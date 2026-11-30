//! Bounded resource observations. Residency, commitment and I/O attribution stay separate.
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, OnceLock,
    },
    time::{Duration, Instant},
};
pub const SAMPLE_INTERVAL: Duration = Duration::from_secs(1);
pub const MAX_SAMPLES: usize = 128;
static ENABLED: AtomicBool = AtomicBool::new(true);
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Acquire)
}
pub fn set_enabled(value: bool) {
    ENABLED.store(value, Ordering::Release);
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct IoBytes {
    pub read: u64,
    pub write: u64,
    pub other: u64,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SystemReading {
    pub provider_epoch: u64,
    pub collection_cost_us: Option<u64>,
    pub sequence: u64,
    pub age_ms: u64,
    pub physical_disk_read_bytes: Option<u64>,
    pub physical_disk_write_bytes: Option<u64>,
    pub physical_disk_read_bytes_per_sec: Option<f64>,
    pub physical_disk_write_bytes_per_sec: Option<f64>,
    pub disk_read_latency_ms: Option<f64>,
    pub system_pages_input_per_sec: Option<f64>,
    pub status: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sample {
    pub logical_cpu_count: usize,
    #[cfg(windows)]
    pub processes: Vec<crate::supervisor::ProcessMemory>,
    pub elapsed_ms: u64,
    pub job_cpu_percent_machine: Option<f64>,
    pub job_cpu_time_ms: Option<f64>,
    pub job_commit_bytes: Option<usize>,
    pub job_peak_commit_bytes: usize,
    pub worker_private_commit_sum_bytes: Option<u64>,
    pub worker_working_set_sum_bytes: Option<u64>,
    pub worker_peak_working_set_sum_bytes: Option<u64>,
    pub job_logical_io: Option<IoBytes>,
    pub job_page_faults: Option<u32>,
    pub controller_working_set_bytes: Option<u64>,
    pub controller_private_bytes: Option<u64>,
    pub system_available_bytes: Option<u64>,
    pub system: SystemReading,
    pub warning: Option<String>,
    pub worker_accounting_cost_us: u64,
}
/// A falling counter means reset/wrap/changed provider: discard interval, never invent a huge rate.
pub fn counter_delta(previous: u64, current: u64) -> Option<u64> {
    current.checked_sub(previous)
}
pub fn cpu_percent(previous: u64, current: u64, elapsed: Duration, cpus: usize) -> Option<f64> {
    if elapsed.is_zero() || cpus == 0 {
        return None;
    }
    let value = counter_delta(previous, current)? as f64
        / (elapsed.as_secs_f64() * 10_000_000.0 * cpus as f64)
        * 100.0;
    (value.is_finite() && (0.0..=100.5).contains(&value)).then_some(value.min(100.0))
}
pub fn valid_counter(status: u32, value: f64) -> Option<f64> {
    ((status == 0 || status == 1) && value.is_finite() && value >= 0.0).then_some(value)
}
#[derive(Default)]
pub struct Sampler {
    last: Option<(Instant, u64)>,
    last_tick: Option<Instant>,
    pressure_streak: u8,
    pressure_source: Option<(u64, u64)>,
}
impl Sampler {
    pub fn due(&mut self, now: Instant) -> bool {
        if self
            .last_tick
            .is_some_and(|at| now.saturating_duration_since(at) < SAMPLE_INTERVAL)
        {
            return false;
        }
        self.last_tick = Some(now);
        true
    }
    pub fn pressure(&mut self, available: Option<u64>, pages: Option<f64>) -> bool {
        let pressured =
            available.is_some_and(|n| n < 1536 * 1024 * 1024) && pages.is_some_and(|p| p > 1024.0);
        self.pressure_streak = if pressured {
            self.pressure_streak.saturating_add(1)
        } else {
            0
        };
        self.pressure_streak >= 3
    }
    pub fn pressure_reading(&mut self, available: Option<u64>, reading: &SystemReading) -> bool {
        let key = (reading.provider_epoch, reading.sequence);
        if reading.sequence == 0 || reading.age_ms > 1500 || self.pressure_source == Some(key) {
            self.pressure_streak = 0;
            return false;
        }
        if self.pressure_source.is_some_and(|old| old.0 != key.0) {
            self.pressure_streak = 0;
        }
        self.pressure_source = Some(key);
        self.pressure(available, reading.system_pages_input_per_sec)
    }
    pub fn cpu(&mut self, now: Instant, ticks: Option<u64>) -> Option<f64> {
        let next = ticks.and_then(|t| {
            self.last.and_then(|(at, old)| {
                cpu_percent(
                    old,
                    t,
                    now.saturating_duration_since(at),
                    std::thread::available_parallelism()
                        .map(|n| n.get())
                        .unwrap_or(1),
                )
            })
        });
        self.last = ticks.map(|t| (now, t));
        next
    }
}
#[cfg(windows)]
impl Sampler {
    pub fn capture(
        &mut self,
        worker: &crate::supervisor::WorkerReport,
        now: Instant,
        elapsed: Duration,
        d: &crate::diagnostics::Diagnostics,
    ) -> Sample {
        let cost = Instant::now();
        let sum = |field: fn(&crate::supervisor::ProcessMemory) -> Option<usize>| {
            worker
                .processes
                .iter()
                .try_fold(0u64, |total, p| Some(total + field(p)? as u64))
        };
        Sample {
            logical_cpu_count: std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
            processes: worker.processes.clone(),
            elapsed_ms: elapsed.as_millis() as u64,
            job_cpu_percent_machine: self.cpu(now, worker.job_cpu_time_100ns),
            job_cpu_time_ms: worker.job_cpu_time_100ns.map(|n| n as f64 / 10000.0),
            job_commit_bytes: worker.job_commit_bytes,
            job_peak_commit_bytes: worker.peak_job_commit_bytes,
            worker_private_commit_sum_bytes: sum(|p| p.private_commit_bytes),
            worker_working_set_sum_bytes: sum(|p| p.working_set_bytes),
            worker_peak_working_set_sum_bytes: sum(|p| p.peak_working_set_bytes),
            job_logical_io: worker.job_logical_io.clone(),
            job_page_faults: worker.job_page_faults,
            controller_working_set_bytes: d.controller_working_set_bytes,
            controller_private_bytes: d.controller_private_bytes,
            system_available_bytes: d.system_available_bytes,
            system: system_reading(),
            warning: d
                .system_available_bytes
                .filter(|n| *n < 1536 * 1024 * 1024)
                .map(|_| "Low system available memory (<1.5 GiB); shared system pressure".into()),
            worker_accounting_cost_us: cost.elapsed().as_micros() as u64,
        }
    }
}
pub fn retain_sample(samples: &mut VecDeque<Sample>, sample: Sample) {
    if samples.len() == MAX_SAMPLES {
        samples.pop_front();
    }
    samples.push_back(sample);
}
struct Cache {
    at: Instant,
    reading: SystemReading,
}
struct Monitor {
    cache: Arc<Mutex<Cache>>,
}
static MONITOR: OnceLock<Monitor> = OnceLock::new();
pub fn system_reading() -> SystemReading {
    if !enabled() {
        return SystemReading {
            status: "Optional telemetry disabled; basic memory safety remains active".into(),
            ..Default::default()
        };
    }
    let monitor = MONITOR.get_or_init(|| {
        let cache = Arc::new(Mutex::new(Cache {
            at: Instant::now(),
            reading: SystemReading {
                status: "Priming local Windows counters".into(),
                ..Default::default()
            },
        }));
        let output = cache.clone();
        let result =
            std::thread::Builder::new()
                .name("horizon-resource-counters".into())
                .spawn(move || {
                    let mut source = None;
                    let mut attempted = false;
                    let mut sequence = 0;
                    let mut epoch = 0u64;
                    loop {
                        if !enabled() {
                            source = None;
                            attempted = false;
                            std::thread::sleep(SAMPLE_INTERVAL);
                            continue;
                        }
                        if !attempted {
                            epoch = epoch.saturating_add(1);
                            source = windows_counters::Source::open().ok();
                            attempted = true;
                        }
                        let started = Instant::now();
                        let mut reading =
                            source.as_mut().map(|s| s.collect()).unwrap_or_else(|| {
                                SystemReading {
                            status:
                                "Windows performance counters unavailable (no elevation attempted)"
                                    .into(),
                            ..Default::default()
                        }
                            });
                        sequence += 1;
                        reading.sequence = sequence;
                        reading.provider_epoch = epoch;
                        reading.collection_cost_us = Some(started.elapsed().as_micros() as u64);
                        if let Ok(mut cache) = output.lock() {
                            *cache = Cache {
                                at: Instant::now(),
                                reading,
                            };
                        }
                        std::thread::sleep(SAMPLE_INTERVAL.saturating_sub(started.elapsed()));
                    }
                });
        if result.is_err() {
            if let Ok(mut cache) = cache.lock() {
                cache.reading.status = "Telemetry thread unavailable".into();
            }
        }
        Monitor { cache }
    });
    monitor
        .cache
        .lock()
        .map(|cache| {
            let mut value = cache.reading.clone();
            value.age_ms = cache.at.elapsed().as_millis() as u64;
            if value.age_ms > 2500 {
                return SystemReading {
                    sequence: value.sequence,
                    age_ms: value.age_ms,
                    status: "Stale Windows counter sample; values unavailable".into(),
                    ..Default::default()
                };
            }
            value
        })
        .unwrap_or_default()
}
#[cfg(windows)]
mod windows_counters {
    use super::*;
    use windows_sys::Win32::System::Performance::*;
    pub struct Source {
        query: PDH_HQUERY,
        counters: [PDH_HCOUNTER; 4],
        collections: u32,
    }
    impl Source {
        pub fn open() -> Result<Self, ()> {
            unsafe {
                let mut query = std::ptr::null_mut();
                if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
                    return Err(());
                }
                let mut source = Self {
                    query,
                    counters: [std::ptr::null_mut(); 4],
                    collections: 0,
                };
                let paths = [
                    r"\PhysicalDisk(_Total)\Disk Read Bytes/sec",
                    r"\PhysicalDisk(_Total)\Disk Write Bytes/sec",
                    r"\PhysicalDisk(_Total)\Avg. Disk sec/Read",
                    r"\Memory\Pages Input/sec",
                ];
                for (i, path) in paths.iter().enumerate() {
                    let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
                    let mut counter = std::ptr::null_mut();
                    if PdhAddEnglishCounterW(query, wide.as_ptr(), 0, &mut counter) == 0 {
                        source.counters[i] = counter;
                    }
                }
                Ok(source)
            }
        }
        fn formatted(&self, index: usize) -> Option<f64> {
            unsafe {
                let h = self.counters[index];
                if h.is_null() || self.collections < 2 {
                    return None;
                }
                let mut value = PDH_FMT_COUNTERVALUE::default();
                if PdhGetFormattedCounterValue(h, PDH_FMT_DOUBLE, std::ptr::null_mut(), &mut value)
                    != 0
                {
                    return None;
                }
                valid_counter(value.CStatus, value.Anonymous.doubleValue)
            }
        }
        fn raw_bytes(&self, index: usize) -> Option<u64> {
            unsafe {
                let h = self.counters[index];
                if h.is_null() {
                    return None;
                }
                let mut raw = PDH_RAW_COUNTER::default();
                let mut kind = 0;
                if PdhGetRawCounterValue(h, &mut kind, &mut raw) != 0
                    || ![0, 1].contains(&raw.CStatus)
                    || kind != 0x10410500
                    || raw.FirstValue < 0
                {
                    return None;
                }
                Some(raw.FirstValue as u64)
            }
        }
        pub fn collect(&mut self) -> SystemReading {
            unsafe {
                if PdhCollectQueryData(self.query) != 0 {
                    return SystemReading {
                        status: "Counter collection unavailable".into(),
                        ..Default::default()
                    };
                }
            }
            self.collections = self.collections.saturating_add(1);
            SystemReading {
                physical_disk_read_bytes: self.raw_bytes(0),
                physical_disk_write_bytes: self.raw_bytes(1),
                physical_disk_read_bytes_per_sec: self.formatted(0),
                physical_disk_write_bytes_per_sec: self.formatted(1),
                disk_read_latency_ms: self
                    .formatted(0)
                    .filter(|v| *v > 0.0)
                    .and_then(|_| self.formatted(2))
                    .map(|v| v * 1000.0),
                system_pages_input_per_sec: self.formatted(3),
                status: if self.collections < 2 {
                    "Priming (rates need two samples)"
                } else {
                    "Local PDH; all physical disks, all applications; not Horizon-attributed"
                }
                .into(),
                ..Default::default()
            }
        }
    }
    impl Drop for Source {
        fn drop(&mut self) {
            unsafe {
                PdhCloseQuery(self.query);
            }
        }
    }
}
#[cfg(not(windows))]
mod windows_counters {
    use super::*;
    pub struct Source;
    impl Source {
        pub fn open() -> Result<Self, ()> {
            Err(())
        }
        pub fn collect(&mut self) -> SystemReading {
            SystemReading::default()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counter_reset_wrap_and_units() {
        assert_eq!(counter_delta(10, 20), Some(10));
        assert_eq!(counter_delta(u64::MAX, 1), None);
        assert_eq!(counter_delta(10, 1), None);
        assert_eq!(
            cpu_percent(0, 10_000_000, Duration::from_secs(1), 4),
            Some(25.0)
        );
        assert_eq!(cpu_percent(0, 1, Duration::ZERO, 4), None);
    }
    #[test]
    fn unavailable_and_invalid_sensors() {
        assert_eq!(valid_counter(0, f64::NAN), None);
        assert_eq!(valid_counter(2, 1.0), None);
        assert_eq!(valid_counter(0, -1.0), None);
        assert_eq!(valid_counter(0, 0.0), Some(0.0));
        assert!(SystemReading::default().physical_disk_read_bytes.is_none());
    }
    #[test]
    fn sampling_and_retention_are_bounded() {
        let mut s = Sampler::default();
        let now = Instant::now();
        assert!(s.due(now));
        for i in 0..1000 {
            assert!(!s.due(now + Duration::from_micros(i)));
        }
        assert!(s.due(now + SAMPLE_INTERVAL));
        let mut samples = VecDeque::new();
        for _ in 0..10000 {
            retain_sample(&mut samples, Sample::default());
        }
        assert_eq!(samples.len(), MAX_SAMPLES);
    }
    #[test]
    fn sustained_pagein_requires_low_memory_and_reliable_samples() {
        let mut s = Sampler::default();
        assert!(!s.pressure(Some(1024), Some(2000.0)));
        assert!(!s.pressure(Some(1024), Some(2000.0)));
        assert!(s.pressure(Some(1024), Some(2000.0)));
        assert!(!s.pressure(Some(1024), None));
        assert!(!s.pressure(Some(4 * 1024 * 1024 * 1024), Some(2000.0)));
    }
    #[test]
    fn repeated_or_stale_counter_samples_cannot_trigger_paging_stop() {
        let mut sampler = Sampler::default();
        let mut reading = SystemReading {
            sequence: 1,
            provider_epoch: 1,
            system_pages_input_per_sec: Some(2000.0),
            ..Default::default()
        };
        for _ in 0..10 {
            assert!(!sampler.pressure_reading(Some(1024), &reading));
        }
        for n in 2..4 {
            reading.sequence = n;
            assert!(!sampler.pressure_reading(Some(1024), &reading));
        }
        reading.age_ms = 3000;
        reading.sequence = 4;
        assert!(!sampler.pressure_reading(Some(1024), &reading));
    }
}
