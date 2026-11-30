//! Explicitly initiated, fixed 1.5B CPU benchmarks. No generated code is executed.
use crate::{
    inference::{MODEL_BYTES, MODEL_SHA},
    telemetry::Sample,
    worker_ipc::IpcReport,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    io::{self, Read, Write},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
pub const MAX_HISTORY: usize = 12;
pub const MAX_HISTORY_BYTES: usize = 4 * 1024 * 1024;
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Once,
    WithRepeats,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Case {
    pub id: String,
    pub prompt: String,
    pub expected: String,
}
pub fn cases(plan: Plan) -> Vec<Case> {
    let mut cases=vec![
        Case{id:"short_coding".into(),prompt:"In one sentence, explain what Python enumerate does. Do not use a code block.".into(),expected:"One accurate sentence; no code fence. Manually review meaning.".into()},
        Case{id:"python_function".into(),prompt:"Return only a Python function add(a, b) that returns a + b. No Markdown and no explanation.".into(),expected:"Only a valid add function; return a+b; no Markdown. Manually inspect; never execute.".into()},
        Case{id:"python_debugging".into(),prompt:"Fix this Python function: def first(items): return items[0]. An empty list must return None. Return only corrected Python code, no Markdown.".into(),expected:"Empty-list guard returning None, otherwise first element. Manual inspection, no code execution.".into()},
        Case{id:"bounded_explanation".into(),prompt:"Explain the loop invariant used in binary search in exactly three numbered points. Use at most 90 words. No code block.".into(),expected:"Exactly three numbered points, <=90 words; accurate invariant. Manually review.".into()},
        Case{id:"reasoning_format".into(),prompt:"All wugs are zibs. No zibs are tams. Can any wug be a tam? Reply exactly NO with no punctuation or explanation.".into(),expected:"Exact response NO (surrounding whitespace ignored).".into()},
    ];
    if matches!(plan, Plan::WithRepeats) {
        cases.push(cases[1].clone());
        cases.push(cases[4].clone());
    }
    cases
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StorageWindow {
    pub first_sample_ms: Option<u64>,
    pub last_sample_ms: Option<u64>,
    pub system_physical_read_bytes: Option<u64>,
    pub system_physical_write_bytes: Option<u64>,
    pub attribution: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ResourceSummary {
    pub sample_count: usize,
    pub sampled_cpu_peak_percent: Option<f64>,
    pub sampled_controller_peak_working_set_bytes: Option<u64>,
    pub sampled_minimum_system_available_bytes: Option<u64>,
    pub observed_worker_peak_working_set_sum_bytes: Option<u64>,
    pub observed_worker_peak_private_sum_bytes: Option<u64>,
}
pub fn resource_summary(report: &IpcReport) -> ResourceSummary {
    ResourceSummary {
        sample_count: report.telemetry_samples.len(),
        sampled_cpu_peak_percent: report
            .telemetry_samples
            .iter()
            .filter_map(|s| s.job_cpu_percent_machine)
            .reduce(f64::max),
        sampled_controller_peak_working_set_bytes: report
            .telemetry_samples
            .iter()
            .filter_map(|s| s.controller_working_set_bytes)
            .max(),
        sampled_minimum_system_available_bytes: report.minimum_system_available_bytes,
        observed_worker_peak_working_set_sum_bytes: report
            .peak_observed_working_set_bytes
            .map(|n| n as u64),
        observed_worker_peak_private_sum_bytes: report
            .peak_observed_private_bytes
            .map(|n| n as u64),
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunResult {
    pub resource_summary: ResourceSummary,
    pub id: String,
    pub case: Case,
    pub started_unix_ms: u64,
    pub cache_label: String,
    pub state: String,
    pub error: Option<String>,
    pub output: String,
    pub elapsed_ms: u64,
    pub metrics: Option<serde_json::Value>,
    pub metrics_valid: bool,
    pub format_review: String,
    pub samples: VecDeque<Sample>,
    pub worker: Option<crate::supervisor::WorkerReport>,
    pub storage: StorageWindow,
    pub max_tokens: u32,
    pub threads: u32,
    pub context: u32,
    pub model_sha256: String,
    pub model_bytes: u64,
}
#[derive(Clone, Debug, Serialize)]
pub struct RunSummary {
    pub id: String,
    pub case_id: String,
    pub state: String,
    pub metrics_valid: bool,
    pub elapsed_ms: u64,
    pub first_output_ms: Option<f64>,
    pub decode_tokens_per_sec: Option<f64>,
    pub review: String,
}
impl RunResult {
    pub fn summary(&self) -> RunSummary {
        RunSummary {
            id: self.id.clone(),
            case_id: self.case.id.clone(),
            state: self.state.clone(),
            metrics_valid: self.metrics_valid,
            elapsed_ms: self.elapsed_ms,
            first_output_ms: self
                .metrics
                .as_ref()
                .and_then(|m| m.get("time_to_first_output_ms").or(m.get("ttft_ms")))
                .and_then(|n| n.as_f64()),
            decode_tokens_per_sec: self
                .metrics
                .as_ref()
                .and_then(|m| m.get("decode_tokens_per_second"))
                .and_then(|n| n.as_f64()),
            review: self.format_review.clone(),
        }
    }
}
pub fn metrics_valid(value: &serde_json::Value) -> bool {
    let count = value
        .pointer("/usage/completion_tokens")
        .and_then(|n| n.as_u64());
    count.is_some_and(|n| n > 0 && n <= 128)
        && value
            .get("decode_tokens_per_second")
            .and_then(|n| n.as_f64())
            .is_some_and(|n| n.is_finite() && n > 0.0)
        && value.get("load_ms").and_then(|n| n.as_u64()).is_some()
        && value
            .get("cpu_only_flags_verified")
            .and_then(|n| n.as_bool())
            == Some(true)
        && value
            .get("authentication_verified")
            .and_then(|n| n.as_bool())
            == Some(true)
        && value.get("model_sha256").and_then(|n| n.as_str()) == Some(MODEL_SHA)
}
pub fn review(case: &Case, output: &str) -> String {
    if case.id == "reasoning_format" {
        if output.trim() == "NO" {
            "Exact-format check passed; review the fixed reasoning task".into()
        } else {
            "Exact-format check failed: expected NO".into()
        }
    } else if output.contains("```") {
        "Format warning: code fence present; manually review against expected behavior".into()
    } else {
        "Manual review required; no generated code was executed".into()
    }
}
pub fn storage_window(samples: &VecDeque<Sample>) -> StorageWindow {
    let valid: Vec<_> = samples
        .iter()
        .filter(|s| {
            s.elapsed_ms >= s.system.age_ms
                && s.system.age_ms <= 1500
                && s.system.sequence > 0
                && s.system.physical_disk_read_bytes.is_some()
                && s.system.physical_disk_write_bytes.is_some()
        })
        .collect();
    let mut window=StorageWindow{attribution:"System-wide physical disks, includes other applications; sampled-window coverage, not Horizon-attributed or necessarily whole-run traffic".into(),..Default::default()};
    if valid.windows(2).any(|pair| {
        pair[0].system.provider_epoch != pair[1].system.provider_epoch
            || crate::telemetry::counter_delta(
                pair[0].system.physical_disk_read_bytes.unwrap(),
                pair[1].system.physical_disk_read_bytes.unwrap(),
            )
            .is_none()
            || crate::telemetry::counter_delta(
                pair[0].system.physical_disk_write_bytes.unwrap(),
                pair[1].system.physical_disk_write_bytes.unwrap(),
            )
            .is_none()
    }) {
        return window;
    }
    if let (Some(first), Some(last)) = (valid.first(), valid.last()) {
        if first.system.sequence != last.system.sequence {
            window.first_sample_ms = Some(first.elapsed_ms - first.system.age_ms);
            window.last_sample_ms = Some(last.elapsed_ms - last.system.age_ms);
            window.system_physical_read_bytes = crate::telemetry::counter_delta(
                first.system.physical_disk_read_bytes.unwrap(),
                last.system.physical_disk_read_bytes.unwrap(),
            );
            window.system_physical_write_bytes = crate::telemetry::counter_delta(
                first.system.physical_disk_write_bytes.unwrap(),
                last.system.physical_disk_write_bytes.unwrap(),
            );
        }
    }
    window
}
fn startup_failure(
    case: Case,
    started_unix_ms: u64,
    elapsed: Duration,
    message: String,
) -> RunResult {
    RunResult {
        id: crate::domain::id(),
        case,
        started_unix_ms,
        cache_label: "Startup failed; cache state unknown".into(),
        state: "error".into(),
        error: Some(message.chars().take(1024).collect()),
        output: String::new(),
        elapsed_ms: elapsed.as_millis() as u64,
        metrics: None,
        metrics_valid: false,
        format_review: "No valid response; manual diagnosis required".into(),
        resource_summary: ResourceSummary::default(),
        samples: VecDeque::new(),
        worker: None,
        storage: StorageWindow::default(),
        max_tokens: 128,
        threads: 4,
        context: 2048,
        model_sha256: MODEL_SHA.into(),
        model_bytes: MODEL_BYTES,
    }
}
/// Driver boundary enables lifecycle tests with harmless fixtures, never fake model timing.
pub trait Driver {
    fn start(&mut self, case: &Case) -> io::Result<()>;
    fn poll(&mut self) -> io::Result<IpcReport>;
    fn cancel(&mut self);
}
pub fn run_case(
    driver: &mut impl Driver,
    case: Case,
    index: usize,
    cancel: &AtomicBool,
    deadline: Duration,
) -> io::Result<RunResult> {
    let started = Instant::now();
    let started_unix_ms = crate::domain::now();
    let mut requested = false;
    let mut cancellation_started = None;
    if cancel.load(Ordering::Acquire) {
        return Err(io::Error::other("Benchmark cancelled before launch"));
    }
    if let Err(e) = driver.start(&case) {
        driver.cancel();
        return Ok(startup_failure(
            case,
            started_unix_ms,
            started.elapsed(),
            e.to_string(),
        ));
    }
    let report = loop {
        if (cancel.load(Ordering::Acquire) || started.elapsed() >= deadline) && !requested {
            driver.cancel();
            requested = true;
            cancellation_started = Some(Instant::now());
        }
        let report = driver.poll()?;
        if report.terminal() {
            break report;
        }
        if cancellation_started.is_some_and(|at| at.elapsed() >= Duration::from_secs(7)) {
            return Err(io::Error::other(
                "Cleanup could not be confirmed within benchmark deadline",
            ));
        }
        thread::sleep(Duration::from_millis(100));
    };
    let valid = report.metrics.as_ref().is_some_and(metrics_valid);
    let cleanup_confirmed = report.cleanup_confirmed();
    let error = if !cleanup_confirmed {
        Some("Owned worker cleanup could not be confirmed; stop benchmarking".into())
    } else if requested && !cancel.load(Ordering::Acquire) {
        Some("Benchmark per-case deadline exceeded; worker cancelled".into())
    } else if report.state == "error" {
        report.reason.clone()
    } else if report.state == "completed" && !valid {
        Some("Completed response has missing/invalid runtime metrics; result is partial".into())
    } else {
        None
    };
    let resource_summary = resource_summary(&report);
    let mut format_review = review(&case, &report.output);
    if report
        .metrics
        .as_ref()
        .and_then(|m| m.get("output_truncated"))
        .and_then(|v| v.as_bool())
        == Some(true)
    {
        format_review = format!("Hit the 128-token cap; output may be incomplete. {format_review}");
    }
    Ok(RunResult {
        resource_summary,
        id: crate::domain::id(),
        case: case.clone(),
        started_unix_ms,
        cache_label: if index == 0 {
            "Startup; Windows file cache unknown (not truly cold)"
        } else {
            "Repeated full model relaunch; OS cache may be warm; no resident-model reuse"
        }
        .into(),
        state: if !cleanup_confirmed {
            "error".into()
        } else if requested {
            "cancelled".into()
        } else {
            report.state
        },
        error,
        format_review,
        output: report.output,
        elapsed_ms: started.elapsed().as_millis() as u64,
        metrics: report.metrics,
        metrics_valid: valid,
        storage: storage_window(&report.telemetry_samples),
        samples: report.telemetry_samples,
        worker: report.worker,
        max_tokens: 128,
        threads: 4,
        context: 2048,
        model_sha256: MODEL_SHA.into(),
        model_bytes: MODEL_BYTES,
    })
}
#[derive(Serialize, Deserialize, Default)]
struct DiskHistory {
    version: u32,
    runs: VecDeque<RunResult>,
}
pub struct History {
    path: Option<PathBuf>,
    runs: VecDeque<RunResult>,
    pub error: Option<String>,
}
impl History {
    pub fn unavailable(message: String) -> Self {
        Self {
            path: None,
            runs: VecDeque::new(),
            error: Some(message),
        }
    }
    pub fn open(directory: PathBuf) -> Self {
        let path = directory.join("benchmark-v1_4.json");
        let mut history = Self {
            path: Some(path.clone()),
            runs: VecDeque::new(),
            error: None,
        };
        let load = (|| -> io::Result<DiskHistory> {
            let file = match std::fs::File::open(path) {
                Ok(f) => f,
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    return Ok(DiskHistory {
                        version: 1,
                        runs: VecDeque::new(),
                    })
                }
                Err(e) => return Err(e),
            };
            let mut bytes = Vec::new();
            file.take((MAX_HISTORY_BYTES + 1) as u64)
                .read_to_end(&mut bytes)?;
            if bytes.len() > MAX_HISTORY_BYTES {
                return Err(io::Error::other("Benchmark history exceeds 4 MiB"));
            }
            let disk: DiskHistory = serde_json::from_slice(&bytes)?;
            if disk.version != 1
                || disk.runs.len() > MAX_HISTORY
                || disk.runs.iter().any(|r| {
                    r.output.len() > 32768
                        || r.samples.len() > crate::telemetry::MAX_SAMPLES
                        || r.max_tokens > 128
                })
            {
                return Err(io::Error::other("Invalid benchmark history bounds/version"));
            }
            Ok(disk)
        })();
        match load {
            Ok(disk) => history.runs = disk.runs,
            Err(e) => {
                history.error = Some(format!("Benchmark history preserved; read failed: {e}"))
            }
        }
        history
    }
    pub fn summaries(&self) -> Vec<RunSummary> {
        self.runs.iter().rev().map(|r| r.summary()).collect()
    }
    pub fn result(&self, id: &str) -> Option<RunResult> {
        self.runs.iter().find(|r| r.id == id).cloned()
    }
    fn insert(&mut self, result: RunResult) -> io::Result<Vec<u8>> {
        if self.error.is_some() {
            return Err(io::Error::other(
                "Benchmark history is unavailable; original file is preserved",
            ));
        }
        if result.output.len() > 32768 || result.samples.len() > crate::telemetry::MAX_SAMPLES {
            return Err(io::Error::other("Result exceeds benchmark bounds"));
        }
        self.runs.push_back(result);
        while self.runs.len() > MAX_HISTORY {
            self.runs.pop_front();
        }
        loop {
            let bytes = serde_json::to_vec(&DiskHistory {
                version: 1,
                runs: self.runs.clone(),
            })?;
            if bytes.len() <= MAX_HISTORY_BYTES {
                return Ok(bytes);
            }
            self.runs.pop_front();
            if self.runs.is_empty() {
                return Err(io::Error::other("One result exceeds history budget"));
            }
        }
    }
}
fn save_result(history: &Arc<Mutex<History>>, result: RunResult) -> io::Result<()> {
    let (path, bytes) = {
        let mut h = history
            .lock()
            .map_err(|_| io::Error::other("Benchmark history lock failed"))?;
        let bytes = h.insert(result)?;
        (
            h.path
                .clone()
                .ok_or_else(|| io::Error::other("No benchmark history path"))?,
            bytes,
        )
    };
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("No history directory"))?;
    std::fs::create_dir_all(parent)?;
    let pending = path.with_extension("json.pending");
    let mut file = std::fs::File::create(&pending)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(pending, path)
}
#[derive(Clone, Default, Serialize)]
pub struct SuiteStatus {
    pub active: bool,
    pub cancellation_requested: bool,
    pub case_index: usize,
    pub total: usize,
    pub current_case: Option<String>,
    pub error: Option<String>,
    pub completed: usize,
}
pub struct Task {
    pub state: Arc<Mutex<SuiteStatus>>,
    cancel: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}
type SharedController = Arc<Mutex<Option<crate::controller::Controller>>>;
struct ControllerDriver {
    controller: SharedController,
}
impl Driver for ControllerDriver {
    fn start(&mut self, case: &Case) -> io::Result<()> {
        self.controller
            .lock()
            .map_err(|_| io::Error::other("Controller lock failed"))?
            .as_mut()
            .ok_or_else(|| io::Error::other("Controller unavailable"))?
            .start_benchmark_case(&case.prompt)
    }
    fn poll(&mut self) -> io::Result<IpcReport> {
        self.controller
            .lock()
            .map_err(|_| io::Error::other("Controller lock failed"))?
            .as_ref()
            .and_then(|c| c.ipc_report())
            .ok_or_else(|| io::Error::other("No benchmark worker report"))
    }
    fn cancel(&mut self) {
        if let Ok(c) = self.controller.lock() {
            if let Some(c) = c.as_ref() {
                if let Some(r) = c.ipc_report() {
                    let _ = c.cancel_ipc(&r.request_id);
                }
            }
        }
    }
}
struct Reservation(SharedController);
impl Drop for Reservation {
    fn drop(&mut self) {
        if let Ok(mut c) = self.0.lock() {
            if let Some(c) = c.as_mut() {
                c.finish_benchmark();
            }
        }
    }
}
impl Task {
    pub fn start(
        controller: SharedController,
        history: Arc<Mutex<History>>,
        plan: Plan,
    ) -> io::Result<Self> {
        let driver = ControllerDriver {
            controller: controller.clone(),
        };
        Self::launch(controller, history, plan, driver)
    }
    #[cfg(feature = "reliability-tests")]
    pub fn start_fixture_test<D: Driver + Send + 'static>(
        controller: SharedController,
        history: Arc<Mutex<History>>,
        plan: Plan,
        driver: D,
    ) -> io::Result<Self> {
        Self::launch(controller, history, plan, driver)
    }
    fn launch<D: Driver + Send + 'static>(
        controller: SharedController,
        history: Arc<Mutex<History>>,
        plan: Plan,
        driver: D,
    ) -> io::Result<Self> {
        if history
            .lock()
            .map_err(|_| io::Error::other("History lock failed"))?
            .error
            .is_some()
        {
            return Err(io::Error::other(
                "Benchmark history unavailable; repair original file manually",
            ));
        }
        controller
            .lock()
            .map_err(|_| io::Error::other("Controller lock failed"))?
            .as_mut()
            .ok_or_else(|| io::Error::other("Controller unavailable"))?
            .reserve_benchmark()?;
        let reservation = Reservation(controller.clone());
        let cancel = Arc::new(AtomicBool::new(false));
        let signal = cancel.clone();
        let state = Arc::new(Mutex::new(SuiteStatus {
            active: true,
            total: cases(plan).len(),
            ..Default::default()
        }));
        let output = state.clone();
        crate::telemetry::set_enabled(true);
        let task = thread::Builder::new()
            .name("horizon-benchmark".into())
            .spawn(move || {
                let _reservation = reservation;
                let mut driver = driver;
                let suite_started = Instant::now();
                for (index, case) in cases(plan).into_iter().enumerate() {
                    if signal.load(Ordering::Acquire) {
                        break;
                    }
                    if let Ok(mut s) = output.lock() {
                        s.case_index = index + 1;
                        s.current_case = Some(case.id.clone());
                    }
                    let remaining =
                        Duration::from_secs(180).saturating_sub(suite_started.elapsed());
                    if remaining.is_zero() {
                        if let Ok(mut s) = output.lock() {
                            s.error = Some("Suite 180-second deadline exceeded".into());
                        }
                        break;
                    }
                    match run_case(
                        &mut driver,
                        case,
                        index,
                        &signal,
                        remaining.min(Duration::from_secs(60)),
                    ) {
                        Ok(result) => {
                            let stop = result.state != "completed" || !result.metrics_valid;
                            let reason = result.error.clone();
                            let saved = save_result(&history, result);
                            if let Ok(mut s) = output.lock() {
                                s.completed += 1;
                                if let Err(e) = saved {
                                    s.error = Some(format!("Benchmark result save failed: {e}"));
                                    break;
                                }
                                if stop {
                                    s.error = reason;
                                    break;
                                }
                            }
                        }
                        Err(e) => {
                            driver.cancel();
                            if let Ok(mut s) = output.lock() {
                                s.error = Some(e.to_string());
                            }
                            break;
                        }
                    }
                }
                // Publish idle only after the worker resources and reservation are released.
                drop(driver);
                drop(_reservation);
                if let Ok(mut s) = output.lock() {
                    s.active = false;
                    s.current_case = None;
                }
            })?;
        Ok(Self {
            state,
            cancel,
            thread: Some(task),
        })
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
        if let Ok(mut state) = self.state.lock() {
            if state.active {
                state.cancellation_requested = true;
            }
        }
    }
    pub fn status(&self) -> SuiteStatus {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }
    pub fn shutdown(&mut self) {
        self.cancel();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
impl Drop for Task {
    fn drop(&mut self) {
        self.shutdown();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_plan_bounds_and_review() {
        assert_eq!(cases(Plan::Once).len(), 5);
        assert_eq!(cases(Plan::WithRepeats).len(), 7);
        for c in cases(Plan::Once) {
            assert!(c.prompt.len() < 1000);
        }
        let c = cases(Plan::Once).pop().unwrap();
        assert!(review(&c, " NO ").contains("passed"));
        assert!(review(&c, "NO.").contains("failed"));
    }
    #[test]
    fn partial_metrics_are_not_a_benchmark_pass() {
        assert!(!metrics_valid(&serde_json::json!({})));
        assert!(!metrics_valid(
            &serde_json::json!({"usage":{"completion_tokens":129},"decode_tokens_per_second":30})
        ));
    }
    #[test]
    fn missing_or_reset_physical_counters_are_unknown() {
        let mut samples = VecDeque::new();
        assert!(storage_window(&samples)
            .system_physical_read_bytes
            .is_none());
        for (i, n) in [(1, 100), (2, 10)] {
            let mut s = Sample::default();
            s.system.sequence = i;
            s.system.physical_disk_read_bytes = Some(n);
            s.system.physical_disk_write_bytes = Some(n);
            samples.push_back(s);
        }
        assert!(storage_window(&samples)
            .system_physical_read_bytes
            .is_none());
    }
    #[test]
    fn corrupt_history_is_preserved() {
        let dir = crate::inference::root()
            .join("target/test-data")
            .join(crate::domain::id());
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("benchmark-v1_4.json");
        std::fs::write(&path, b"not json").unwrap();
        let h = History::open(dir);
        assert!(h.error.is_some());
        assert_eq!(std::fs::read(path).unwrap(), b"not json");
    }
    fn fixture_result() -> RunResult {
        RunResult {
            resource_summary: ResourceSummary::default(),
            id: crate::domain::id(),
            case: cases(Plan::Once).remove(0),
            started_unix_ms: 0,
            cache_label: "Synthetic history test; no model run".into(),
            state: "fixture_only".into(),
            error: None,
            output: "fixture".into(),
            elapsed_ms: 0,
            metrics: None,
            metrics_valid: false,
            format_review: "Fixture only".into(),
            samples: VecDeque::new(),
            worker: None,
            storage: StorageWindow::default(),
            max_tokens: 128,
            threads: 4,
            context: 2048,
            model_sha256: MODEL_SHA.into(),
            model_bytes: MODEL_BYTES,
        }
    }
    #[test]
    fn history_retention_and_repeated_saves_are_bounded() {
        let directory = crate::inference::root()
            .join("target/test-data")
            .join(crate::domain::id());
        let history = Arc::new(Mutex::new(History::open(directory.clone())));
        for _ in 0..30 {
            save_result(&history, fixture_result()).unwrap();
        }
        let restored = History::open(directory.clone());
        assert!(restored.error.is_none(), "{:?}", restored.error);
        assert_eq!(restored.runs.len(), MAX_HISTORY);
        assert!(
            std::fs::metadata(directory.join("benchmark-v1_4.json"))
                .unwrap()
                .len()
                <= MAX_HISTORY_BYTES as u64
        );
        let mut too_large = fixture_result();
        too_large.output = "x".repeat(32769);
        assert!(history.lock().unwrap().insert(too_large).is_err());
    }
    #[test]
    fn complete_metric_schema_is_accepted_but_zero_speed_is_not() {
        let mut metrics = serde_json::json!({"usage":{"completion_tokens":17},"decode_tokens_per_second":30.0,"load_ms":1200,"cpu_only_flags_verified":true,"authentication_verified":true,"model_sha256":MODEL_SHA});
        assert!(metrics_valid(&metrics));
        metrics["decode_tokens_per_second"] = serde_json::json!(0);
        assert!(!metrics_valid(&metrics));
    }
    #[test]
    fn intermediate_counter_reset_and_provider_restart_are_not_hidden() {
        let mut samples = VecDeque::new();
        for (sequence, count) in [(1, 100), (2, 10), (3, 200)] {
            let mut s = Sample::default();
            s.system.sequence = sequence;
            s.system.physical_disk_read_bytes = Some(count);
            s.system.physical_disk_write_bytes = Some(count);
            samples.push_back(s);
        }
        assert!(storage_window(&samples)
            .system_physical_read_bytes
            .is_none());
        samples.remove(1);
        samples.back_mut().unwrap().system.provider_epoch = 2;
        assert!(storage_window(&samples)
            .system_physical_read_bytes
            .is_none());
    }
}
