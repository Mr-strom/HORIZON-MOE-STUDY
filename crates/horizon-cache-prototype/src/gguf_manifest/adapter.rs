//! Test-only gather source. The manifest owns immutable authenticated bytes; no file API.
use super::*;
use crate::ggml_parity::ffi::quantized::BatchView;
use crate::q4k_parity::Fixture;
use crate::{Cache, Error, ExpertSource, Kind, Lease, LoadResult, Lru, Mode};
use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};
pub(super) struct Source {
    pub manifest: Arc<Manifest>,
    sizes: BTreeMap<ExpertId, usize>,
    copied: AtomicUsize,
    #[cfg(test)]
    pub gate: Option<Arc<Gate>>,
    #[cfg(test)]
    pub corrupt: bool,
}
impl Source {
    fn new(manifest: Arc<Manifest>) -> Self {
        let sizes = (0..2)
            .flat_map(|layer| (0..4).map(move |index| (ExpertId { layer, index }, EXPERT_BYTES)))
            .collect();
        Self {
            manifest,
            sizes,
            copied: AtomicUsize::new(0),
            #[cfg(test)]
            gate: None,
            #[cfg(test)]
            corrupt: false,
        }
    }
}
impl ExpertSource for Source {
    fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
        &self.sizes
    }
    fn load(&self, key: ExpertId, out: &mut [u8], cancel: &AtomicBool) -> LoadResult {
        let fail = |error| LoadResult {
            completed: 0,
            error: Some(error),
        };
        if out.len() != EXPERT_BYTES || !self.sizes.contains_key(&key) {
            return fail(Error::Integrity);
        }
        #[cfg(test)]
        if let Some(gate) = &self.gate {
            if !gate.wait() {
                return fail(Error::Deadline);
            }
        }
        for role in 0..3 {
            if cancel.load(Ordering::Acquire) {
                return fail(Error::Cancelled);
            }
            let Ok(r) = self.manifest.region(key, role) else {
                return fail(Error::Integrity);
            };
            let Ok(bytes) = self.manifest.bytes(r) else {
                return fail(Error::Integrity);
            };
            out[role * PROJECTION_BYTES..(role + 1) * PROJECTION_BYTES].copy_from_slice(bytes);
            self.copied.fetch_add(bytes.len(), Ordering::Relaxed);
        }
        #[cfg(test)]
        if self.corrupt {
            out[0] ^= 1;
        }
        if self.manifest.verify_payload(key, out).is_err() {
            return fail(Error::Integrity);
        }
        LoadResult {
            completed: out.len(),
            error: None,
        }
    }
}
struct Verified {
    lease: Lease,
    active: Arc<AtomicUsize>,
}
impl Drop for Verified {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::AcqRel);
    }
}
pub(super) struct Batch {
    manifest: Arc<Manifest>,
    layer: u16,
    leases: Vec<Verified>,
    original: Vec<i32>,
    slots: Vec<i32>,
}
#[cfg(test)]
impl Batch {
    pub(super) fn change_layer_for_test(&mut self, layer: u16) {
        self.layer = layer;
    }
}
impl BatchView for Batch {
    fn check(&self, ds: &Dataset, f: &Fixture) -> Result<(), String> {
        f.validate()?;
        if self.layer >= 2
            || self.original != f.ids
            || self.slots.len() != f.ids.len()
            || self.leases.len() != 2
        {
            return Err("manifest route batch".into());
        }
        for l in &self.leases {
            let key = l.lease.id();
            if key.layer != self.layer {
                return Err("lease layer mismatch".into());
            }
            self.manifest.verify_payload(key, l.lease.bytes())?;
            // Reuse the sealed V1.8.1 arithmetic fixture, not a new math engine.
            if l.lease.bytes() != ds.payload(key.index as usize)? {
                return Err("parity fixture source mismatch".into());
            }
        }
        for (&slot, &original) in self.slots.iter().zip(&self.original) {
            let l = self
                .leases
                .get(usize::try_from(slot).map_err(|_| "negative slot")?)
                .ok_or("invalid slot")?;
            if l.lease.id()
                != (ExpertId {
                    layer: self.layer,
                    index: original as u16,
                })
            {
                return Err("original expert substitution".into());
            }
        }
        Ok(())
    }
    fn originals(&self) -> Vec<usize> {
        self.leases
            .iter()
            .map(|l| l.lease.id().index as usize)
            .collect()
    }
    fn slots(&self) -> &[i32] {
        &self.slots
    }
    fn projection(&self, slot: usize, role: usize) -> Result<&[u8], String> {
        if role >= 3 {
            return Err("projection identity".into());
        }
        self.leases
            .get(slot)
            .ok_or("slot identity")?
            .lease
            .bytes()
            .get(role * PROJECTION_BYTES..(role + 1) * PROJECTION_BYTES)
            .ok_or("projection bounds".into())
    }
}
pub(super) struct Adapter {
    pub cache: Cache,
    pub source: Arc<Source>,
    pub active: Arc<AtomicUsize>,
    peak_pending: usize,
}
impl Adapter {
    pub fn new(manifest: Arc<Manifest>, budget: usize) -> Result<Self, String> {
        Self::from_source(Arc::new(Source::new(manifest)), budget)
    }
    fn from_source(source: Arc<Source>, budget: usize) -> Result<Self, String> {
        Self::with_workers(source, budget, 2)
    }
    fn with_workers(source: Arc<Source>, budget: usize, workers: usize) -> Result<Self, String> {
        let cache = Cache::with_source(
            source.clone(),
            budget,
            2,
            workers,
            Mode::Cache,
            Box::new(Lru),
        )
        .map_err(|e| format!("cache {e:?}"))?;
        Ok(Self {
            cache,
            source,
            active: Arc::new(AtomicUsize::new(0)),
            peak_pending: 0,
        })
    }
    pub fn acquire(
        &mut self,
        layer: u16,
        f: &Fixture,
        cancel: &AtomicBool,
    ) -> Result<Batch, String> {
        f.validate()?;
        if layer >= 2 || cancel.load(Ordering::Acquire) {
            return Err("invalid layer/cancelled".into());
        }
        if self.cache.budget < CACHE_BYTES {
            return Err("insufficient live-set budget".into());
        }
        let mut keys = Vec::with_capacity(2);
        for &index in &f.ids {
            let key = ExpertId {
                layer,
                index: index as u16,
            };
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        for &key in &keys {
            if let Err(e) = self.cache.request(key, Kind::Demand) {
                for &k in &keys {
                    self.cache.cancel(k);
                }
                let _ = self.cache.drain();
                return Err(format!("request {e:?}"));
            }
            self.peak_pending = self
                .peak_pending
                .max(self.cache.pending.values().map(|p| p.bytes).sum());
        }
        let mut failure = None;
        while self.cache.outstanding() > 0 {
            if cancel.load(Ordering::Acquire) {
                for &key in &keys {
                    self.cache.cancel(key);
                }
            }
            if let Err(e) = self.cache.wait_one() {
                failure.get_or_insert(e);
                for &key in &keys {
                    self.cache.cancel(key);
                }
                if e == Error::Deadline {
                    return Err("source deadline; cache ownership retained until teardown".into());
                }
            }
        }
        if failure.is_some() || cancel.load(Ordering::Acquire) {
            return Err(format!("load failed/cancelled {failure:?}"));
        }
        let mut leases = Vec::with_capacity(2);
        for &key in &keys {
            let lease = self.cache.lease(key).map_err(|e| format!("lease {e:?}"))?;
            if lease.id() != key {
                return Err("lease identity".into());
            }
            self.source.manifest.verify_payload(key, lease.bytes())?;
            self.active.fetch_add(1, Ordering::AcqRel);
            leases.push(Verified {
                lease,
                active: self.active.clone(),
            });
        }
        let slots = f
            .ids
            .iter()
            .map(|&index| {
                keys.iter()
                    .position(|key| key.index == index as u16)
                    .unwrap() as i32
            })
            .collect();
        Ok(Batch {
            manifest: self.source.manifest.clone(),
            layer,
            leases,
            original: f.ids.clone(),
            slots,
        })
    }
    pub fn metrics(&self) -> Value {
        let s = self.cache.stats();
        json!({"hits":s.hits,"misses":s.misses,"evictions":s.evictions,"peak_payload":s.peak_payload_bytes,"peak_pending":self.peak_pending,"max_outstanding":s.peak_outstanding,"active_leases_end":self.active.load(Ordering::Acquire),"outstanding_end":self.cache.outstanding(),"source_gather_copy_bytes":self.source.copied.load(Ordering::Acquire)})
    }
}
#[cfg(test)]
pub(super) struct Gate {
    entered: AtomicUsize,
    open: std::sync::Mutex<bool>,
    wake: std::sync::Condvar,
}
#[cfg(test)]
impl Gate {
    pub fn new() -> Self {
        Self {
            entered: AtomicUsize::new(0),
            open: std::sync::Mutex::new(false),
            wake: std::sync::Condvar::new(),
        }
    }
    fn wait(&self) -> bool {
        self.entered.fetch_add(1, Ordering::Release);
        let g = self.open.lock().unwrap();
        let (g, _) = self
            .wake
            .wait_timeout_while(g, std::time::Duration::from_secs(1), |o| !*o)
            .unwrap();
        *g
    }
    pub fn reached(&self, n: usize) {
        let start = std::time::Instant::now();
        while self.entered.load(Ordering::Acquire) < n {
            assert!(start.elapsed() < std::time::Duration::from_secs(1));
            std::thread::yield_now();
        }
    }
    pub fn release(&self) {
        *self.open.lock().unwrap() = true;
        self.wake.notify_all();
    }
}
#[cfg(test)]
pub(super) fn test_adapter(m: Arc<Manifest>, gate: Option<Arc<Gate>>, corrupt: bool) -> Adapter {
    let mut s = Source::new(m);
    s.gate = gate;
    s.corrupt = corrupt;
    Adapter::with_workers(Arc::new(s), CACHE_BYTES, 1).unwrap()
}
