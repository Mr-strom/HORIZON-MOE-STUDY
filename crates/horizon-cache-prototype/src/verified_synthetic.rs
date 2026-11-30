//! Closed synthetic trust domain for the validation A/B study, NOT a generic source adapter.
//! No constructor accepts a loader, external bytes, file, or an unchecked Lease.
use crate::{
    timing::{Span, Stage, Timing},
    *,
};
use sha2::{Digest, Sha256};
use std::sync::atomic::AtomicU64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub id: ExpertId,
    /// Virtual packed offset only; this module never opens a file.
    pub offset: u64,
    pub len: usize,
    pub revision: u64,
    pub sha256: [u8; 32],
}
#[derive(Default)]
struct Counters {
    source_passes: AtomicU64,
    source_bytes: AtomicU64,
    caller_passes: AtomicU64,
    caller_bytes: AtomicU64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerificationCounts {
    pub source_passes: u64,
    pub source_bytes: u64,
    pub caller_passes: u64,
    pub caller_bytes: u64,
}
impl Counters {
    fn snapshot(&self) -> VerificationCounts {
        VerificationCounts {
            source_passes: self.source_passes.load(Ordering::Relaxed),
            source_bytes: self.source_bytes.load(Ordering::Relaxed),
            caller_passes: self.caller_passes.load(Ordering::Relaxed),
            caller_bytes: self.caller_bytes.load(Ordering::Relaxed),
        }
    }
}
struct Manifest {
    sizes: BTreeMap<ExpertId, usize>,
    records: BTreeMap<ExpertId, Descriptor>,
}
fn byte(id: ExpertId, revision: u64, offset: usize) -> u8 {
    ((SyntheticStore::byte(id, offset) as u64 + revision % 251) % 251) as u8
}
fn digest_pattern(id: ExpertId, revision: u64, len: usize) -> [u8; 32] {
    // Small stack block, no second expert payload or retained backing store.
    let mut hash = Sha256::new();
    let mut block = [0u8; 256];
    for base in (0..len).step_by(256) {
        let n = (len - base).min(256);
        for (i, b) in block[..n].iter_mut().enumerate() {
            *b = byte(id, revision, base + i);
        }
        hash.update(&block[..n]);
    }
    hash.finalize().into()
}
impl Manifest {
    fn new(
        sizes: impl IntoIterator<Item = (ExpertId, usize)>,
        revision: u64,
    ) -> Result<Self, Error> {
        let sizes = SyntheticStore::new(sizes)?.sizes;
        let mut records = BTreeMap::new();
        let mut offset = 0u64;
        for (&id, &len) in &sizes {
            records.insert(
                id,
                Descriptor {
                    id,
                    offset,
                    len,
                    revision,
                    sha256: digest_pattern(id, revision, len),
                },
            );
            offset = offset.checked_add(len as u64).ok_or(Error::Configuration)?;
        }
        Ok(Self { sizes, records })
    }
}
fn verify(expected: &Descriptor, observed: &Descriptor, bytes: &[u8]) -> Result<(), Error> {
    // Metadata and digest are independent checks. A different offset/ID/revision with the
    // same digest is still rejected. Expected values are pinned, never worker supplied.
    if observed != expected || bytes.len() != expected.len {
        return Err(Error::Integrity);
    }
    if bytes
        .iter()
        .enumerate()
        .any(|(i, b)| *b != byte(expected.id, expected.revision, i))
    {
        return Err(Error::Integrity);
    }
    let actual: [u8; 32] = Sha256::digest(bytes).into();
    if actual != expected.sha256 {
        return Err(Error::Integrity);
    }
    Ok(())
}
struct Source {
    manifest: Arc<Manifest>,
    counts: Arc<Counters>,
    #[cfg(test)]
    fault: Option<u8>,
}
impl ExpertSource for Source {
    fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
        &self.manifest.sizes
    }
    fn load(&self, id: ExpertId, out: &mut [u8], cancel: &AtomicBool) -> LoadResult {
        self.load_traced(id, out, cancel, None)
    }
    fn load_traced(
        &self,
        id: ExpertId,
        out: &mut [u8],
        cancel: &AtomicBool,
        trace: Option<&Timing>,
    ) -> LoadResult {
        let Some(record) = self.manifest.records.get(&id) else {
            return LoadResult {
                completed: 0,
                error: Some(Error::UnknownExpert),
            };
        };
        if out.len() != record.len {
            return LoadResult {
                completed: 0,
                error: Some(Error::Integrity),
            };
        }
        let mut completed = 0;
        {
            let _span = Span::new(trace, Stage::Generation);
            for (i, b) in out.iter_mut().enumerate() {
                if i % 256 == 0 && cancel.load(Ordering::Acquire) {
                    break;
                }
                *b = byte(id, record.revision, i);
                completed += 1;
            }
        }
        if completed != out.len() || cancel.load(Ordering::Acquire) {
            return LoadResult {
                completed,
                error: Some(Error::Cancelled),
            };
        }
        let _span = Span::new(trace, Stage::Verification);
        self.counts.source_passes.fetch_add(1, Ordering::Relaxed);
        self.counts
            .source_bytes
            .fetch_add(out.len() as u64, Ordering::Relaxed);
        #[cfg(test)]
        let observed = {
            let mut d = record.clone();
            match self.fault {
                Some(0) => out[0] ^= 1,
                Some(1) => d.id.index += 1,
                Some(2) => d.offset += 1,
                Some(3) => d.len += 1,
                Some(4) => d.sha256[0] ^= 1,
                Some(5) => d.revision += 1,
                _ => (),
            }
            d
        };
        #[cfg(not(test))]
        let observed = record;
        LoadResult {
            completed,
            error: verify(record, &observed, out).err(),
        }
    }
}

/// Immutable verified metadata + the existing read-only, eviction-pinning lease.
/// Construction is private and only follows successful publication from our fixed Source.
pub struct VerifiedLease {
    lease: Lease,
    descriptor: Descriptor,
}
impl VerifiedLease {
    pub fn bytes(&self) -> &[u8] {
        self.lease.bytes()
    }
    pub fn descriptor(&self) -> &Descriptor {
        &self.descriptor
    }
    /// Original caller's full deterministic pattern rescan, for rollback/A/B only.
    /// The mandatory source hash/pattern verification is identical in both variants.
    pub fn rescan(&self) -> Result<(), Error> {
        if self
            .bytes()
            .iter()
            .enumerate()
            .all(|(i, b)| *b == byte(self.descriptor.id, self.descriptor.revision, i))
        {
            Ok(())
        } else {
            Err(Error::Integrity)
        }
    }
}
/// A frozen synthetic source identity per instance: replacement requires a new cache.
/// Generic Cache/Lease APIs deliberately retain their old, unverified-source contract.
pub struct VerifiedSyntheticCache {
    cache: Cache,
    manifest: Arc<Manifest>,
    counts: Arc<Counters>,
}
impl VerifiedSyntheticCache {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sizes: impl IntoIterator<Item = (ExpertId, usize)>,
        revision: u64,
        budget: usize,
        max_loads: usize,
        workers: usize,
        mode: Mode,
        policy: Box<dyn CachePolicy>,
        trace: Option<Arc<Timing>>,
    ) -> Result<Self, Error> {
        let manifest = Arc::new(Manifest::new(sizes, revision)?);
        let counts = Arc::new(Counters::default());
        let source = Arc::new(Source {
            manifest: manifest.clone(),
            counts: counts.clone(),
            #[cfg(test)]
            fault: None,
        });
        let cache =
            Cache::with_source_timing(source, budget, max_loads, workers, mode, policy, trace)?;
        Ok(Self {
            cache,
            manifest,
            counts,
        })
    }
    fn checked(&self, id: ExpertId, lease: Lease) -> Result<VerifiedLease, Error> {
        let descriptor = self.manifest.records.get(&id).ok_or(Error::UnknownExpert)?;
        if lease.id() != id || lease.bytes().len() != descriptor.len {
            return Err(Error::Integrity);
        }
        // Cache is private, source is frozen, and worker publication requires Source success.
        // No external loader/lease can enter here, and bytes have no mutable accessor.
        Ok(VerifiedLease {
            lease,
            descriptor: descriptor.clone(),
        })
    }
    pub fn exact(&mut self, id: ExpertId) -> Result<VerifiedLease, Error> {
        let lease = self.cache.exact(id, None)?;
        self.checked(id, lease)
    }
    pub fn lease(&mut self, id: ExpertId) -> Result<VerifiedLease, Error> {
        let lease = self.cache.lease(id)?;
        self.checked(id, lease)
    }
    pub fn request(&mut self, id: ExpertId) -> Result<State, Error> {
        self.cache.request(id, Kind::Demand)
    }
    pub fn cancel(&mut self, id: ExpertId) {
        self.cache.cancel(id);
    }
    pub fn drain(&mut self) -> Result<(), Error> {
        self.cache.drain()
    }
    pub fn payload_bytes(&self) -> usize {
        self.cache.payload_bytes()
    }
    pub fn outstanding(&self) -> usize {
        self.cache.outstanding()
    }
    pub fn stats(&self) -> Stats {
        self.cache.stats()
    }
    pub fn verification_counts(&self) -> VerificationCounts {
        self.counts.snapshot()
    }
    pub fn caller_rescan(&self, lease: &VerifiedLease) -> Result<(), Error> {
        // Also reject a lease from another revision/manifest at this boundary.
        if self.manifest.records.get(&lease.descriptor.id) != Some(&lease.descriptor) {
            return Err(Error::Integrity);
        }
        self.counts.caller_passes.fetch_add(1, Ordering::Relaxed);
        self.counts
            .caller_bytes
            .fetch_add(lease.bytes().len() as u64, Ordering::Relaxed);
        let _span = Span::new(self.cache.trace.as_deref(), Stage::DriverVerification);
        lease.rescan()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cache(mode: Mode, revision: u64) -> VerifiedSyntheticCache {
        VerifiedSyntheticCache::new(
            (0..4).map(|n| (id(n), 64)),
            revision,
            128,
            2,
            2,
            mode,
            Box::new(Lru),
            None,
        )
        .unwrap()
    }
    #[test]
    fn all_faults_at_source_boundary_fail_before_publication() {
        for fault in 0..6 {
            let mut c = cache(Mode::Cache, 0);
            c.cache = Cache::with_source(
                Arc::new(Source {
                    manifest: c.manifest.clone(),
                    counts: c.counts.clone(),
                    fault: Some(fault),
                }),
                128,
                2,
                2,
                Mode::Cache,
                Box::new(Lru),
            )
            .unwrap();
            assert_eq!(c.exact(id(0)).err(), Some(Error::Integrity));
            assert!(c.lease(id(0)).is_err());
            assert_eq!(c.payload_bytes(), 0);
            assert_eq!(c.outstanding(), 0);
            assert_eq!(c.stats().load_failures, 1);
        }
    }
    #[test]
    fn deterministic_active_and_queued_cancellation_drains_before_restart() {
        struct Gate {
            source: Source,
            entered: SyncSender<()>,
            resume: Mutex<Receiver<()>>,
            once: AtomicBool,
        }
        impl ExpertSource for Gate {
            fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
                self.source.sizes()
            }
            fn load(&self, id: ExpertId, out: &mut [u8], cancel: &AtomicBool) -> LoadResult {
                if !self.once.swap(true, Ordering::AcqRel) {
                    self.entered.send(()).unwrap();
                    self.resume
                        .lock()
                        .unwrap()
                        .recv_timeout(Duration::from_secs(2))
                        .unwrap();
                }
                self.source.load(id, out, cancel)
            }
        }
        let mut c = cache(Mode::Cache, 0);
        let (entered, wait) = mpsc::sync_channel(1);
        let (resume, release) = mpsc::sync_channel(1);
        let gated = Arc::new(Gate {
            source: Source {
                manifest: c.manifest.clone(),
                counts: c.counts.clone(),
                fault: None,
            },
            entered,
            resume: Mutex::new(release),
            once: AtomicBool::new(false),
        });
        c.cache = Cache::with_source(gated, 128, 2, 1, Mode::Cache, Box::new(Lru)).unwrap();
        c.request(id(0)).unwrap();
        wait.recv_timeout(Duration::from_secs(2)).unwrap();
        c.request(id(1)).unwrap();
        c.cancel(id(0));
        c.cancel(id(1));
        assert_eq!(c.payload_bytes(), 128);
        assert_eq!(c.outstanding(), 2);
        resume.send(()).unwrap();
        c.drain().unwrap();
        assert_eq!(c.verification_counts().source_passes, 0);
        assert_eq!(c.payload_bytes(), 0);
        assert_eq!(c.outstanding(), 0);
        assert!(c.lease(id(0)).is_err() && c.lease(id(1)).is_err());
        c.exact(id(0)).unwrap().rescan().unwrap();
        assert_eq!(c.verification_counts().source_passes, 1);
    }
    #[test]
    fn metadata_hash_corruption_and_lengths_are_independently_rejected() {
        let m = Manifest::new([(id(0), 64), (id(1), 64)], 0).unwrap();
        let d = &m.records[&id(0)];
        let good: Vec<_> = (0..64).map(|i| byte(id(0), 0, i)).collect();
        assert_eq!(verify(d, d, &good), Ok(()));
        for field in 0..5 {
            let mut bad = d.clone();
            match field {
                0 => bad.id = id(1),
                1 => bad.offset += 1,
                2 => bad.len += 1,
                3 => bad.revision += 1,
                _ => bad.sha256[0] ^= 1,
            }
            assert_eq!(verify(d, &bad, &good), Err(Error::Integrity));
        }
        let mut corrupt = good.clone();
        corrupt[17] ^= 1;
        assert_eq!(verify(d, d, &corrupt), Err(Error::Integrity));
        assert_eq!(verify(d, d, &good[..63]), Err(Error::Integrity));
        let mut wrong_hash = d.clone();
        wrong_hash.sha256[0] ^= 1;
        assert_eq!(
            verify(&wrong_hash, &wrong_hash, &good),
            Err(Error::Integrity)
        );
        let wrong_id: Vec<_> = (0..64).map(|i| byte(id(1), 0, i)).collect();
        assert_eq!(verify(d, d, &wrong_id), Err(Error::Integrity));
        let wrong_offset: Vec<_> = (1..65).map(|i| byte(id(0), 0, i)).collect();
        assert_eq!(verify(d, d, &wrong_offset), Err(Error::Integrity));
    }
    #[test]
    fn source_verification_precedes_publication_and_is_not_repeated_on_hits() {
        println!(
            "descriptor_bytes={} verified_lease_bytes={} generic_lease_bytes={} wrapper_bytes={}",
            std::mem::size_of::<Descriptor>(),
            std::mem::size_of::<VerifiedLease>(),
            std::mem::size_of::<Lease>(),
            std::mem::size_of::<VerifiedSyntheticCache>()
        );
        let mut c = cache(Mode::Cache, 0);
        for _ in 0..5 {
            let l = c.exact(id(0)).unwrap();
            assert_eq!(l.descriptor().len, 64);
            c.caller_rescan(&l).unwrap();
        }
        assert_eq!(
            c.verification_counts(),
            VerificationCounts {
                source_passes: 1,
                source_bytes: 64,
                caller_passes: 5,
                caller_bytes: 320
            }
        );
        assert_eq!((c.stats().hits, c.stats().misses), (4, 1));
    }
    #[test]
    fn corrupt_digest_in_source_cannot_publish_and_releases_reservation() {
        let mut c = cache(Mode::Cache, 0);
        // Both wrapper and Source refer to the same frozen manifest; mutate only during test setup.
        // Construct a deliberately bad source before handing it to a private cache.
        let mut manifest = Manifest::new([(id(0), 64)], 0).unwrap();
        manifest.records.get_mut(&id(0)).unwrap().sha256[0] ^= 1;
        let manifest = Arc::new(manifest);
        c.cache = Cache::with_source(
            Arc::new(Source {
                manifest,
                counts: Arc::new(Counters::default()),
                fault: None,
            }),
            64,
            1,
            1,
            Mode::Cache,
            Box::new(Lru),
        )
        .unwrap();
        assert_eq!(c.exact(id(0)).err(), Some(Error::Integrity));
        assert_eq!(c.payload_bytes(), 0);
        assert_eq!(c.outstanding(), 0);
        assert!(c.lease(id(0)).is_err());
    }
    #[test]
    fn leases_pin_budget_and_can_be_read_concurrently_without_mutation() {
        let mut c = cache(Mode::Cache, 0);
        let a = c.exact(id(0)).unwrap();
        let b = c.exact(id(1)).unwrap();
        assert_eq!(c.request(id(2)), Err(Error::LeasedBudget));
        std::thread::scope(|s| {
            s.spawn(|| {
                for _ in 0..10 {
                    a.rescan().unwrap();
                }
            });
            s.spawn(|| {
                for _ in 0..10 {
                    b.rescan().unwrap();
                }
            });
        });
        drop(a);
        drop(c.exact(id(2)).unwrap());
        b.rescan().unwrap();
        assert!(c.stats().peak_payload_bytes <= 128);
    }
    #[test]
    fn late_cancelled_completion_is_discarded_before_same_id_reload() {
        let mut c = cache(Mode::Cache, 0);
        c.request(id(0)).unwrap();
        let done = c.cache.rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(done.data.is_some());
        c.cancel(id(0));
        c.cancel(id(0));
        assert_eq!(c.payload_bytes(), 64);
        assert_eq!(c.request(id(0)), Err(Error::Busy));
        c.cache.complete(done).unwrap();
        assert!(c.lease(id(0)).is_err());
        c.exact(id(0)).unwrap().rescan().unwrap();
        assert_eq!(c.verification_counts().source_passes, 2);
    }
    #[test]
    fn pending_cancel_and_repeated_no_cache_loads_remain_bounded() {
        let mut c = cache(Mode::NoCache, 0);
        c.request(id(0)).unwrap();
        c.request(id(1)).unwrap();
        assert_eq!(c.request(id(2)), Err(Error::Busy));
        c.cancel(id(0));
        c.cancel(id(1));
        c.drain().unwrap();
        assert_eq!(c.payload_bytes(), 0);
        assert_eq!(c.outstanding(), 0);
        let before = c.verification_counts().source_passes;
        for _ in 0..10 {
            c.exact(id(0)).unwrap().rescan().unwrap();
        }
        assert_eq!(c.verification_counts().source_passes - before, 10);
        assert!(c.stats().peak_payload_bytes <= 128);
    }
    #[test]
    fn replacement_uses_a_new_revision_and_never_relabels_old_leases() {
        let mut old = cache(Mode::Cache, 0);
        let lease = old.exact(id(0)).unwrap();
        drop(old);
        let mut new = cache(Mode::Cache, 1);
        let newer = new.exact(id(0)).unwrap();
        assert_ne!(lease.bytes(), newer.bytes());
        assert_ne!(lease.descriptor(), newer.descriptor());
        assert_eq!(new.caller_rescan(&lease), Err(Error::Integrity));
        lease.rescan().unwrap();
        newer.rescan().unwrap();
        // Retained leases across caches are NOT a global lifetime-wide budget guarantee.
    }
    #[test]
    fn invalid_manifest_and_mismatched_lease_identity_are_not_accepted() {
        assert!(VerifiedSyntheticCache::new(
            [(id(0), 65537)],
            0,
            128,
            2,
            2,
            Mode::Cache,
            Box::new(Lru),
            None
        )
        .is_err());
        let mut c = cache(Mode::Cache, 0);
        assert_eq!(c.exact(id(99)).err(), Some(Error::UnknownExpert));
        let l = c.cache.exact(id(1), None).unwrap();
        assert_eq!(c.checked(id(0), l).err(), Some(Error::Integrity));
    }
    #[test]
    fn mixed_lengths_layers_and_eviction_preserve_every_verified_byte() {
        let a = ExpertId { layer: 0, index: 1 };
        let b = ExpertId { layer: 1, index: 1 };
        let mut c = VerifiedSyntheticCache::new(
            [(a, 1), (b, 65536), (id(2), 257)],
            7,
            65537,
            2,
            2,
            Mode::Cache,
            Box::new(Lru),
            None,
        )
        .unwrap();
        for key in [a, b, id(2), a, b, id(2)] {
            let lease = c.exact(key).unwrap();
            assert_eq!(lease.descriptor().id, key);
            lease.rescan().unwrap();
            assert_eq!(
                Sha256::digest(lease.bytes()).as_slice(),
                lease.descriptor().sha256
            );
            assert!(c.payload_bytes() <= 65537);
        }
        assert_eq!(c.outstanding(), 0);
    }
}
