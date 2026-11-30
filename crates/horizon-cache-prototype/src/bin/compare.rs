//! Short fixed synthetic traces. Prints CSV; never opens expert files.
use horizon_cache_prototype::*;
use std::time::Instant;
#[cfg(windows)]
fn cpu() -> Option<(u64, u64)> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> *mut c_void;
        fn GetThreadTimes(
            h: *mut c_void,
            c: *mut [u32; 2],
            e: *mut [u32; 2],
            k: *mut [u32; 2],
            u: *mut [u32; 2],
        ) -> i32;
        fn QueryThreadCycleTime(h: *mut c_void, cycles: *mut u64) -> i32;
    }
    unsafe {
        let h = GetCurrentThread();
        let mut c = [0; 2];
        let mut e = [0; 2];
        let mut k = [0; 2];
        let mut u = [0; 2];
        let mut cycles = 0;
        if GetThreadTimes(h, &mut c, &mut e, &mut k, &mut u) == 0
            || QueryThreadCycleTime(h, &mut cycles) == 0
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
fn main() {
    let hot_scan: Vec<u16> = (0..12)
        .flat_map(|n| [0, 0, 0, 1 + n % 6, 1 + (n + 1) % 6, 1 + (n + 2) % 6])
        .collect();
    let phase: Vec<_> = std::iter::repeat_n(0, 20)
        .chain((0..20).flat_map(|_| [1, 2, 3]))
        .collect();
    let cycle: Vec<_> = (0..10).flat_map(|_| 0..8).collect();
    println!("trace,policy,repeat,tokens,hits,misses,hit_ratio,bytes_requested_per_token,bytes_transferred,bytes_transferred_per_token,evictions,peak_payload_bytes,peak_outstanding,simulated_stall_us,controller_active_wall_ns,controller_cpu_100ns,controller_cycles,elapsed_us");
    for (trace_name, trace) in [
        ("hot_scan", hot_scan),
        ("phase_shift", phase),
        ("cyclic", cycle),
    ] {
        for policy_name in ["no_cache", "lru", "usage"] {
            for repeat in 0..3 {
                let before = cpu();
                let start = Instant::now();
                let policy: Box<dyn CachePolicy> = if policy_name == "usage" {
                    Box::new(UsageInformed)
                } else {
                    Box::new(Lru)
                };
                let mode = if policy_name == "no_cache" {
                    Mode::NoCache
                } else {
                    Mode::Cache
                };
                let mut cache = Cache::new(
                    SyntheticStore::new((0..8).map(|n| (id(n), 4096))).unwrap(),
                    12288,
                    2,
                    2,
                    mode,
                    policy,
                )
                .unwrap();
                for n in &trace {
                    let lease = cache.exact(id(*n), None).unwrap();
                    assert_eq!(lease.id(), id(*n));
                    assert!(lease
                        .bytes()
                        .iter()
                        .enumerate()
                        .all(|(i, b)| *b == SyntheticStore::byte(id(*n), i)));
                    assert!(cache.payload_bytes() <= 12288);
                }
                let s = cache.stats();
                drop(cache);
                let elapsed = start.elapsed().as_micros();
                let after = cpu();
                let cpu = before.zip(after).map(|(a, b)| {
                    (
                        (b.0.saturating_sub(a.0)).to_string(),
                        (b.1.saturating_sub(a.1)).to_string(),
                    )
                });
                let (ticks, cycles) = cpu.unwrap_or(("unavailable".into(), "unavailable".into()));
                println!("{trace_name},{policy_name},{repeat},{},{},{},{:.6},{},{},{:.3},{},{},{},{},{},{},{},{}",trace.len(),s.hits,s.misses,s.hits as f64/trace.len() as f64,s.bytes_requested/trace.len() as u64,s.bytes_transferred,s.bytes_transferred as f64/trace.len() as f64,s.evictions,s.peak_payload_bytes,s.peak_outstanding,s.simulated_stall_us,s.controller_wall_ns,ticks,cycles,elapsed);
            }
        }
    }
}
