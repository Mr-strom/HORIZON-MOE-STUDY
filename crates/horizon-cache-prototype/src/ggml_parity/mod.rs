//! Fixed in-memory F32 CPU parity fixture. Never linked into Horizon inference.
use serde_json::{json, Value};
#[cfg(test)]
use std::time::Duration;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Instant,
};
pub(crate) mod ffi;
mod source;
use source::*;

const D: usize = 8;
const F: usize = 8;
const E: usize = 4;
const K: usize = 2;
const ATOL: f32 = 1e-6;
const RTOL: f32 = 1e-5;
#[derive(Clone)]
struct Fixture {
    name: &'static str,
    ids: Vec<i32>,     // [K,T], selected-slot axis fastest; exact original IDs.
    weights: Vec<f32>, // OLMoE-like unnormalized selected weights, NOT recomputed.
    x: Vec<f32>,       // [D,1,T]
}
impl Fixture {
    fn validate(&self) -> Result<(), String> {
        if self.ids.is_empty()
            || self.ids.len() > 4
            || self.ids.len() % K != 0
            || self.weights.len() != self.ids.len()
            || self.x.len() != D * self.ids.len() / K
            || self.ids.iter().any(|i| *i < 0 || *i >= E as i32)
            || self.x.iter().chain(&self.weights).any(|f| !f.is_finite())
            || self.weights.iter().any(|w| *w < 0.0)
        {
            return Err("invalid fixed fixture shape/ID/value".into());
        }
        // Upstream warns duplicate IDs within one token are not a portable contract.
        if self.ids.chunks_exact(K).any(|p| p[0] == p[1]) {
            return Err("duplicate experts within token unsupported".into());
        }
        let mut unique = self.ids.clone();
        unique.sort();
        unique.dedup();
        if unique.len() > K {
            return Err("microbatch unique set exceeds fixed live-set bound".into());
        }
        Ok(())
    }
}
fn fixtures() -> Vec<Fixture> {
    let a: Vec<f32> = (0..D).map(|i| (i as f32 - 3.0) / 8.0).collect();
    let b: Vec<f32> = (0..D).map(|i| ((i * 3 % 7) as f32 - 2.0) / 4.0).collect();
    vec![
        Fixture {
            name: "miss-reordered",
            ids: vec![3, 1],
            weights: vec![0.125, 0.625],
            x: a.clone(),
        },
        Fixture {
            name: "hit-reversed-slots",
            ids: vec![1, 3],
            weights: vec![0.625, 0.125],
            x: a.clone(),
        },
        Fixture {
            name: "evict-reload",
            ids: vec![2, 0],
            weights: vec![0.75, 0.0625],
            x: b.clone(),
        },
        Fixture {
            name: "reload-original",
            ids: vec![3, 1],
            weights: vec![0.125, 0.625],
            x: a.clone(),
        },
        Fixture {
            name: "repeated-across-tokens",
            ids: vec![3, 1, 1, 3],
            weights: vec![0.125, 0.625, 0.5, 0.25],
            x: a.into_iter().chain(b).collect(),
        },
        Fixture {
            name: "zero-activation",
            ids: vec![1, 3],
            weights: vec![0.25, 0.5],
            x: vec![0.0; D],
        },
    ]
}
fn compare(a: &[f32], b: &[f32]) -> Result<Value, String> {
    if a.len() != b.len() {
        return Err("output shape mismatch".into());
    }
    let mut abs = 0.0f32;
    let mut rel = 0.0f32;
    let mut exact = true;
    for (a, b) in a.iter().zip(b) {
        if !a.is_finite() || !b.is_finite() {
            return Err("non-finite output".into());
        }
        let delta = (a - b).abs();
        abs = abs.max(delta);
        // Relative error is bounded away from division by zero and reported with its denominator.
        rel = rel.max(delta / a.abs().max(1e-12));
        exact &= a.to_bits() == b.to_bits();
        if delta > ATOL + RTOL * a.abs() {
            return Err(format!(
                "F32 parity failed: expected={a} actual={b} delta={delta}"
            ));
        }
    }
    Ok(
        json!({"elements":a.len(),"max_absolute_error":abs,"max_relative_error":rel,"bit_exact":exact}),
    )
}
/// One fixed correctness study, no timing repetitions or parameter sweep.
pub fn run() -> Result<Value, String> {
    let api = ffi::Api::load()?;
    let mut rows = Vec::with_capacity(12);
    let mut peaks = json!({});
    let mut cache_runs = Vec::with_capacity(2);
    for threads in [1, 4] {
        let mut cache = ExpertCache::new(CACHE_BYTES).map_err(|e| format!("cache: {e:?}"))?;
        let cancel = AtomicBool::new(false);
        for f in fixtures() {
            let start = Instant::now();
            let before = cache.stats();
            let reference = api.compute(&f, None, threads, &cancel)?;
            let acquire_start = Instant::now();
            let batch = cache.acquire(&f, &cancel)?;
            let acquisition_ns = acquire_start.elapsed().as_nanos();
            let active_before = cache.active.load(Ordering::Acquire);
            let candidate = api.compute(&f, Some(&batch), threads, &cancel)?;
            if cache.active.load(Ordering::Acquire) != active_before || active_before != 2 {
                return Err("leases not held through synchronous graph completion".into());
            }
            let parity = reference.compare(&candidate)?;
            let mapping = batch
                .leases
                .iter()
                .map(|l| l.descriptor.id.index)
                .collect::<Vec<_>>();
            let slots = batch.slots.clone();
            drop(batch);
            if cache.active.load(Ordering::Acquire) != 0 || cache.cache.outstanding() != 0 {
                return Err("lease/load leak".into());
            }
            let stats = cache.stats();
            rows.push(json!({"name":f.name,"threads":threads,"ids":f.ids,"routing_weights":f.weights,
                "activations":f.x,"slot_to_original":mapping,"remapped_ids":slots,"parity":parity,
                "reference":reference.json(),"candidate":candidate.json(),
                "cache_acquisition_ns":acquisition_ns,"fixture_end_to_end_ns":start.elapsed().as_nanos(),
                "cache_hits":stats.hits-before.hits,"cache_misses":stats.misses-before.misses,
                "evictions":stats.evictions-before.evictions,"resident_and_pending_bytes":cache.cache.payload_bytes(),
                "active_leases_during_compute":active_before,"active_after_release":0,
                "scratch_scope":"ggml context used-memory delta around synchronous graph execution"}));
        }
        let stats = cache.stats();
        peaks = json!({"payload_budget":CACHE_BYTES,"peak_cache_payload":stats.peak_payload_bytes,
            "peak_pending_reservations":cache.peak_pending_bytes,"max_outstanding":stats.peak_outstanding,
            "verified_source_loads":cache.verification_passes(),"source_hashes":cache.hashes(),
            "cache_hits":stats.hits,"cache_misses":stats.misses,"evictions":stats.evictions});
        cache_runs.push(json!({"threads":threads,"summary":peaks.clone()}));
        if stats.peak_payload_bytes > CACHE_BYTES || stats.peak_outstanding > 2 {
            return Err("cache bound exceeded".into());
        }
        drop(cache); // Joins both source workers; no graph retains a raw pointer to a lease.
    }
    let identity = api.identity();
    let calls = api.calls();
    api.close()?;
    Ok(
        json!({"status":"passed","runtime":identity,"cpu_graph_calls":calls,"contexts_and_owned_dlls_closed":true,"fixture":{"D":D,"F":F,"experts":E,"K":K,"max_tokens":2,
        "expert_bytes":EXPERT_BYTES,"source":"deterministic in-memory F32 only","routing":"fixed exact IDs, no router model"},
        "tolerance":{"absolute":ATOL,"relative":RTOL,"rule":"abs(a-b)<=atol+rtol*abs(reference)","relative_error_denominator_floor":1e-12},
        "bounds":peaks,"cache_runs":cache_runs,"rows":rows,"scope":"F32 CPU numerical compatibility only, no model or SSD inference"}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_ids_and_duplicate_slots_rejected() {
        let mut f = fixtures().remove(0);
        for ids in [vec![-1, 1], vec![4, 1], vec![1, 1], vec![3]] {
            f.ids = ids;
            assert!(f.validate().is_err());
        }
    }
    #[test]
    fn invalid_shapes_nonfinite_and_unique_set_rejected() {
        let mut f = fixtures().remove(0);
        f.weights[0] = f32::NAN;
        assert!(f.validate().is_err());
        let mut f = fixtures().remove(0);
        f.x.pop();
        assert!(f.validate().is_err());
        let mut f = fixtures().remove(4);
        f.ids = vec![0, 1, 2, 3];
        assert!(f.validate().is_err());
    }
    #[test]
    fn tolerance_rejects_real_errors_and_nonfinite() {
        assert!(compare(&[1.0], &[1.1]).is_err());
        assert!(compare(&[0.0], &[f32::NAN]).is_err());
        assert!(compare(&[1.0], &[]).is_err());
        assert!(compare(&[1.0], &[1.0]).unwrap()["bit_exact"]
            .as_bool()
            .unwrap());
    }
    #[test]
    fn actual_pinned_ggml_cpu_parity() {
        let report = run().unwrap();
        assert_eq!(report["rows"].as_array().unwrap().len(), 12);
        assert_eq!(report["status"], "passed");
        let expected = [
            -0.00021779541385845547,
            0.002118711596308208,
            0.0011952556597670332,
            -0.0018060938849010877,
            -0.0002560748952377821,
            0.0014135370334045206,
            -0.0020077119432446726,
            -0.0003886324388369636,
        ];
        for (value, expected) in report["rows"][0]["reference"]["outputs"]["combined"]
            .as_array()
            .unwrap()
            .iter()
            .zip(expected)
        {
            assert!((value.as_f64().unwrap() - expected).abs() < 1e-7);
        }
        assert_eq!(report["cpu_graph_calls"], 24);
        assert_eq!(report["contexts_and_owned_dlls_closed"], true);
    }
    #[test]
    fn cancelled_before_cpu_call_is_not_executed() {
        let api = ffi::Api::load().unwrap();
        let mut cache = ExpertCache::new(CACHE_BYTES).unwrap();
        let f = fixtures().remove(0);
        let b = cache.acquire(&f, &AtomicBool::new(false)).unwrap();
        assert!(api
            .compute(&f, Some(&b), 1, &AtomicBool::new(true))
            .is_err());
        assert_eq!(api.calls(), 0);
        assert_eq!(cache.active.load(Ordering::Acquire), 2);
        drop(b);
        assert_eq!(cache.active.load(Ordering::Acquire), 0);
        drop(cache);
        api.close().unwrap();
    }
    #[test]
    fn cancellation_after_gather_before_execution_frees_context_without_releasing_leases_early() {
        let api = ffi::Api::load().unwrap();
        let mut c = ExpertCache::new(CACHE_BYTES).unwrap();
        let f = fixtures().remove(0);
        let flag = AtomicBool::new(false);
        let batch = c.acquire(&f, &flag).unwrap();
        api.cancel_at_boundary.set(true);
        assert!(api.compute(&f, Some(&batch), 4, &flag).is_err());
        assert_eq!(api.calls(), 0);
        assert_eq!(c.active.load(Ordering::Acquire), 2);
        drop(batch);
        drop(c);
        api.close().unwrap();
    }
}
