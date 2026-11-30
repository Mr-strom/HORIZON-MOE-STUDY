//! Closed verified-lease adapter for the fixed native-quantized dataset.
use super::*;
use crate::{id, Cache, Error, ExpertId, ExpertSource, Kind, Lease, LoadResult, Lru, Mode};
use std::{collections::BTreeMap, sync::atomic::AtomicUsize};

struct Source {
    dataset: Arc<Dataset>,
    sizes: BTreeMap<ExpertId, usize>,
    verified: AtomicUsize,
    copied: AtomicUsize,
    #[cfg(test)]
    fault: Option<u8>,
    #[cfg(test)]
    gate: Option<Arc<Gate>>,
}
impl Source {
    fn new(dataset: Arc<Dataset>) -> Self {
        Self {
            dataset,
            sizes: (0..EXPERTS).map(|e| (id(e as u16), EXPERT_BYTES)).collect(),
            verified: AtomicUsize::new(0),
            copied: AtomicUsize::new(0),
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
        let failure = |error| LoadResult {
            completed: 0,
            error: Some(error),
        };
        if key.layer != 0 {
            return failure(Error::UnknownExpert);
        }
        let Ok(expected) = self.dataset.record(key.index as usize) else {
            return failure(Error::UnknownExpert);
        };
        if expected.validate().is_err() || out.len() != EXPERT_BYTES {
            return failure(Error::Integrity);
        }
        #[cfg(test)]
        if let Some(gate) = &self.gate {
            if !gate.wait() {
                return failure(Error::Deadline);
            }
        }
        if cancel.load(Ordering::Acquire) {
            return failure(Error::Cancelled);
        }
        out.copy_from_slice(self.dataset.payload(key.index as usize).unwrap());
        self.copied.fetch_add(out.len(), Ordering::Relaxed);
        #[allow(unused_mut)]
        let mut observed = expected.clone();
        #[cfg(test)]
        match self.fault {
            Some(0) => out[16] ^= 1, // Packed quant value.
            Some(1) => out[0] ^= 1,  // Superblock scale metadata.
            Some(2) => out[4] ^= 1,  // Packed subblock scales/mins.
            Some(3) => observed.id.index ^= 1,
            Some(4) => observed.block_values = 255,
            Some(5) => observed.block_bytes = 145,
            Some(6) => observed.projections[0].input = 513,
            Some(7) => observed.len -= 1,
            Some(8) => {
                observed.projections.pop();
            }
            Some(9) => observed.hash[0] ^= 1,
            Some(10) => observed.projections.swap(0, 1),
            Some(11) => observed.projections[1].offset += 144,
            Some(12) => observed.revision += 1,
            _ => (),
        }
        let error = verify(expected, &observed, out)
            .err()
            .map(|_| Error::Integrity);
        if error.is_none() {
            self.verified.fetch_add(1, Ordering::Release);
        }
        LoadResult {
            completed: out.len(),
            error,
        }
    }
}
pub(crate) struct Verified {
    lease: Lease,
    pub record: Record,
    active: Arc<AtomicUsize>,
}
impl Verified {
    pub fn bytes(&self) -> &[u8] {
        self.lease.bytes()
    }
}
impl Drop for Verified {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::AcqRel);
    }
}
pub(crate) struct Batch {
    pub leases: Vec<Verified>,
    pub original: Vec<i32>,
    pub slots: Vec<i32>,
}
impl crate::ggml_parity::ffi::quantized::BatchView for Batch {
    fn check(&self, ds: &Dataset, f: &Fixture) -> Result<(), String> {
        Batch::check(self, ds, f)
    }
    fn originals(&self) -> Vec<usize> {
        self.leases
            .iter()
            .map(|l| l.record.id.index as usize)
            .collect()
    }
    fn slots(&self) -> &[i32] {
        &self.slots
    }
    fn projection(&self, slot: usize, role: usize) -> Result<&[u8], String> {
        let l = self.leases.get(slot).ok_or("invalid slot")?;
        let p = l.record.projections.get(role).ok_or("invalid role")?;
        l.bytes()
            .get(p.offset..p.offset + p.len)
            .ok_or("invalid projection range".into())
    }
}
impl Batch {
    pub fn check(&self, ds: &Dataset, f: &Fixture) -> Result<(), String> {
        f.validate()?;
        if self.original != f.ids || self.slots.len() != f.ids.len() || self.leases.len() != TOPK {
            return Err("route batch mismatch".into());
        }
        for l in &self.leases {
            let expected = ds.record(l.record.id.index as usize)?;
            verify(expected, &l.record, l.bytes())?;
        }
        for (&slot, &original) in self.slots.iter().zip(&f.ids) {
            let lease = usize::try_from(slot)
                .ok()
                .and_then(|i| self.leases.get(i))
                .ok_or("invalid temporary slot")?;
            if lease.record.id != id(original as u16) {
                return Err("original expert was substituted".into());
            }
        }
        Ok(())
    }
}
pub(crate) struct ExpertCache {
    pub cache: Cache,
    source: Arc<Source>,
    pub active: Arc<AtomicUsize>,
    pub peak_pending: usize,
}
impl ExpertCache {
    pub fn new(dataset: Arc<Dataset>, budget: usize) -> Result<Self, String> {
        Self::from_source(Arc::new(Source::new(dataset)), budget, 2)
    }
    fn from_source(source: Arc<Source>, budget: usize, workers: usize) -> Result<Self, String> {
        let cache = Cache::with_source(
            source.clone(),
            budget,
            2,
            workers,
            Mode::Cache,
            Box::new(Lru),
        )
        .map_err(|e| format!("cache: {e:?}"))?;
        Ok(Self {
            cache,
            source,
            active: Arc::new(AtomicUsize::new(0)),
            peak_pending: 0,
        })
    }
    pub fn acquire(&mut self, f: &Fixture, cancel: &AtomicBool) -> Result<Batch, String> {
        f.validate()?;
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before acquisition".into());
        }
        let mut keys = Vec::with_capacity(TOPK);
        for original in &f.ids {
            let key = id(*original as u16);
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        if keys.len() * EXPERT_BYTES > self.cache.budget {
            return Err("insufficient live-set budget".into());
        }
        for key in &keys {
            if let Err(error) = self.cache.request(*key, Kind::Demand) {
                for key in &keys {
                    self.cache.cancel(*key);
                }
                let _ = self.cache.drain();
                return Err(format!("request: {error:?}"));
            }
            self.peak_pending = self
                .peak_pending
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
                    return Err("source deadline".into());
                }
            }
        }
        if let Some(error) = failure {
            return Err(format!("load rejected: {error:?}"));
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before leases".into());
        }
        let mut leases = Vec::with_capacity(TOPK);
        for key in &keys {
            let lease = self
                .cache
                .lease(*key)
                .map_err(|e| format!("lease: {e:?}"))?;
            let record = self.source.dataset.record(key.index as usize)?.clone();
            if lease.id() != *key {
                return Err("wrong expert lease".into());
            }
            verify(&record, &record, lease.bytes())?;
            self.active.fetch_add(1, Ordering::AcqRel);
            leases.push(Verified {
                lease,
                record,
                active: self.active.clone(),
            });
        }
        let slots = f
            .ids
            .iter()
            .map(|original| {
                keys.iter()
                    .position(|key| key.index == *original as u16)
                    .unwrap() as i32
            })
            .collect();
        let batch = Batch {
            leases,
            original: f.ids.clone(),
            slots,
        };
        batch.check(&self.source.dataset, f)?;
        Ok(batch)
    }
    pub fn metrics(&self) -> Value {
        let s = self.cache.stats();
        json!({"hits":s.hits,"misses":s.misses,"evictions":s.evictions,"peak_cache_payload":s.peak_payload_bytes,
            "peak_pending_reservations":self.peak_pending,"max_outstanding":s.peak_outstanding,"source_verified_loads":self.source.verified.load(Ordering::Acquire),
            "source_copy_bytes":self.source.copied.load(Ordering::Acquire),"active_leases":self.active.load(Ordering::Acquire),"outstanding_end":self.cache.outstanding()})
    }
}
#[cfg(test)]
struct Gate {
    entered: AtomicUsize,
    open: std::sync::Mutex<bool>,
    wake: std::sync::Condvar,
}
#[cfg(test)]
impl Gate {
    fn new() -> Self {
        Self {
            entered: AtomicUsize::new(0),
            open: std::sync::Mutex::new(false),
            wake: std::sync::Condvar::new(),
        }
    }
    fn wait(&self) -> bool {
        self.entered.fetch_add(1, Ordering::Release);
        let (open, _) = self
            .wake
            .wait_timeout_while(
                self.open.lock().unwrap(),
                std::time::Duration::from_secs(2),
                |b| !*b,
            )
            .unwrap();
        *open
    }
    fn reached(&self, n: usize) {
        let start = Instant::now();
        while self.entered.load(Ordering::Acquire) < n {
            assert!(start.elapsed() < std::time::Duration::from_secs(2));
            std::thread::yield_now();
        }
    }
    fn release(&self) {
        *self.open.lock().unwrap() = true;
        self.wake.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ggml_parity::ffi::Api;
    fn first() -> Fixture {
        fixtures().remove(0)
    }
    #[test]
    fn hashes_layout_metadata_and_corruption_rejected_before_cpu() {
        let api = Api::load().unwrap();
        let native = Native::new(&api).unwrap();
        let ds = Dataset::new(&native).unwrap();
        for fault in 0..13 {
            let mut source = Source::new(ds.clone());
            source.fault = Some(fault);
            let mut c = ExpertCache::from_source(Arc::new(source), CACHE_BYTES, 2).unwrap();
            assert!(
                c.acquire(&first(), &AtomicBool::new(false)).is_err(),
                "fault {fault}"
            );
            assert_eq!(c.cache.payload_bytes(), 0);
            assert_eq!(c.cache.outstanding(), 0);
            assert_eq!(c.active.load(Ordering::Acquire), 0);
            assert_eq!(c.source.verified.load(Ordering::Acquire), 0);
        }
        let d = ds.record(0).unwrap();
        assert!(verify(d, d, &ds.payload(0).unwrap()[..EXPERT_BYTES - 1]).is_err());
        assert_eq!(api.calls(), 0);
        drop(ds);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn leased_entries_survive_cpu_and_block_eviction() {
        let api = Api::load().unwrap();
        let native = Native::new(&api).unwrap();
        let ds = Dataset::new(&native).unwrap();
        let mut c = ExpertCache::new(ds.clone(), CACHE_BYTES).unwrap();
        let f = first();
        let flag = AtomicBool::new(false);
        let b = c.acquire(&f, &flag).unwrap();
        assert_eq!(
            c.cache.request(id(0), Kind::Demand),
            Err(Error::LeasedBudget)
        );
        let reference = native.compute(&ds, &f, None, Q4_K, 1, &flag).unwrap();
        let candidate = native.compute(&ds, &f, Some(&b), Q4_K, 1, &flag).unwrap();
        assert!(reference
            .errors_against(&candidate)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v["error"]["within_parity_tolerance"] == true));
        assert_eq!(c.active.load(Ordering::Acquire), 2);
        drop(b);
        assert_eq!(c.active.load(Ordering::Acquire), 0);
        drop(c);
        drop(ds);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn misses_hits_eviction_reload_and_gate_bits() {
        let api = Api::load().unwrap();
        let native = Native::new(&api).unwrap();
        let ds = Dataset::new(&native).unwrap();
        let mut c = ExpertCache::new(ds, CACHE_BYTES).unwrap();
        let flag = AtomicBool::new(false);
        for f in [first(), fixtures().remove(1), fixtures().remove(2), first()] {
            let b = c.acquire(&f, &flag).unwrap();
            b.check(&c.source.dataset, &f).unwrap();
            drop(b);
        }
        assert_eq!(c.cache.stats().hits, 2);
        assert_eq!(c.cache.stats().misses, 6);
        assert_eq!(c.cache.stats().evictions, 4);
        assert_eq!(c.source.verified.load(Ordering::Acquire), 6);
        assert_eq!(c.peak_pending, CACHE_BYTES);
        drop(c);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn concurrent_loads_bounded_and_exact_bytes_delivered() {
        let api = Api::load().unwrap();
        let native = Native::new(&api).unwrap();
        let ds = Dataset::new(&native).unwrap();
        let gate = Arc::new(Gate::new());
        let mut s = Source::new(ds.clone());
        s.gate = Some(gate.clone());
        let mut c = ExpertCache::from_source(Arc::new(s), CACHE_BYTES, 2).unwrap();
        c.cache.request(id(0), Kind::Demand).unwrap();
        c.cache.request(id(1), Kind::Demand).unwrap();
        gate.reached(2);
        assert_eq!(c.cache.outstanding(), 2);
        assert_eq!(c.cache.payload_bytes(), CACHE_BYTES);
        assert_eq!(c.cache.request(id(2), Kind::Demand), Err(Error::Busy));
        gate.release();
        c.cache.drain().unwrap();
        for i in [0, 1] {
            let lease = c.cache.lease(id(i)).unwrap();
            assert_eq!(lease.bytes(), ds.payload(i as usize).unwrap());
        }
        drop(c);
        drop(ds);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn active_and_queued_cancellation_retains_reservations_and_recovers() {
        let api = Api::load().unwrap();
        let native = Native::new(&api).unwrap();
        let ds = Dataset::new(&native).unwrap();
        let gate = Arc::new(Gate::new());
        let mut s = Source::new(ds);
        s.gate = Some(gate.clone());
        let mut c = ExpertCache::from_source(Arc::new(s), CACHE_BYTES, 1).unwrap();
        c.cache.request(id(0), Kind::Demand).unwrap();
        gate.reached(1);
        c.cache.request(id(1), Kind::Demand).unwrap();
        for _ in 0..2 {
            c.cache.cancel(id(0));
            c.cache.cancel(id(1));
        }
        assert_eq!(c.cache.payload_bytes(), CACHE_BYTES);
        gate.release();
        c.cache.drain().unwrap();
        assert_eq!(c.cache.payload_bytes(), 0);
        assert_eq!(c.source.copied.load(Ordering::Acquire), 0);
        drop(c.acquire(&first(), &AtomicBool::new(false)).unwrap());
        assert_eq!(c.source.verified.load(Ordering::Acquire), 2);
        drop(c);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn stale_verified_completion_cannot_be_leased_and_reload_is_fresh() {
        let api = Api::load().unwrap();
        let native = Native::new(&api).unwrap();
        let ds = Dataset::new(&native).unwrap();
        let mut c = ExpertCache::new(ds, CACHE_BYTES).unwrap();
        c.cache.request(id(0), Kind::Demand).unwrap();
        let start = Instant::now();
        while c.source.verified.load(Ordering::Acquire) != 1 {
            assert!(start.elapsed() < std::time::Duration::from_secs(2));
            std::thread::yield_now();
        }
        c.cache.cancel(id(0));
        c.cache.drain().unwrap();
        assert!(c.cache.lease(id(0)).is_err());
        drop(c.acquire(&first(), &AtomicBool::new(false)).unwrap());
        assert_eq!(c.source.verified.load(Ordering::Acquire), 3);
        drop(c);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn insufficient_budget_and_cancel_before_load_are_safe() {
        let api = Api::load().unwrap();
        let native = Native::new(&api).unwrap();
        let ds = Dataset::new(&native).unwrap();
        let mut c = ExpertCache::new(ds.clone(), CACHE_BYTES - 1).unwrap();
        assert!(c.acquire(&first(), &AtomicBool::new(false)).is_err());
        assert_eq!(c.cache.stats().misses, 0);
        drop(c);
        let mut c = ExpertCache::new(ds, CACHE_BYTES).unwrap();
        assert!(c.acquire(&first(), &AtomicBool::new(true)).is_err());
        assert_eq!(c.cache.outstanding(), 0);
        assert_eq!(c.cache.payload_bytes(), 0);
        drop(c);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn cancelled_after_gather_never_starts_native_cpu() {
        let api = Api::load().unwrap();
        let native = Native::new(&api).unwrap();
        let ds = Dataset::new(&native).unwrap();
        let mut c = ExpertCache::new(ds.clone(), CACHE_BYTES).unwrap();
        let f = first();
        let flag = AtomicBool::new(false);
        let b = c.acquire(&f, &flag).unwrap();
        api.cancel_at_boundary.set(true);
        assert!(native.compute(&ds, &f, Some(&b), Q4_K, 4, &flag).is_err());
        assert_eq!(api.calls(), 0);
        assert_eq!(c.active.load(Ordering::Acquire), 2);
        drop(b);
        drop(c);
        drop(ds);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn remapping_cannot_substitute_original_experts() {
        let api = Api::load().unwrap();
        let native = Native::new(&api).unwrap();
        let ds = Dataset::new(&native).unwrap();
        let mut c = ExpertCache::new(ds.clone(), CACHE_BYTES).unwrap();
        let f = first();
        let mut b = c.acquire(&f, &AtomicBool::new(false)).unwrap();
        b.slots.swap(0, 1);
        assert!(native
            .compute(&ds, &f, Some(&b), Q4_K, 1, &AtomicBool::new(false))
            .is_err());
        assert_eq!(api.calls(), 0);
        drop(b);
        drop(c);
        drop(ds);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn teardown_joins_sources_and_lease_retains_immutable_payload() {
        let api = Api::load().unwrap();
        let native = Native::new(&api).unwrap();
        let ds = Dataset::new(&native).unwrap();
        let source = Arc::new(Source::new(ds));
        let weak = Arc::downgrade(&source);
        let mut c = ExpertCache::from_source(source, CACHE_BYTES, 2).unwrap();
        let active = c.active.clone();
        let b = c.acquire(&first(), &AtomicBool::new(false)).unwrap();
        drop(c);
        assert!(weak.upgrade().is_none());
        for lease in &b.leases {
            verify(&lease.record, &lease.record, lease.bytes()).unwrap();
        }
        assert_eq!(active.load(Ordering::Acquire), 2);
        drop(b);
        assert_eq!(active.load(Ordering::Acquire), 0);
        drop(native);
        api.close().unwrap();
    }
}
