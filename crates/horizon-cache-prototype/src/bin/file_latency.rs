//! Fixed V1.6.4 preparation/one-run tool. Default and --plan never probe data paths.
#[cfg(not(windows))]
fn main() {
    println!("Windows-only experiment. No file access.");
}
#[cfg(windows)]
fn main() {
    app::main();
}

#[cfg(windows)]
mod app {
    use horizon_cache_prototype::{
        file_latency_plan as plan,
        read_budget::{ReadBudget, FILE_BYTES},
        timing::{Span, Stage, Timing},
        tiny_file::{self, FileSource, Gate},
        *,
    };
    use serde_json::{json, Value};
    use std::{
        fs::OpenOptions,
        io::Write,
        os::windows::fs::{MetadataExt, OpenOptionsExt},
        path::PathBuf,
        sync::Arc,
        time::Instant,
    };
    type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
    fn checked<T>(r: std::result::Result<T, Error>) -> Result<T> {
        r.map_err(|e| std::io::Error::other(format!("{e:?}")).into())
    }
    fn report_dir() -> PathBuf {
        tiny_file::directory()
            .parent()
            .unwrap()
            .join("v1_6_4-file-latency")
    }
    fn preparation_plan() -> Value {
        json!({"status":"PLAN ONLY; new explicit approval required","file":tiny_file::data_path(),"expected_sha256":tiny_file::EXPECTED_SHA,"data_writes":0,"no_replacement_file":true,"read_limit":plan::READ_LIMIT,"expected_reads_without_retries":plan::EXPECTED_READS,"pre_post_hash_reads":plan::HASH_READS,"traced_untraced_row_reads":plan::ROW_READS,"correctness_reads":plan::CHECK_READS,"retry_margin":plan::READ_LIMIT-plan::EXPECTED_READS,"report_write_limit":plan::REPORT_LIMIT,"report_directory":report_dir(),"payload_limit":plan::PAYLOAD_LIMIT,"max_outstanding":2,"workers":2,"policy":"existing generic LRU only; caller rescan retained","workloads":plan::WORKLOADS,"full_trace_default":false,"physical_ssd_attribution":null,"cleanup":"drain/join workers; close read handles; retain old data and new reports; no deletion or retry"})
    }
    pub fn main() {
        // Bounded fixed panic output: no payload dumps/backtraces in approved run logs.
        std::panic::set_hook(Box::new(|_| {
            eprintln!("Owned fixed experiment failed; no automatic retry.")
        }));
        let mode = std::env::args().nth(1);
        match mode.as_deref() {
            Some("--memory") => memory(),
            Some("--run-approved-v1-6-4-once") => {
                let result = std::panic::catch_unwind(run);
                match result {
                    Ok(Ok(())) => (),
                    Ok(Err(e)) => {
                        eprintln!(
                            "Failed; retain attempt and do not retry: {}",
                            e.to_string().chars().take(512).collect::<String>()
                        );
                        std::process::exit(1);
                    }
                    Err(_) => std::process::exit(1),
                }
            }
            _ => println!("{}", preparation_plan()),
        }
    }
    struct MemorySource {
        inner: SyntheticStore,
    }
    impl ExpertSource for MemorySource {
        fn sizes(&self) -> &std::collections::BTreeMap<ExpertId, usize> {
            self.inner.sizes()
        }
        fn load(
            &self,
            id: ExpertId,
            out: &mut [u8],
            cancel: &std::sync::atomic::AtomicBool,
        ) -> LoadResult {
            self.load_traced(id, out, cancel, None)
        }
        fn load_traced(
            &self,
            key: ExpertId,
            out: &mut [u8],
            cancel: &std::sync::atomic::AtomicBool,
            trace: Option<&Timing>,
        ) -> LoadResult {
            let mut r = self.inner.load_traced(key, out, cancel, trace);
            if r.completed == out.len() && !cancel.load(std::sync::atomic::Ordering::Acquire) {
                let _s = Span::new(trace, Stage::Verification);
                if out
                    .iter()
                    .enumerate()
                    .any(|(i, b)| *b != SyntheticStore::byte(key, i))
                {
                    r.error = Some(Error::Integrity);
                }
            }
            r
        }
    }
    fn validate(lease: &Lease, key: ExpertId, trace: Option<&Timing>) {
        let _s = Span::new(trace, Stage::DriverVerification);
        assert_eq!(lease.id(), key);
        assert_eq!(lease.bytes().len(), plan::EXPERT_BYTES as usize);
        assert!(lease
            .bytes()
            .iter()
            .enumerate()
            .all(|(i, b)| *b == SyntheticStore::byte(key, i)));
    }
    fn latency(xs: &[u64]) -> Value {
        if xs.is_empty() {
            return Value::Null;
        }
        let mut sorted = xs.to_vec();
        sorted.sort_unstable();
        let p = |n: usize| {
            if xs.len() >= 20 {
                Some(sorted[(xs.len() * n).div_ceil(100) - 1])
            } else {
                None
            }
        };
        json!({"count":xs.len(),"total_ns":xs.iter().sum::<u64>(),"mean_ns":xs.iter().sum::<u64>() as f64/xs.len() as f64,"max_ns":sorted.last(),"p50_ns":p(50),"p95_ns":p(95)})
    }
    fn stages(t: Option<&Timing>) -> Value {
        json!(t.map(|t|t.snapshot().into_iter().filter(|s|s.count>0).map(|s|json!({"stage":format!("{:?}",s.stage),"count":s.count,"total_ns":s.total_ns,"mean_ns":s.total_ns as f64/s.count as f64,"max_ns":s.max_ns,"p50_bucket_ns":s.p50,"p95_bucket_ns":s.p95})).collect::<Vec<_>>()).unwrap_or_default())
    }
    fn cache(source: Arc<dyn ExpertSource>, workers: usize, trace: Option<Arc<Timing>>) -> Cache {
        Cache::with_source_timing(
            source,
            plan::PAYLOAD_LIMIT,
            2,
            workers,
            Mode::Cache,
            Box::new(Lru),
            trace,
        )
        .unwrap()
    }
    fn row(source: Arc<dyn ExpertSource>, name: &str, on: bool) -> Value {
        let outer = Instant::now();
        let t = on.then(|| Arc::new(Timing::default()));
        let mut c = cache(source, 2, t.clone());
        let keys = plan::trace(name);
        let mut hit = Vec::with_capacity(32);
        let mut miss = Vec::with_capacity(32);
        let mut caller_hit = Vec::with_capacity(32);
        let mut caller_miss = Vec::with_capacity(32);
        let mut batches = Vec::with_capacity(4);
        let mut pipeline = 0u128;
        let start = Instant::now();
        if name == "batch" {
            for pair in keys.chunks_exact(2) {
                let caller = Instant::now();
                let exact = Instant::now();
                for &k in pair {
                    c.request(id(k), Kind::Demand).unwrap();
                }
                c.drain().unwrap();
                pipeline += exact.elapsed().as_nanos();
                for &k in pair {
                    let lease = c.lease(id(k)).unwrap();
                    validate(&lease, id(k), t.as_deref());
                    drop(lease);
                }
                batches.push(caller.elapsed().as_nanos() as u64);
            }
        } else {
            for &k in &keys {
                let old = c.stats().hits;
                let caller = Instant::now();
                let exact = Instant::now();
                let lease = c.exact(id(k), None).unwrap();
                let exact_ns = exact.elapsed().as_nanos() as u64;
                pipeline += exact_ns as u128;
                validate(&lease, id(k), t.as_deref());
                drop(lease);
                let caller_ns = caller.elapsed().as_nanos() as u64;
                if c.stats().hits > old {
                    hit.push(exact_ns);
                    caller_hit.push(caller_ns);
                } else {
                    miss.push(exact_ns);
                    caller_miss.push(caller_ns);
                }
                assert!(c.payload_bytes() <= plan::PAYLOAD_LIMIT);
            }
        }
        let caller_ns = start.elapsed().as_nanos();
        assert_eq!(c.outstanding(), 0);
        let stats = c.stats();
        assert_eq!(stats.misses, plan::misses(name));
        assert_eq!(stats.hits, keys.len() as u64 - stats.misses);
        assert_eq!(stats.load_failures, 0);
        assert!(stats.peak_outstanding <= 2 && stats.peak_payload_bytes <= plan::PAYLOAD_LIMIT);
        drop(c);
        json!({"case":name,"traced":on,"requests":keys.len(),"caller_verification_passes":keys.len(),"caller_verification_bytes":keys.len() as u64*plan::EXPERT_BYTES,"caller_wall_ns":caller_ns,"pipeline_ns":pipeline,"row_including_setup_teardown_ns":outer.elapsed().as_nanos(),"exact_hit":latency(&hit),"exact_miss":latency(&miss),"caller_hit":latency(&caller_hit),"caller_miss":latency(&caller_miss),"batch_caller":latency(&batches),"stats":tiny_file::stats_value(&stats),"outstanding_end":0,"stages":stages(t.as_deref())})
    }
    fn memory() {
        let mut bytes = 0;
        for name in plan::WORKLOADS {
            // One excluded warmup pair; same source geometry/caller checks as prepared file rows.
            for on in [false, true] {
                row(
                    Arc::new(MemorySource {
                        inner: SyntheticStore::new((0..16).map(|n| (id(n), 65536))).unwrap(),
                    }),
                    name,
                    on,
                );
            }
            for repeat in 0..5 {
                for on in if repeat % 2 == 0 {
                    [false, true]
                } else {
                    [true, false]
                } {
                    let mut r = row(
                        Arc::new(MemorySource {
                            inner: SyntheticStore::new((0..16).map(|n| (id(n), 65536))).unwrap(),
                        }),
                        name,
                        on,
                    );
                    r["repeat"] = json!(repeat);
                    r["source"]=json!("deterministic memory generation + mandatory pattern verification; not file IO");
                    let s = r.to_string();
                    assert!(s.len() <= plan::ROW_LIMIT);
                    bytes += s.len() + 1;
                    assert!(bytes <= 1024 * 1024);
                    println!("{s}");
                }
            }
        }
    }
    fn io_delta(a: &Value, b: &Value) -> Value {
        let mut v = json!({});
        for k in [
            "submitted_read_lengths",
            "completed_file_bytes",
            "read_calls",
            "read_api_ns",
            "pattern_checks",
            "pattern_verified_bytes",
            "integrity_failures",
        ] {
            v[k] = json!(b[k]
                .as_u64()
                .unwrap()
                .checked_sub(a[k].as_u64().unwrap())
                .unwrap());
        }
        v
    }
    fn nonredirected(path: &std::path::Path) -> Result<()> {
        for p in path.ancestors() {
            if std::fs::symlink_metadata(p)?.file_attributes() & 0x400 != 0 {
                return Err(std::io::Error::other("Reparse path refused").into());
            }
        }
        Ok(())
    }
    struct Attempt {
        dir: PathBuf,
        budget: Arc<ReadBudget>,
        completed: bool,
        phase: &'static str,
    }
    impl Drop for Attempt {
        fn drop(&mut self) {
            // Best effort on normal unwind/error. A watchdog/process kill cannot run Drop.
            let receipt=json!({"completed":self.completed,"last_phase":self.phase,"submitted":self.budget.submitted(),"completed_bytes":self.budget.completed(),"read_calls":self.budget.calls(),"read_cap":plan::READ_LIMIT,"automatic_retry":false}).to_string();
            if receipt.len() <= 1024 {
                if let Ok(mut f) = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(self.dir.join("read-budget-receipt.json"))
                {
                    let _ = f.write_all(receipt.as_bytes());
                }
            }
        }
    }
    fn run() -> Result<()> {
        // This is the ONLY code path that probes/opens the retained data file.
        let overall = Instant::now();
        let dir = report_dir();
        nonredirected(dir.parent().unwrap())?;
        std::fs::create_dir(&dir)?; // Existing attempt blocks all automatic retry.
        let mut sentinel = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join("approval-used.txt"))?;
        sentinel.write_all(b"V1.6.4: one newly approved retained-file run; 8 MiB cumulative submitted reads; no retry.\n")?;
        drop(sentinel);
        let process_before = observe();
        let budget = Arc::new(ReadBudget::new(plan::READ_LIMIT));
        let mut attempt = Attempt {
            dir: dir.clone(),
            budget: budget.clone(),
            completed: false,
            phase: "open_read_only",
        };
        let source = FileSource::open_retained(budget.clone())?;
        let metadata_before = source.metadata_value()?;
        attempt.phase = "pre_hash";
        let pre_io = source.io_snapshot();
        let start = Instant::now();
        let pre_hash = checked(source.verify_hash())?;
        let pre_hash_wall = start.elapsed().as_nanos();
        let hash_before_io = io_delta(&pre_io, &source.io_snapshot());
        assert_eq!(budget.submitted(), FILE_BYTES);
        let mut rows = Vec::with_capacity(8);
        for (i, name) in plan::WORKLOADS.iter().enumerate() {
            attempt.phase = name;
            // One fixed pair/case; alternate trace-off/on order. No file warmup/repeats.
            for on in if i % 2 == 0 {
                [false, true]
            } else {
                [true, false]
            } {
                let before = source.io_snapshot();
                let process = observe();
                let mut r = row(source.clone(), name, on);
                r["file_api"] = io_delta(&before, &source.io_snapshot());
                r["process_before"] = process;
                r["process_after"] = observe();
                assert_eq!(
                    r["file_api"]["submitted_read_lengths"],
                    json!(plan::misses(name) * plan::EXPERT_BYTES)
                );
                assert_eq!(r["file_api"]["pattern_checks"], json!(plan::misses(name)));
                assert_eq!(
                    r["file_api"]["pattern_verified_bytes"],
                    json!(plan::misses(name) * plan::EXPERT_BYTES)
                );
                assert_eq!(r["file_api"]["integrity_failures"], json!(0));
                assert!(r.to_string().len() <= plan::ROW_LIMIT);
                rows.push(r);
            }
        }
        let before = source.io_snapshot();
        attempt.phase = "correctness";
        let checks = correctness(source.clone())?;
        let checks_io = io_delta(&before, &source.io_snapshot());
        assert_eq!(
            checks_io["submitted_read_lengths"],
            json!(plan::CHECK_READS)
        );
        let pre_io = source.io_snapshot();
        attempt.phase = "post_hash";
        let start = Instant::now();
        let post_hash = checked(source.verify_hash())?;
        let post_hash_wall = start.elapsed().as_nanos();
        let hash_after_io = io_delta(&pre_io, &source.io_snapshot());
        assert_eq!(pre_hash, post_hash);
        let metadata_after = source.metadata_value()?;
        assert_eq!(metadata_before, metadata_after);
        assert_eq!(budget.submitted(), plan::EXPECTED_READS);
        assert!(budget.submitted() <= plan::READ_LIMIT);
        assert_eq!(budget.completed(), budget.submitted());
        let global_io = source.io_snapshot();
        drop(source);
        // Read-only handle/metadata check after every worker/source reference has closed.
        let file = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(tiny_file::data_path())?;
        assert_eq!(file.metadata()?.len(), FILE_BYTES);
        drop(file);
        let process_after = observe();
        let report = json!({"status":"completed","plan":preparation_plan(),"metadata_before":metadata_before,"metadata_after":metadata_after,"sha256_before":pre_hash,"sha256_after":post_hash,"hash_before":{"wall_ns_including_api":pre_hash_wall,"file_api":hash_before_io},"hash_after":{"wall_ns_including_api":post_hash_wall,"file_api":hash_after_io},"rows":rows,"correctness":checks,"correctness_file_api":checks_io,"global_file_api":global_io,"process_before":process_before,"process_after":process_after,"elapsed_ns_before_serialization":overall.elapsed().as_nanos(),"handles_closed":true,"data_writes":0,"no_optimized_file_path":true,"system_physical_disk_activity":null,"horizon_attributable_physical_ssd_bytes":null,"physical_note":"Buffered cached API timings only. Prehash warms the complete 1 MiB; no device latency/NAND attribution or truly cold condition.","cancellation_note":"Synchronous kernel reads are not interrupted by the cancellation flag. Buffers/reservations are retained until completion/drain. Gates occur after completed chunks, not inside ReadFile."});
        let encoded = serde_json::to_vec_pretty(&report)?;
        // 112 KiB results + 1 KiB receipt + 1 KiB marker + 8 KiB bounded logs <128 KiB.
        assert!(encoded.len() <= 112 * 1024);
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join("results.json"))?;
        f.write_all(&encoded)?;
        drop(f);
        attempt.completed = true;
        attempt.phase = "completed";
        drop(attempt);
        println!("Completed one V1.6.4 run: submitted={} completed={}; no data writes; all handles closed. No repeat authorized.",budget.submitted(),budget.completed());
        Ok(())
    }
    fn correctness(source: Arc<FileSource>) -> Result<Value> {
        let mut checks = Vec::with_capacity(3);
        {
            let t = Arc::new(Timing::default());
            let mut c = cache(source.clone(), 2, Some(t.clone()));
            let a = checked(c.exact(id(0), None))?;
            let b = checked(c.exact(id(1), None))?;
            validate(&b, id(1), Some(&t));
            checked(c.request(id(2), Kind::Demand))?;
            assert_eq!(c.payload_bytes(), plan::PAYLOAD_LIMIT);
            assert_eq!(c.request(id(3), Kind::Demand), Err(Error::Busy));
            checked(c.drain())?;
            let d = checked(c.lease(id(2)))?;
            assert_eq!(c.request(id(3), Kind::Demand), Err(Error::LeasedBudget));
            drop(b);
            let e = checked(c.exact(id(3), None))?;
            for l in [&a, &d, &e] {
                validate(l, l.id(), Some(&t));
            }
            let stats = c.stats();
            drop((a, d, e));
            drop(c);
            checks.push(json!({"case":"leases_and_pending_budget","passed":true,"stats":tiny_file::stats_value(&stats),"stages":stages(Some(&t))}));
        }
        {
            let gate = Gate::new(id(8), 4096);
            let t = Arc::new(Timing::default());
            let mut c = cache(source.with_gate(gate.clone()), 1, Some(t.clone()));
            let queued = source.expert_completed(9);
            let active = source.expert_completed(8);
            checked(c.request(id(8), Kind::Demand))?;
            checked(gate.wait_entered())?;
            checked(c.request(id(9), Kind::Demand))?;
            assert_eq!(c.outstanding(), 2);
            let reserved = c.payload_bytes();
            c.cancel(id(8));
            c.cancel(id(9));
            c.cancel(id(9));
            assert_eq!(c.payload_bytes(), reserved);
            gate.release();
            checked(c.drain())?;
            assert!(c.lease(id(8)).is_err() && c.lease(id(9)).is_err());
            assert_eq!(source.expert_completed(9) - queued, 0);
            assert_eq!(source.expert_completed(8) - active, 4096);
            assert_eq!(c.payload_bytes(), 0);
            assert_eq!(c.outstanding(), 0);
            let stats = c.stats();
            drop(c);
            checks.push(json!({"case":"active_multichunk_and_queued_cancel","passed":true,"active_read_bytes":4096,"queued_read_bytes":0,"stats":tiny_file::stats_value(&stats),"stages":stages(Some(&t)),"controlled_gate_not_os_interrupt":true}));
        }
        {
            let gate = Gate::new(id(10), 65536);
            let t = Arc::new(Timing::default());
            let mut c = cache(source.with_gate(gate.clone()), 1, Some(t.clone()));
            checked(c.request(id(10), Kind::Demand))?;
            checked(gate.wait_entered())?;
            c.cancel(id(10));
            gate.release();
            checked(c.drain())?;
            assert!(c.lease(id(10)).is_err());
            assert_eq!(c.payload_bytes(), 0);
            let lease = checked(c.exact(id(10), None))?;
            validate(&lease, id(10), Some(&t));
            drop(lease);
            assert_eq!(c.outstanding(), 0);
            let stats = c.stats();
            drop(c);
            checks.push(json!({"case":"full_read_cancel_before_publish_and_restart","passed":true,"stats":tiny_file::stats_value(&stats),"stages":stages(Some(&t)),"controlled_gate_before_source_verification":true}));
        }
        Ok(json!(checks))
    }
    fn observe() -> Value {
        use std::ffi::c_void;
        #[repr(C)]
        struct IoCounters {
            read_ops: u64,
            write_ops: u64,
            other_ops: u64,
            read_bytes: u64,
            write_bytes: u64,
            other_bytes: u64,
        }
        #[repr(C)]
        struct ProcessMemory {
            cb: u32,
            faults: u32,
            peak_ws: usize,
            ws: usize,
            peak_paged: usize,
            paged: usize,
            peak_nonpaged: usize,
            nonpaged: usize,
            pagefile: usize,
            peak_pagefile: usize,
            private: usize,
        }
        #[repr(C)]
        struct Memory {
            length: u32,
            load: u32,
            total: u64,
            available: u64,
            total_pagefile: u64,
            available_pagefile: u64,
            total_virtual: u64,
            available_virtual: u64,
            extended: u64,
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> *mut c_void;
            fn GetProcessIoCounters(p: *mut c_void, c: *mut IoCounters) -> i32;
            fn GlobalMemoryStatusEx(m: *mut Memory) -> i32;
        }
        #[link(name = "psapi")]
        extern "system" {
            fn GetProcessMemoryInfo(p: *mut c_void, m: *mut ProcessMemory, cb: u32) -> i32;
        }
        let start = Instant::now();
        unsafe {
            let mut io: IoCounters = std::mem::zeroed();
            let mut p: ProcessMemory = std::mem::zeroed();
            let mut m: Memory = std::mem::zeroed();
            p.cb = std::mem::size_of::<ProcessMemory>() as u32;
            m.length = std::mem::size_of::<Memory>() as u32;
            let process = GetCurrentProcess();
            let counters = if GetProcessIoCounters(process, &mut io) != 0 {
                json!({"read_operations":io.read_ops,"write_operations":io.write_ops,"read_bytes":io.read_bytes,"write_bytes":io.write_bytes,"other_operations":io.other_ops,"other_bytes":io.other_bytes})
            } else {
                Value::Null
            };
            let memory = if GetProcessMemoryInfo(process, &mut p, p.cb) != 0 {
                json!({"private_commit_bytes":p.private,"working_set_bytes":p.ws,"peak_working_set_bytes":p.peak_ws,"page_faults_soft_and_hard":p.faults})
            } else {
                Value::Null
            };
            let available = if GlobalMemoryStatusEx(&mut m) != 0 {
                Some(m.available)
            } else {
                None
            };
            json!({"io":counters,"memory":memory,"system_available_bytes":available,"observation_cost_ns":start.elapsed().as_nanos(),"note":"Owned research process only; private commit is not working set, faults are not physical IO; system disk attribution unavailable."})
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn prepared_rows_validate_memory_without_opening_expert_files() {
            for name in plan::WORKLOADS {
                for on in [false, true] {
                    let r = row(
                        Arc::new(MemorySource {
                            inner: SyntheticStore::new((0..16).map(|n| (id(n), 65536))).unwrap(),
                        }),
                        name,
                        on,
                    );
                    assert_eq!(r["outstanding_end"], json!(0));
                    assert!(r.to_string().len() <= plan::ROW_LIMIT);
                    if on {
                        assert!(!r["stages"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|s| s["stage"] == "FileApi"));
                    }
                }
            }
        }
        #[test]
        fn unavailable_percentiles_and_plan_are_explicit() {
            assert!(latency(&[10, 20])["p95_ns"].is_null());
            assert!(latency(&[]).is_null());
            assert_eq!(preparation_plan()["data_writes"], json!(0));
            assert_eq!(preparation_plan()["read_limit"], json!(plan::READ_LIMIT));
        }
        #[test]
        fn owned_process_observation_preserves_units_and_unavailable_values() {
            let v = observe();
            assert!(v["observation_cost_ns"].as_u64().unwrap() > 0);
            if !v["memory"].is_null() {
                assert!(v["memory"]["working_set_bytes"].as_u64().unwrap() > 0);
                assert!(v["memory"]["private_commit_bytes"].as_u64().unwrap() > 0);
                assert!(
                    v["memory"]["peak_working_set_bytes"].as_u64().unwrap()
                        >= v["memory"]["working_set_bytes"].as_u64().unwrap()
                );
            }
            if !v["io"].is_null() {
                assert!(v["io"]["read_bytes"].is_u64());
            }
            assert!(
                v["system_available_bytes"].is_null()
                    || v["system_available_bytes"].as_u64().unwrap() > 0
            );
        }
    }
}
