//! V1 staged CPU provider. Fixed synthetic bank only; no path/network/model API.
use crate::ffn_study::{hash, validate_blocks};
use crate::{Cache, Error, ExpertId, ExpertSource, Kind, Lease, LoadResult, Lru, Mode};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Instant,
};
pub(crate) const D: usize = 256;
pub(crate) const E: usize = 64;
pub(crate) const K: usize = 8;
pub(crate) const MAX_LAYERS: usize = 16;
pub(crate) const LENGTHS: [usize; 3] = [36864, 36864, 53760];
pub(crate) const EXPERT: usize = 127488;
pub(crate) const CACHE_BYTES: usize = K * EXPERT;
pub(crate) const ARENA: usize = 16 * 1024 * 1024;
pub(crate) const CEILING: usize = 40 * 1024 * 1024;
pub(crate) fn plan() -> Result<usize, String> {
    // Immutable full bank + maximum resident arena + selected cache + separate
    // router arena + bounded captures/metadata/JSON + transient/safety reserve.
    let n = E
        .checked_mul(EXPERT)
        .and_then(|n| n.checked_add(ARENA + CACHE_BYTES + 1048576 + 8388608 + 4194304))
        .ok_or("memory overflow")?;
    if n > CEILING {
        return Err("component allocation plan".into());
    }
    Ok(n)
}
pub(crate) fn key(layer: usize, expert: usize, role: usize) -> ExpertId {
    assert!(layer < MAX_LAYERS && expert < E && role < 3);
    ExpertId {
        layer: layer as u16,
        index: (expert * 3 + role) as u16,
    }
}
pub(crate) struct Projection {
    pub layer: usize,
    pub expert: usize,
    pub role: usize,
    pub model_identity: [u8; 32],
    pub kind: u32,
    pub dims: [u64; 3],
    pub bytes: Arc<[u8]>,
    pub digest: [u8; 32],
}
pub(crate) struct Bank {
    pub model_identity: [u8; 32],
    pub layer_count: usize,
    pub parts: Vec<Projection>,
    pub sizes: BTreeMap<ExpertId, usize>,
}
impl Bank {
    pub fn check(&self) -> Result<(), String> {
        plan()?;
        if self.layer_count == 0
            || self.layer_count > MAX_LAYERS
            || self.parts.len() != self.layer_count * E * 3
            || self.sizes.is_empty()
            || self.sizes.len() > 256
            || self.model_identity == [0; 32]
        {
            return Err("missing projection".into());
        }
        for (i, p) in self.parts.iter().enumerate() {
            let role = i % 3;
            let expert = (i / 3) % E;
            let layer = i / (E * 3);
            if p.layer != layer
                || p.expert != expert
                || p.role != role
                || p.model_identity != self.model_identity
                || p.kind != if role == 2 { 14 } else { 12 }
                || p.dims != [D as u64, D as u64, 1]
                || p.bytes.len() != LENGTHS[role]
                || self
                    .sizes
                    .get(&key(layer, expert, role))
                    .is_some_and(|&n| n != LENGTHS[role])
                || hash(&p.bytes) != p.digest
            {
                return Err("expert identity/descriptor/hash".into());
            }
            validate_blocks(p.kind, &p.bytes)?;
        }
        Ok(())
    }
}
impl ExpertSource for Bank {
    fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
        &self.sizes
    }
    fn load(&self, id: ExpertId, out: &mut [u8], cancel: &AtomicBool) -> LoadResult {
        let fail = |e| LoadResult {
            completed: 0,
            error: Some(e),
        };
        if cancel.load(Ordering::Acquire) {
            return fail(Error::Cancelled);
        }
        let layer = id.layer as usize;
        let expert = id.index as usize / 3;
        let role = id.index as usize % 3;
        let Some(p) = self.parts.get(layer * E * 3 + expert * 3 + role) else {
            return fail(Error::Integrity);
        };
        if layer >= self.layer_count
            || self.sizes.get(&id) != Some(&out.len())
            || key(layer, p.expert, p.role) != id
            || p.layer != layer
            || p.model_identity != self.model_identity
            || p.bytes.len() != out.len()
            || hash(&p.bytes) != p.digest
            || validate_blocks(p.kind, &p.bytes).is_err()
        {
            return fail(Error::Integrity);
        }
        out.copy_from_slice(&p.bytes);
        if hash(out) != p.digest {
            return fail(Error::Integrity);
        }
        LoadResult {
            completed: out.len(),
            error: None,
        }
    }
}
#[derive(Clone)]
pub(crate) struct Route {
    pub layer: usize,
    pub epoch: u64,
    pub ids: [i32; K],
    pub weights: [f32; K],
    pub x: [f32; D],
}
impl Route {
    pub fn check(&self) -> Result<(), String> {
        if self.layer >= MAX_LAYERS
            || self.epoch == 0
            || self.ids.iter().any(|&id| !(0..E as i32).contains(&id))
            || self.weights.iter().any(|x| !x.is_finite() || *x < 0.)
            || self.x.iter().any(|x| !x.is_finite())
        {
            return Err("invalid exact route".into());
        }
        let mut ids = self.ids;
        ids.sort();
        if ids.windows(2).any(|w| w[0] == w[1]) {
            return Err("native top-k cannot duplicate IDs within token".into());
        }
        Ok(())
    }
}
pub(crate) struct Binding {
    pub model_identity: [u8; 32],
    pub layer: usize,
    pub generation: u64,
    pub route: Route,
    pub slot_original: [i32; K],
    pub slots: [i32; K],
    pub leases: Vec<Lease>,
    bank: Arc<Bank>,
}
impl Binding {
    pub fn check(&self, bank: &Bank, route: &Route, generation: u64) -> Result<(), String> {
        route.check()?;
        if !std::ptr::eq(bank, self.bank.as_ref())
            || self.model_identity != bank.model_identity
            || self.layer != route.layer
            || generation != self.generation
            || route.epoch != self.route.epoch
            || route.ids != self.route.ids
            || route.weights.map(f32::to_bits) != self.route.weights.map(f32::to_bits)
            || route.x.map(f32::to_bits) != self.route.x.map(f32::to_bits)
            || self.leases.len() != K * 3
        {
            return Err("stale binding/source/route epoch".into());
        }
        for (i, &slot) in self.slots.iter().enumerate() {
            if !(0..K as i32).contains(&slot) || self.slot_original[slot as usize] != route.ids[i] {
                return Err("slot identity mismatch".into());
            }
        }
        for (slot, &original) in self.slot_original.iter().enumerate() {
            for role in 0..3 {
                let p = &bank.parts[self.layer * E * 3 + original as usize * 3 + role];
                let l = &self.leases[slot * 3 + role];
                if p.model_identity != self.model_identity
                    || p.layer != self.layer
                    || l.id() != key(self.layer, original as usize, role)
                    || l.bytes().len() != LENGTHS[role]
                    || hash(l.bytes()) != p.digest
                {
                    return Err("lease identity/hash".into());
                }
            }
        }
        Ok(())
    }
}
pub(crate) struct Provider {
    pub cache: Cache,
    pub bank: Arc<Bank>,
    pub generation: u64,
    pub wait_ns: u128,
    pub binding_ns: u128,
    pub peak_pending_bytes: usize,
    #[cfg(test)]
    pub cancel_on_queue: bool,
}
impl Provider {
    pub fn new(bank: Arc<Bank>, budget: usize) -> Result<Self, String> {
        Self::with_trace(bank, budget, None)
    }
    pub fn with_trace(
        bank: Arc<Bank>,
        budget: usize,
        trace: Option<Arc<crate::timing::Timing>>,
    ) -> Result<Self, String> {
        bank.check()?;
        if budget != CACHE_BYTES {
            return Err("all eight experts must fit".into());
        }
        let cache = Cache::with_source_timing(
            bank.clone(),
            budget,
            2,
            2,
            Mode::Cache,
            Box::new(Lru),
            trace,
        )
        .map_err(|e| format!("{e:?}"))?;
        Ok(Self {
            cache,
            bank,
            generation: 0,
            wait_ns: 0,
            binding_ns: 0,
            peak_pending_bytes: 0,
            #[cfg(test)]
            cancel_on_queue: false,
        })
    }
    fn abort(&mut self) {
        let keys = self.cache.pending.keys().copied().collect::<Vec<_>>();
        for k in keys {
            self.cache.cancel(k);
        }
        let _ = self.cache.drain();
    }
    pub fn bind(&mut self, route: &Route, cancel: &AtomicBool) -> Result<Binding, String> {
        let start = Instant::now();
        route.check()?;
        if cancel.load(Ordering::Acquire) {
            return Err("cancel before binding".into());
        }
        self.generation = self
            .generation
            .checked_add(1)
            .ok_or("generation overflow")?;
        // Gather in ascending original-ID order, never reorder the native route.
        let mut slot_original = route.ids;
        slot_original.sort();
        let slots = route
            .ids
            .map(|id| slot_original.iter().position(|&e| e == id).unwrap() as i32);
        let mut leases = Vec::with_capacity(K * 3);
        // Pin every already-resident selected projection BEFORE admitting any miss.
        // Otherwise an early miss can evict a selected hit not leased yet.
        let mut resident = BTreeMap::new();
        for &id in &slot_original {
            for role in 0..3 {
                let k = key(route.layer, id as usize, role);
                if self.cache.entries.contains_key(&k) {
                    resident.insert(k, self.cache.lease(k).map_err(|e| format!("{e:?}"))?);
                }
            }
        }
        for &id in &slot_original {
            for role in 0..3 {
                let k = key(route.layer, id as usize, role);
                if let Err(e) = self.cache.request(k, Kind::Demand) {
                    self.abort();
                    return Err(format!("materialize {e:?}"));
                }
                self.peak_pending_bytes = self
                    .peak_pending_bytes
                    .max(self.cache.pending.values().map(|p| p.bytes).sum());
                #[cfg(test)]
                if self.cancel_on_queue {
                    cancel.store(true, Ordering::Release);
                }
                // Up to two actual loads queued at once; drain before third request.
                if self.cache.outstanding() >= 2 || role == 2 {
                    if cancel.load(Ordering::Acquire) {
                        self.abort();
                        return Err("cancel materialization".into());
                    }
                    let wait = Instant::now();
                    let r = self.cache.drain();
                    self.wait_ns += wait.elapsed().as_nanos();
                    if let Err(e) = r {
                        self.abort();
                        return Err(format!("load {e:?}"));
                    }
                }
                // Request can be pending until the second submission. Pin completed
                // selected results after each drain, so eviction never steals them.
                for &selected in &slot_original {
                    for r in 0..3 {
                        let q = key(route.layer, selected as usize, r);
                        if self.cache.entries.contains_key(&q) && !resident.contains_key(&q) {
                            resident.insert(q, self.cache.lease(q).map_err(|e| format!("{e:?}"))?);
                        }
                    }
                }
            }
        }
        if cancel.load(Ordering::Acquire) {
            self.abort();
            return Err("cancel before publication".into());
        }
        for &id in &slot_original {
            for role in 0..3 {
                leases.push(
                    resident
                        .remove(&key(route.layer, id as usize, role))
                        .ok_or("incomplete live set")?,
                );
            }
        }
        let b = Binding {
            model_identity: self.bank.model_identity,
            layer: route.layer,
            generation: self.generation,
            route: route.clone(),
            slot_original,
            slots,
            leases,
            bank: self.bank.clone(),
        };
        b.check(&self.bank, route, self.generation)?;
        self.binding_ns += start.elapsed().as_nanos();
        Ok(b)
    }
}
pub fn run() -> Result<Value, String> {
    crate::ggml_parity::ffi::routing::run(false)
}
pub fn run_traced() -> Result<Value, String> {
    crate::ggml_parity::ffi::routing::run(true)
}
#[cfg(feature = "graph-boundary")]
pub fn run_graph_boundary() -> Result<Value, String> {
    crate::ggml_parity::ffi::routing::boundary::run()
}
#[cfg(feature = "workspace-reuse")]
pub fn run_workspace_reuse() -> Result<Value, String> {
    crate::ggml_parity::ffi::routing::boundary::run_workspace()
}
#[cfg(feature = "native-seam")]
pub fn run_native_seam() -> Result<Value, String> {
    crate::ggml_parity::ffi::routing::seam::run()
}
#[cfg(test)]
mod tests;
