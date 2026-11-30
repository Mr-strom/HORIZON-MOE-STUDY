use super::adapter::*;
use super::*;
use crate::{Error, Kind};
use std::sync::atomic::{AtomicBool, Ordering};
fn valid() -> Arc<Manifest> {
    let b = fixture::build(None).unwrap().bytes;
    let h = digest(&b);
    Manifest::new(b.into(), h).unwrap()
}
fn reject(mutator: impl FnOnce(&mut fixture::FixtureBuffer)) {
    let mut f = fixture::build(None).unwrap();
    mutator(&mut f);
    assert!(parse::parse(&f.bytes).is_err());
}
fn p32(f: &mut fixture::FixtureBuffer, p: usize, v: u32) {
    f.bytes[p..p + 4].copy_from_slice(&v.to_le_bytes());
}
fn p64(f: &mut fixture::FixtureBuffer, p: usize, v: u64) {
    f.bytes[p..p + 8].copy_from_slice(&v.to_le_bytes());
}
#[test]
fn valid_header_and_ranges() {
    let m = valid();
    assert_eq!(m.parsed.entries.len(), 6);
    assert_eq!(m.parsed.alignment, 32);
    assert_eq!(m.parsed.metadata_count, 8);
    assert!(m.bytes.len() < 65536);
}
#[test]
fn bad_magic() {
    reject(|f| f.bytes[0] = 0);
}
#[test]
fn unsupported_version() {
    reject(|f| p32(f, 4, 2));
}
#[test]
fn truncated_metadata() {
    reject(|f| f.bytes.truncate(70));
}
#[test]
fn incorrect_counts() {
    for n in [0, 5, 7, 17, u64::MAX] {
        reject(|f| p64(f, 8, n));
    }
    reject(|f| p64(f, 16, u64::MAX));
}
#[test]
fn excessive_string() {
    reject(|f| p64(f, 24, u64::MAX));
}
#[test]
fn excessive_array() {
    reject(|f| p64(f, f.array_length_position, u64::MAX));
}
#[test]
fn integer_overflow() {
    reject(|f| p64(f, f.tensor_positions[0] + 4, u64::MAX - 255));
    reject(|f| p64(f, f.tensor_positions[0] + 12, u64::MAX));
    reject(|f| p64(f, f.tensor_positions[0] + 32, u64::MAX - 31));
}
#[test]
fn invalid_alignment() {
    for n in [0, 3, 24, 8192] {
        reject(|f| p32(f, f.alignment_position, n));
    }
}
#[test]
fn out_of_bounds_offset() {
    reject(|f| p64(f, f.tensor_positions[0] + 32, 1 << 20));
    reject(|f| {
        f.bytes.pop();
    });
}
#[test]
fn overlapping_ranges() {
    reject(|f| p64(f, f.tensor_positions[1] + 32, 0));
}
#[test]
fn incorrect_dimensions() {
    for n in [0, 255, 513, 768] {
        reject(|f| p64(f, f.tensor_positions[0] + 4, n));
    }
}
#[test]
fn unsupported_type() {
    reject(|f| p32(f, f.tensor_positions[0] + 28, 0));
}
#[test]
fn block_mismatch() {
    reject(|f| p32(f, f.block_position, 145));
}
#[test]
fn corrupt_payload_and_source_hash() {
    let mut b = fixture::build(None).unwrap().bytes;
    let h = digest(&b);
    b[2000] ^= 1;
    assert!(Manifest::new(b.into(), h).is_err());
    let m = valid();
    let mut b = vec![0; EXPERT_BYTES];
    b[0] = 1;
    assert!(m
        .verify_payload(ExpertId { layer: 0, index: 0 }, &b)
        .is_err());
}
#[test]
fn incorrect_expert() {
    assert!(valid().region(ExpertId { layer: 0, index: 4 }, 0).is_err());
}
#[test]
fn incorrect_layer_and_projection() {
    let m = valid();
    assert!(m.region(ExpertId { layer: 2, index: 0 }, 0).is_err());
    assert!(m.region(crate::id(0), 3).is_err());
}
#[test]
fn missing_projection_and_duplicate_name() {
    reject(|f| p64(f, 8, 5));
    reject(|f| {
        let p = f.tensor_positions[1];
        let start = p - "hzn.layer.0.up.weight".len();
        f.bytes[start] = b'x';
    });
    reject(|f| {
        let end = f.tensor_positions[0];
        let start = end - "hzn.layer.0.gate.weight".len();
        f.bytes[start..end].copy_from_slice(b"hzn.layer.0.down.weight");
    });
}
#[test]
fn duplicate_metadata_keys_rejected() {
    reject(|f| {
        let p = f
            .bytes
            .windows(13)
            .position(|s| s == b"horizon.input")
            .unwrap();
        f.bytes[p..p + 13].copy_from_slice(b"horizon.block");
    });
}
#[test]
fn every_metadata_and_directory_prefix_is_rejected() {
    let f = fixture::build(None).unwrap();
    let m = parse::parse(&f.bytes).unwrap();
    for end in 0..m.data_offset {
        assert!(parse::parse(&f.bytes[..end]).is_err(), "prefix {end}");
    }
}
#[test]
fn noncontiguous_expert_requires_three_regions() {
    let m = valid();
    let key = ExpertId { layer: 1, index: 3 };
    let r: Vec<_> = (0..3).map(|role| m.region(key, role).unwrap()).collect();
    assert!(r.windows(2).all(|w| w[0].start + w[0].len < w[1].start));
    for r in r {
        let t = &m.parsed.entries[r.tensor];
        assert_eq!(
            r.start,
            m.parsed.data_offset + t.relative + 3 * t.strides[2]
        );
        assert_eq!((r.start - t.absolute) % 144, 0);
        assert_eq!(r.len % 144, 0);
        assert_eq!(m.bytes(r).unwrap().len(), 2304);
    }
}
#[test]
fn unsupported_strided_or_wrong_expert_axis() {
    reject(|f| p32(f, f.tensor_positions[0], 4));
    reject(|f| {
        let p = f.tensor_positions[0];
        p64(f, p + 12, 4);
        p64(f, p + 20, 8);
    });
    reject(|f| {
        let p = f.bytes.windows(7).position(|s| s == b"stacked").unwrap();
        f.bytes[p..p + 7].copy_from_slice(b"striped");
    });
}
#[test]
fn unaligned_offset() {
    reject(|f| p64(f, f.tensor_positions[0] + 32, 144));
}
#[test]
fn bounds_before_allocations() {
    let b = vec![0; MAX_BUFFER + 1];
    assert!(parse::parse(&b).is_err());
    let m = valid();
    assert!(
        m.report()["owned_manifest_capacity_bytes_excluding_source"]
            .as_u64()
            .unwrap()
            < 16384
    );
}
#[test]
fn cache_hits_eviction_leases_and_teardown() {
    let m = valid();
    let weak = Arc::downgrade(&m);
    let mut c = Adapter::new(m, CACHE_BYTES).unwrap();
    let f = crate::q4k_parity::fixtures().remove(0);
    let flag = AtomicBool::new(false);
    let b = c.acquire(0, &f, &flag).unwrap();
    assert_eq!(c.active.load(Ordering::Acquire), 2);
    assert_eq!(
        c.cache.request(crate::id(0), Kind::Demand),
        Err(Error::LeasedBudget)
    );
    assert_eq!(c.cache.stats().peak_payload_bytes, CACHE_BYTES);
    drop(b);
    drop(c.acquire(0, &f, &flag).unwrap());
    assert_eq!(c.cache.stats().hits, 2);
    let b = c.acquire(1, &f, &flag).unwrap();
    assert!(c.cache.stats().evictions >= 2);
    assert_eq!(c.cache.stats().peak_outstanding, 2);
    assert!(c.metrics()["peak_pending"].as_u64().unwrap() <= CACHE_BYTES as u64);
    drop(c);
    assert!(weak.upgrade().is_some());
    drop(b);
    assert!(weak.upgrade().is_none());
}
#[test]
fn cancellation_before_computation_and_insufficient_budget() {
    let m = valid();
    let f = crate::q4k_parity::fixtures().remove(0);
    let mut c = Adapter::new(m.clone(), CACHE_BYTES).unwrap();
    assert!(c.acquire(0, &f, &AtomicBool::new(true)).is_err());
    assert_eq!(c.cache.outstanding(), 0);
    assert!(Adapter::new(m, EXPERT_BYTES)
        .unwrap()
        .acquire(0, &f, &AtomicBool::new(false))
        .is_err());
}
#[test]
fn cancelled_active_and_queued_late_results_are_rejected() {
    let gate = Arc::new(Gate::new());
    let mut c = test_adapter(valid(), Some(gate.clone()), false);
    let k = crate::id(3);
    c.cache.request(k, Kind::Demand).unwrap();
    gate.reached(1);
    c.cache.request(crate::id(1), Kind::Demand).unwrap();
    c.cache.cancel(k);
    c.cache.cancel(crate::id(1));
    c.cache.cancel(k);
    assert!(c.cache.payload_bytes() <= CACHE_BYTES);
    gate.release();
    c.cache.drain().unwrap();
    assert_eq!(c.cache.payload_bytes(), 0);
    assert!(c.cache.lease(k).is_err());
    assert_eq!(c.cache.stats().cancelled_loads, 2);
    c.cache.request(k, Kind::Demand).unwrap();
    c.cache.drain().unwrap();
    assert!(c.cache.lease(k).is_ok());

    // Receive a fully verified completion, then cancel before actor publication.
    // This proves stale-success rejection independently of source cancellation.
    let mut c = test_adapter(valid(), None, false);
    c.cache.request(k, Kind::Demand).unwrap();
    let done = c
        .cache
        .rx
        .recv_timeout(std::time::Duration::from_secs(1))
        .unwrap();
    assert!(done.error.is_none());
    assert!(done.data.is_some());
    c.cache.cancel(k);
    assert_eq!(c.cache.payload_bytes(), EXPERT_BYTES);
    c.cache.complete(done).unwrap();
    assert_eq!(c.cache.payload_bytes(), 0);
    assert!(c.cache.lease(k).is_err());
    c.cache.request(k, Kind::Demand).unwrap();
    c.cache.drain().unwrap();
    assert!(c.cache.lease(k).is_ok());
}
#[test]
fn corruption_never_published() {
    let mut c = test_adapter(valid(), None, true);
    c.cache.request(crate::id(1), Kind::Demand).unwrap();
    assert_eq!(c.cache.drain(), Err(Error::Integrity));
    assert!(c.cache.lease(crate::id(1)).is_err());
    assert_eq!(c.cache.payload_bytes(), 0);
}
#[test]
fn wrong_layer_cannot_substitute_identical_bytes() {
    let api = crate::ggml_parity::ffi::Api::load().unwrap();
    let native = crate::ggml_parity::ffi::quantized::Native::new(&api).unwrap();
    let ds = Dataset::new(&native).unwrap();
    let f = crate::q4k_parity::fixtures().remove(0);
    let source = fixture::build(Some(&ds)).unwrap().bytes;
    let hash = digest(&source);
    let m = Manifest::new(source.into(), hash).unwrap();
    let mut c = Adapter::new(m, CACHE_BYTES).unwrap();
    let mut b = c.acquire(0, &f, &AtomicBool::new(false)).unwrap();
    use crate::ggml_parity::ffi::quantized::BatchView;
    assert!(b.check(&ds, &f).is_ok());
    b.change_layer_for_test(1);
    assert!(b.check(&ds, &f).is_err());
    drop(b);
    drop(c);
    drop(native);
    api.close().unwrap();
}
#[test]
fn native_gguf_and_reused_q4_kernel_handoff() {
    let v = run().unwrap();
    assert_eq!(v["native_manifest"]["tensors_compared"], 6);
    assert_eq!(v["rows"].as_array().unwrap().len(), 12);
    for r in v["rows"].as_array().unwrap() {
        assert!(r["comparison"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["error"]["bit_exact"] == true));
    }
    assert_eq!(v["cache"]["active_leases_end"], 0);
    assert_eq!(v["cache"]["outstanding_end"], 0);
}
