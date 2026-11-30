use crate::{
    supervisor::ApprovedFixture,
    worker_ipc::{Frame, IpcSession, Kind},
};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    net::TcpListener,
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
pub const MODEL_ID: &str = "qwen25-coder-1.5b-cpu";
pub const MODEL_SHA: &str = "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046";
pub const MODEL_BYTES: u64 = 1117320768;
pub const OUTPUT_TOKEN_LIMIT: u32 = if cfg!(feature = "reliability-tests") {
    512
} else {
    384
};
pub const DEFAULT_OUTPUT_TOKEN_LIMIT: u32 = if cfg!(feature = "reliability-tests") {
    512
} else {
    128
};
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("Horizon project root")
}
pub fn model_path() -> PathBuf {
    root().join("models/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf")
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InferenceRequest {
    pub messages: Vec<ChatMessage>,
    pub max_tokens: u32,
    pub probe: bool,
}
impl InferenceRequest {
    pub fn validate(&self) -> io::Result<()> {
        if self.max_tokens == 0
            || self.max_tokens > OUTPUT_TOKEN_LIMIT
            || self.messages.len() > 30
            || self
                .messages
                .iter()
                .any(|m| !["system", "user", "assistant"].contains(&m.role.as_str()))
            || serde_json::to_vec(self)?.len() > 16000
        {
            return Err(io::Error::other(
                "Real request exceeds compiled output-token, message-count or 16,000-byte input limit",
            ));
        }
        Ok(())
    }
}
/// The exact chat-completions payload. Keep request text and runtime defaults unchanged.
pub fn chat_completion_body(request: &InferenceRequest) -> io::Result<serde_json::Value> {
    request.validate()?;
    Ok(
        serde_json::json!({"messages":request.messages,"max_tokens":request.max_tokens,"temperature":0,"stream":true,"stream_options":{"include_usage":true}}),
    )
}
pub fn start(request: InferenceRequest) -> io::Result<IpcSession> {
    request.validate()?;
    if !request.probe
        && crate::diagnostics::diagnostics()
            .system_available_bytes
            .unwrap_or(0)
            < 3072 * 1024 * 1024
    {
        return Err(io::Error::other("Real baseline requires at least 3 GiB system available RAM before loading. Close other applications manually and retry."));
    }
    let worker = std::env::current_exe()?
        .parent()
        .ok_or_else(|| io::Error::other("No executable directory"))?
        .join("horizon-inference-worker.exe");
    let approved = ApprovedFixture::approve_inference(&worker)?;
    IpcSession::start_inference(&approved, serde_json::to_string(&request)?)
}
pub fn start_with_worker(worker: &Path, request: InferenceRequest) -> io::Result<IpcSession> {
    request.validate()?;
    if !request.probe
        && crate::diagnostics::diagnostics()
            .system_available_bytes
            .unwrap_or(0)
            < 3072 * 1024 * 1024
    {
        return Err(io::Error::other(
            "At least 3 GiB system available RAM is required",
        ));
    }
    let approved = ApprovedFixture::approve_inference(worker)?;
    IpcSession::start_inference(&approved, serde_json::to_string(&request)?)
}
fn locked_hash(path: &Path, expected: &str, cancel: &AtomicBool) -> io::Result<File> {
    let mut file = OpenOptions::new().read(true).share_mode(1).open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(io::Error::other("Cancelled during integrity check"));
        }
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    if format!("{:x}", hash.finalize()) != expected {
        return Err(io::Error::other(format!(
            "Integrity check failed: {}",
            path.file_name().unwrap_or_default().to_string_lossy()
        )));
    }
    Ok(file)
}
struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn command(runtime: &Path) -> Command {
    let mut cmd = Command::new(runtime.join("llama-server.exe"));
    cmd.current_dir(runtime)
        .env_clear()
        .env(
            "SystemRoot",
            std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()),
        )
        .env("PATH", runtime)
        .creation_flags(0x08000000);
    cmd
}
fn capture(runtime: &Path, args: &[&str]) -> io::Result<String> {
    let mut child = ChildGuard(
        command(runtime)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?,
    );
    let out = child.0.stdout.take().unwrap();
    let err = child.0.stderr.take().unwrap();
    let exceeded = Arc::new(AtomicBool::new(false));
    let a = exceeded.clone();
    let b = exceeded.clone();
    let read = |mut reader: Box<dyn Read + Send>, signal: Arc<AtomicBool>| {
        let mut data = Vec::new();
        let result = reader.by_ref().take(131073).read_to_end(&mut data);
        if data.len() > 131072 {
            signal.store(true, Ordering::Release);
        }
        result.map(|_| data)
    };
    let t1 = thread::spawn(move || read(Box::new(out), a));
    let t2 = thread::spawn(move || read(Box::new(err), b));
    let start = Instant::now();
    loop {
        if exceeded.load(Ordering::Acquire) || start.elapsed() > Duration::from_secs(8) {
            return Err(io::Error::other(
                "Runtime probe exceeded bounded output/time",
            ));
        }
        if child.0.try_wait()?.is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    let mut bytes = t1
        .join()
        .map_err(|_| io::Error::other("Probe reader failed"))??;
    bytes.extend(
        t2.join()
            .map_err(|_| io::Error::other("Probe reader failed"))??,
    );
    if exceeded.load(Ordering::Acquire) {
        return Err(io::Error::other("Runtime help too large"));
    }
    Ok(String::from_utf8_lossy(&bytes).into())
}
fn emit(kind: Kind, id: &str, text: Option<String>, sequence: Option<u32>) -> io::Result<()> {
    let frame = Frame::new(kind, id, text, sequence);
    let bytes = serde_json::to_vec(&frame)?;
    if bytes.len() > 65535 {
        return Err(io::Error::other("Worker protocol output too large"));
    }
    let mut stdout = io::stdout().lock();
    stdout.write_all(&bytes)?;
    stdout.write_all(b"\n")?;
    stdout.flush()
}
pub fn worker_main() -> io::Result<()> {
    emit(Kind::WorkerReady, "", None, None)?;
    let mut input = BufReader::new(io::stdin());
    let frame = crate::worker_ipc::read_frame(&mut input, 65536)?
        .ok_or_else(|| io::Error::other("No request"))?;
    let id = frame.request_id;
    if frame.kind == Kind::CancelRequest {
        return emit(Kind::CancelAcknowledged, &id, None, None);
    }
    if frame.kind != Kind::Request {
        return Err(io::Error::other("Expected Request"));
    }
    let request: InferenceRequest = serde_json::from_str(frame.text.as_deref().unwrap_or(""))?;
    request.validate()?;
    let cancelled = Arc::new(AtomicBool::new(false));
    let signal = cancelled.clone();
    let request_id = id.clone();
    thread::spawn(move || {
        while let Ok(Some(frame)) = crate::worker_ipc::read_frame(&mut input, 65536) {
            if frame.kind == Kind::CancelRequest && frame.request_id == request_id {
                signal.store(true, Ordering::Release);
                break;
            }
        }
    });
    let result = generate(&id, request, &cancelled);
    if cancelled.load(Ordering::Acquire) {
        emit(Kind::CancelAcknowledged, &id, None, None)
    } else {
        match result {
            Ok(()) => emit(Kind::Completed, &id, None, None),
            Err(e) => emit(Kind::Error, &id, Some(e.to_string()), None),
        }
    }
}
fn generate(id: &str, request: InferenceRequest, cancel: &AtomicBool) -> io::Result<()> {
    emit(Kind::Status, id, Some("loading".into()), None)?;
    let verification_started = Instant::now();
    let runtime = root().join("runtimes/llama-b12015");
    let manifest: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("../../../docs/llama-b12015-manifest.json"))?;
    let mut guards = Vec::new();
    for entry in std::fs::read_dir(&runtime)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".dll") && !manifest.contains_key(&name) {
            return Err(io::Error::other("Unapproved runtime DLL present"));
        }
    }
    for (name, sha) in &manifest {
        guards.push(locked_hash(&runtime.join(name), sha, cancel)?);
    }
    let help = capture(&runtime, &["--help"])?;
    let flags = [
        "--device",
        "--n-gpu-layers",
        "--threads",
        "--ctx-size",
        "--parallel",
        "--host",
        "--port",
        "--api-key",
        "--no-webui",
    ];
    for flag in flags {
        if !help.contains(flag) {
            return Err(io::Error::other(format!(
                "Pinned runtime does not advertise required flag {flag}"
            )));
        }
    }
    let devices = capture(&runtime, &["--list-devices"])?;
    let version = capture(&runtime, &["--version"])?;
    if devices.to_ascii_lowercase().contains("vulkan")
        || devices.to_ascii_lowercase().contains("cuda")
        || devices.to_ascii_lowercase().contains("hip")
        || devices.to_ascii_lowercase().contains("metal")
    {
        return Err(io::Error::other("GPU device found in CPU-only runtime"));
    }
    let advertised_controls: Vec<_> = help
        .lines()
        .filter(|line| {
            [
                "--threads-batch",
                "--batch-size",
                "--ubatch-size",
                "--load-mode",
                "--cache-type-k",
                "--cache-type-v",
                "--cache-prompt",
                "--jinja",
            ]
            .iter()
            .any(|flag| line.contains(flag))
        })
        .map(|line| line.chars().take(256).collect::<String>())
        .take(16)
        .collect();
    let sampling_help: Vec<_> = help
        .lines()
        .filter(|line| {
            [
                "--temp",
                "--top-p",
                "--top-k",
                "--min-p",
                "--repeat-penalty",
                "--repeat-last-n",
                "--presence-penalty",
                "--frequency-penalty",
            ]
            .iter()
            .any(|flag| line.contains(flag))
        })
        .take(16)
        .map(|line| line.chars().take(256).collect::<String>())
        .collect();
    let evidence = serde_json::json!({"runtime":"llama.cpp b12015 CPU x64","version":version.trim(),"devices":devices.trim(),"cpu_only_flags_verified":true,"model_sha256":MODEL_SHA,"model_bytes":MODEL_BYTES,"runtime_advertised_controls":advertised_controls,"runtime_sampling_help":sampling_help});
    if request.probe {
        emit(Kind::Metrics, id, Some(evidence.to_string()), None)?;
        return Ok(());
    }
    let model = model_path();
    guards.push(locked_hash(&model, MODEL_SHA, cancel)?);
    if cancel.load(Ordering::Acquire) {
        return Err(io::Error::other("Cancelled before load"));
    }
    let integrity_ms = verification_started.elapsed().as_millis();
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let mut random = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut random);
    let key = random
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let port_text = port.to_string();
    drop(listener);
    let load_started = Instant::now();
    let mut server = ChildGuard(
        command(&runtime)
            .args([
                "--model",
                model
                    .to_str()
                    .ok_or_else(|| io::Error::other("Invalid model path"))?,
                "--device",
                "none",
                "--n-gpu-layers",
                "0",
                "--threads",
                "4",
                "--ctx-size",
                "2048",
                "--parallel",
                "1",
                "--host",
                "127.0.0.1",
                "--port",
                &port_text,
                "--api-key",
                &key,
                "--no-webui",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?,
    );
    let logs = server
        .0
        .stderr
        .take()
        .ok_or_else(|| io::Error::other("Missing server log pipe"))?;
    let secret = key.clone();
    let _logs = thread::spawn(move || {
        let mut logs = BufReader::new(logs);
        while let Ok(Some(line)) = bounded_line(&mut logs, 65536) {
            eprint!(
                "{}",
                String::from_utf8_lossy(&line).replace(&secret, "[redacted]")
            );
        }
    });
    let url = format!("http://127.0.0.1:{port}");
    let health = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_millis(200))
        .timeout(Duration::from_millis(500))
        .build()
        .map_err(io::Error::other)?;
    loop {
        if cancel.load(Ordering::Acquire) {
            return Ok(());
        }
        if server.0.try_wait()?.is_some() {
            return Err(io::Error::other(
                "llama-server exited while loading; inspect bounded stderr",
            ));
        }
        if load_started.elapsed() > Duration::from_secs(75) {
            return Err(io::Error::other("Model load deadline exceeded"));
        }
        if !owns_loopback_port(server.0.id(), port)
            .map_err(|e| io::Error::other(format!("Loopback ownership verification: {e}")))?
        {
            thread::sleep(Duration::from_millis(50));
            continue;
        }
        if let Ok(response) = health.get(format!("{url}/health")).bearer_auth(&key).send() {
            if response.status().is_success() {
                break;
            }
        }
        thread::sleep(Duration::from_millis(100));
    }
    let load_ms = load_started.elapsed().as_millis();
    let unauthorized = health
        .get(format!("{url}/v1/models"))
        .send()
        .map_err(io::Error::other)?;
    if ![401, 403].contains(&unauthorized.status().as_u16()) {
        return Err(io::Error::other(
            "Runtime did not enforce API-key authentication",
        ));
    }
    let modules = loaded_backend_modules(&server.0)
        .map_err(|e| io::Error::other(format!("CPU module verification: {e}")))?;
    if !modules.iter().any(|n| n.starts_with("ggml-cpu-"))
        || modules.iter().any(|n| {
            ["cuda", "vulkan", "hip", "metal", "opencl", "sycl", "rpc"]
                .iter()
                .any(|bad| n.contains(bad))
        })
    {
        return Err(io::Error::other(
            "Loaded backend modules did not prove CPU-only execution",
        ));
    }
    emit(Kind::Status, id, Some("ready".into()), None)?;
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(1))
        .timeout(Duration::from_secs(45))
        .build()
        .map_err(io::Error::other)?;
    emit(Kind::Status, id, Some("generating".into()), None)?;
    let generation = Instant::now();
    let cpu_start = cpu_time(&server.0);
    let body = chat_completion_body(&request)?;
    let body_sha = format!("{:x}", Sha256::digest(serde_json::to_vec(&body)?));
    let response = client
        .post(format!("{url}/v1/chat/completions"))
        .bearer_auth(&key)
        .json(&body)
        .send()
        .map_err(io::Error::other)?;
    if !response.status().is_success() {
        return Err(io::Error::other(format!(
            "Inference HTTP error {}",
            response.status()
        )));
    }
    let mut reader = BufReader::with_capacity(4096, response);
    let mut sequence = 0;
    let mut retained = 0;
    let mut times = Vec::new();
    let mut usage = serde_json::Value::Null;
    let mut server_timings = serde_json::Value::Null;
    let mut finished = false;
    let mut finish_reason: Option<String> = None;
    loop {
        if cancel.load(Ordering::Acquire) {
            return Ok(());
        }
        let Some(line) = bounded_line(&mut reader, 65536)? else {
            break;
        };
        let line = std::str::from_utf8(&line).map_err(io::Error::other)?.trim();
        if let Some(data) = line.strip_prefix("data:") {
            let data = data.trim();
            if data == "[DONE]" {
                finished = true;
                break;
            }
            let value: serde_json::Value = serde_json::from_str(data)?;
            crate::completion::merge_finish_reason(&mut finish_reason, &value)?;
            if let Some(t) = value.get("timings") {
                server_timings = t.clone();
            }
            if let Some(u) = value.get("usage") {
                if !u.is_null() {
                    usage = u.clone();
                }
            }
            if let Some(text) = value
                .pointer("/choices/0/delta/content")
                .and_then(|v| v.as_str())
            {
                if text.is_empty() {
                    continue;
                }
                if retained + text.len() > 32768 {
                    return Err(io::Error::other("Inference output quota exceeded"));
                }
                retained += text.len();
                times.push(generation.elapsed().as_secs_f64() * 1000.0);
                emit(Kind::OutputChunk, id, Some(text.into()), Some(sequence))?;
                sequence += 1;
            }
        }
    }
    if !finished {
        return Err(io::Error::other("SSE ended without completion marker"));
    }
    let mut intervals: Vec<f64> = times.windows(2).map(|t| t[1] - t[0]).collect();
    intervals.sort_by(f64::total_cmp);
    let percentile = |q: f64| {
        intervals
            .get(((intervals.len().saturating_sub(1)) as f64 * q).round() as usize)
            .copied()
    };
    let mut metrics = evidence;
    metrics["request_body_sha256"] = serde_json::json!(body_sha);
    metrics["integrity_and_probe_ms"] = serde_json::json!(integrity_ms);
    metrics["authentication_verified"] = serde_json::json!(true);
    metrics["generation_cpu_percent_machine"] = serde_json::json!(cpu_start
        .zip(cpu_time(&server.0))
        .map(|(a, b)| (b.saturating_sub(a)) as f64
            / (generation.elapsed().as_secs_f64() * 10_000_000.0)
            / std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1) as f64
            * 100.0));
    metrics["loaded_backend_modules"] = serde_json::json!(modules);
    metrics["loopback_owner_verified"] = serde_json::json!(true);
    metrics["model_path"] = serde_json::json!(model);
    metrics["load_ms"] = serde_json::json!(load_ms);
    metrics["ttft_ms"] = serde_json::json!(times.first()); // Historical field: first nonempty SSE content, not proven first tokenizer token.
    metrics["time_to_first_output_ms"] = serde_json::json!(times.first());
    metrics["time_to_first_token_ms"] = serde_json::Value::Null;
    metrics["token_interval_median_ms"] = serde_json::Value::Null;
    metrics["token_interval_p95_ms"] = serde_json::Value::Null;
    metrics["maximum_token_pause_ms"] = serde_json::Value::Null;
    metrics["generation_total_ms"] = serde_json::json!(generation.elapsed().as_secs_f64() * 1000.0);
    metrics["configured_inference_threads"] = serde_json::json!(4);
    metrics["context_tokens"] = serde_json::json!(2048);
    metrics["maximum_output_tokens"] = serde_json::json!(request.max_tokens);
    metrics["temperature"] = serde_json::json!(0);
    metrics["model_handle_read_only"] = serde_json::json!(true);
    metrics["model_readonly_attribute"] = serde_json::json!(std::fs::metadata(&model)
        .ok()
        .map(|m| m.permissions().readonly()));
    metrics["chat_template_source"] = serde_json::json!(
        "Pinned GGUF embedded template via llama-server chat completions; no template override"
    );
    metrics["output_token_count"] = usage
        .get("completion_tokens")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    metrics["finish_reason"] = serde_json::json!(finish_reason);
    metrics["output_truncated"] =
        serde_json::json!(finish_reason.as_deref().map(|r| r == "length"));
    metrics["usage"] = usage;
    metrics["prompt_processing_tokens_per_second"] = server_timings
        .get("prompt_per_second")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let server_decode_speed = server_timings
        .get("predicted_per_second")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    metrics["server_timings"] = server_timings;
    metrics["observed_content_window_tokens_per_second"] = serde_json::Value::Null;
    metrics["token_timing_note"] = serde_json::json!("Tokenizer timestamps unavailable; SSE content gaps are transport diagnostics, not tokenizer inter-token timing");
    metrics["decode_tokens_per_second"] = server_decode_speed;
    metrics["chunk_gap_median_ms"] = serde_json::json!(percentile(0.5));
    metrics["chunk_gap_p95_ms"] = serde_json::json!(percentile(0.95));
    metrics["longest_chunk_gap_ms"] = serde_json::json!(intervals.last());
    metrics["gap_note"] = serde_json::json!(
        "Observed SSE content chunks; not guaranteed one tokenizer token per chunk"
    );
    emit(Kind::Metrics, id, Some(metrics.to_string()), None)?;
    drop(server);
    drop(guards);
    Ok(())
}
pub fn bounded_line(reader: &mut impl BufRead, limit: usize) -> io::Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    loop {
        let bytes = reader.fill_buf()?;
        if bytes.is_empty() {
            return if line.is_empty() {
                Ok(None)
            } else {
                Err(io::Error::other("Truncated SSE line"))
            };
        }
        let newline = bytes.iter().position(|b| *b == b'\n');
        let n = newline.map(|i| i + 1).unwrap_or(bytes.len());
        if line.len() + n > limit {
            return Err(io::Error::other("SSE frame quota exceeded"));
        }
        line.extend_from_slice(&bytes[..n]);
        reader.consume(n);
        if newline.is_some() {
            return Ok(Some(line));
        }
    }
}

fn owns_loopback_port(pid: u32, port: u16) -> io::Result<bool> {
    use windows_sys::Win32::{NetworkManagement::IpHelper::*, Networking::WinSock::AF_INET};
    unsafe {
        let mut bytes = 0;
        GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut bytes,
            0,
            AF_INET as u32,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        );
        if bytes > 1024 * 1024 {
            return Err(io::Error::other("TCP ownership table exceeds bound"));
        }
        let mut buffer = vec![0usize; (bytes as usize).div_ceil(std::mem::size_of::<usize>())];
        let status = GetExtendedTcpTable(
            buffer.as_mut_ptr() as _,
            &mut bytes,
            0,
            AF_INET as u32,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        );
        if status != 0 {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        let count = *(buffer.as_ptr() as *const u32) as usize;
        let max = (bytes as usize).saturating_sub(4) / std::mem::size_of::<MIB_TCPROW_OWNER_PID>();
        let rows = std::slice::from_raw_parts(
            (buffer.as_ptr() as *const u8).add(4) as *const MIB_TCPROW_OWNER_PID,
            count.min(max),
        );
        Ok(rows.iter().any(|r| {
            r.dwOwningPid == pid
                && r.dwLocalAddr == u32::from_ne_bytes([127, 0, 0, 1])
                && u16::from_be(r.dwLocalPort as u16) == port
        }))
    }
}
fn loaded_backend_modules(child: &Child) -> io::Result<Vec<String>> {
    use windows_sys::Win32::System::ProcessStatus::*;
    unsafe {
        let mut modules = [std::ptr::null_mut(); 256];
        let mut bytes = 0;
        if EnumProcessModulesEx(
            child.as_raw_handle(),
            modules.as_mut_ptr(),
            std::mem::size_of_val(&modules) as u32,
            &mut bytes,
            LIST_MODULES_ALL,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        if bytes as usize > std::mem::size_of_val(&modules) {
            return Err(io::Error::other(
                "Loaded module count exceeds verification bound",
            ));
        }
        let mut names = Vec::new();
        for module in modules
            .iter()
            .take(bytes as usize / std::mem::size_of::<windows_sys::Win32::Foundation::HMODULE>())
        {
            let mut path = [0u16; 1024];
            let n = GetModuleFileNameExW(
                child.as_raw_handle(),
                *module,
                path.as_mut_ptr(),
                path.len() as u32,
            );
            if n == 0 || n as usize >= path.len() {
                return Err(io::Error::other("Cannot verify loaded module path"));
            }
            let path = String::from_utf16_lossy(&path[..n as usize]);
            let name = Path::new(&path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase();
            if name.starts_with("ggml") {
                names.push(name);
            }
        }
        Ok(names)
    }
}

pub fn verify_model() -> io::Result<File> {
    locked_hash(&model_path(), MODEL_SHA, &AtomicBool::new(false))
}

fn cpu_time(child: &Child) -> Option<u64> {
    unsafe {
        use windows_sys::Win32::{Foundation::FILETIME, System::Threading::GetProcessTimes};
        let mut creation = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let mut exit = creation;
        let mut kernel = creation;
        let mut user = creation;
        if GetProcessTimes(
            child.as_raw_handle(),
            &mut creation,
            &mut exit,
            &mut kernel,
            &mut user,
        ) == 0
        {
            return None;
        }
        let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
        Some(ticks(kernel) + ticks(user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verified_file_lock_denies_write_and_delete() {
        let dir = root().join("target/integrity-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(crate::domain::id());
        std::fs::write(&path, b"read only fixture").unwrap();
        let sha = format!("{:x}", Sha256::digest(b"read only fixture"));
        let guard = locked_hash(&path, &sha, &AtomicBool::new(false)).unwrap();
        assert!(OpenOptions::new().write(true).open(&path).is_err());
        assert!(std::fs::remove_file(&path).is_err());
        drop(guard);
        assert_eq!(std::fs::read(&path).unwrap(), b"read only fixture");
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn corrupted_model_digest_rejected_before_load() {
        let dir = root().join("target/integrity-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bad.gguf");
        std::fs::write(&path, b"GGUF corrupt").unwrap();
        assert!(locked_hash(&path, MODEL_SHA, &AtomicBool::new(false)).is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn integrity_scan_can_cancel() {
        assert!(locked_hash(&model_path(), MODEL_SHA, &AtomicBool::new(true)).is_err());
    }
}
