use std::{
    fs::{File, OpenOptions},
    io,
    mem::{size_of, zeroed},
    os::windows::{
        ffi::OsStrExt,
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{JobObjects::*, ProcessStatus::*, Threading::*},
};

fn owned(handle: HANDLE) -> io::Result<OwnedHandle> {
    if handle.is_null() {
        Err(io::Error::last_os_error())
    } else {
        Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
    }
}
fn raw(handle: &OwnedHandle) -> HANDLE {
    handle.as_raw_handle()
}
fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
fn wide(value: &std::ffi::OsStr) -> io::Result<Vec<u16>> {
    let mut v: Vec<_> = value.encode_wide().collect();
    if v.contains(&0) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"));
    }
    v.push(0);
    Ok(v)
}

/// Trusted Rust callers explicitly approve this exact fixture; never constructed from chat/UI.
/// The open file denies write/delete replacement during the approval's lifetime.
pub struct ApprovedFixture {
    path: PathBuf,
    _file: File,
    inference: bool,
}
impl ApprovedFixture {
    pub fn approve(path: &Path) -> io::Result<Self> {
        Self::approve_named(path, false)
    }
    pub(crate) fn approve_inference(path: &Path) -> io::Result<Self> {
        Self::approve_named(path, true)
    }
    fn approve_named(path: &Path, inference: bool) -> io::Result<Self> {
        let path = path.canonicalize()?;
        if path.file_name().and_then(|s| s.to_str())
            != Some(if inference {
                "horizon-inference-worker.exe"
            } else {
                "horizon-fixture.exe"
            })
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Only horizon-fixture.exe may be approved in this milestone",
            ));
        }
        let file = OpenOptions::new().read(true).share_mode(1).open(&path)?;
        if !file.metadata()?.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Fixture must be a regular file",
            ));
        }
        Ok(Self {
            path,
            _file: file,
            inference,
        })
    }
}
#[derive(Clone, Copy)]
pub enum FixtureMode {
    Success,
    Failure,
    Crash,
    Wait,
    IgnoreCancel,
    Allocate,
    Tree,
    OwnerExit,
    Ipc(crate::worker_ipc::FixtureScenario),
    Inference,
}
impl FixtureMode {
    fn arg(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Crash => "crash",
            Self::Wait => "wait",
            Self::IgnoreCancel => "ignore",
            Self::Allocate => "allocate",
            Self::Tree => "tree",
            Self::OwnerExit => "owner_exit",
            Self::Ipc(mode) => mode.arg(),
            Self::Inference => "real",
        }
    }
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProcessMemory {
    pub image_name: Option<String>,
    pub peak_working_set_bytes: Option<usize>,
    pub page_faults: Option<u32>,
    pub cpu_time_100ns: Option<u64>,
    pub logical_io: Option<crate::telemetry::IoBytes>,
    pub pid: u32,
    pub working_set_bytes: Option<usize>,
    pub private_commit_bytes: Option<usize>,
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WorkerReport {
    pub job_cpu_time_100ns: Option<u64>,
    pub job_logical_io: Option<crate::telemetry::IoBytes>,
    pub job_page_faults: Option<u32>,
    pub pid: u32,
    pub active_process_ids: Vec<u32>,
    pub processes: Vec<ProcessMemory>,
    pub job_commit_bytes: Option<usize>,
    pub peak_job_commit_bytes: usize,
    pub commit_limit_bytes: usize,
    pub exit_code: Option<u32>,
    pub exit_reason: String,
    pub cancellation_requested: bool,
    pub forced: bool,
    pub errors: Vec<String>,
    pub parent_in_job: bool,
}
/// Job/process/event handles are non-inheritable and RAII-owned. No breakaway flags.
pub struct Supervisor {
    accounting_at: Option<Instant>,
    job: OwnedHandle,
    process: OwnedHandle,
    event: OwnedHandle,
    report: WorkerReport,
}
impl Supervisor {
    /// Test builds only: duplicate this supervisor's root handle, never a caller PID.
    #[cfg(feature = "reliability-tests")]
    pub(crate) fn failure_test_handle(&self) -> io::Result<OwnedHandle> {
        let mut copy = std::ptr::null_mut();
        unsafe {
            check(DuplicateHandle(
                GetCurrentProcess(),
                raw(&self.process),
                GetCurrentProcess(),
                &mut copy,
                PROCESS_TERMINATE,
                0,
                0,
            ))?;
        }
        owned(copy)
    }
    pub fn launch(
        fixture: &ApprovedFixture,
        mode: FixtureMode,
        limit_mib: usize,
    ) -> io::Result<Self> {
        Self::launch_with_process_limit(fixture, mode, limit_mib, 4)
    }
    fn launch_with_process_limit(
        fixture: &ApprovedFixture,
        mode: FixtureMode,
        limit_mib: usize,
        active_limit: u32,
    ) -> io::Result<Self> {
        Self::launch_internal(fixture, mode, limit_mib, active_limit, None)
    }
    pub(crate) fn launch_ipc(
        fixture: &ApprovedFixture,
        mode: FixtureMode,
    ) -> io::Result<(Self, crate::worker_ipc::ParentPipes)> {
        let (child, parent) = crate::worker_ipc::create_pipes()?;
        let supervisor = Self::launch_internal(
            fixture,
            mode,
            if fixture.inference { 2560 } else { 64 },
            4,
            Some(&child),
        )?;
        drop(child);
        Ok((supervisor, parent))
    }
    fn launch_internal(
        fixture: &ApprovedFixture,
        mode: FixtureMode,
        limit_mib: usize,
        active_limit: u32,
        pipes: Option<&crate::worker_ipc::ChildPipes>,
    ) -> io::Result<Self> {
        let inference = matches!(mode, FixtureMode::Inference);
        if inference != fixture.inference {
            return Err(io::Error::other("Executable capability mismatch"));
        }
        if !(16..=if inference { 3072 } else { 128 }).contains(&limit_mib) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Fixture limit must be 16..128 MiB",
            ));
        }
        unsafe {
            let job = owned(CreateJobObjectW(std::ptr::null(), std::ptr::null()))?;
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                | JOB_OBJECT_LIMIT_JOB_MEMORY
                | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
            limits.BasicLimitInformation.ActiveProcessLimit = active_limit;
            limits.JobMemoryLimit = limit_mib * 1024 * 1024;
            check(SetInformationJobObject(
                raw(&job),
                JobObjectExtendedLimitInformation,
                &limits as *const _ as _,
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            ))?;
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let name = format!(
                "Local\\HorizonFixture-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let event_name = wide(std::ffi::OsStr::new(&name))?;
            let event = owned(CreateEventW(std::ptr::null(), 1, 0, event_name.as_ptr()))?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "Cancellation event already exists",
                ));
            }
            let executable = wide(fixture.path.as_os_str())?;
            let command = format!("\"{}\" {} {}", fixture.path.display(), mode.arg(), name);
            let mut command = wide(std::ffi::OsStr::new(&command))?;
            let mut startup: STARTUPINFOEXW = zeroed();
            startup.StartupInfo.cb = size_of::<STARTUPINFOW>() as u32;
            let mut attributes = if let Some(pipes) = pipes {
                Some(crate::worker_ipc::HandleList::new(pipes)?)
            } else {
                None
            };
            if let (Some(pipes), Some(attributes)) = (pipes, attributes.as_mut()) {
                startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
                startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
                startup.StartupInfo.hStdInput = pipes.stdin.as_raw_handle();
                startup.StartupInfo.hStdOutput = pipes.stdout.as_raw_handle();
                startup.StartupInfo.hStdError = pipes.stderr.as_raw_handle();
                startup.lpAttributeList = attributes.pointer();
            }
            let mut info: PROCESS_INFORMATION = zeroed();
            let mut parent_in_job = 0;
            check(IsProcessInJob(
                GetCurrentProcess(),
                std::ptr::null_mut(),
                &mut parent_in_job,
            ))?;
            check(CreateProcessW(
                executable.as_ptr(),
                command.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                if pipes.is_some() { 1 } else { 0 },
                CREATE_SUSPENDED
                    | CREATE_NO_WINDOW
                    | if pipes.is_some() {
                        EXTENDED_STARTUPINFO_PRESENT
                    } else {
                        0
                    },
                std::ptr::null(),
                std::ptr::null(),
                &startup.StartupInfo,
                &mut info,
            ))?;
            let process = owned(info.hProcess)?;
            let thread = owned(info.hThread)?;
            if AssignProcessToJobObject(raw(&job), raw(&process)) == 0 {
                let original = io::Error::last_os_error();
                let terminated = TerminateProcess(raw(&process), 0xE001);
                let waited = WaitForSingleObject(raw(&process), 5000);
                return Err(io::Error::other(format!("Job assignment failed (parent_in_job={parent_in_job}); nested-job restrictions may apply: {original}; suspended cleanup terminate={terminated}, wait={waited}. No unsupervised fallback.")));
            }
            if ResumeThread(raw(&thread)) == u32::MAX {
                let error = io::Error::last_os_error();
                TerminateJobObject(raw(&job), 0xE002);
                WaitForSingleObject(raw(&process), 5000);
                return Err(error);
            }
            Ok(Self {
                accounting_at: None,
                job,
                process,
                event,
                report: WorkerReport {
                    job_cpu_time_100ns: None,
                    job_logical_io: None,
                    job_page_faults: None,
                    pid: info.dwProcessId,
                    active_process_ids: vec![info.dwProcessId],
                    processes: vec![],
                    job_commit_bytes: None,
                    peak_job_commit_bytes: 0,
                    commit_limit_bytes: limits.JobMemoryLimit,
                    exit_code: None,
                    exit_reason: "running".into(),
                    cancellation_requested: false,
                    forced: false,
                    errors: vec![],
                    parent_in_job: parent_in_job != 0,
                },
            })
        }
    }
    pub fn snapshot(&mut self) -> WorkerReport {
        let exited = unsafe { WaitForSingleObject(raw(&self.process), 0) == WAIT_OBJECT_0 };
        if self
            .accounting_at
            .is_none_or(|at| at.elapsed() >= crate::telemetry::SAMPLE_INTERVAL)
            || (exited && self.report.exit_code.is_none())
        {
            self.accounting_at = Some(Instant::now());
            return self.collect_snapshot();
        }
        // Lifecycle polling remains prompt; expensive resource accounting is cached at 1 Hz.
        unsafe {
            let mut ids = [0usize; 18];
            if QueryInformationJobObject(
                raw(&self.job),
                JobObjectBasicProcessIdList,
                ids.as_mut_ptr() as _,
                size_of_val(&ids) as u32,
                std::ptr::null_mut(),
            ) != 0
            {
                let count = *((ids.as_ptr() as *const u32).add(1)) as usize;
                self.report.active_process_ids = ids[1..1 + count.min(16)]
                    .iter()
                    .map(|p| *p as u32)
                    .collect();
            } else {
                self.error("Query process IDs");
            }
        }
        self.report.clone()
    }
    pub fn sample_now(&mut self) -> WorkerReport {
        self.accounting_at = Some(Instant::now());
        self.collect_snapshot()
    }
    fn collect_snapshot(&mut self) -> WorkerReport {
        unsafe {
            // Fixed capacity exceeds our enforced four-process job limit; correctly aligned usize buffer.
            let mut ids = [0usize; 18];
            if QueryInformationJobObject(
                raw(&self.job),
                JobObjectBasicProcessIdList,
                ids.as_mut_ptr() as _,
                size_of_val(&ids) as u32,
                std::ptr::null_mut(),
            ) != 0
            {
                let count = *((ids.as_ptr() as *const u32).add(1)) as usize;
                self.report.active_process_ids = ids[1..1 + count.min(16)]
                    .iter()
                    .map(|p| *p as u32)
                    .collect();
            } else {
                self.error("Query process IDs");
            }
            self.report.processes = self
                .report
                .active_process_ids
                .iter()
                .map(|pid| {
                    let handle = if *pid == self.report.pid {
                        None
                    } else {
                        owned(OpenProcess(
                            PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
                            0,
                            *pid,
                        ))
                        .ok()
                    };
                    let h = if *pid == self.report.pid {
                        raw(&self.process)
                    } else {
                        handle.as_ref().map(raw).unwrap_or(std::ptr::null_mut())
                    };
                    let mut memory: PROCESS_MEMORY_COUNTERS_EX = zeroed();
                    memory.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
                    let ok = !h.is_null()
                        && GetProcessMemoryInfo(h, &mut memory as *mut _ as _, memory.cb) != 0;
                    let mut io = IO_COUNTERS::default();
                    let io_ok = !h.is_null() && GetProcessIoCounters(h, &mut io) != 0;
                    let mut created = FILETIME::default();
                    let mut exit = created;
                    let mut kernel = created;
                    let mut user = created;
                    let time_ok = !h.is_null()
                        && GetProcessTimes(h, &mut created, &mut exit, &mut kernel, &mut user) != 0;
                    let ticks =
                        |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
                    let mut image = [0u16; 4096];
                    let mut image_len = image.len() as u32;
                    let image_name = if !h.is_null()
                        && QueryFullProcessImageNameW(h, 0, image.as_mut_ptr(), &mut image_len) != 0
                    {
                        let text = String::from_utf16_lossy(&image[..image_len as usize]);
                        std::path::Path::new(&text)
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                    } else {
                        None
                    };
                    ProcessMemory {
                        image_name,
                        peak_working_set_bytes: ok.then_some(memory.PeakWorkingSetSize),
                        page_faults: ok.then_some(memory.PageFaultCount),
                        cpu_time_100ns: time_ok.then(|| ticks(kernel).saturating_add(ticks(user))),
                        logical_io: io_ok.then_some(crate::telemetry::IoBytes {
                            read: io.ReadTransferCount,
                            write: io.WriteTransferCount,
                            other: io.OtherTransferCount,
                        }),
                        pid: *pid,
                        working_set_bytes: ok.then_some(memory.WorkingSetSize),
                        private_commit_bytes: ok.then_some(memory.PrivateUsage),
                    }
                })
                .collect();
            #[repr(C)]
            struct JobMemory {
                current: u64,
                peak: u64,
            }
            let mut memory = JobMemory {
                current: 0,
                peak: 0,
            };
            self.report.job_commit_bytes = if QueryInformationJobObject(
                raw(&self.job),
                28,
                &mut memory as *mut _ as _,
                size_of::<JobMemory>() as u32,
                std::ptr::null_mut(),
            ) != 0
            {
                Some(memory.current as usize)
            } else {
                None
            };
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            if QueryInformationJobObject(
                raw(&self.job),
                JobObjectExtendedLimitInformation,
                &mut limits as *mut _ as _,
                size_of_val(&limits) as u32,
                std::ptr::null_mut(),
            ) != 0
            {
                self.report.peak_job_commit_bytes = limits.PeakJobMemoryUsed;
            }
            let mut accounting = JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION::default();
            if QueryInformationJobObject(
                raw(&self.job),
                JobObjectBasicAndIoAccountingInformation,
                &mut accounting as *mut _ as _,
                size_of_val(&accounting) as u32,
                std::ptr::null_mut(),
            ) != 0
            {
                self.report.job_cpu_time_100ns = u64::try_from(
                    accounting
                        .BasicInfo
                        .TotalKernelTime
                        .saturating_add(accounting.BasicInfo.TotalUserTime),
                )
                .ok();
                self.report.job_page_faults = Some(accounting.BasicInfo.TotalPageFaultCount);
                self.report.job_logical_io = Some(crate::telemetry::IoBytes {
                    read: accounting.IoInfo.ReadTransferCount,
                    write: accounting.IoInfo.WriteTransferCount,
                    other: accounting.IoInfo.OtherTransferCount,
                });
            }
            if WaitForSingleObject(raw(&self.process), 0) == WAIT_OBJECT_0 {
                let mut code = 0;
                if GetExitCodeProcess(raw(&self.process), &mut code) != 0 {
                    self.report.exit_code = Some(code);
                    if self.report.exit_reason == "running" {
                        self.report.exit_reason = if code == 0 {
                            "success"
                        } else if code >= 0xC0000000 {
                            "crash"
                        } else {
                            "failure"
                        }
                        .into();
                    }
                }
            }
        }
        self.report.clone()
    }
    fn error(&mut self, operation: &str) {
        let text = format!("{operation}: {}", io::Error::last_os_error());
        if self.report.errors.len() < 16 && !self.report.errors.contains(&text) {
            self.report.errors.push(text);
        }
    }
    pub fn wait(&mut self, timeout: Duration) -> WorkerReport {
        let deadline = Instant::now() + timeout;
        loop {
            let report = self.snapshot();
            if report.exit_code.is_some() || Instant::now() >= deadline {
                return report;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    pub fn terminate(&mut self) -> io::Result<WorkerReport> {
        unsafe {
            check(TerminateJobObject(raw(&self.job), 0xE003))?;
        }
        self.report.forced = true;
        self.report.exit_reason = "terminated".into();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let report = self.snapshot();
            if report.exit_code.is_some() && report.active_process_ids.is_empty() {
                return Ok(report);
            }
            if Instant::now() >= deadline {
                let message = "Timed out waiting for job-wide termination";
                self.report.errors.push(message.into());
                return Err(io::Error::new(io::ErrorKind::TimedOut, message));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    pub fn cancel(&mut self, grace: Duration) -> io::Result<WorkerReport> {
        self.report.cancellation_requested = true;
        unsafe {
            check(SetEvent(raw(&self.event)))?;
        }
        let report = self.wait(grace);
        if report.exit_code.is_none() || !report.active_process_ids.is_empty() {
            self.terminate()?;
        }
        self.report.exit_reason = "cancelled".into();
        Ok(self.snapshot())
    }
}
impl Drop for Supervisor {
    fn drop(&mut self) {
        unsafe {
            TerminateJobObject(raw(&self.job), 0xE004);
            WaitForSingleObject(raw(&self.process), 5000);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assignment_failure_reaps_suspended_worker() {
        let path = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("horizon-fixture.exe");
        let fixture = ApprovedFixture::approve(&path).unwrap();
        let result = Supervisor::launch_with_process_limit(&fixture, FixtureMode::Success, 64, 0);
        let error = match result {
            Ok(_) => panic!("Zero-process job unexpectedly accepted worker"),
            Err(e) => e.to_string(),
        };
        assert!(error.contains("Job assignment failed"), "{error}");
        assert!(error.contains("terminate=1, wait=0"), "{error}");
    }
}
