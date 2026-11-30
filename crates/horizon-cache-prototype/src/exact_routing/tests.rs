use super::*;
use serde_json::json;
fn bank() -> Arc<Bank> {
    bank_layers(1)
}
const MODEL_ID: [u8; 32] = [0x5a; 32];
fn bank_layers(layer_count: usize) -> Arc<Bank> {
    let mut parts = Vec::with_capacity(layer_count * E * 3);
    let mut sizes = BTreeMap::new();
    for layer in 0..layer_count {
        for expert in 0..E {
            for role in 0..3 {
                let byte = (layer as u8)
                    .wrapping_mul(41)
                    .wrapping_add(expert as u8)
                    .wrapping_add(role as u8);
                let bytes: Arc<[u8]> = vec![byte; LENGTHS[role]].into();
                if layer == 0 || [41, 7, 2, 60, 19, 33, 11, 53].contains(&expert) {
                    sizes.insert(key(layer, expert, role), bytes.len());
                }
                parts.push(Projection {
                    layer,
                    expert,
                    role,
                    model_identity: MODEL_ID,
                    kind: if role == 2 { 14 } else { 12 },
                    dims: [256, 256, 1],
                    digest: hash(&bytes),
                    bytes,
                });
            }
        }
    }
    Arc::new(Bank {
        model_identity: MODEL_ID,
        layer_count,
        parts,
        sizes,
    })
}
fn route(layer: usize, epoch: u64, shift: i32) -> Route {
    Route {
        layer,
        epoch,
        ids: [53, 7, 41, 2, 60, 19, 33, 11].map(|id| (id + shift) % 64),
        weights: [0.1; K],
        x: [0.125; D],
    }
}
#[test]
fn complete_native_routing_and_mixture_parity() {
    let report = run().unwrap();
    assert_eq!(report["cpu_graphs"], 21);
    assert_eq!(report["outstanding_end"], 0);
    let cases = report["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 7);
    assert_eq!(cases[0]["misses"], 24);
    assert_eq!(cases[1]["hits"], 24);
    assert_eq!(cases[1]["misses"], 0);
    assert_eq!(
        cases[0]["router"]["ids"],
        json!([53, 7, 41, 2, 60, 19, 33, 11])
    );
    assert!(cases
        .iter()
        .any(|c| c["hits"].as_u64().unwrap() > 0 && c["misses"].as_u64().unwrap() > 0));
    for c in cases {
        assert!(c["comparisons"]
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v["bit_exact"] == true));
    }
}
#[test]
fn rejects_identity_type_missing_projection_hash_and_alignment() {
    let mut b = bank();
    let inner = Arc::get_mut(&mut b).unwrap();
    inner.parts[0].expert = 1;
    assert!(inner.check().is_err());
    inner.parts[0].expert = 0;
    inner.parts[0].kind = 14;
    assert!(inner.check().is_err());
    inner.parts[0].kind = 12;
    inner.parts[0].dims = [255, 256, 1];
    assert!(inner.check().is_err());
    inner.parts[0].dims = [256, 256, 1];
    inner.parts[0].digest[0] ^= 1;
    assert!(inner.check().is_err());
    inner.parts[0].digest[0] ^= 1;
    inner.parts.pop();
    assert!(inner.check().is_err());
}
#[test]
fn invalid_route_layer_budget_and_source_corruption() {
    let b = bank();
    let mut r = route(0, 1, 0);
    r.ids[0] = 64;
    assert!(r.check().is_err());
    r = route(0, 1, 0);
    r.ids[0] = r.ids[1];
    assert!(r.check().is_err());
    r = route(0, 1, 0);
    r.weights[0] = f32::NAN;
    assert!(r.check().is_err());
    assert!(Provider::new(b.clone(), CACHE_BYTES - 1).is_err());
    let mut out = vec![0; LENGTHS[0]];
    let flag = AtomicBool::new(false);
    assert_eq!(
        b.load(ExpertId { layer: 1, index: 0 }, &mut out, &flag)
            .error,
        Some(Error::Integrity)
    );
    let mut bad = bank();
    let b = Arc::get_mut(&mut bad).unwrap();
    Arc::get_mut(&mut b.parts[0].bytes).unwrap()[0] = 1;
    assert_eq!(
        b.load(key(0, 0, 0), &mut out, &flag).error,
        Some(Error::Integrity)
    );
}
#[test]
fn hits_eviction_lease_protection_and_checked_generation_reuse() {
    let bank = bank();
    let mut p = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = AtomicBool::new(false);
    let r = route(0, 1, 0);
    let b = p.bind(&r, &flag).unwrap();
    assert_eq!(b.leases.len(), 24);
    assert!(p.bind(&route(0, 2, 1), &flag).is_err()); // live leases protect all eight
    assert!(b.check(&bank, &r, p.generation).is_err()); // attempted rebind invalidates epoch
    drop(b);
    let next = route(0, 3, 1);
    let b = p.bind(&next, &flag).unwrap();
    b.check(&bank, &next, p.generation).unwrap();
    let mut stale = next.clone();
    stale.epoch += 1;
    assert!(b.check(&bank, &stale, p.generation).is_err());
    let other = bank_for_epoch();
    assert!(b.check(&other, &next, p.generation).is_err());
    assert!(p.cache.stats().evictions > 0);
    assert!(p.cache.payload_bytes() <= CACHE_BYTES);
    assert_eq!(p.cache.outstanding(), 0);
    let weak = Arc::downgrade(&p.bank);
    drop(bank);
    drop(p);
    assert!(weak.upgrade().is_some());
    drop(b);
    assert!(weak.upgrade().is_none());
}
fn bank_for_epoch() -> Arc<Bank> {
    bank()
}
#[test]
fn cancellation_before_binding_and_during_queued_materialization() {
    let b = bank();
    let mut p = Provider::new(b, CACHE_BYTES).unwrap();
    let flag = AtomicBool::new(true);
    assert!(p.bind(&route(0, 1, 0), &flag).is_err());
    assert_eq!(p.cache.payload_bytes(), 0);
    assert_eq!(p.generation, 0);
    flag.store(false, Ordering::Release);
    p.cancel_on_queue = true;
    assert!(p.bind(&route(0, 2, 0), &flag).is_err());
    assert_eq!(p.cache.outstanding(), 0);
    p.cancel_on_queue = false;
    flag.store(false, Ordering::Release);
    let b = p.bind(&route(0, 3, 0), &flag).unwrap();
    b.check(&p.bank, &b.route, p.generation).unwrap();
}

#[test]
fn wrong_slot_weights_projection_and_corrupt_lease_rejected() {
    let bank = bank();
    let mut p = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = AtomicBool::new(false);
    let r = route(0, 1, 0);
    let mut b = p.bind(&r, &flag).unwrap();
    b.slots[0] = 8;
    assert!(b.check(&bank, &r, p.generation).is_err());
    b.slots[0] = b
        .slot_original
        .iter()
        .position(|&id| id == r.ids[0])
        .unwrap() as i32;
    let mut different = r.clone();
    different.weights[0] = 0.2;
    assert!(b.check(&bank, &different, p.generation).is_err());
    b.leases.swap(0, 1);
    assert!(b.check(&bank, &r, p.generation).is_err());
    b.leases.swap(0, 1);
    b.leases[0].data = Some(Arc::new(vec![1; LENGTHS[0]]));
    assert!(b.check(&bank, &r, p.generation).is_err());
}
#[test]
fn cancelled_active_queued_results_drain_before_reuse() {
    use std::sync::{atomic::AtomicUsize, Condvar, Mutex};
    struct Gated {
        bank: Arc<Bank>,
        gate: Arc<(Mutex<bool>, Condvar)>,
        entered: AtomicUsize,
    }
    impl ExpertSource for Gated {
        fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
            &self.bank.sizes
        }
        fn load(&self, id: ExpertId, out: &mut [u8], _: &AtomicBool) -> LoadResult {
            self.entered.fetch_add(1, Ordering::Release);
            let open = self.gate.0.lock().unwrap();
            let (open, _) = self
                .gate
                .1
                .wait_timeout_while(open, std::time::Duration::from_secs(2), |v| !*v)
                .unwrap();
            if !*open {
                return LoadResult {
                    completed: 0,
                    error: Some(Error::Deadline),
                };
            }
            // Deliberately complete valid bytes after cancellation; cache must discard.
            self.bank.load(id, out, &AtomicBool::new(false))
        }
    }
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let source = Arc::new(Gated {
        bank: bank(),
        gate: gate.clone(),
        entered: AtomicUsize::new(0),
    });
    let mut c = Cache::with_source(
        source.clone(),
        CACHE_BYTES,
        2,
        1,
        Mode::Cache,
        Box::new(Lru),
    )
    .unwrap();
    c.request(key(0, 3, 0), Kind::Demand).unwrap();
    let begin = Instant::now();
    while source.entered.load(Ordering::Acquire) == 0 {
        assert!(begin.elapsed().as_secs() < 2);
        std::thread::yield_now();
    }
    c.request(key(0, 3, 1), Kind::Demand).unwrap();
    for role in 0..2 {
        c.cancel(key(0, 3, role));
    }
    assert_eq!(c.payload_bytes(), LENGTHS[0] + LENGTHS[1]);
    assert_eq!(c.request(key(0, 3, 0), Kind::Demand), Err(Error::Busy));
    *gate.0.lock().unwrap() = true;
    gate.1.notify_all();
    c.drain().unwrap();
    assert_eq!(c.payload_bytes(), 0);
    assert!(c.lease(key(0, 3, 0)).is_err());
    c.request(key(0, 3, 0), Kind::Demand).unwrap();
    c.drain().unwrap();
    assert_eq!(
        c.lease(key(0, 3, 0)).unwrap().bytes(),
        source.bank.parts[9].bytes.as_ref()
    );
    assert_eq!(c.outstanding(), 0);
    assert_eq!(c.stats().cancelled_loads, 2);
}

#[test]
fn layer_and_model_identity_prevent_same_expert_projection_aliasing() {
    let bank = bank_layers(2);
    assert_ne!(key(0, 41, 0), key(1, 41, 0));
    assert_ne!(key(0, 41, 1), key(1, 41, 1));
    let cancel = AtomicBool::new(false);
    let mut layer0 = vec![0; LENGTHS[0]];
    let mut layer1 = vec![0; LENGTHS[0]];
    assert_eq!(
        bank.load(key(0, 41, 0), &mut layer0, &cancel).completed,
        LENGTHS[0]
    );
    assert_eq!(
        bank.load(key(1, 41, 0), &mut layer1, &cancel).completed,
        LENGTHS[0]
    );
    assert_ne!(layer0, layer1);

    let mut route0 = route(0, 1, 0);
    route0.ids = [41, 7, 2, 60, 19, 33, 11, 53];
    let mut route1 = route(1, 2, 0);
    route1.ids = route0.ids;
    let mut provider = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let binding0 = provider.bind(&route0, &cancel).unwrap();
    assert_eq!(binding0.layer, 0);
    assert!(binding0.leases.iter().all(|lease| lease.id().layer == 0));
    assert!(provider.bind(&route1, &cancel).is_err()); // live layer-0 leases prevent cross-layer eviction
    drop(binding0);
    let binding1 = provider.bind(&route1, &cancel).unwrap();
    assert_eq!(binding1.layer, 1);
    assert!(binding1.leases.iter().all(|lease| lease.id().layer == 1));
    binding1.check(&bank, &route1, provider.generation).unwrap();
}
