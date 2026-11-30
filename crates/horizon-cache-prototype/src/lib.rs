//! Synthetic, in-memory research only. Payload reservation includes pending loads.
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ExpertId {
    pub layer: u16,
    pub index: u16,
}
pub fn id(index: u16) -> ExpertId {
    ExpertId { layer: 0, index }
}

/// No files, mapped weights or preallocated backing payloads. At most 256 descriptors.
pub struct SyntheticStore {
    sizes: BTreeMap<ExpertId, usize>,
}
impl SyntheticStore {
    pub fn new(sizes: impl IntoIterator<Item = (ExpertId, usize)>) -> Result<Self, Error> {
        let mut map = BTreeMap::new();
        for (id, size) in sizes {
            if size == 0 || size > 65536 || map.len() >= 256 || map.insert(id, size).is_some() {
                return Err(Error::Configuration);
            }
        }
        if map.is_empty() {
            return Err(Error::Configuration);
        }
        Ok(Self { sizes: map })
    }
    pub fn byte(id: ExpertId, offset: usize) -> u8 {
        ((id.layer as usize * 31 + id.index as usize * 17 + offset) % 251) as u8
    }
}

/// Trusted storage implementation: fill only the supplied, already reserved buffer.
pub trait ExpertSource: Send + Sync {
    fn sizes(&self) -> &BTreeMap<ExpertId, usize>;
    fn load(&self, id: ExpertId, buffer: &mut [u8], cancel: &AtomicBool) -> LoadResult;
    fn load_traced(
        &self,
        id: ExpertId,
        buffer: &mut [u8],
        cancel: &AtomicBool,
        _trace: Option<&Timing>,
    ) -> LoadResult {
        self.load(id, buffer, cancel)
    }
}
#[derive(Default)]
pub struct LoadResult {
    pub completed: usize,
    pub error: Option<Error>,
}
impl ExpertSource for SyntheticStore {
    fn load_traced(
        &self,
        id: ExpertId,
        buffer: &mut [u8],
        cancel: &AtomicBool,
        trace: Option<&Timing>,
    ) -> LoadResult {
        let _span = Span::new(trace, Stage::Generation);
        self.load(id, buffer, cancel)
    }
    fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
        &self.sizes
    }
    fn load(&self, id: ExpertId, buffer: &mut [u8], cancel: &AtomicBool) -> LoadResult {
        let mut result = LoadResult::default();
        for (offset, byte) in buffer.iter_mut().enumerate() {
            if offset % 256 == 0 && cancel.load(Ordering::Acquire) {
                break;
            }
            *byte = Self::byte(id, offset);
            result.completed += 1;
        }
        result
    }
}
#[cfg(all(windows, feature = "exact-routing"))]
pub mod exact_routing;
#[cfg(all(windows, feature = "ffn-study"))]
pub mod ffn_study;
#[cfg(feature = "file-latency")]
pub mod file_latency_plan;
#[cfg(all(windows, feature = "ggml-parity"))]
pub mod ggml_parity;
#[cfg(all(windows, feature = "gguf-manifest"))]
pub mod gguf_manifest;
#[cfg(all(windows, feature = "olmoe-metadata"))]
pub mod olmoe_metadata;
#[cfg(all(windows, feature = "projection-study"))]
pub mod projection_study;
#[cfg(all(windows, feature = "q4k-parity"))]
pub mod q4k_parity;
pub mod read_budget;
#[cfg(all(windows, feature = "real-ffn-study"))]
pub mod real_ffn;
pub mod timing;
#[cfg(feature = "validation-study")]
pub mod verified_synthetic;
use timing::{Span, Stage, Timing};
#[cfg(all(windows, feature = "tiny-file-io"))]
pub mod tiny_file;

#[derive(Clone, Copy)]
pub struct Candidate {
    pub id: ExpertId,
    pub last_used: u64,
    pub uses: u64,
}
/// Victims are unleased resident entries only. Implementations cannot evict directly.
pub trait CachePolicy: Send {
    fn victim(&self, entries: &[Candidate]) -> Option<ExpertId>;
}
pub struct Lru;
impl CachePolicy for Lru {
    fn victim(&self, e: &[Candidate]) -> Option<ExpertId> {
        e.iter().min_by_key(|x| (x.last_used, x.id)).map(|x| x.id)
    }
}
/// Cumulative demand counts, bounded by the store manifest. No decay or learned predictor.
pub struct UsageInformed;
impl CachePolicy for UsageInformed {
    fn victim(&self, e: &[Candidate]) -> Option<ExpertId> {
        e.iter()
            .min_by_key(|x| (x.uses, x.last_used, x.id))
            .map(|x| x.id)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    NoCache,
    Cache,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Demand,
    Prefetch,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Resident,
    Queued,
    Coalesced,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Configuration,
    UnknownExpert,
    TooLarge,
    Busy,
    LeasedBudget,
    Cancelled,
    Worker,
    Deadline,
    Io,
    Integrity,
    ReadBudget,
}
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub bytes_requested: u64,
    pub bytes_transferred: u64,
    pub cancelled_loads: u64,
    pub wrong_predictions: u64,
    pub coalesced: u64,
    pub prefetch_requests: u64,
    pub peak_payload_bytes: usize,
    pub peak_outstanding: usize,
    pub simulated_stall_us: u64,
    pub controller_wall_ns: u128,
    pub load_wall_ns: u128,
    pub wait_wall_ns: u128,
    pub load_failures: u64,
}
struct Entry {
    data: Arc<Vec<u8>>,
    last: u64,
}
struct Pending {
    submitted: Option<Instant>,
    cancel_at: Option<Instant>,
    bytes: usize,
    cancel: Arc<AtomicBool>,
    kind: Kind,
}
struct Job {
    submitted: Option<Instant>,
    id: ExpertId,
    bytes: usize,
    cancel: Arc<AtomicBool>,
}
struct Completion {
    ready: Option<Instant>,
    id: ExpertId,
    data: Option<Arc<Vec<u8>>>,
    transferred: usize,
    error: Option<Error>,
    load_ns: u128,
}
/// Lease owns a read-only reference. Its payload cannot be evicted/reused while live.
pub struct Lease {
    id: ExpertId,
    data: Option<Arc<Vec<u8>>>,
    trace: Option<Arc<Timing>>,
    acquired: Option<Instant>,
}
impl Drop for Lease {
    fn drop(&mut self) {
        timing::record(self.trace.as_deref(), Stage::LeaseLifetime, self.acquired);
        let _span = Span::new(self.trace.as_deref(), Stage::LeaseRelease);
        self.data.take();
    }
}
impl Lease {
    pub fn id(&self) -> ExpertId {
        self.id
    }
    pub fn bytes(&self) -> &[u8] {
        self.data.as_ref().unwrap()
    }
}

pub struct Cache {
    trace: Option<Arc<Timing>>,
    store: Arc<dyn ExpertSource>,
    budget: usize,
    max_loads: usize,
    mode: Mode,
    policy: Box<dyn CachePolicy>,
    entries: BTreeMap<ExpertId, Entry>,
    pending: BTreeMap<ExpertId, Pending>,
    uses: BTreeMap<ExpertId, u64>,
    clock: u64,
    tx: Option<SyncSender<Job>>,
    rx: Receiver<Completion>,
    workers: Vec<JoinHandle<()>>,
    stats: Stats,
}
impl Cache {
    pub fn new(
        store: SyntheticStore,
        budget: usize,
        max_loads: usize,
        workers: usize,
        mode: Mode,
        policy: Box<dyn CachePolicy>,
    ) -> Result<Self, Error> {
        Self::with_source(Arc::new(store), budget, max_loads, workers, mode, policy)
    }
    pub fn with_source(
        store: Arc<dyn ExpertSource>,
        budget: usize,
        max_loads: usize,
        workers: usize,
        mode: Mode,
        policy: Box<dyn CachePolicy>,
    ) -> Result<Self, Error> {
        Self::with_source_timing(store, budget, max_loads, workers, mode, policy, None)
    }
    pub fn with_source_timing(
        store: Arc<dyn ExpertSource>,
        budget: usize,
        max_loads: usize,
        workers: usize,
        mode: Mode,
        policy: Box<dyn CachePolicy>,
        trace: Option<Arc<Timing>>,
    ) -> Result<Self, Error> {
        if store.sizes().is_empty()
            || store.sizes().len() > 256
            || store.sizes().values().any(|n| *n == 0 || *n > 65536)
        {
            return Err(Error::Configuration);
        }
        if budget == 0
            || budget > 8 * 1024 * 1024
            || max_loads == 0
            || max_loads > 8
            || workers == 0
            || workers > 2
            || workers > max_loads
        {
            return Err(Error::Configuration);
        }
        let (tx, input) = mpsc::sync_channel::<Job>(max_loads);
        let input = Arc::new(Mutex::new(input));
        let (reply, rx) = mpsc::sync_channel(max_loads);
        let mut handles = Vec::new();
        for _ in 0..workers {
            let input = input.clone();
            let reply = reply.clone();
            let source = store.clone();
            let trace = trace.clone();
            handles.push(thread::spawn(move || loop {
                let job = match input.lock().unwrap().recv() {
                    Ok(j) => j,
                    Err(_) => break,
                };
                timing::record(trace.as_deref(), Stage::QueueDelay, job.submitted);
                let started = Instant::now();
                let dispatch = timing::clock(trace.as_deref());
                let cancelled = job.cancel.load(Ordering::Acquire);
                timing::record(trace.as_deref(), Stage::Dispatch, dispatch);
                let mut result = LoadResult::default();
                let data = if cancelled {
                    None
                } else {
                    let allocating = timing::clock(trace.as_deref());
                    let mut data = vec![0u8; job.bytes];
                    timing::record(trace.as_deref(), Stage::Allocation, allocating);
                    let source_start = timing::clock(trace.as_deref());
                    result = source.load_traced(job.id, &mut data, &job.cancel, trace.as_deref());
                    timing::record(trace.as_deref(), Stage::Source, source_start);
                    let _assembly = Span::new(trace.as_deref(), Stage::Assembly);
                    if result.completed > job.bytes {
                        result.error = Some(Error::Worker);
                        result.completed = job.bytes;
                    }
                    if result.completed == job.bytes
                        && result.error.is_none()
                        && !job.cancel.load(Ordering::Acquire)
                    {
                        Some(Arc::new(data))
                    } else {
                        drop(data); // Include cancelled/failed buffer disposal in assembly span.
                        None
                    }
                };
                let publication = timing::clock(trace.as_deref());
                let sent = reply.send(Completion {
                    ready: timing::clock(trace.as_deref()),
                    id: job.id,
                    data,
                    transferred: result.completed,
                    error: result.error,
                    load_ns: started.elapsed().as_nanos(),
                });
                timing::record(trace.as_deref(), Stage::Publication, publication);
                if sent.is_err() {
                    break;
                }
            }));
        }
        Ok(Self {
            trace,
            store,
            budget,
            max_loads,
            mode,
            policy,
            entries: BTreeMap::new(),
            pending: BTreeMap::new(),
            uses: BTreeMap::new(),
            clock: 0,
            tx: Some(tx),
            rx,
            workers: handles,
            stats: Stats::default(),
        })
    }
    pub fn payload_bytes(&self) -> usize {
        self.entries.values().map(|e| e.data.len()).sum::<usize>()
            + self.pending.values().map(|p| p.bytes).sum::<usize>()
    }
    pub fn outstanding(&self) -> usize {
        self.pending.len()
    }
    pub fn stats(&self) -> Stats {
        self.stats.clone()
    }
    pub fn hot_experts(&self, count: usize) -> Vec<(ExpertId, u64)> {
        let mut items: Vec<_> = self.uses.iter().map(|(k, v)| (*k, *v)).collect();
        items.sort_by_key(|(id, n)| (std::cmp::Reverse(*n), *id));
        items.truncate(count.min(256));
        items
    }
    fn mark_peak(&mut self) {
        self.stats.peak_payload_bytes = self.stats.peak_payload_bytes.max(self.payload_bytes());
        self.stats.peak_outstanding = self.stats.peak_outstanding.max(self.pending.len());
        assert!(self.payload_bytes() <= self.budget);
    }
    fn evict(&mut self, id: ExpertId) {
        self.entries.remove(&id);
        self.stats.evictions += 1;
    }
    fn room(&mut self, bytes: usize) -> Result<(), Error> {
        let trace = self.trace.clone();
        if bytes > self.budget {
            return Err(Error::TooLarge);
        }
        while self.payload_bytes() + bytes > self.budget {
            let candidates: Vec<_> = self
                .entries
                .iter()
                .filter(|(_, e)| Arc::strong_count(&e.data) == 1)
                .map(|(id, e)| Candidate {
                    id: *id,
                    last_used: e.last,
                    uses: *self.uses.get(id).unwrap_or(&0),
                })
                .collect();
            let victim = {
                let _span = Span::new(trace.as_deref(), Stage::Policy);
                self.policy.victim(&candidates)
            }
            .filter(|id| candidates.iter().any(|c| c.id == *id));
            if let Some(victim) = victim {
                self.evict(victim);
            } else {
                return Err(if self.pending.is_empty() {
                    Error::LeasedBudget
                } else {
                    Error::Busy
                });
            }
        }
        Ok(())
    }
    pub fn request(&mut self, id: ExpertId, kind: Kind) -> Result<State, Error> {
        let trace = self.trace.clone();
        let _request = Span::new(trace.as_deref(), Stage::Request);
        let started = Instant::now();
        let result = self.request_inner(id, kind);
        if kind == Kind::Prefetch {
            self.stats.prefetch_requests += 1;
        }
        if let Ok(state) = result {
            if kind == Kind::Demand {
                let uses = self.uses.entry(id).or_default();
                *uses = uses.saturating_add(1);
                self.stats.bytes_requested += self.store.sizes()[&id] as u64;
                if state == State::Resident {
                    self.stats.hits += 1;
                } else {
                    self.stats.misses += 1;
                }
            }
        }
        self.stats.controller_wall_ns += started.elapsed().as_nanos();
        result
    }
    fn request_inner(&mut self, id: ExpertId, kind: Kind) -> Result<State, Error> {
        let trace = self.trace.clone();
        let bytes = {
            let _span = Span::new(trace.as_deref(), Stage::Lookup);
            *self.store.sizes().get(&id).ok_or(Error::UnknownExpert)?
        };
        self.clock = self.clock.saturating_add(1);
        if self.mode == Mode::NoCache {
            let _span = Span::new(trace.as_deref(), Stage::Admission);
            let expired: Vec<_> = self
                .entries
                .iter()
                .filter(|(_, e)| Arc::strong_count(&e.data) == 1)
                .map(|(k, _)| *k)
                .collect();
            for key in expired {
                self.evict(key);
            }
        }
        {
            let _span = Span::new(trace.as_deref(), Stage::Lookup);
            if let Some(entry) = self.entries.get_mut(&id) {
                entry.last = self.clock;
                return Ok(State::Resident);
            }
            if let Some(pending) = self.pending.get_mut(&id) {
                if pending.cancel.load(Ordering::Acquire) {
                    return Err(Error::Busy);
                }
                if kind == Kind::Demand {
                    pending.kind = Kind::Demand;
                }
                self.stats.coalesced += 1;
                return Ok(State::Coalesced);
            }
        }
        let submitted = timing::clock(trace.as_deref());
        {
            let _span = Span::new(trace.as_deref(), Stage::Admission);
            if self.pending.len() >= self.max_loads {
                return Err(Error::Busy);
            }
            self.room(bytes)?;
            let cancel = Arc::new(AtomicBool::new(false));
            self.pending.insert(
                id,
                Pending {
                    submitted,
                    cancel_at: None,
                    bytes,
                    cancel: cancel.clone(),
                    kind,
                },
            );
            self.mark_peak();
        }
        let _enqueue = Span::new(trace.as_deref(), Stage::Enqueue);
        if self
            .tx
            .as_ref()
            .ok_or(Error::Worker)?
            .try_send(Job {
                id,
                bytes,
                cancel: self.pending[&id].cancel.clone(),
                submitted: timing::clock(trace.as_deref()),
            })
            .is_err()
        {
            self.pending.remove(&id);
            return Err(Error::Worker);
        }
        Ok(State::Queued)
    }
    pub fn cancel(&mut self, id: ExpertId) {
        let trace = self.trace.clone();
        let _span = Span::new(trace.as_deref(), Stage::CancelSignal);
        if let Some(pending) = self.pending.get_mut(&id) {
            if pending.cancel_at.is_none() {
                pending.cancel_at = timing::clock(trace.as_deref());
            }
            pending.cancel.store(true, Ordering::Release);
        }
        // Reservation is retained until the worker acknowledges completion/discard.
    }
    fn complete(&mut self, mut c: Completion) -> Result<(), Error> {
        let trace = self.trace.clone();
        let _completion = Span::new(trace.as_deref(), Stage::Completion);
        let p = self.pending.remove(&c.id).ok_or(Error::Worker)?;
        self.stats.bytes_transferred += c.transferred as u64;
        self.stats.load_wall_ns += c.load_ns;
        if p.cancel.load(Ordering::Acquire) {
            let _cleanup = Span::new(trace.as_deref(), Stage::CancelCleanup);
            timing::record(trace.as_deref(), Stage::CancelLatency, p.cancel_at);
            drop(c.data.take());
            self.stats.cancelled_loads += 1;
            return Ok(());
        }
        if let Some(error) = c.error {
            self.stats.load_failures += 1;
            return Err(error);
        }
        if c.data.is_none() {
            self.stats.load_failures += 1;
            return Err(Error::Worker);
        }
        let data = c.data.unwrap();
        if data.len() != p.bytes {
            return Err(Error::Worker);
        }
        self.entries.insert(
            c.id,
            Entry {
                data,
                last: self.clock,
            },
        );
        self.mark_peak();
        timing::record(trace.as_deref(), Stage::MissReady, p.submitted);
        Ok(())
    }
    pub fn wait_one(&mut self) -> Result<(), Error> {
        let waiting = Instant::now();
        let c = self
            .rx
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| Error::Deadline)?;
        timing::record(self.trace.as_deref(), Stage::DeliveryDelay, c.ready);
        self.stats.wait_wall_ns += waiting.elapsed().as_nanos();
        let start = Instant::now();
        let result = self.complete(c);
        self.stats.controller_wall_ns += start.elapsed().as_nanos();
        result
    }
    pub fn drain(&mut self) -> Result<(), Error> {
        while !self.pending.is_empty() {
            self.wait_one()?;
        }
        Ok(())
    }
    pub fn lease(&mut self, id: ExpertId) -> Result<Lease, Error> {
        let trace = self.trace.clone();
        let _span = Span::new(trace.as_deref(), Stage::LeaseAcquire);
        let entry = self.entries.get_mut(&id).ok_or(Error::Cancelled)?;
        self.clock = self.clock.saturating_add(1);
        entry.last = self.clock;
        Ok(Lease {
            id,
            data: Some(entry.data.clone()),
            trace: self.trace.clone(),
            acquired: timing::clock(self.trace.as_deref()),
        })
    }
    /// Exact routing is authoritative; a prediction can never substitute another ID's bytes.
    /// Blocking research helper, never called by Tauri or inference.
    pub fn exact(&mut self, id: ExpertId, prediction: Option<ExpertId>) -> Result<Lease, Error> {
        let exact = timing::clock(self.trace.as_deref());
        if let Some(predicted) = prediction {
            let _ = self.request(predicted, Kind::Prefetch);
            if predicted != id {
                self.stats.wrong_predictions += 1;
                self.cancel(predicted);
            }
        }
        // Wait for reservations when a wrong prefetch consumed the available budget.
        while self
            .pending
            .values()
            .any(|p| p.cancel.load(Ordering::Acquire))
        {
            self.wait_one()?;
        }
        let state = loop {
            match self.request(id, Kind::Demand) {
                Err(Error::Busy) if !self.pending.is_empty() => {
                    for (pending_id, p) in &self.pending {
                        if *pending_id != id && p.kind == Kind::Prefetch {
                            p.cancel.store(true, Ordering::Release);
                        }
                    }
                    self.wait_one()?;
                }
                result => break result?,
            }
        };
        if state != State::Resident {
            let bytes = self.store.sizes()[&id] as u64;
            self.stats.simulated_stall_us += 100 + bytes.div_ceil(64);
            while self.pending.contains_key(&id) {
                self.wait_one()?;
            }
        }
        let lease = self.lease(id);
        timing::record(
            self.trace.as_deref(),
            if state == State::Resident {
                Stage::HitExact
            } else {
                Stage::MissExact
            },
            exact,
        );
        lease
    }
}
impl Drop for Cache {
    fn drop(&mut self) {
        for p in self.pending.values() {
            p.cancel.store(true, Ordering::Release);
        }
        self.tx.take();
        // Reply channel capacity covers every outstanding job; no producer can deadlock here.
        for handle in self.workers.drain(..) {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timed_pipeline_is_consistent_and_lease_payload_does_not_leak() {
        let trace = Arc::new(Timing::default());
        let source = Arc::new(SyntheticStore::new([(id(0), 64)]).unwrap());
        let mut cache = Cache::with_source_timing(
            source,
            64,
            1,
            1,
            Mode::Cache,
            Box::new(Lru),
            Some(trace.clone()),
        )
        .unwrap();
        let lease = cache.exact(id(0), None).unwrap();
        let weak = Arc::downgrade(lease.data.as_ref().unwrap());
        assert_eq!(cache.outstanding(), 0);
        drop(cache);
        assert!(weak.upgrade().is_some());
        drop(lease);
        assert!(weak.upgrade().is_none());
        let summaries = trace.snapshot();
        let stat = |stage: Stage| &summaries[stage as usize];
        assert_eq!(stat(Stage::MissExact).count, 1);
        assert_eq!(stat(Stage::LeaseRelease).count, 1);
        assert_eq!(stat(Stage::Publication).count, 1);
        assert!(stat(Stage::Source).total_ns >= stat(Stage::Generation).total_ns);
        assert!(
            stat(Stage::MissExact).total_ns
                >= stat(Stage::QueueDelay).total_ns + stat(Stage::Source).total_ns
        );
    }
    struct FailingSource {
        inner: SyntheticStore,
        fail: AtomicBool,
        error: Error,
    }
    impl ExpertSource for FailingSource {
        fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
            self.inner.sizes()
        }
        fn load(&self, id: ExpertId, out: &mut [u8], cancel: &AtomicBool) -> LoadResult {
            if self.fail.swap(false, Ordering::AcqRel) {
                return LoadResult {
                    completed: 0,
                    error: Some(self.error),
                };
            }
            self.inner.load(id, out, cancel)
        }
    }
    #[test]
    fn storage_errors_release_reservations_never_publish_and_allow_restart() {
        for error in [Error::Io, Error::Integrity, Error::ReadBudget] {
            let source = Arc::new(FailingSource {
                inner: SyntheticStore::new([(id(0), 64)]).unwrap(),
                fail: AtomicBool::new(true),
                error,
            });
            let mut cache =
                Cache::with_source(source, 64, 1, 1, Mode::Cache, Box::new(Lru)).unwrap();
            assert_eq!(cache.exact(id(0), None).err(), Some(error));
            assert_eq!(cache.payload_bytes(), 0);
            assert_eq!(cache.outstanding(), 0);
            assert!(cache.lease(id(0)).is_err());
            assert_eq!(cache.stats().load_failures, 1);
            let lease = cache.exact(id(0), None).unwrap();
            assert_eq!(lease.bytes()[0], 0);
        }
    }
    #[test]
    fn cancellation_after_worker_completion_before_actor_commit_discards_payload() {
        let store = SyntheticStore::new([(id(0), 64)]).unwrap();
        let mut cache = Cache::new(store, 64, 1, 1, Mode::Cache, Box::new(Lru)).unwrap();
        cache.request(id(0), Kind::Prefetch).unwrap();
        let completed = cache.rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(completed.data.is_some());
        assert_eq!(cache.payload_bytes(), 64);
        cache.cancel(id(0));
        cache.complete(completed).unwrap();
        assert_eq!(cache.payload_bytes(), 0);
        assert!(cache.lease(id(0)).is_err());
        assert_eq!(cache.stats().cancelled_loads, 1);
    }
}
