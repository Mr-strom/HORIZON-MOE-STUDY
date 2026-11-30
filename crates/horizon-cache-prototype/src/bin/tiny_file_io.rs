#[cfg(not(windows))]
fn main() {
    eprintln!("Windows-only approved experiment; no file operations performed");
}
#[cfg(windows)]
fn main() {
    if std::env::args().nth(1).as_deref() != Some("--run-approved-once") {
        println!("PLAN ONLY: 1 MiB create-new file, shared 8 MiB submitted reads, 192 KiB payload, 2 outstanding; explicit approval required");
        return;
    }
    if let Err(error) = run() {
        eprintln!(
            "Experiment failed; no automatic retry: {}",
            error.to_string().chars().take(512).collect::<String>()
        );
        std::process::exit(1);
    }
}
#[cfg(windows)]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    use horizon_cache_prototype::{read_budget::*, tiny_file::*, *};
    use serde_json::{json, Value};
    use std::os::windows::fs::OpenOptionsExt;
    use std::{fs::OpenOptions, io::Write, sync::Arc, time::Instant};
    fn checked<T>(r: Result<T, Error>) -> Result<T, std::io::Error> {
        r.map_err(|e| std::io::Error::other(format!("{e:?}")))
    }
    fn stats_delta(a: &Value, b: &Value) -> Value {
        let mut out = json!({});
        for key in [
            "submitted_read_lengths",
            "completed_file_bytes",
            "read_calls",
            "read_api_ns",
        ] {
            out[key] = json!(b[key].as_u64().unwrap() - a[key].as_u64().unwrap());
        }
        out
    }
    fn cache(
        source: Arc<FileSource>,
        mode: Mode,
        policy: Box<dyn CachePolicy>,
        workers: usize,
    ) -> Cache {
        Cache::with_source(source, PAYLOAD_BUDGET, 2, workers, mode, policy).unwrap()
    }
    fn valid(lease: &Lease, key: ExpertId) {
        assert_eq!(lease.id(), key);
        assert_eq!(lease.bytes().len(), 65536);
        assert!(lease
            .bytes()
            .iter()
            .enumerate()
            .all(|(i, b)| *b == SyntheticStore::byte(key, i)));
    }
    let experiment = Instant::now();
    let monitored = Instant::now();
    let process_before = process_io();
    let monitor_before_ns = monitored.elapsed().as_nanos();
    let budget = Arc::new(ReadBudget::new(READ_LIMIT));
    let source = FileSource::create_once(budget.clone())?;
    let hash = checked(source.verify_hash())?;
    assert_eq!(budget.submitted(), FILE_BYTES);
    assert_eq!(budget.completed(), FILE_BYTES);
    let write_open_denied = OpenOptions::new().write(true).open(data_path()).is_err();
    assert!(
        write_open_denied,
        "Read-only held handle must deny write sharing"
    );
    let mut rows = Vec::new();
    let phase: Vec<u16> = std::iter::repeat_n(0, 4)
        .chain((0..4).flat_map(|_| [1, 2, 3]))
        .collect();
    let cycle: Vec<u16> = (0..2).flat_map(|_| 0..8).collect();
    for policy in ["no-cache", "lru", "usage"] {
        for (name, trace) in [("phase-change", &phase), ("cyclic", &cycle)] {
            let before = source.io_snapshot();
            let start = Instant::now();
            let p: Box<dyn CachePolicy> = if policy == "usage" {
                Box::new(UsageInformed)
            } else {
                Box::new(Lru)
            };
            let mut c = cache(
                source.clone(),
                if policy == "no-cache" {
                    Mode::NoCache
                } else {
                    Mode::Cache
                },
                p,
                2,
            );
            for expert in trace {
                let lease = checked(c.exact(id(*expert), None))?;
                valid(&lease, id(*expert));
                assert!(c.payload_bytes() <= PAYLOAD_BUDGET);
            }
            let s = c.stats();
            assert_eq!(c.outstanding(), 0);
            drop(c);
            let elapsed = start.elapsed().as_nanos();
            let delta = stats_delta(&before, &source.io_snapshot());
            rows.push(json!({"policy":policy,"trace":name,"tokens":trace.len(),"stats":stats_value(&s),"file_api":delta,"elapsed_ns":elapsed,"mean_read_api_ns":delta["read_api_ns"].as_u64().unwrap() as f64/delta["read_calls"].as_u64().unwrap().max(1) as f64,"corruption":false}));
        }
    }
    assert!(budget.submitted() <= FILE_BYTES + 6 * 1024 * 1024);
    let correctness_before = source.io_snapshot();
    let mut checks = Vec::new();
    {
        let mut c = cache(source.clone(), Mode::Cache, Box::new(Lru), 2);
        let a = checked(c.exact(id(0), None))?;
        let b = checked(c.exact(id(1), None))?;
        checked(c.request(id(2), Kind::Prefetch))?;
        assert_eq!(c.payload_bytes(), PAYLOAD_BUDGET);
        assert_eq!(c.request(id(3), Kind::Demand), Err(Error::Busy));
        checked(c.drain())?;
        let d = checked(c.lease(id(2)))?;
        assert_eq!(c.request(id(3), Kind::Demand), Err(Error::LeasedBudget));
        drop(b);
        let e = checked(c.exact(id(3), None))?;
        valid(&a, id(0));
        valid(&d, id(2));
        valid(&e, id(3));
        checks.push(json!({"case":"leased-and-pending-budget","passed":true,"stats":stats_value(&c.stats())}));
        drop((a, d, e));
    }
    {
        let mut c = cache(source.clone(), Mode::Cache, Box::new(Lru), 2);
        for expert in [15, 7] {
            let lease = checked(c.exact(id(expert), None))?;
            valid(&lease, id(expert));
        }
        let before = budget.submitted();
        assert_eq!(c.request(id(99), Kind::Demand), Err(Error::UnknownExpert));
        assert_eq!(budget.submitted(), before);
        checks.push(json!({"case":"offset-last-expert-and-unknown-id","passed":true,"stats":stats_value(&c.stats())}));
    }
    {
        let gate = Gate::new(id(8), 4096);
        let gated = source.with_gate(gate.clone());
        let mut c = cache(gated, Mode::Cache, Box::new(Lru), 1);
        let queued_before = source.expert_completed(9);
        let active_before = source.expert_completed(8);
        checked(c.request(id(8), Kind::Prefetch))?;
        checked(gate.wait_entered())?;
        checked(c.request(id(9), Kind::Prefetch))?;
        assert_eq!(c.outstanding(), 2);
        let reserved = c.payload_bytes();
        c.cancel(id(8));
        c.cancel(id(9));
        c.cancel(id(9));
        assert_eq!(c.payload_bytes(), reserved);
        gate.release();
        checked(c.drain())?;
        assert!(c.lease(id(8)).is_err() && c.lease(id(9)).is_err());
        assert_eq!(source.expert_completed(9), queued_before);
        assert_eq!(source.expert_completed(8) - active_before, 4096);
        assert_eq!(c.payload_bytes(), 0);
        checks.push(json!({"case":"queued-and-active-multichunk-load-cancel","passed":true,"queued_file_bytes":0,"active_file_bytes":4096,"os_read_interruption_proven":false,"stats":stats_value(&c.stats())}));
    }
    {
        let gate = Gate::new(id(10), 65536);
        let mut c = cache(
            source.with_gate(gate.clone()),
            Mode::Cache,
            Box::new(Lru),
            1,
        );
        checked(c.request(id(10), Kind::Prefetch))?;
        checked(gate.wait_entered())?;
        assert_eq!(c.payload_bytes(), 65536);
        c.cancel(id(10));
        gate.release();
        checked(c.drain())?;
        assert!(c.lease(id(10)).is_err());
        assert_eq!(c.payload_bytes(), 0);
        let lease = checked(c.exact(id(10), None))?;
        valid(&lease, id(10));
        drop(lease);
        checks.push(json!({"case":"completed-read-cancel-and-clean-restart","passed":true,"stats":stats_value(&c.stats())}));
    }
    let correct_delta = stats_delta(&correctness_before, &source.io_snapshot());
    assert!(correct_delta["submitted_read_lengths"].as_u64().unwrap() <= 12 * 65536);
    assert!(budget.submitted() <= READ_LIMIT);
    assert!(budget.completed() <= budget.submitted());
    let io = source.io_snapshot();
    drop(source); // All caches drained/dropped; final read handle closes here.
                  // Exclusive read-only reopen checks that the owned deny-write handle is released.
                  // This is handle/metadata validation, not another data read or hash pass.
    let exclusive = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(data_path())?;
    assert_eq!(exclusive.metadata()?.len(), FILE_BYTES);
    drop(exclusive);
    let monitored = Instant::now();
    let process_after = process_io();
    let monitor_after_ns = monitored.elapsed().as_nanos();
    let report = json!({"status":"completed","sha256":hash,"data_path":data_path(),"payload_writes":FILE_BYTES,"read_limit":READ_LIMIT,"payload_limit":PAYLOAD_BUDGET,"max_loads":2,"global_file_api":io,"policies":rows,"correctness":checks,"correctness_file_api":correct_delta,"write_open_denied":write_open_denied,"handles_closed":true,"elapsed_ns":experiment.elapsed().as_nanos(),"process_io_before":process_before,"process_io_after":process_after,"monitoring_call_ns":monitor_before_ns+monitor_after_ns,"system_physical_disk_activity":null,"horizon_attributable_physical_bytes":null,"physical_note":"Unavailable in this short standalone run; process counters and cached file reads are not physical SSD attribution","cancellation_note":"Cooperative cancellation of queued/active multi-chunk loads; already-issued synchronous reads drain; no OS interruption claim","retained_file":true});
    let encoded = serde_json::to_vec_pretty(&report)?;
    assert!(encoded.len() < 60 * 1024);
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory().join("results.json"))?;
    output.write_all(&encoded)?;
    drop(output);
    println!("Completed one approved experiment: submitted={} completed={} calls={}; data retained, handles closed",budget.submitted(),budget.completed(),budget.calls());
    Ok(())
}
#[cfg(windows)]
fn process_io() -> serde_json::Value {
    use std::ffi::c_void;
    #[repr(C)]
    struct Counters {
        read_ops: u64,
        write_ops: u64,
        other_ops: u64,
        read_bytes: u64,
        write_bytes: u64,
        other_bytes: u64,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetProcessIoCounters(p: *mut c_void, c: *mut Counters) -> i32;
    }
    unsafe {
        let mut c: Counters = std::mem::zeroed();
        if GetProcessIoCounters(GetCurrentProcess(), &mut c) == 0 {
            return serde_json::Value::Null;
        }
        serde_json::json!({"read_operations":c.read_ops,"write_operations":c.write_ops,"other_operations":c.other_ops,"read_bytes":c.read_bytes,"write_bytes":c.write_bytes,"other_bytes":c.other_bytes})
    }
}
