//! Fixed approved 1 MiB experiment only. Cached read-only I/O; no runtime/model paths.
use crate::{read_budget::*, *};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    os::windows::fs::{FileExt, MetadataExt, OpenOptionsExt},
    path::PathBuf,
    sync::{atomic::AtomicU64, Condvar},
};
pub const EXPECTED_SHA: &str = "583fd36bcc001f09ed8d6c9f99d43916cef868471dabc2a32906b3f9680059c6";
pub const PAYLOAD_BUDGET: usize = 196608;
pub fn directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("artifacts/v1_6_1-physical")
}
pub fn data_path() -> PathBuf {
    directory().join("experts-1mib.bin")
}
fn io_error(e: impl std::fmt::Display) -> io::Error {
    io::Error::other(e.to_string())
}
fn reject_reparse(path: &std::path::Path) -> io::Result<()> {
    for p in path.ancestors() {
        let meta = std::fs::symlink_metadata(p)?;
        if meta.file_attributes() & 0x400 != 0 {
            return Err(io_error("Redirected/reparse path refused"));
        }
    }
    Ok(())
}
/// Diagnostic barrier: a load remains owned after a completed chunk. Not a fake OS cancellation.
pub struct Gate {
    id: ExpertId,
    after: usize,
    fired: AtomicBool,
    entered: Mutex<bool>,
    released: Mutex<bool>,
    cv: Condvar,
}
impl Gate {
    pub fn new(id: ExpertId, after: usize) -> Arc<Self> {
        Arc::new(Self {
            id,
            after,
            fired: AtomicBool::new(false),
            entered: Mutex::new(false),
            released: Mutex::new(false),
            cv: Condvar::new(),
        })
    }
    fn pause(&self, id: ExpertId, done: usize) -> Result<(), Error> {
        if id != self.id || done < self.after || self.fired.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        *self.entered.lock().unwrap() = true;
        let released = self.released.lock().unwrap();
        let (released, result) = self
            .cv
            .wait_timeout_while(released, Duration::from_secs(2), |r| !*r)
            .unwrap();
        if result.timed_out() && !*released {
            return Err(Error::Deadline);
        }
        Ok(())
    }
    pub fn wait_entered(&self) -> Result<(), Error> {
        let start = Instant::now();
        while !*self.entered.lock().unwrap() {
            if start.elapsed() > Duration::from_secs(1) {
                return Err(Error::Deadline);
            }
            thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    }
    pub fn release(&self) {
        *self.released.lock().unwrap() = true;
        self.cv.notify_all();
    }
}
#[derive(Default)]
struct IoStats {
    ns: AtomicU64,
    max_ns: AtomicU64,
    reads: [AtomicU64; 16],
    pattern_checks: AtomicU64,
    verified_bytes: AtomicU64,
    integrity_failures: AtomicU64,
}
pub struct FileSource {
    file: Arc<File>,
    sizes: BTreeMap<ExpertId, usize>,
    pub budget: Arc<ReadBudget>,
    stats: Arc<IoStats>,
    gate: Option<Arc<Gate>>,
}
impl FileSource {
    /// Separate V1.6.4 entry point: NEVER creates/replaces data. Caller must obtain
    /// new run approval, then hash through the same shared allowance before workloads.
    pub fn open_retained(budget: Arc<ReadBudget>) -> io::Result<Arc<Self>> {
        reject_reparse(&data_path())?;
        let file = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(data_path())?;
        let meta = file.metadata()?;
        if !meta.is_file() || meta.len() != FILE_BYTES || meta.file_attributes() & 0x400 != 0 {
            return Err(io_error(
                "Unexpected retained data file; no replacement permitted",
            ));
        }
        Ok(Arc::new(Self {
            file: Arc::new(file),
            sizes: (0..16).map(|n| (id(n), 65536)).collect(),
            budget,
            stats: Arc::new(IoStats::default()),
            gate: None,
        }))
    }
    pub fn create_once(budget: Arc<ReadBudget>) -> io::Result<Arc<Self>> {
        let dir = directory();
        reject_reparse(dir.parent().unwrap())?;
        std::fs::create_dir(&dir)?; // Existing directory means an earlier attempt: never rerun automatically.
        let mut marker = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join("authorization-used.txt"))?;
        marker.write_all(b"One explicitly approved run; no automatic retry; data retained.\n")?;
        let mut writer = OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(data_path())?;
        let mut buffer = vec![0u8; 65536];
        let mut written = 0;
        for expert in 0..16 {
            for (offset, b) in buffer.iter_mut().enumerate() {
                *b = SyntheticStore::byte(id(expert), offset);
            }
            let mut offset = 0;
            while offset < buffer.len() {
                let n = writer.write(&buffer[offset..])?;
                if n == 0 {
                    return Err(io_error("Short zero write"));
                }
                written += n;
                offset += n;
                if written > FILE_BYTES as usize {
                    return Err(io_error("Write cap"));
                }
            }
        }
        drop(writer);
        drop(buffer);
        reject_reparse(&dir)?;
        let file = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(data_path())?;
        let meta = file.metadata()?;
        if !meta.is_file() || meta.len() != FILE_BYTES || meta.file_attributes() & 0x400 != 0 {
            return Err(io_error("Unexpected data file"));
        }
        Ok(Arc::new(Self {
            file: Arc::new(file),
            sizes: (0..16).map(|n| (id(n), 65536)).collect(),
            budget,
            stats: Arc::new(IoStats::default()),
            gate: None,
        }))
    }
    pub fn with_gate(&self, gate: Arc<Gate>) -> Arc<Self> {
        Arc::new(Self {
            file: self.file.clone(),
            sizes: self.sizes.clone(),
            budget: self.budget.clone(),
            stats: self.stats.clone(),
            gate: Some(gate),
        })
    }
    pub fn metadata_value(&self) -> io::Result<serde_json::Value> {
        let m = self.file.metadata()?;
        Ok(
            serde_json::json!({"file_bytes":m.len(),"readonly_attribute":m.permissions().readonly(),"last_write_time":m.last_write_time(),"opened_read_only":true,"write_delete_sharing_denied":true}),
        )
    }
    fn raw_read(
        &self,
        buf: &mut [u8],
        offset: u64,
        expert: usize,
        trace: Option<&Timing>,
    ) -> Result<usize, Error> {
        let start = Instant::now();
        let result = self.file.seek_read(buf, offset).map_err(|_| Error::Io);
        let ns = start.elapsed().as_nanos().min(u64::MAX as u128) as u64;
        if let Some(t) = trace {
            t.record(Stage::FileApi, ns);
        }
        self.stats.ns.fetch_add(ns, Ordering::Relaxed);
        self.stats.max_ns.fetch_max(ns, Ordering::Relaxed);
        if let Ok(n) = result {
            self.stats.reads[expert].fetch_add(n as u64, Ordering::Relaxed);
        }
        result
    }
    pub fn verify_hash(&self) -> Result<String, Error> {
        let mut hash = Sha256::new();
        let mut buffer = [0u8; 4096];
        for offset in (0..FILE_BYTES).step_by(4096) {
            read_exact_counted(offset, &mut buffer, &self.budget, |buf, off| {
                self.raw_read(buf, off, (off / 65536) as usize, None)
            })?;
            hash.update(buffer);
        }
        let sha = format!("{:x}", hash.finalize());
        if sha != EXPECTED_SHA {
            return Err(Error::Integrity);
        }
        Ok(sha)
    }
    pub fn io_snapshot(&self) -> serde_json::Value {
        serde_json::json!({"submitted_read_lengths":self.budget.submitted(),"completed_file_bytes":self.budget.completed(),"read_calls":self.budget.calls(),"read_api_ns":self.stats.ns.load(Ordering::Relaxed),"max_read_api_ns":self.stats.max_ns.load(Ordering::Relaxed),"pattern_checks":self.stats.pattern_checks.load(Ordering::Relaxed),"pattern_verified_bytes":self.stats.verified_bytes.load(Ordering::Relaxed),"integrity_failures":self.stats.integrity_failures.load(Ordering::Relaxed)})
    }
    pub fn expert_completed(&self, index: usize) -> u64 {
        self.stats.reads[index].load(Ordering::Acquire)
    }
}
impl ExpertSource for FileSource {
    fn load_traced(
        &self,
        key: ExpertId,
        buffer: &mut [u8],
        cancel: &AtomicBool,
        trace: Option<&Timing>,
    ) -> LoadResult {
        self.load_impl(key, buffer, cancel, trace)
    }

    fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
        &self.sizes
    }
    fn load(&self, key: ExpertId, buffer: &mut [u8], cancel: &AtomicBool) -> LoadResult {
        self.load_impl(key, buffer, cancel, None)
    }
}
impl FileSource {
    fn load_impl(
        &self,
        key: ExpertId,
        buffer: &mut [u8],
        cancel: &AtomicBool,
        trace: Option<&Timing>,
    ) -> LoadResult {
        let mut out = LoadResult::default();
        if key.layer != 0 || key.index >= 16 || buffer.len() != 65536 {
            out.error = Some(Error::Configuration);
            return out;
        }
        let base = key.index as u64 * 65536;
        for (chunk_index, chunk) in buffer.chunks_mut(4096).enumerate() {
            if cancel.load(Ordering::Acquire) {
                return out;
            }
            let result = read_exact_counted(
                base + (chunk_index * 4096) as u64,
                chunk,
                &self.budget,
                |buf, offset| {
                    let n = self.raw_read(buf, offset, key.index as usize, trace)?;
                    out.completed += n;
                    Ok(n)
                },
            );
            if let Err(error) = result {
                out.error = Some(error);
                return out;
            }
            if let Some(gate) = &self.gate {
                if let Err(error) = gate.pause(key, out.completed) {
                    out.error = Some(error);
                    return out;
                }
            }
        }
        let _verification = Span::new(trace, Stage::Verification);
        self.stats.pattern_checks.fetch_add(1, Ordering::Relaxed);
        if buffer
            .iter()
            .enumerate()
            .any(|(offset, b)| *b != SyntheticStore::byte(key, offset))
        {
            out.error = Some(Error::Integrity);
            self.stats
                .integrity_failures
                .fetch_add(1, Ordering::Relaxed);
        } else {
            self.stats
                .verified_bytes
                .fetch_add(buffer.len() as u64, Ordering::Relaxed);
        }
        out
    }
}

pub fn stats_value(s: &Stats) -> serde_json::Value {
    serde_json::json!({"hits":s.hits,"misses":s.misses,"evictions":s.evictions,"demand_bytes":s.bytes_requested,"load_completed_bytes":s.bytes_transferred,"peak_payload_bytes":s.peak_payload_bytes,"peak_outstanding":s.peak_outstanding,"cancelled":s.cancelled_loads,"load_failures":s.load_failures,"controller_wall_ns":s.controller_wall_ns,"load_wall_ns":s.load_wall_ns,"wait_wall_ns":s.wait_wall_ns})
}
