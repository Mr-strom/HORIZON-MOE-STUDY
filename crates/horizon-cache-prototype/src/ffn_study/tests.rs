use super::*;
use crate::ggml_parity::ffi::{mixed_ffn::Native, Api};
fn setup() -> (Api, AtomicBool) {
    (Api::load().unwrap(), AtomicBool::new(false))
}
#[test]
fn native_complete_mixed_ffn_parity() {
    let v = run().unwrap();
    assert_eq!(v["cases"].as_array().unwrap().len(), 24);
    assert_eq!(v["cpu_graphs"], 48);
    for c in v["cases"].as_array().unwrap() {
        assert!(c["comparison"]
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v["bit_exact"] == true));
    }
    for b in v["banks"].as_array().unwrap() {
        assert_eq!(b["outstanding_end"], 0);
        assert!(b["named_plan_bytes"].as_u64().unwrap() <= LIMIT as u64);
    }
}
#[test]
fn metadata_corruption_missing_projection_and_budget_rejected() {
    let (api, _) = setup();
    let native = Native::new(&api).unwrap();
    let original = native.bank(512, 256).unwrap();
    for fault in 0..8 {
        let mut bank = Bank {
            d: 512,
            f: 256,
            original: original.original,
            projections: original.projections.clone(),
        };
        match fault {
            0 => bank.original.index = 2,
            1 => {
                bank.projections.pop();
            }
            2 => bank.projections[0].kind = 14,
            3 => bank.projections[2].dims[0] = 255,
            4 => bank.projections[0].digest[0] ^= 1,
            5 => bank.projections.swap(0, 1),
            6 => {
                bank.projections[0].bytes = vec![0; 143].into();
                bank.projections[0].digest = hash(&bank.projections[0].bytes);
            }
            _ => bank.d = 2049,
        };
        assert!(bank.plan().is_err(), "fault {fault}");
    }
    assert!(Adapter::new(original.clone(), original.total() - 1).is_err());
    assert!(validate_blocks(14, &vec![0; 209]).is_err());
    let mut bad = vec![0; 210];
    bad[209] = 0x7c;
    assert!(validate_blocks(14, &bad).is_err());
    assert_eq!(api.calls(), 0);
    drop(native);
    api.close().unwrap();
}
#[test]
fn leases_hits_protect_identity_and_survive_cache_teardown() {
    let (api, flag) = setup();
    let native = Native::new(&api).unwrap();
    let bank = native.bank(512, 256).unwrap();
    let mut adapter = Adapter::new(bank.clone(), bank.total()).unwrap();
    let bundle = adapter.acquire(&flag).unwrap();
    assert_eq!(bundle.count(), 32);
    bundle.check(&bank).unwrap();
    let different = native.bank(512, 256).unwrap();
    assert!(bundle.check(&different).is_err());
    drop(bundle);
    drop(adapter.acquire(&flag).unwrap());
    assert_eq!(adapter.cache.stats().hits, 32);
    let bundle = adapter.acquire(&flag).unwrap();
    drop(adapter);
    bundle.check(&bank).unwrap();
    drop(bundle);
    drop(native);
    api.close().unwrap();
}
#[test]
fn cancellation_before_graph_retains_leases_and_frees_context() {
    let (api, flag) = setup();
    let native = Native::new(&api).unwrap();
    let bank = native.bank(512, 256).unwrap();
    let mut cache = Adapter::new(bank.clone(), bank.total()).unwrap();
    assert!(cache.acquire(&AtomicBool::new(true)).is_err());
    let bundle = cache.acquire(&flag).unwrap();
    api.cancel_at_boundary.set(true);
    assert!(native
        .compute(&bank, Some(&bundle), 0, 1, 1, &flag)
        .is_err());
    assert_eq!(bundle.count(), 32);
    bundle.check(&bank).unwrap();
    assert_eq!(api.calls(), 0);
    drop(bundle);
    drop(cache);
    drop(native);
    api.close().unwrap();
}
#[test]
fn verified_stale_completion_and_pending_cancellation_do_not_publish() {
    let (api, _) = setup();
    let native = Native::new(&api).unwrap();
    let bank = native.bank(512, 256).unwrap();
    let mut a = Adapter::new(bank.clone(), bank.total()).unwrap();
    let key = ExpertId { layer: 0, index: 0 };
    a.cache.request(key, Kind::Demand).unwrap();
    let done = a
        .cache
        .rx
        .recv_timeout(std::time::Duration::from_secs(1))
        .unwrap();
    assert!(done.error.is_none());
    a.cache.cancel(key);
    a.cache.complete(done).unwrap();
    assert!(a.cache.lease(key).is_err());
    for index in 0..2 {
        a.cache
            .request(ExpertId { layer: 0, index }, Kind::Demand)
            .unwrap();
    }
    for index in 0..2 {
        a.cache.cancel(ExpertId { layer: 0, index });
    }
    a.cache.drain().unwrap();
    assert_eq!(a.cache.payload_bytes(), 0);
    a.acquire(&AtomicBool::new(false))
        .unwrap()
        .check(&bank)
        .unwrap();
    drop(a);
    drop(native);
    api.close().unwrap();
}
#[test]
fn active_fragment_leases_cannot_be_evicted() {
    let (api, _) = setup();
    let native = Native::new(&api).unwrap();
    let bank = native.bank(512, 256).unwrap();
    let source = Arc::new(Source::new(bank).unwrap());
    let size = source.fragments[0].len;
    let mut c = Cache::with_source(source, size, 2, 2, Mode::Cache, Box::new(Lru)).unwrap();
    let first = ExpertId { layer: 0, index: 0 };
    c.request(first, Kind::Demand).unwrap();
    c.drain().unwrap();
    let lease = c.lease(first).unwrap();
    assert_eq!(
        c.request(ExpertId { layer: 0, index: 1 }, Kind::Demand),
        Err(Error::LeasedBudget)
    );
    drop(lease);
    c.request(ExpertId { layer: 0, index: 1 }, Kind::Demand)
        .unwrap();
    c.drain().unwrap();
    drop(c);
    drop(native);
    api.close().unwrap();
}
#[test]
fn wrong_fragment_projection_and_local_corruption_never_publish() {
    let (api, flag) = setup();
    let native = Native::new(&api).unwrap();
    let bank = native.bank(512, 256).unwrap();
    let mut source = Source::new(bank.clone()).unwrap();
    source.fragments[0].role = 1;
    let mut c = Cache::with_source(
        Arc::new(source),
        bank.total(),
        2,
        2,
        Mode::Cache,
        Box::new(Lru),
    )
    .unwrap();
    let key = ExpertId { layer: 0, index: 0 };
    c.request(key, Kind::Demand).unwrap();
    assert_eq!(c.drain(), Err(Error::Integrity));
    assert!(c.lease(key).is_err());
    drop(c);
    let mut a = Adapter::new(bank.clone(), bank.total()).unwrap();
    let weak = Arc::downgrade(&a.source);
    let mut bundle = a.acquire(&flag).unwrap();
    let len = bundle.parts[0].bytes().len();
    bundle.parts[0].data = Some(Arc::new(vec![1; len]));
    assert!(bundle.check(&bank).is_err());
    drop(a);
    assert!(weak.upgrade().is_some());
    drop(bundle);
    assert!(weak.upgrade().is_none());
    drop(native);
    api.close().unwrap();
}
#[test]
fn controlled_active_and_queued_cancellation_retains_reservations() {
    use std::sync::{atomic::AtomicUsize, Condvar, Mutex};
    struct GateSource {
        inner: Arc<Source>,
        gate: Arc<(Mutex<bool>, Condvar)>,
        entered: AtomicUsize,
    }
    impl ExpertSource for GateSource {
        fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
            &self.inner.sizes
        }
        fn load(&self, key: ExpertId, out: &mut [u8], cancel: &AtomicBool) -> LoadResult {
            self.entered.fetch_add(1, Ordering::Release);
            let lock = self.gate.0.lock().unwrap();
            let (open, _) = self
                .gate
                .1
                .wait_timeout_while(lock, std::time::Duration::from_secs(2), |o| !*o)
                .unwrap();
            if !*open {
                return LoadResult {
                    completed: 0,
                    error: Some(Error::Deadline),
                };
            }
            self.inner.load(key, out, cancel)
        }
    }
    let (api, _) = setup();
    let native = Native::new(&api).unwrap();
    let bank = native.bank(512, 256).unwrap();
    let inner = Arc::new(Source::new(bank.clone()).unwrap());
    let fragment = inner.fragments[0].len;
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let source = Arc::new(GateSource {
        inner,
        gate: gate.clone(),
        entered: AtomicUsize::new(0),
    });
    let mut c = Cache::with_source(
        source.clone(),
        bank.total(),
        2,
        1,
        Mode::Cache,
        Box::new(Lru),
    )
    .unwrap();
    c.request(ExpertId { layer: 0, index: 0 }, Kind::Demand)
        .unwrap();
    let start = std::time::Instant::now();
    while source.entered.load(Ordering::Acquire) == 0 {
        assert!(start.elapsed() < std::time::Duration::from_secs(2));
        std::thread::yield_now();
    }
    c.request(ExpertId { layer: 0, index: 1 }, Kind::Demand)
        .unwrap();
    for index in 0..2 {
        c.cancel(ExpertId { layer: 0, index });
    }
    assert_eq!(c.payload_bytes(), 2 * fragment);
    *gate.0.lock().unwrap() = true;
    gate.1.notify_all();
    c.drain().unwrap();
    assert_eq!(c.payload_bytes(), 0);
    assert_eq!(c.outstanding(), 0);
    drop(c);
    drop(source);
    drop(native);
    api.close().unwrap();
}
