//! Closed F32 fixture source. Not a generic verifier or a file/model provider.
use super::*;
use crate::{id, Cache, Error, ExpertId, ExpertSource, Kind, Lease, LoadResult, Lru, Mode, Stats};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::atomic::AtomicUsize};

pub(super) const EXPERT_BYTES: usize = 3 * D * F * 4;
pub(super) const CACHE_BYTES: usize = 2 * EXPERT_BYTES;
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Descriptor {
    pub id: ExpertId,
    pub offset: usize, // Virtual fixture offset, never a file offset.
    pub len: usize,
    pub revision: u64,
    pub shape: [usize; 3],
    pub hash: [u8; 32],
}

// Small binary fractions; role 0=gate, 1=up, 2=down, ggml input axis fastest.
pub(super) fn weight(expert: usize, role: usize, row: usize, col: usize) -> f32 {
    ((expert * 7 + role * 3 + row * 5 + col * 11) as i32 % 17 - 8) as f32 / 32.0
}
fn fill(expert: usize, out: &mut [u8]) {
    for role in 0..3 {
        for row in 0..F {
            for col in 0..D {
                let offset = (role * D * F + row * D + col) * 4;
                out[offset..offset + 4]
                    .copy_from_slice(&weight(expert, role, row, col).to_le_bytes());
            }
        }
    }
}
fn verify(expected: &Descriptor, observed: &Descriptor, out: &[u8]) -> Result<(), Error> {
    if observed != expected
        || out.len() != expected.len
        || Sha256::digest(out).as_slice() != expected.hash
        || out
            .chunks_exact(4)
            .any(|b| !f32::from_le_bytes(b.try_into().unwrap()).is_finite())
    {
        Err(Error::Integrity)
    } else {
        Ok(())
    }
}
pub(super) struct Source {
    sizes: BTreeMap<ExpertId, usize>,
    records: BTreeMap<ExpertId, Descriptor>,
    passes: AtomicUsize,
    #[cfg(test)]
    fault: Option<u8>,
    #[cfg(test)]
    gate: Option<Arc<TestGate>>,
}
impl Source {
    fn new() -> Self {
        let mut records = BTreeMap::new();
        for e in 0..E {
            let mut bytes = [0; EXPERT_BYTES];
            fill(e, &mut bytes);
            records.insert(
                id(e as u16),
                Descriptor {
                    id: id(e as u16),
                    offset: e * EXPERT_BYTES,
                    len: EXPERT_BYTES,
                    revision: 1,
                    shape: [D, F, 3],
                    hash: Sha256::digest(bytes).into(),
                },
            );
        }
        Self {
            sizes: (0..E).map(|e| (id(e as u16), EXPERT_BYTES)).collect(),
            records,
            passes: AtomicUsize::new(0),
            #[cfg(test)]
            fault: None,
            #[cfg(test)]
            gate: None,
        }
    }
}
impl ExpertSource for Source {
    fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
        &self.sizes
    }
    fn load(&self, key: ExpertId, out: &mut [u8], cancel: &AtomicBool) -> LoadResult {
        let Some(expected) = self.records.get(&key) else {
            return LoadResult {
                completed: 0,
                error: Some(Error::UnknownExpert),
            };
        };
        if out.len() != EXPERT_BYTES {
            return LoadResult {
                completed: 0,
                error: Some(Error::Integrity),
            };
        }
        #[cfg(test)]
        if let Some(gate) = &self.gate {
            if !gate.wait() {
                return LoadResult {
                    completed: 0,
                    error: Some(Error::Deadline),
                };
            }
        }
        if cancel.load(Ordering::Acquire) {
            return LoadResult {
                completed: 0,
                error: Some(Error::Cancelled),
            };
        }
        fill(key.index as usize, out);
        #[allow(unused_mut)]
        let mut observed = expected.clone();
        #[cfg(test)]
        match self.fault {
            Some(0) => out[0] ^= 1,
            Some(1) => observed.id.index ^= 1,
            Some(2) => observed.offset += 1,
            Some(3) => observed.len -= 1,
            Some(4) => observed.revision += 1,
            Some(5) => observed.hash[0] ^= 1,
            Some(6) => observed.shape[0] += 1,
            Some(7) => out[..4].copy_from_slice(&f32::NAN.to_le_bytes()),
            _ => (),
        }
        // No mutable source or external caller can bypass this before cache publication.
        let error = verify(expected, &observed, out).err();
        if error.is_none() {
            self.passes.fetch_add(1, Ordering::Relaxed);
        }
        LoadResult {
            completed: out.len(),
            error,
        }
    }
}

pub(super) struct VerifiedExpert {
    lease: Lease,
    pub descriptor: Descriptor,
    active: Arc<AtomicUsize>,
}
impl VerifiedExpert {
    pub fn bytes(&self) -> &[u8] {
        self.lease.bytes()
    }
}
impl Drop for VerifiedExpert {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::AcqRel);
    }
}
pub(super) struct Batch {
    pub leases: Vec<VerifiedExpert>,
    pub slots: Vec<i32>,
    pub original: Vec<i32>,
}
impl Batch {
    pub fn check(&self, f: &Fixture) -> Result<(), String> {
        f.validate()?;
        if self.original != f.ids || self.slots.len() != f.ids.len() || self.leases.len() > K {
            return Err("route identity mismatch".into());
        }
        for (slot, original) in self.slots.iter().zip(&f.ids) {
            let lease = usize::try_from(*slot)
                .ok()
                .and_then(|s| self.leases.get(s))
                .ok_or("invalid gathered slot")?;
            if lease.descriptor.id != id(*original as u16)
                || lease.bytes().len() != EXPERT_BYTES
                || lease.descriptor.shape != [D, F, 3]
            {
                return Err("wrong expert lease".into());
            }
        }
        Ok(())
    }
}
pub(super) struct ExpertCache {
    pub cache: Cache,
    source: Arc<Source>,
    pub active: Arc<AtomicUsize>,
    pub peak_pending_bytes: usize,
}
impl ExpertCache {
    pub fn new(budget: usize) -> Result<Self, Error> {
        Self::with_source(Arc::new(Source::new()), budget)
    }
    fn with_source(source: Arc<Source>, budget: usize) -> Result<Self, Error> {
        let cache = Cache::with_source(source.clone(), budget, 2, 2, Mode::Cache, Box::new(Lru))?;
        Ok(Self {
            cache,
            source,
            active: Arc::new(AtomicUsize::new(0)),
            peak_pending_bytes: 0,
        })
    }
    fn checked(&self, key: ExpertId, lease: Lease) -> Result<VerifiedExpert, Error> {
        let descriptor = self.source.records.get(&key).ok_or(Error::UnknownExpert)?;
        if lease.id() != key || lease.bytes().len() != descriptor.len {
            return Err(Error::Integrity);
        }
        self.active.fetch_add(1, Ordering::AcqRel);
        Ok(VerifiedExpert {
            lease,
            descriptor: descriptor.clone(),
            active: self.active.clone(),
        })
    }
    pub fn acquire(&mut self, f: &Fixture, cancel: &AtomicBool) -> Result<Batch, String> {
        f.validate()?; // Reject invalid/duplicate IDs before touching ggml or reserving payload.
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before acquisition".into());
        }
        let mut keys = Vec::with_capacity(K);
        for original in &f.ids {
            let key = id(*original as u16);
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        if keys.len() * EXPERT_BYTES > self.cache.budget {
            return Err("selected set exceeds cache budget".into());
        }
        for key in &keys {
            if let Err(error) = self.cache.request(*key, Kind::Demand) {
                for key in &keys {
                    self.cache.cancel(*key);
                }
                let _ = self.cache.drain();
                return Err(format!("cache request: {error:?}"));
            }
            self.peak_pending_bytes = self
                .peak_pending_bytes
                .max(self.cache.pending.values().map(|p| p.bytes).sum());
        }
        let mut failure = None;
        while self.cache.outstanding() > 0 {
            if let Err(error) = self.cache.wait_one() {
                failure.get_or_insert(error);
                for key in &keys {
                    self.cache.cancel(*key);
                }
                if error == Error::Deadline {
                    return Err("bounded source deadline".into());
                }
            }
        }
        if let Some(error) = failure {
            return Err(format!("cache load: {error:?}"));
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before lease publication".into());
        }
        let mut leases = Vec::with_capacity(keys.len());
        for key in &keys {
            let lease = self
                .cache
                .lease(*key)
                .map_err(|e| format!("lease: {e:?}"))?;
            leases.push(
                self.checked(*key, lease)
                    .map_err(|e| format!("verification: {e:?}"))?,
            );
        }
        let slots = f
            .ids
            .iter()
            .map(|original| {
                keys.iter()
                    .position(|k| k.index == *original as u16)
                    .unwrap() as i32
            })
            .collect();
        let batch = Batch {
            leases,
            slots,
            original: f.ids.clone(),
        };
        batch.check(f)?;
        Ok(batch)
    }
    pub fn stats(&self) -> Stats {
        self.cache.stats()
    }
    pub fn verification_passes(&self) -> usize {
        self.source.passes.load(Ordering::Acquire)
    }
    pub fn hashes(&self) -> Vec<String> {
        self.source
            .records
            .values()
            .map(|d| d.hash.iter().map(|b| format!("{b:02x}")).collect())
            .collect()
    }
}

#[cfg(test)]
pub(super) struct TestGate {
    entered: AtomicUsize,
    open: std::sync::Mutex<bool>,
    wake: std::sync::Condvar,
}
#[cfg(test)]
impl TestGate {
    fn new() -> Self {
        Self {
            entered: AtomicUsize::new(0),
            open: std::sync::Mutex::new(false),
            wake: std::sync::Condvar::new(),
        }
    }
    fn wait(&self) -> bool {
        self.entered.fetch_add(1, Ordering::Release);
        let (lock, _) = self
            .wake
            .wait_timeout_while(self.open.lock().unwrap(), Duration::from_secs(2), |open| {
                !*open
            })
            .unwrap();
        *lock
    }
    fn release(&self) {
        *self.open.lock().unwrap() = true;
        self.wake.notify_all();
    }
    fn entered(&self, n: usize) {
        let start = Instant::now();
        while self.entered.load(Ordering::Acquire) < n {
            assert!(start.elapsed() < Duration::from_secs(2));
            std::thread::yield_now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn first() -> Fixture {
        fixtures().remove(0)
    }
    #[test]
    fn deterministic_source_hashes_and_finite_values() {
        let c = ExpertCache::new(CACHE_BYTES).unwrap();
        assert_eq!(
            c.hashes(),
            [
                "5cef6bcd848cfc32cb2fce34ca692b55bad639500d778bd158949b2603efb7a4",
                "49ae8ac6349e47986d39831115b1c30311bbc911e2438bfa204b1b13e865c54a",
                "13cc7ff19117c96441dae8aeca6ca52508f97737c4d5140be2b58b1ca209cfab",
                "4c10021f4a5ff8b9646c56e91bd1eacdc45e59c7d837aa0053d30b6aa050f047"
            ]
        );
    }
    #[test]
    fn misses_hits_and_original_remapping() {
        let mut c = ExpertCache::new(CACHE_BYTES).unwrap();
        let f = first();
        let flag = AtomicBool::new(false);
        let a = c.acquire(&f, &flag).unwrap();
        assert_eq!(a.slots, [0, 1]);
        assert_eq!(a.original, [3, 1]);
        assert_eq!(c.active.load(Ordering::Acquire), 2);
        drop(a);
        let b = c.acquire(&f, &flag).unwrap();
        b.check(&f).unwrap();
        drop(b);
        assert_eq!(
            (c.stats().hits, c.stats().misses, c.verification_passes()),
            (2, 2, 2)
        );
        assert_eq!(c.active.load(Ordering::Acquire), 0);
        assert_eq!(c.peak_pending_bytes, CACHE_BYTES);
    }
    #[test]
    fn leased_entries_cannot_be_evicted_or_overwritten() {
        let mut c = ExpertCache::new(CACHE_BYTES).unwrap();
        let f = first();
        let a = c.acquire(&f, &AtomicBool::new(false)).unwrap();
        assert_eq!(
            c.cache.request(id(0), Kind::Demand),
            Err(Error::LeasedBudget)
        );
        for lease in &a.leases {
            verify(&lease.descriptor, &lease.descriptor, lease.bytes()).unwrap();
        }
        drop(a);
        assert!(c.cache.exact(id(0), None).is_ok());
    }
    #[test]
    fn eviction_reload_reverifies_source() {
        let mut c = ExpertCache::new(CACHE_BYTES).unwrap();
        let flag = AtomicBool::new(false);
        for f in [first(), fixtures().remove(2), first()] {
            drop(c.acquire(&f, &flag).unwrap());
        }
        assert_eq!(c.verification_passes(), 6);
        assert_eq!(c.stats().evictions, 4);
        assert!(c.cache.payload_bytes() <= CACHE_BYTES);
    }
    #[test]
    fn two_concurrent_loads_stay_reserved_until_drain() {
        let gate = Arc::new(TestGate::new());
        let mut s = Source::new();
        s.gate = Some(gate.clone());
        let mut c = ExpertCache::with_source(Arc::new(s), CACHE_BYTES).unwrap();
        for key in [id(0), id(1)] {
            c.cache.request(key, Kind::Demand).unwrap();
        }
        gate.entered(2);
        assert_eq!(c.cache.outstanding(), 2);
        assert_eq!(c.cache.payload_bytes(), CACHE_BYTES);
        assert_eq!(c.cache.request(id(2), Kind::Demand), Err(Error::Busy));
        gate.release();
        c.cache.drain().unwrap();
        assert_eq!(c.verification_passes(), 2);
        assert_eq!(c.cache.outstanding(), 0);
    }
    #[test]
    fn queued_and_active_cancellation_retains_budget_then_restarts() {
        let gate = Arc::new(TestGate::new());
        let mut source = Source::new();
        source.gate = Some(gate.clone());
        let source = Arc::new(source);
        // One worker only for this test, so ID1 is deterministically queued.
        let cache = Cache::with_source(
            source.clone(),
            CACHE_BYTES,
            2,
            1,
            Mode::Cache,
            Box::new(Lru),
        )
        .unwrap();
        let mut c = ExpertCache {
            cache,
            source,
            active: Arc::new(AtomicUsize::new(0)),
            peak_pending_bytes: 0,
        };
        c.cache.request(id(0), Kind::Demand).unwrap();
        gate.entered(1);
        c.cache.request(id(1), Kind::Demand).unwrap();
        for _ in 0..2 {
            c.cache.cancel(id(0));
            c.cache.cancel(id(1));
        }
        assert_eq!(c.cache.payload_bytes(), CACHE_BYTES);
        assert!(c.cache.lease(id(0)).is_err());
        gate.release();
        c.cache.drain().unwrap();
        assert_eq!(c.cache.payload_bytes(), 0);
        assert_eq!(c.verification_passes(), 0);
        assert_eq!(c.stats().cancelled_loads, 2);
        drop(c.acquire(&first(), &AtomicBool::new(false)).unwrap());
        assert_eq!(c.verification_passes(), 2);
    }
    #[test]
    fn verified_late_completion_is_discarded_not_relabelled() {
        let mut c = ExpertCache::new(CACHE_BYTES).unwrap();
        c.cache.request(id(0), Kind::Demand).unwrap();
        let start = Instant::now();
        while c.verification_passes() != 1 {
            assert!(start.elapsed() < Duration::from_secs(2));
            std::thread::yield_now();
        }
        c.cache.cancel(id(0));
        c.cache.drain().unwrap();
        assert!(c.cache.lease(id(0)).is_err());
        assert_eq!(c.cache.payload_bytes(), 0);
        drop(c.cache.exact(id(0), None).unwrap());
        assert_eq!(c.verification_passes(), 2);
    }
    #[test]
    fn corrupt_bytes_identity_offsets_size_revision_shape_hash_rejected() {
        for fault in 0..8 {
            let mut s = Source::new();
            s.fault = Some(fault);
            let mut c = ExpertCache::with_source(Arc::new(s), CACHE_BYTES).unwrap();
            assert!(
                c.acquire(&first(), &AtomicBool::new(false)).is_err(),
                "fault {fault}"
            );
            assert_eq!(c.verification_passes(), 0);
            assert_eq!(c.active.load(Ordering::Acquire), 0);
            assert_eq!(c.cache.outstanding(), 0);
            assert_eq!(c.cache.payload_bytes(), 0);
        }
    }
    #[test]
    fn source_verification_independently_rejects_nan_and_short_payload() {
        let s = Source::new();
        let mut d = s.records[&id(0)].clone();
        let mut bytes = [0; EXPERT_BYTES];
        fill(0, &mut bytes);
        assert!(verify(&d, &d, &bytes[..EXPERT_BYTES - 1]).is_err());
        bytes[..4].copy_from_slice(&f32::NAN.to_le_bytes());
        d.hash = Sha256::digest(bytes).into();
        assert_eq!(verify(&d, &d, &bytes), Err(Error::Integrity));
    }
    #[test]
    fn insufficient_live_set_fails_before_any_load() {
        let mut c = ExpertCache::new(CACHE_BYTES - 1).unwrap();
        assert!(c.acquire(&first(), &AtomicBool::new(false)).is_err());
        assert_eq!(c.stats().misses, 0);
        assert_eq!(c.cache.payload_bytes(), 0);
    }
    #[test]
    fn cancellation_before_acquisition_never_loads() {
        let mut c = ExpertCache::new(CACHE_BYTES).unwrap();
        assert!(c.acquire(&first(), &AtomicBool::new(true)).is_err());
        assert_eq!(c.verification_passes(), 0);
        assert_eq!(c.cache.outstanding(), 0);
    }
    #[test]
    fn forged_remap_and_wrong_lease_identity_rejected() {
        let mut c = ExpertCache::new(CACHE_BYTES).unwrap();
        let f = first();
        let mut b = c.acquire(&f, &AtomicBool::new(false)).unwrap();
        b.slots.swap(0, 1);
        assert!(b.check(&f).is_err());
        b.slots[0] = -1;
        assert!(b.check(&f).is_err());
        drop(b);
        let lease = c.cache.exact(id(0), None).unwrap();
        assert!(c.checked(id(1), lease).is_err());
    }
    #[test]
    fn shutdown_joins_sources_and_lease_remains_immutable_until_release() {
        let source = Arc::new(Source::new());
        let weak = Arc::downgrade(&source);
        let mut c = ExpertCache::with_source(source, CACHE_BYTES).unwrap();
        let active = c.active.clone();
        let b = c.acquire(&first(), &AtomicBool::new(false)).unwrap();
        drop(c);
        assert!(weak.upgrade().is_none());
        for l in &b.leases {
            verify(&l.descriptor, &l.descriptor, l.bytes()).unwrap();
        }
        assert_eq!(active.load(Ordering::Acquire), 2);
        drop(b);
        assert_eq!(active.load(Ordering::Acquire), 0);
    }
}
