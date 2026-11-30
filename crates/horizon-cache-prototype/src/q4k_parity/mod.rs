//! Native Q4_K selected-projection parity. Fixed memory data, no model or file source.
use serde_json::{json, Value};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Instant,
};
pub(crate) mod cache;
pub(crate) mod data;
use crate::ggml_parity::ffi::{quantized::Native, Api};
use cache::ExpertCache;
use data::*;

const ATOL: f64 = 1e-6;
const RTOL: f64 = 1e-5;
#[derive(Clone)]
pub(crate) struct Fixture {
    pub name: &'static str,
    pub ids: Vec<i32>,
    pub weights: Vec<f32>,
    pub x: Vec<f32>,
}
impl Fixture {
    pub fn validate(&self) -> Result<(), String> {
        if self.ids.is_empty()
            || self.ids.len() > 4
            || self.ids.len() % TOPK != 0
            || self.weights.len() != self.ids.len()
            || self.x.len() != INPUT * self.ids.len() / TOPK
            || self.ids.iter().any(|&i| i < 0 || i >= EXPERTS as i32)
            || self.x.iter().chain(&self.weights).any(|v| !v.is_finite())
            || self.weights.iter().any(|&w| w < 0.0)
            || self.ids.chunks_exact(TOPK).any(|row| row[0] == row[1])
        {
            return Err("invalid fixed route/activation/shape".into());
        }
        let mut unique = self.ids.clone();
        unique.sort();
        unique.dedup();
        if unique.len() != TOPK {
            return Err("fixed microbatch requires two distinct experts".into());
        }
        Ok(())
    }
}
pub(crate) fn fixtures() -> Vec<Fixture> {
    let a: Vec<f32> = (0..INPUT)
        .map(|i| ((i * 5 + 3) % 31) as f32 / 128.0 - 15.0 / 128.0)
        .collect();
    let b: Vec<f32> = (0..INPUT)
        .map(|i| (i * 11 % 37) as f32 / 256.0 - 18.0 / 256.0)
        .collect();
    vec![
        Fixture {
            name: "miss-reordered",
            ids: vec![3, 1],
            weights: vec![0.125, 0.625],
            x: a.clone(),
        },
        Fixture {
            name: "hit-reversed",
            ids: vec![1, 3],
            weights: vec![0.625, 0.125],
            x: a.clone(),
        },
        Fixture {
            name: "evict-new",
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
            name: "shared-across-tokens",
            ids: vec![3, 1, 1, 3],
            weights: vec![0.125, 0.625, 0.5, 0.25],
            x: a.into_iter().chain(b).collect(),
        },
        Fixture {
            name: "zero-activation",
            ids: vec![1, 3],
            weights: vec![0.25, 0.5],
            x: vec![0.0; INPUT],
        },
    ]
}
/// Measurement, not a quantization-loss acceptance threshold. Only comparison A gates parity.
pub(crate) fn errors(a: &[f32], b: &[f32]) -> Result<Value, String> {
    if a.is_empty() || a.len() != b.len() {
        return Err("empty/mismatched numerical result".into());
    }
    let (mut max_abs, mut max_rel, mut sum_abs, mut sum_sq, mut ref_sq) =
        (0.0f64, 0.0f64, 0.0, 0.0, 0.0);
    let mut exact = true;
    let mut within = true;
    for (&a, &b) in a.iter().zip(b) {
        if !a.is_finite() || !b.is_finite() {
            return Err("nonfinite numerical result".into());
        }
        let delta = (a as f64 - b as f64).abs();
        max_abs = max_abs.max(delta);
        max_rel = max_rel.max(delta / (a as f64).abs().max(1e-12));
        sum_abs += delta;
        sum_sq += delta * delta;
        ref_sq += (a as f64) * (a as f64);
        exact &= a.to_bits() == b.to_bits();
        within &= delta <= ATOL + RTOL * (a as f64).abs();
    }
    Ok(
        json!({"count":a.len(),"max_absolute_error":max_abs,"max_relative_error":max_rel,
        "mean_absolute_error":sum_abs/a.len() as f64,"rmse":(sum_sq/a.len() as f64).sqrt(),
        "relative_l2":if ref_sq>0.0{Some((sum_sq/ref_sq).sqrt())}else if sum_sq==0.0{Some(0.0)}else{None},
        "sum_squared_error":sum_sq,"reference_sum_squared":ref_sq,"bit_exact":exact,"within_parity_tolerance":within}),
    )
}
pub fn run() -> Result<Value, String> {
    let api = Api::load()?;
    let native = Native::new(&api)?;
    let dataset = Dataset::new(&native)?;
    let mut rows = Vec::with_capacity(12);
    let mut cache_runs = Vec::with_capacity(2);
    for threads in [1, 4] {
        let mut cache = ExpertCache::new(dataset.clone(), CACHE_BYTES)?;
        for f in fixtures() {
            let start = Instant::now();
            let before = cache.cache.stats();
            let cancel = AtomicBool::new(false);
            let original = native.compute(&dataset, &f, None, 0, threads, &cancel)?;
            let reference = native.compute(&dataset, &f, None, Q4_K, threads, &cancel)?;
            let acquisition = Instant::now();
            let batch = cache.acquire(&f, &cancel)?;
            let acquire_ns = acquisition.elapsed().as_nanos();
            let candidate = native.compute(&dataset, &f, Some(&batch), Q4_K, threads, &cancel)?;
            if cache.active.load(Ordering::Acquire) != TOPK {
                return Err("lease lifetime violation".into());
            }
            let a = reference.errors_against(&candidate)?;
            if a.as_array()
                .unwrap()
                .iter()
                .any(|v| v["error"]["within_parity_tolerance"] != true)
            {
                return Err(format!("quantized-to-quantized parity failed: {a}"));
            }
            let b = original.errors_against(&reference)?;
            let mapping = batch
                .leases
                .iter()
                .map(|l| l.record.id.index)
                .collect::<Vec<_>>();
            let slots = batch.slots.clone();
            drop(batch);
            if cache.active.load(Ordering::Acquire) != 0 || cache.cache.outstanding() != 0 {
                return Err("unreleased fixture resources".into());
            }
            let after = cache.cache.stats();
            rows.push(json!({"name":f.name,"threads":threads,"original_ids":f.ids,"gate_weights":f.weights,
                "activations":f.x,"slot_to_original":mapping,"remapped_ids":slots,"comparison_a_cache_parity":a,
                "comparison_b_quantized_execution_difference":b,"original_f32":original.json(),"reference_q4k":reference.json(),
                "candidate_q4k":candidate.json(),"cache_hits":after.hits-before.hits,"cache_misses":after.misses-before.misses,
                "evictions":after.evictions-before.evictions,"cache_acquisition_ns":acquire_ns,
                "fixture_end_to_end_ns":start.elapsed().as_nanos(),"leases_during_cpu":TOPK,"leases_after_release":0}));
        }
        cache_runs.push(json!({"threads":threads,"metrics":cache.metrics()}));
        drop(cache);
    }
    let mut runtime = api.identity();
    runtime["reference_scope"] =
        json!("Q4_K indexed projection probes; original F32 is a separate error baseline");
    let metadata = native.metadata.clone();
    let calls = api.calls();
    let quantization = dataset.metrics.clone();
    let source = dataset.evidence();
    drop(dataset);
    drop(native);
    api.close()?;
    Ok(
        json!({"status":"passed","runtime":runtime,"installed_q4k_api":metadata,"cpu_graph_calls":calls,
        "fixture":{"input":INPUT,"output":OUTPUT,"independent_projections":ROLES,"experts":EXPERTS,"top_k":TOPK,
            "blocks_per_row":INPUT/BLOCK_VALUES,"expert_quantized_bytes":EXPERT_BYTES,"cache_budget":CACHE_BYTES,
            "full_ffn":false,"description":"three distinct independent linear projections; not a gate/up/down FFN chain"},
        "parity_tolerance":{"absolute":ATOL,"relative":RTOL,"relative_denominator_floor":1e-12},
        "quantization":quantization,"source_payloads":source,"cache_runs":cache_runs,"rows":rows,
        "contexts_modules_and_handles_closed":true,"scope":"synthetic in-memory CPU Q4_K only; no model, file source or zero-copy"}),
    )
}
#[cfg(test)]
mod tests;
