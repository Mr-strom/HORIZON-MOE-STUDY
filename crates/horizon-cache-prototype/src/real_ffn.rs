//! Approved-run adapter only. Pinned-transport quarantine, not authenticated import.
use crate::ffn_study::{hash, hex, Adapter, Bank, Projection};
use crate::ggml_parity::ffi::{mixed_ffn::Native, Api};
use crate::ExpertId;
use serde_json::{json, Value};
use std::sync::{atomic::AtomicBool, Arc};
pub const TOTAL: usize = 4079616;
pub const CEILING: usize = 48 * 1024 * 1024;
pub const LENGTHS: [usize; 3] = [1179648, 1179648, 1720320];
pub const STARTS: [u64; 3] = [268433952, 344463904, 159955488];
const OLD_GATE: &str = "de99b47618679ec59d53812d85609d7b84fcfe4ccb583c85b5493f3f87c754a8";
pub fn plan() -> Result<usize, String> {
    let n = TOTAL
        .checked_mul(3)
        .and_then(|n| {
            n.checked_add(
                8 * 1024 * 1024 + 8 * 1024 * 1024 + 4 * 1024 * 1024 + 8 * 1024 * 1024 + 131072,
            )
        })
        .ok_or("allocation arithmetic")?;
    if n > CEILING {
        return Err("named-buffer ceiling".into());
    }
    Ok(n)
}
fn bank(input: &[u8]) -> Result<Arc<Bank>, String> {
    plan()?;
    if input.len() != TOTAL {
        return Err("exact three-projection input required".into());
    }
    // Revalidate the sealed descriptor snapshot and its fixed ranges locally.
    let metadata = crate::olmoe_metadata::run()?;
    let spans = metadata["samples"][0]["regions"]
        .as_array()
        .ok_or("manifest regions")?;
    if spans.len() != 3 {
        return Err("projection count".into());
    }
    let mut at = 0usize;
    let mut projections = Vec::with_capacity(3);
    for role in 0..3 {
        let dims = if role == 2 {
            [1024, 2048, 1]
        } else {
            [2048, 1024, 1]
        };
        let kind = if role == 2 { 14 } else { 12 };
        let s = &spans[role];
        if s["layer"] != 0
            || s["expert"] != 3
            || s["type"] != kind
            || s["absolute_offset"] != STARTS[role]
            || s["bytes"] != LENGTHS[role]
        {
            return Err("pinned manifest/range mismatch".into());
        }
        let end = at
            .checked_add(LENGTHS[role])
            .ok_or("projection offset overflow")?;
        let bytes = input.get(at..end).ok_or("missing projection")?;
        crate::ffn_study::validate_blocks(kind, bytes)?;
        let digest = hash(bytes);
        if role == 0 && hex(&digest) != OLD_GATE {
            return Err("gate differs from previous approved local slice".into());
        }
        projections.push(Projection {
            role,
            kind,
            dims,
            bytes: Arc::from(bytes),
            digest,
        });
        at = end;
    }
    let bank = Arc::new(Bank {
        d: 2048,
        f: 1024,
        original: ExpertId { layer: 0, index: 3 },
        projections,
    });
    bank.plan()?;
    Ok(bank)
}
pub fn run(input: Vec<u8>) -> Result<Value, String> {
    if input.capacity() > 8 * 1024 * 1024 {
        return Err("stdin capacity budget".into());
    }
    let input_capacity = input.capacity();
    let bank = bank(&input)?;
    drop(input); // Release stdin Vec BEFORE any native arena.
    let api = Api::load()?;
    let native = Native::new(&api)?;
    let flag = AtomicBool::new(false);
    let reference = native.compute(&bank, None, 0, 1, 1, &flag)?;
    let mut cache = Adapter::new(bank.clone(), TOTAL)?;
    let bundle = cache.acquire(&flag)?;
    if bundle.count() != 128 {
        return Err("complete expert lease bundle missing".into());
    }
    let candidate = native.compute(&bank, Some(&bundle), 0, 1, 1, &flag)?;
    let mut comparisons = Vec::with_capacity(5);
    for (a, b) in reference.output.iter().zip(&candidate.output) {
        comparisons.push(crate::q4k_parity::errors(a, b)?);
    }
    if comparisons.len() != 5 || comparisons.iter().any(|v| v["bit_exact"] != true) {
        return Err("real expert FFN parity mismatch".into());
    }
    bundle.check(&bank)?;
    drop(bundle);
    let s = cache.cache.stats();
    let report = json!({"stdin_capacity_bytes":input_capacity,"provenance":"pinned HTTPS quarantine/local consistency; independent checkpoint authenticity NOT established","revision":"e26cdcd7368f20a8d5eb5926e07242ac69844819","original_layer":0,"original_expert":3,"projection_sha256":bank.projections.iter().map(|p|hex(&p.digest)).collect::<Vec<_>>(),"stages":["gate","up","silu_diagnostic","fused_product","down_final"],"reference_outputs":reference.output,"candidate_outputs":candidate.output,"comparison":comparisons,"reference":reference.metrics,"candidate":candidate.metrics,"native":api.identity(),"properties":native.properties,"cpu_graphs":api.calls(),"weight_payload_bytes":TOTAL,"named_buffer_ceiling":CEILING,"named_component_plan":plan()?,"peak_cache_payload":s.peak_payload_bytes,"peak_pending_reservations":cache.peak_pending,"max_outstanding":s.peak_outstanding,"lease_fragments_during_compute":128,"lease_bundle_released":true,"outstanding_end":cache.cache.outstanding()});
    drop(cache);
    drop(bank);
    drop(native);
    api.close()?;
    Ok(report)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_range_sum_and_named_plan() {
        assert_eq!(LENGTHS.iter().sum::<usize>(), TOTAL);
        assert_eq!(STARTS[0] + LENGTHS[0] as u64 - 1, 269613599);
        assert_eq!(STARTS[1] + LENGTHS[1] as u64 - 1, 345643551);
        assert_eq!(STARTS[2] + LENGTHS[2] as u64 - 1, 161675807);
        assert!(plan().unwrap() < CEILING);
    }
    #[test]
    fn missing_projection_input_rejected_before_native() {
        assert!(bank(&[]).is_err());
        assert!(bank(&[0; 144]).is_err());
    }
}
