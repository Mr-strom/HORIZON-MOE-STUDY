//! Fixed, bounded IN-MEMORY A/B. No file source, model, network, or arbitrary input.
use horizon_cache_prototype::{timing::Timing, verified_synthetic::*, *};
use serde_json::{json, Value};
use std::{sync::Arc, time::Instant};

#[cfg(windows)]
fn cpu() -> Option<(u64, u64)> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetProcessTimes(
            h: *mut c_void,
            c: *mut [u32; 2],
            e: *mut [u32; 2],
            k: *mut [u32; 2],
            u: *mut [u32; 2],
        ) -> i32;
        fn QueryProcessCycleTime(h: *mut c_void, cycles: *mut u64) -> i32;
    }
    unsafe {
        let mut c = [0; 2];
        let mut e = [0; 2];
        let mut k = [0; 2];
        let mut u = [0; 2];
        let mut cycles = 0;
        let h = GetCurrentProcess();
        if GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u) == 0
            || QueryProcessCycleTime(h, &mut cycles) == 0
        {
            return None;
        }
        let ticks = |t: [u32; 2]| ((t[1] as u64) << 32) | t[0] as u64;
        Some((ticks(k) + ticks(u), cycles))
    }
}
#[cfg(not(windows))]
fn cpu() -> Option<(u64, u64)> {
    None
}
fn summary(samples: &[u64]) -> Value {
    if samples.is_empty() {
        return Value::Null;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let percentile = |p: usize| {
        if sorted.len() >= 20 {
            Some(sorted[(sorted.len() * p).div_ceil(100) - 1])
        } else {
            None
        }
    };
    json!({"count":samples.len(),"sum_ns":samples.iter().sum::<u64>(),"mean_ns":samples.iter().sum::<u64>() as f64/samples.len() as f64,"max_ns":sorted.last(),"p50_ns":percentile(50),"p95_ns":percentile(95)})
}
fn keys(workload: &str) -> Vec<u16> {
    match workload {
        "hits" => vec![0; 512],
        "alternating" => (0..80).map(|i| i % 2).collect(),
        "phase" => std::iter::repeat_n(0, 20)
            .chain((0..20).flat_map(|_| [1, 2, 3]))
            .collect(),
        "cyclic" => (0..10).flat_map(|_| 0..8).collect(),
        "batch" => (0..20)
            .flat_map(|n| [(n % 4) * 2, (n % 4) * 2 + 1])
            .collect(),
        _ => unreachable!(),
    }
}
fn run(workload: &str, policy: &str, rescan: bool, traced: bool, repeat: i32) -> Value {
    let trace = traced.then(|| Arc::new(Timing::default()));
    let budget = if workload == "alternating" {
        4096
    } else {
        12288
    };
    let mode = if policy == "none" {
        Mode::NoCache
    } else {
        Mode::Cache
    };
    let victim: Box<dyn CachePolicy> = if policy == "usage" {
        Box::new(UsageInformed)
    } else {
        Box::new(Lru)
    };
    let mut cache = VerifiedSyntheticCache::new(
        (0..8).map(|n| (id(n), 4096)),
        0,
        budget,
        2,
        2,
        mode,
        victim,
        trace.clone(),
    )
    .unwrap();
    let keys = keys(workload);
    let mut hit = Vec::with_capacity(512);
    let mut miss = Vec::with_capacity(512);
    let mut exact_hit = Vec::with_capacity(512);
    let mut exact_miss = Vec::with_capacity(512);
    let mut batch = Vec::with_capacity(20);
    let before = cpu();
    let start = Instant::now();
    if workload == "batch" {
        for pair in keys.chunks_exact(2) {
            let t = Instant::now();
            for &key in pair {
                cache.request(id(key)).unwrap();
            }
            cache.drain().unwrap();
            for &key in pair {
                let lease = cache.lease(id(key)).unwrap();
                assert_eq!(lease.descriptor().id, id(key));
                assert_eq!(lease.bytes().len(), 4096);
                if rescan {
                    cache.caller_rescan(&lease).unwrap();
                }
                drop(lease);
            }
            batch.push(t.elapsed().as_nanos() as u64);
        }
    } else {
        for &key in &keys {
            let old_hits = cache.stats().hits;
            let t = Instant::now();
            let inner = Instant::now();
            let lease = cache.exact(id(key)).unwrap();
            let exact = inner.elapsed().as_nanos() as u64;
            assert_eq!(lease.descriptor().id, id(key));
            assert_eq!(lease.bytes().len(), 4096);
            if rescan {
                cache.caller_rescan(&lease).unwrap();
            }
            drop(lease);
            let caller = t.elapsed().as_nanos() as u64;
            if cache.stats().hits > old_hits {
                hit.push(caller);
                exact_hit.push(exact);
            } else {
                miss.push(caller);
                exact_miss.push(exact);
            }
            assert!(cache.payload_bytes() <= budget);
        }
    }
    let elapsed = start.elapsed().as_nanos();
    let after = cpu();
    let cpu_delta = before
        .zip(after)
        .map(|(a, b)| (b.0.saturating_sub(a.0), b.1.saturating_sub(a.1)));
    cache.drain().unwrap();
    let stats = cache.stats();
    let counts = cache.verification_counts();
    assert_eq!(stats.load_failures, 0);
    assert_eq!(cache.outstanding(), 0);
    assert!(stats.peak_payload_bytes <= budget && stats.peak_outstanding <= 2);
    assert_eq!(counts.source_passes, stats.misses);
    assert_eq!(counts.source_bytes, stats.bytes_transferred);
    assert_eq!(
        counts.caller_passes,
        if rescan { keys.len() as u64 } else { 0 }
    );
    drop(cache); // Join before diagnostic snapshot; teardown excluded from caller wall.
    let stages=trace.map(|t|t.snapshot().into_iter().filter(|s|s.count>0).map(|s|json!({"stage":format!("{:?}",s.stage),"count":s.count,"total_ns":s.total_ns,"mean_ns":s.total_ns as f64/s.count as f64,"max_ns":s.max_ns,"p50_bucket_ns":s.p50,"p95_bucket_ns":s.p95})).collect::<Vec<_>>()).unwrap_or_default();
    json!({"workload":workload,"policy":policy,"rescan":rescan,"traced":traced,"repeat":repeat,"requests":keys.len(),"elapsed_ns":elapsed,"caller_hit":summary(&hit),"caller_miss":summary(&miss),"exact_hit":summary(&exact_hit),"exact_miss":summary(&exact_miss),"batch":summary(&batch),"hits":stats.hits,"misses":stats.misses,"evictions":stats.evictions,"bytes_requested":stats.bytes_requested,"bytes_transferred":stats.bytes_transferred,"source_passes":counts.source_passes,"source_pattern_bytes":counts.source_bytes,"source_hash_bytes":counts.source_bytes,"caller_passes":counts.caller_passes,"caller_pattern_bytes":counts.caller_bytes,"peak_payload":stats.peak_payload_bytes,"budget":budget,"peak_outstanding":stats.peak_outstanding,"outstanding_end":0,"correctness_failures":0,"process_cpu_100ns":cpu_delta.map(|x|x.0),"process_cycles":cpu_delta.map(|x|x.1),"stages":stages})
}
fn main() {
    let mut bytes = 0;
    for workload in ["hits", "alternating", "phase", "cyclic", "batch"] {
        for policy in ["none", "lru", "usage"] {
            // Fixed unreported warmups, fresh cache per row; no OS-cache or cold claim.
            run(workload, policy, true, false, -2);
            run(workload, policy, false, false, -2);
            for repeat in 0..5 {
                for rescan in if repeat % 2 == 0 {
                    [true, false]
                } else {
                    [false, true]
                } {
                    let row = run(workload, policy, rescan, false, repeat).to_string();
                    assert!(row.len() <= 16384);
                    bytes += row.len() + 1;
                    assert!(bytes <= 2 * 1024 * 1024);
                    println!("{row}");
                }
            }
            // Separate diagnostics, never used to compute primary speedup.
            for rescan in [true, false] {
                let row = run(workload, policy, rescan, true, -1).to_string();
                assert!(row.len() <= 16384);
                bytes += row.len() + 1;
                assert!(bytes <= 2 * 1024 * 1024);
                println!("{row}");
            }
        }
    }
}
