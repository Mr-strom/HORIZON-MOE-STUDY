//! Bounded, supervised fixture stdio protocol. Output is data, never commands.
use crate::supervisor::{ApprovedFixture, FixtureMode, Supervisor, WorkerReport};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read, Write},
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender, TrySendError},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::SECURITY_ATTRIBUTES,
    System::{Pipes::*, Threading::*},
};
// Peek before reading the single-reader byte pipe: no read waits for new bytes.
// The stop flag closes outstanding reader loops even if job termination reports failure.
struct PipeReader {
    file: File,
    stop: Arc<AtomicBool>,
}
impl Read for PipeReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        loop {
            if self.stop.load(Ordering::Acquire) {
                return Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    "IPC reader stopped",
                ));
            }
            let mut available = 0;
            let ok = unsafe {
                PeekNamedPipe(
                    self.file.as_raw_handle(),
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null_mut(),
                    &mut available,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() == Some(ERROR_BROKEN_PIPE as i32) {
                    return Ok(0);
                }
                return Err(error);
            }
            if available > 0 {
                let take = buffer.len().min(available as usize);
                return self.file.read(&mut buffer[..take]);
            }
            thread::sleep(Duration::from_millis(2));
        }
    }
}
pub(crate) struct ChildPipes {
    pub stdin: OwnedHandle,
    pub stdout: OwnedHandle,
    pub stderr: OwnedHandle,
}
pub(crate) struct ParentPipes {
    stdin: File,
    stdout: File,
    stderr: File,
}
fn pipe(parent_reads: bool) -> io::Result<(OwnedHandle, OwnedHandle)> {
    unsafe {
        let (mut r, mut w) = (std::ptr::null_mut(), std::ptr::null_mut());
        let sa = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: std::ptr::null_mut(),
            bInheritHandle: 1,
        };
        if CreatePipe(
            &mut r,
            &mut w,
            &sa,
            if parent_reads { 4096 } else { 131072 },
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let r = OwnedHandle::from_raw_handle(r);
        let w = OwnedHandle::from_raw_handle(w);
        let (parent, child) = if parent_reads { (r, w) } else { (w, r) };
        if SetHandleInformation(parent.as_raw_handle(), HANDLE_FLAG_INHERIT, 0) == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok((parent, child))
    }
}
pub(crate) fn create_pipes() -> io::Result<(ChildPipes, ParentPipes)> {
    let (input, stdin) = pipe(false)?;
    let (output, stdout) = pipe(true)?;
    let (error, stderr) = pipe(true)?;
    Ok((
        ChildPipes {
            stdin,
            stdout,
            stderr,
        },
        ParentPipes {
            stdin: File::from(input),
            stdout: File::from(output),
            stderr: File::from(error),
        },
    ))
}
pub(crate) struct HandleList {
    storage: Vec<usize>,
    handles: Box<[HANDLE; 3]>,
    initialized: bool,
}
impl HandleList {
    pub fn pointer(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.storage.as_mut_ptr() as _
    }
    pub fn new(p: &ChildPipes) -> io::Result<Self> {
        unsafe {
            let mut size = 0;
            InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut size);
            let mut result = Self {
                storage: vec![0; size.div_ceil(size_of::<usize>())],
                handles: Box::new([
                    p.stdin.as_raw_handle(),
                    p.stdout.as_raw_handle(),
                    p.stderr.as_raw_handle(),
                ]),
                initialized: false,
            };
            if InitializeProcThreadAttributeList(result.pointer(), 1, 0, &mut size) == 0 {
                return Err(io::Error::last_os_error());
            }
            result.initialized = true;
            if UpdateProcThreadAttribute(
                result.pointer(),
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                result.handles.as_mut_ptr() as _,
                size_of::<[HANDLE; 3]>(),
                std::ptr::null_mut(),
                std::ptr::null(),
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok(result)
        }
    }
}
impl Drop for HandleList {
    fn drop(&mut self) {
        if self.initialized {
            unsafe {
                DeleteProcThreadAttributeList(self.pointer());
            }
        }
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixtureScenario {
    Stream,
    Delayed,
    Cooperative,
    IgnoreCancel,
    Crash,
    Invalid,
    Oversized,
    Excessive,
    Flood,
    Hang,
    NoReady,
    Stderr,
    Tree,
    WrongId,
    Duplicate,
    BrokenPipe,
}
impl FixtureScenario {
    pub(crate) fn arg(self) -> &'static str {
        match self {
            Self::Stream => "ipc_stream",
            Self::Delayed => "ipc_delayed",
            Self::Cooperative => "ipc_cooperative",
            Self::IgnoreCancel => "ipc_ignore",
            Self::Crash => "ipc_crash",
            Self::Invalid => "ipc_invalid",
            Self::Oversized => "ipc_oversized",
            Self::Excessive => "ipc_excessive",
            Self::Flood => "ipc_flood",
            Self::Hang => "ipc_hang",
            Self::NoReady => "ipc_no_ready",
            Self::Stderr => "ipc_stderr",
            Self::Tree => "ipc_tree",
            Self::WrongId => "ipc_wrong_id",
            Self::Duplicate => "ipc_duplicate",
            Self::BrokenPipe => "ipc_broken_pipe",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    WorkerReady,
    Request,
    OutputChunk,
    Completed,
    Error,
    CancelRequest,
    CancelAcknowledged,
    Status,
    Metrics,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    pub version: u8,
    pub request_id: String,
    pub kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}
impl Frame {
    pub fn new(kind: Kind, id: &str, text: Option<String>, sequence: Option<u32>) -> Self {
        Self {
            version: 1,
            request_id: id.into(),
            kind,
            text,
            sequence,
        }
    }
}
/// Count raw bytes (including newline) before extending the frame buffer.
pub fn read_frame(reader: &mut impl BufRead, limit: usize) -> io::Result<Option<Frame>> {
    let mut line = Vec::new();
    loop {
        let bytes = reader.fill_buf()?;
        if bytes.is_empty() {
            return if line.is_empty() {
                Ok(None)
            } else {
                Err(io::Error::other("Unterminated protocol frame"))
            };
        }
        let newline = bytes.iter().position(|b| *b == b'\n');
        let count = newline.map(|i| i + 1).unwrap_or(bytes.len());
        if line.len() + count > limit {
            return Err(io::Error::other("Protocol message quota exceeded"));
        }
        line.extend_from_slice(&bytes[..count]);
        reader.consume(count);
        if newline.is_some() {
            let frame: Frame = serde_json::from_slice(&line)
                .map_err(|_| io::Error::other("Malformed protocol message"))?;
            if frame.version != 1 || frame.request_id.len() > 128 {
                return Err(io::Error::other(
                    "Unsupported protocol version or request ID",
                ));
            }
            return Ok(Some(frame));
        }
    }
}
fn send(writer: &mut File, frame: &Frame) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(frame)?;
    bytes.push(b'\n');
    if bytes.len() > 32768 {
        return Err(io::Error::other("Controller message limit"));
    }
    writer.write_all(&bytes)
}
#[derive(Clone)]
pub struct Limits {
    pub message: usize,
    pub output: usize,
    pub stderr: usize,
    pub queue: usize,
    pub handshake: Duration,
    pub idle: Duration,
    pub overall: Duration,
    pub grace: Duration,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            message: 65536,
            output: 2 * 1024 * 1024,
            stderr: 256 * 1024,
            queue: 256,
            handshake: Duration::from_secs(2),
            idle: Duration::from_secs(2),
            overall: Duration::from_secs(8),
            grace: Duration::from_millis(250),
        }
    }
}
impl Limits {
    fn validate(&self) -> io::Result<()> {
        if !(128..=65536).contains(&self.message)
            || !(1..=2 * 1024 * 1024).contains(&self.output)
            || !(1..=256 * 1024).contains(&self.stderr)
            || !(1..=256).contains(&self.queue)
            || [self.handshake, self.idle, self.overall, self.grace]
                .iter()
                .any(|d| d.is_zero() || *d > Duration::from_secs(30))
        {
            return Err(io::Error::other("IPC limits outside engineering bounds"));
        }
        Ok(())
    }
}
#[derive(Clone, Serialize)]
pub struct IpcReport {
    pub profiling_enabled: bool,
    pub telemetry_samples: std::collections::VecDeque<crate::telemetry::Sample>,
    pub request_id: String,
    pub backend: String,
    pub peak_observed_working_set_bytes: Option<usize>,
    pub peak_observed_private_bytes: Option<usize>,
    pub state: String,
    pub output: String,
    pub stderr: String,
    pub reason: Option<String>,
    pub terminal_count: u32,
    pub chunks: u32,
    pub cancel_acknowledged: bool,
    pub cancellation_requested: bool,
    pub worker: Option<WorkerReport>,
    pub metrics: Option<serde_json::Value>,
    pub minimum_system_available_bytes: Option<u64>,
    pub initial_system_available_bytes: Option<u64>,
    pub final_system_available_bytes: Option<u64>,
}
impl IpcReport {
    pub fn cleanup_confirmed(&self) -> bool {
        self.worker
            .as_ref()
            .is_some_and(|w| w.exit_code.is_some() && w.active_process_ids.is_empty())
    }
    pub fn terminal(&self) -> bool {
        self.terminal_count == 1
    }
}
enum Input {
    Frame(io::Result<Option<Frame>>),
    Stderr(Vec<u8>),
    StderrDone(Option<String>),
}
fn enqueue(tx: &SyncSender<Input>, value: Input, overflow: &AtomicBool) -> bool {
    match tx.try_send(value) {
        Ok(()) => true,
        Err(TrySendError::Full(_)) => {
            overflow.store(true, Ordering::Release);
            false
        }
        Err(_) => false,
    }
}
#[derive(Clone)]
pub struct ChatReport {
    pub metrics: Option<serde_json::Value>,
    pub output: String,
    pub state: String,
    pub reason: Option<String>,
    pub terminal_count: u32,
}
impl ChatReport {
    pub fn terminal(&self) -> bool {
        self.terminal_count == 1
    }
}
pub struct IpcSession {
    #[cfg(feature = "reliability-tests")]
    failure_test_handle: std::os::windows::io::OwnedHandle,
    report: Arc<Mutex<IpcReport>>,
    cancel: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}
impl IpcSession {
    pub fn start(
        fixture: &ApprovedFixture,
        scenario: FixtureScenario,
        limits: Limits,
    ) -> io::Result<Self> {
        limits.validate()?;
        Self::start_inner(
            fixture,
            FixtureMode::Ipc(scenario),
            limits,
            "fixture diagnostic".into(),
            false,
        )
    }
    pub(crate) fn start_inference(worker: &ApprovedFixture, payload: String) -> io::Result<Self> {
        if payload.len() > 16000 {
            return Err(io::Error::other(
                "Inference input exceeds 16,000 UTF-8 bytes",
            ));
        }
        Self::start_inner(
            worker,
            FixtureMode::Inference,
            Limits {
                output: 32768,
                idle: Duration::from_secs(90),
                overall: Duration::from_secs(120),
                ..Limits::default()
            },
            payload,
            true,
        )
    }
    fn start_inner(
        fixture: &ApprovedFixture,
        mode: FixtureMode,
        limits: Limits,
        payload: String,
        real: bool,
    ) -> io::Result<Self> {
        let (supervisor, pipes) = Supervisor::launch_ipc(fixture, mode)?;
        #[cfg(feature = "reliability-tests")]
        let failure_test_handle = supervisor.failure_test_handle()?;
        let report = Arc::new(Mutex::new(IpcReport {
            profiling_enabled: crate::telemetry::enabled(),
            telemetry_samples: std::collections::VecDeque::new(),
            request_id: crate::domain::id(),
            backend: if real { "llama.cpp_cpu" } else { "fixture" }.into(),
            peak_observed_working_set_bytes: None,
            peak_observed_private_bytes: None,
            state: "starting".into(),
            output: String::new(),
            stderr: String::new(),
            reason: None,
            terminal_count: 0,
            chunks: 0,
            cancel_acknowledged: false,
            cancellation_requested: false,
            worker: None,
            metrics: None,
            minimum_system_available_bytes: None,
            initial_system_available_bytes: if real {
                crate::diagnostics::diagnostics().system_available_bytes
            } else {
                None
            },
            final_system_available_bytes: None,
        }));
        let cancel = Arc::new(AtomicBool::new(false));
        let state = report.clone();
        let signal = cancel.clone();
        let task = thread::Builder::new()
            .name("horizon-ipc".into())
            .spawn(move || run(supervisor, pipes, limits, state, signal, payload, real))?;
        Ok(Self {
            #[cfg(feature = "reliability-tests")]
            failure_test_handle,
            report,
            cancel,
            thread: Some(task),
        })
    }
    pub fn snapshot(&self) -> IpcReport {
        self.report
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
    pub fn chat_snapshot(&self) -> ChatReport {
        let r = self.report.lock().unwrap_or_else(|e| e.into_inner());
        ChatReport {
            metrics: if r.terminal() {
                r.metrics.clone()
            } else {
                None
            },
            output: r.output.clone(),
            state: r.state.clone(),
            reason: r.reason.clone(),
            terminal_count: r.terminal_count,
        }
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }
    /// Explicit test feature only; abrupt exit of this owned root, no arbitrary PID API.
    #[cfg(feature = "reliability-tests")]
    pub fn simulate_owned_worker_failure(&self) -> io::Result<()> {
        use std::os::windows::io::AsRawHandle;
        let ok = unsafe {
            windows_sys::Win32::System::Threading::TerminateProcess(
                self.failure_test_handle.as_raw_handle(),
                0xE103,
            )
        };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}
impl IpcSession {
    pub fn shutdown(&mut self) {
        self.cancel();
        if let Some(task) = self.thread.take() {
            let _ = task.join();
        }
    }
}
impl Drop for IpcSession {
    fn drop(&mut self) {
        self.shutdown();
    }
}
fn run(
    mut supervisor: Supervisor,
    pipes: ParentPipes,
    limits: Limits,
    state: Arc<Mutex<IpcReport>>,
    cancel: Arc<AtomicBool>,
    payload: String,
    real: bool,
) {
    let ParentPipes {
        mut stdin,
        stdout,
        stderr,
    } = pipes;
    let (tx, rx) = mpsc::sync_channel(limits.queue);
    let overflow = Arc::new(AtomicBool::new(false));
    let stop = Arc::new(AtomicBool::new(false));
    let out_stop = stop.clone();
    let err_stop = stop.clone();
    let out_tx = tx.clone();
    let out_overflow = overflow.clone();
    let message_limit = limits.message;
    let stdout_task = thread::spawn(move || {
        let mut reader = BufReader::with_capacity(
            4096,
            PipeReader {
                file: stdout,
                stop: out_stop,
            },
        );
        loop {
            let item = read_frame(&mut reader, message_limit);
            let done = !matches!(item, Ok(Some(_)));
            if !enqueue(&out_tx, Input::Frame(item), &out_overflow) || done {
                break;
            }
        }
    });
    let err_overflow = overflow.clone();
    let stderr_task = thread::spawn(move || {
        let mut reader = PipeReader {
            file: stderr,
            stop: err_stop,
        };
        let mut bytes = [0; 4096];
        loop {
            match reader.read(&mut bytes) {
                Ok(0) => {
                    enqueue(&tx, Input::StderrDone(None), &err_overflow);
                    break;
                }
                Err(e) => {
                    enqueue(&tx, Input::StderrDone(Some(e.to_string())), &err_overflow);
                    break;
                }
                Ok(n) => {
                    if !enqueue(&tx, Input::Stderr(bytes[..n].to_vec()), &err_overflow) {
                        break;
                    }
                }
            }
        }
    });
    let id = state
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .request_id
        .clone();
    let start = Instant::now();
    let mut last = start;
    let mut sampler = crate::telemetry::Sampler::default();
    let (mut ready, mut completed, mut eof, mut stderr_eof) = (false, false, false, false);
    let mut cancelling = None;
    let mut root_exited_at = None;
    let mut sequence = 0;
    let mut outcome = "error";
    let mut reason: String;
    loop {
        let now = Instant::now();
        if cancel.load(Ordering::Acquire) && cancelling.is_none() {
            cancelling = Some(now);
            {
                let mut r = state.lock().unwrap_or_else(|e| e.into_inner());
                r.state = "cancelling".into();
                r.cancellation_requested = true;
            }
            // At most one bounded request plus one cancel, under 34 KiB total into the 128 KiB input pipe.
            if let Err(e) = send(
                &mut stdin,
                &Frame::new(Kind::CancelRequest, &id, None, None),
            ) {
                reason = format!("Cancel pipe: {e}");
                break;
            }
        }
        if let Some(at) = cancelling {
            if now.duration_since(at) >= limits.grace {
                outcome = "cancelled";
                reason = "Cancellation grace expired".into();
                break;
            }
        }
        if overflow.load(Ordering::Acquire) {
            reason = "Event queue quota exceeded".into();
            break;
        }
        if now.duration_since(start) >= limits.overall {
            reason = "Overall request deadline exceeded".into();
            break;
        }
        if !ready && now.duration_since(start) >= limits.handshake {
            reason = "WorkerReady handshake deadline exceeded".into();
            break;
        }
        if ready && !completed && cancelling.is_none() && now.duration_since(last) >= limits.idle {
            reason = "Output idle deadline exceeded".into();
            break;
        }
        match rx.recv_timeout(Duration::from_millis(10)) {
            Ok(Input::StderrDone(error)) => {
                stderr_eof = true;
                if let Some(error) = error {
                    reason = format!("Stderr pipe: {error}");
                    break;
                }
            }
            Ok(Input::Stderr(bytes)) => {
                let text = String::from_utf8_lossy(&bytes);
                let mut r = state.lock().unwrap_or_else(|e| e.into_inner());
                if r.stderr.len() + text.len() > limits.stderr {
                    reason = "Stderr quota exceeded".into();
                    break;
                }
                r.stderr.push_str(&text);
            }
            Ok(Input::Frame(Err(e))) => {
                reason = e.to_string();
                break;
            }
            Ok(Input::Frame(Ok(None))) => {
                eof = true;
            }
            Ok(Input::Frame(Ok(Some(frame)))) => {
                if !ready {
                    if frame.kind != Kind::WorkerReady
                        || !frame.request_id.is_empty()
                        || frame.text.is_some()
                        || frame.sequence.is_some()
                    {
                        reason = "Unexpected handshake message".into();
                        break;
                    }
                    ready = true;
                    last = now;
                    state.lock().unwrap_or_else(|e| e.into_inner()).state = "streaming".into();
                    if cancelling.is_none() {
                        if let Err(e) = send(
                            &mut stdin,
                            &Frame::new(Kind::Request, &id, Some(payload.clone()), None),
                        ) {
                            reason = format!("Request pipe: {e}");
                            break;
                        }
                    }
                } else {
                    if frame.request_id != id {
                        reason = "Request ID mismatch".into();
                        break;
                    }
                    if cancelling.is_some() {
                        if frame.kind == Kind::CancelAcknowledged {
                            state
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .cancel_acknowledged = true;
                        }
                        continue;
                    }
                    if completed {
                        reason = "Late or duplicate protocol message".into();
                        break;
                    }
                    match frame.kind {
                        Kind::Status if real => {
                            let phase = frame.text.unwrap_or_default();
                            if !["loading", "ready", "generating"].contains(&phase.as_str()) {
                                reason = "Invalid inference phase".into();
                                break;
                            }
                            state.lock().unwrap_or_else(|e| e.into_inner()).state = phase;
                            last = now;
                        }
                        Kind::Metrics if real => {
                            state.lock().unwrap_or_else(|e| e.into_inner()).metrics = frame
                                .text
                                .as_ref()
                                .and_then(|s| serde_json::from_str(s).ok());
                        }
                        Kind::OutputChunk => {
                            if frame.sequence != Some(sequence) || frame.text.is_none() {
                                reason = "Invalid output sequence or payload".into();
                                break;
                            }
                            let text = frame.text.unwrap();
                            let mut r = state.lock().unwrap_or_else(|e| e.into_inner());
                            if r.output.len() + text.len() > limits.output {
                                reason = "Output quota exceeded".into();
                                break;
                            }
                            r.output.push_str(&text);
                            r.chunks += 1;
                            sequence += 1;
                            last = now;
                        }
                        Kind::Completed if frame.text.is_none() && frame.sequence.is_none() => {
                            completed = true;
                            last = now;
                        }
                        Kind::Error => {
                            reason = frame.text.unwrap_or_else(|| "Worker error".into());
                            break;
                        }
                        _ => {
                            reason = "Unexpected protocol message".into();
                            break;
                        }
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                eof = true;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if sampler.due(now) && real {
            let accounting_started = Instant::now();
            let d = crate::diagnostics::diagnostics();
            let accounting = supervisor.sample_now();
            let mut r = state.lock().unwrap_or_else(|e| e.into_inner());
            r.profiling_enabled = crate::telemetry::enabled();
            if let Some(available) = d.system_available_bytes {
                r.minimum_system_available_bytes = Some(
                    r.minimum_system_available_bytes
                        .unwrap_or(available)
                        .min(available),
                );
                if available < 768 * 1024 * 1024 {
                    reason = "System memory pressure: safe stop below 768 MiB available".into();
                    break;
                }
            }
            if crate::telemetry::enabled() {
                let mut sample = sampler.capture(&accounting, now, start.elapsed(), &d);
                sample.worker_accounting_cost_us = accounting_started.elapsed().as_micros() as u64;
                let stop = sampler.pressure_reading(d.system_available_bytes, &sample.system);
                crate::telemetry::retain_sample(&mut r.telemetry_samples, sample);
                if stop {
                    reason="Safe stop: sustained system page-ins with low available RAM (not Horizon-attributed paging)".into();
                    break;
                }
            }
        }
        let worker = supervisor.snapshot();
        {
            let mut r = state.lock().unwrap_or_else(|e| e.into_inner());
            let ws: Option<usize> = worker
                .processes
                .iter()
                .try_fold(0usize, |sum, p| sum.checked_add(p.working_set_bytes?));
            let private: Option<usize> = worker
                .processes
                .iter()
                .try_fold(0usize, |sum, p| sum.checked_add(p.private_commit_bytes?));
            if let Some(ws) = ws {
                r.peak_observed_working_set_bytes =
                    Some(r.peak_observed_working_set_bytes.unwrap_or(0).max(ws));
            }
            if let Some(private) = private {
                r.peak_observed_private_bytes =
                    Some(r.peak_observed_private_bytes.unwrap_or(0).max(private));
            }
        }
        let exited = worker.exit_code.is_some();
        state.lock().unwrap_or_else(|e| e.into_inner()).worker = Some(worker.clone());
        // A descendant can retain an inherited pipe after the root dies. Drain
        // briefly, then clean the owned job rather than waiting for an idle timeout.
        if exited && !(eof && stderr_eof) {
            let at = root_exited_at.get_or_insert(now);
            if now.duration_since(*at) >= Duration::from_millis(250) {
                if cancelling.is_some() {
                    outcome = "cancelled";
                } else if completed && worker.exit_code == Some(0) {
                    outcome = "completed";
                }
                reason = "Worker exited while diagnostic pipes remained open".into();
                break;
            }
        }
        if exited && eof && stderr_eof {
            if cancelling.is_some() {
                outcome = "cancelled";
                reason = "Worker exited after cancellation".into();
            } else if completed && worker.exit_code == Some(0) {
                outcome = "completed";
                reason = "Completed".into();
            } else {
                reason = format!(
                    "Worker exited before valid completion: {:?}",
                    worker.exit_code
                );
            }
            break;
        }
        if completed && now.duration_since(last) >= limits.grace {
            outcome = "completed";
            reason = "Completed; cleaned remaining worker processes".into();
            break;
        }
    }
    drop(rx);
    stop.store(true, Ordering::Release);
    drop(stdin);
    let mut current = supervisor.snapshot();
    if current.exit_code.is_some() {
        let settle = Instant::now() + Duration::from_millis(50);
        while !current.active_process_ids.is_empty() && Instant::now() < settle {
            thread::sleep(Duration::from_millis(5));
            current = supervisor.snapshot();
        }
    }
    let cleanup = if current.exit_code.is_some() && current.active_process_ids.is_empty() {
        Ok(current)
    } else {
        supervisor.terminate()
    };
    let _ = stdout_task.join();
    let _ = stderr_task.join();
    let mut r = state.lock().unwrap_or_else(|e| e.into_inner());
    match cleanup {
        Ok(worker) => r.worker = Some(worker),
        Err(e) => {
            outcome = "error";
            reason = format!("{reason}; cleanup: {e}");
            r.worker = Some(supervisor.snapshot());
        }
    }
    if real && crate::telemetry::enabled() {
        if let Some(worker) = r.worker.as_ref() {
            let d = crate::diagnostics::diagnostics();
            let sample = sampler.capture(worker, Instant::now(), start.elapsed(), &d);
            crate::telemetry::retain_sample(&mut r.telemetry_samples, sample);
        }
    }
    r.profiling_enabled = crate::telemetry::enabled();
    r.state = outcome.into();
    r.reason = Some(reason);
    r.terminal_count = 1;
    if real {
        r.final_system_available_bytes = crate::diagnostics::diagnostics().system_available_bytes;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reader_stop_releases_an_empty_open_pipe() {
        let (_child, parent) = create_pipes().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let signal = stop.clone();
        let task = thread::spawn(move || {
            let mut reader = PipeReader {
                file: parent.stdout,
                stop: signal,
            };
            reader.read(&mut [0; 16])
        });
        thread::sleep(Duration::from_millis(10));
        let start = Instant::now();
        stop.store(true, Ordering::Release);
        assert_eq!(
            task.join().unwrap().unwrap_err().kind(),
            io::ErrorKind::Interrupted
        );
        assert!(start.elapsed() < Duration::from_millis(500));
    }
    #[test]
    fn queue_cannot_grow_for_slow_consumer() {
        let (tx, rx) = mpsc::sync_channel(2);
        let overflow = AtomicBool::new(false);
        assert!(enqueue(&tx, Input::Stderr(vec![1]), &overflow));
        assert!(enqueue(&tx, Input::Stderr(vec![2]), &overflow));
        assert!(!enqueue(&tx, Input::Stderr(vec![3]), &overflow));
        assert!(overflow.load(Ordering::Acquire));
        assert_eq!(rx.try_iter().count(), 2);
    }
}
