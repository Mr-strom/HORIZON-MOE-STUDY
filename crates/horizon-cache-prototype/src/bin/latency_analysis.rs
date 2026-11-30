//! Fixed in-memory workloads only. Does not compile/use the file feature or open files.
use horizon_cache_prototype::{
    timing::{Span, Stage, Timing},
    *,
};
use serde_json::json;
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Condvar, Mutex,
    },
    time::{Duration, Instant},
};
struct Gate {
    entered: Mutex<bool>,
    released: Mutex<bool>,
    cv: Condvar,
    fired: AtomicBool,
}
impl Gate {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            entered: Mutex::new(false),
            released: Mutex::new(false),
            cv: Condvar::new(),
            fired: AtomicBool::new(false),
        })
    }
    fn pause(&self) {
        if self.fired.swap(true, Ordering::AcqRel) {
            return;
        }
        *self.entered.lock().unwrap() = true;
        let r = self.released.lock().unwrap();
        assert!(
            *self
                .cv
                .wait_timeout_while(r, Duration::from_secs(2), |r| !*r)
                .unwrap()
                .0
        );
    }
    fn wait(&self) {
        let start = Instant::now();
        while !*self.entered.lock().unwrap() {
            assert!(start.elapsed() < Duration::from_secs(1));
            std::thread::sleep(Duration::from_micros(50));
        }
    }
    fn release(&self) {
        *self.released.lock().unwrap() = true;
        self.cv.notify_all();
    }
}
struct VerifiedMemory {
    inner: SyntheticStore,
    gate: Option<Arc<Gate>>,
}
impl ExpertSource for VerifiedMemory {
    fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
        self.inner.sizes()
    }
    fn load(&self, id: ExpertId, out: &mut [u8], cancel: &AtomicBool) -> LoadResult {
        self.load_traced(id, out, cancel, None)
    }
    fn load_traced(
        &self,
        id: ExpertId,
        out: &mut [u8],
        cancel: &AtomicBool,
        trace: Option<&Timing>,
    ) -> LoadResult {
        let mut result = self.inner.load_traced(id, out, cancel, trace);
        if let Some(g) = &self.gate {
            if id.index == 0 {
                g.pause();
            }
        }
        if result.completed == out.len() && !cancel.load(Ordering::Acquire) {
            let _s = Span::new(trace, Stage::Verification);
            if out
                .iter()
                .enumerate()
                .any(|(i, b)| *b != SyntheticStore::byte(id, i))
            {
                result.error = Some(Error::Integrity);
            }
        }
        result
    }
}
fn validate(lease: &Lease, trace: Option<&Timing>) {
    let _s = Span::new(trace, Stage::DriverVerification);
    assert!(lease
        .bytes()
        .iter()
        .enumerate()
        .all(|(i, b)| *b == SyntheticStore::byte(lease.id(), i)));
}
fn main() {
    let mut output_bytes = 0;
    for workload in [
        "hits",
        "alternating",
        "phase",
        "cyclic",
        "bounded_batch",
        "cancellation",
    ] {
        for policy in ["lru", "usage"] {
            for repeat in 0..5 {
                for on in if repeat % 2 == 0 {
                    [false, true]
                } else {
                    [true, false]
                } {
                    let trace = on.then(|| Arc::new(Timing::default()));
                    let gate = (workload == "cancellation").then(Gate::new);
                    let source = Arc::new(VerifiedMemory {
                        inner: SyntheticStore::new((0..8).map(|i| (id(i), 4096))).unwrap(),
                        gate: gate.clone(),
                    });
                    let p: Box<dyn CachePolicy> = if policy == "lru" {
                        Box::new(Lru)
                    } else {
                        Box::new(UsageInformed)
                    };
                    let budget = if workload == "alternating" {
                        4096
                    } else {
                        12288
                    };
                    let mut cache = Cache::with_source_timing(
                        source,
                        budget,
                        2,
                        if gate.is_some() { 1 } else { 2 },
                        Mode::Cache,
                        p,
                        trace.clone(),
                    )
                    .unwrap();
                    let start = Instant::now();
                    let mut client_ns = 0u128;
                    let mut verified = 0;
                    match workload {
                        "bounded_batch" => {
                            for n in 0..20 {
                                let pair = [id((n % 4) * 2), id((n % 4) * 2 + 1)];
                                let c = Instant::now();
                                for key in pair {
                                    cache.request(key, Kind::Demand).unwrap();
                                }
                                cache.drain().unwrap();
                                client_ns += c.elapsed().as_nanos();
                                for key in pair {
                                    let lease = cache.lease(key).unwrap();
                                    validate(&lease, trace.as_deref());
                                    verified += 1;
                                }
                            }
                        }
                        "cancellation" => {
                            let gate = gate.as_ref().unwrap();
                            let c = Instant::now();
                            cache.request(id(0), Kind::Demand).unwrap();
                            gate.wait();
                            cache.request(id(1), Kind::Demand).unwrap();
                            let reserved = cache.payload_bytes();
                            cache.cancel(id(0));
                            cache.cancel(id(1));
                            cache.cancel(id(1));
                            assert_eq!(cache.payload_bytes(), reserved);
                            gate.release();
                            cache.drain().unwrap();
                            client_ns += c.elapsed().as_nanos();
                            assert!(cache.lease(id(0)).is_err() && cache.lease(id(1)).is_err());
                            let c = Instant::now();
                            let lease = cache.exact(id(0), None).unwrap();
                            client_ns += c.elapsed().as_nanos();
                            validate(&lease, trace.as_deref());
                            verified += 1;
                        }
                        _ => {
                            let keys: Vec<u16> = match workload {
                                "hits" => vec![0; 501],
                                "alternating" => (0..80).map(|i| i % 2).collect(),
                                "phase" => std::iter::repeat_n(0, 20)
                                    .chain((0..20).flat_map(|_| [1, 2, 3]))
                                    .collect(),
                                "cyclic" => (0..10).flat_map(|_| 0..8).collect(),
                                _ => unreachable!(),
                            };
                            for key in keys {
                                let c = Instant::now();
                                let lease = cache.exact(id(key), None).unwrap();
                                client_ns += c.elapsed().as_nanos();
                                validate(&lease, trace.as_deref());
                                verified += 1;
                                assert!(cache.payload_bytes() <= budget);
                            }
                        }
                    }
                    assert_eq!(cache.outstanding(), 0);
                    let stats = cache.stats();
                    assert!(stats.peak_payload_bytes <= budget && stats.peak_outstanding <= 2);
                    assert_eq!(stats.load_failures, 0);
                    drop(cache);
                    let elapsed = start.elapsed().as_nanos();
                    let summaries=trace.as_ref().map(|t|t.snapshot().into_iter().filter(|s|s.count>0).map(|s|json!({"stage":format!("{:?}",s.stage),"count":s.count,"total_ns":s.total_ns,"mean_ns":s.total_ns as f64/s.count as f64,"max_ns":s.max_ns,"p50_bucket_ns":s.p50,"p95_bucket_ns":s.p95})).collect::<Vec<_>>()).unwrap_or_default();
                    let row = json!({"workload":workload,"policy":policy,"repeat":repeat,"timing":on,"payload_bytes_per_expert":4096,"budget":budget,"hits":stats.hits,"misses":stats.misses,"evictions":stats.evictions,"bytes":stats.bytes_transferred,"cancelled":stats.cancelled_loads,"peak_payload":stats.peak_payload_bytes,"peak_outstanding":stats.peak_outstanding,"outstanding_end":0,"verified_leases":verified,"elapsed_ns":elapsed,"client_pipeline_ns":client_ns,"client_scope":if workload=="bounded_batch"{"batch submit+drain; excludes lease"}else if workload=="cancellation"{"controlled cancellation+restart; not overhead estimator"}else{"sum exact calls; excludes driver verification and lease release"},"stages":summaries});
                    let encoded = row.to_string();
                    assert!(encoded.len() < 16384);
                    output_bytes += encoded.len() + 1;
                    assert!(output_bytes <= 1024 * 1024);
                    println!("{encoded}");
                }
            }
        }
    }
}
