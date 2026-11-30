use super::*;
use std::sync::{Condvar, Mutex};

#[cfg(feature = "workspace-reuse")]
#[test]
fn opaque_backend_reuses_work_without_context_growth_and_preserves_parity() {
    let report = run_workspace().unwrap();
    assert_eq!(report["backend_workspace_reuse"], true);
    let samples = report["context_samples_before_after"].as_array().unwrap();
    assert_eq!(samples.len(), 14);
    for sample in samples {
        assert_eq!(sample[0], sample[1]);
        assert_eq!(sample[0], samples[0][0]);
    }
    for case in report["cases"].as_array().unwrap() {
        for field in ["comparison", "replay_comparison"] {
            assert!(case[field]
                .as_array()
                .unwrap()
                .iter()
                .all(|v| v["bit_exact"] == true));
        }
    }
    assert!(report["rebuilt_candidate"]["comparison"]
        .as_array()
        .unwrap()
        .iter()
        .all(|v| v["bit_exact"] == true));
}
#[cfg(feature = "workspace-reuse")]
#[test]
fn backend_native_abort_keeps_binding_and_releases_callback() {
    let api = Api::load().unwrap();
    let ops = Ops::new(&api).unwrap();
    let bank = ops.bank().unwrap();
    let mut p = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let (route, _, _) = ops.routing_only(0, 1, &flag).unwrap();
    let b = p.bind(&route, &flag).unwrap();
    let mut hook = TestHook::new(&api, flag.clone());
    hook.cancel_inside = true;
    let mut g = Graph::construct(&ops, bank.clone(), Some(hook)).unwrap();
    g.backend = Some(workspace::Backend::new(&api).unwrap());
    g.bind(b, p.generation).unwrap();
    assert!(g.evaluate(&route, p.generation, &flag).is_err());
    assert_ne!(g.backend.as_ref().unwrap().last_status, 0);
    assert_eq!(g.binding.as_ref().unwrap().leases.len(), 24);
    assert!(g.ticket().is_err());
    drop(g);
    drop(p);
    drop(bank);
    drop(ops);
    api.close().unwrap();
}
#[cfg(feature = "workspace-reuse")]
#[test]
fn backend_cap_survives_clear_rebind_and_sixteen_flat_evaluations() {
    let api = Api::load().unwrap();
    let ops = Ops::new(&api).unwrap();
    let bank = ops.bank().unwrap();
    let mut p = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = AtomicBool::new(false);
    let (route, _, _) = ops.routing_only(0, 1, &flag).unwrap();
    let b = p.bind(&route, &flag).unwrap();
    let mut g = Graph::new(&ops, bank.clone()).unwrap();
    g.backend = Some(workspace::Backend::new(&api).unwrap());
    g.bind(b, p.generation).unwrap();
    let c = g.context.as_ref().unwrap().ptr;
    let before = unsafe { (api.used)(c) };
    for _ in 0..MAX_EVALUATIONS {
        g.evaluate(&route, p.generation, &flag).unwrap();
    }
    let calls = api.calls();
    g.clear_edges();
    g.rebuild_edges();
    assert!(g.evaluate(&route, p.generation, &flag).is_err());
    assert_eq!(calls, api.calls());
    assert_eq!(before, unsafe { (api.used)(c) });
    drop(g);
    drop(p);
    drop(bank);
    drop(ops);
    api.close().unwrap();
}

#[test]
fn replay_work_growth_is_bounded_before_native_arena_exhaustion() {
    let api = Api::load().unwrap();
    let ops = Ops::new(&api).unwrap();
    let bank = ops.bank().unwrap();
    let mut p = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = AtomicBool::new(false);
    let (route, _, _) = ops.routing_only(0, 1, &flag).unwrap();
    let b = p.bind(&route, &flag).unwrap();
    let mut g = Graph::new(&ops, bank.clone()).unwrap();
    g.bind(b, p.generation).unwrap();
    let c = g.context.as_ref().unwrap().ptr;
    let before = unsafe { (api.used)(c) };
    for _ in 0..MAX_EVALUATIONS {
        g.evaluate(&route, p.generation, &flag).unwrap();
    }
    let after = unsafe { (api.used)(c) };
    assert!(after > before);
    assert!(after < CANDIDATE_ARENA - 262144);
    let calls = api.calls();
    assert!(g.evaluate(&route, p.generation, &flag).is_err());
    assert_eq!(api.calls(), calls);
    assert!(g.ticket().is_err());
    drop(g);
    drop(p);
    drop(bank);
    drop(ops);
    api.close().unwrap();
}
pub(super) struct TestHook {
    data: unsafe extern "C" fn(Ptr) -> Ptr,
    pub cancel: Arc<AtomicBool>,
    cancel_inside: bool,
    pub fail_result: AtomicBool,
    gate: Option<Arc<(Mutex<(bool, bool)>, Condvar)>>,
}

#[cfg(feature = "workspace-reuse")]
#[test]
fn backend_replans_from_f32_graph_to_quantized_graph_without_context_growth() {
    let api = Api::load().unwrap();
    let ops = Ops::new(&api).unwrap();
    let bank = ops.bank().unwrap();
    let mut p = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = AtomicBool::new(false);
    let mut backend = workspace::Backend::new(&api).unwrap();
    {
        let ctx = ops.context(1048576).unwrap();
        let a = ops.float(ctx.ptr, [D as i64, 1, 1], &[0.125; D]).unwrap();
        let sum = unsafe { (api.add)(ctx.ptr, a, a) };
        let graph = unsafe { (api.graph)(ctx.ptr, 32, false) };
        assert!(!graph.is_null());
        unsafe {
            (api.expand)(graph, sum);
        }
        let used = unsafe { (api.used)(ctx.ptr) };
        assert_eq!(backend.evaluate(graph, &flag), 0);
        assert_eq!(used, unsafe { (api.used)(ctx.ptr) });
        assert!(ops.capture(sum).unwrap().iter().all(|&v| v == 0.25));
    }
    let (route, _, _) = ops.routing_only(0, 1, &flag).unwrap();
    let b = p.bind(&route, &flag).unwrap();
    let mut g = Graph::new(&ops, bank.clone()).unwrap();
    g.backend = Some(backend);
    g.bind(b, p.generation).unwrap();
    let used = unsafe { (api.used)(g.context.as_ref().unwrap().ptr) };
    g.evaluate(&route, p.generation, &flag).unwrap();
    assert_eq!(used, unsafe { (api.used)(g.context.as_ref().unwrap().ptr) });
    drop(g);
    drop(p);
    drop(bank);
    drop(ops);
    api.close().unwrap();
}
impl TestHook {
    fn new(api: &Api, cancel: Arc<AtomicBool>) -> Box<Self> {
        Box::new(Self {
            data: api.data,
            cancel,
            cancel_inside: false,
            fail_result: AtomicBool::new(false),
            gate: None,
        })
    }
}
pub(super) unsafe extern "C" fn test_hook(dst: Ptr, src: Ptr, ith: i32, nth: i32, user: Ptr) {
    // Both tensors are validated F32[256,8,1,1] before graph evaluation;
    // the stable Box outlives the graph/context and this callback.
    let h = unsafe { &*user.cast::<TestHook>() };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if ith != 0 || nth != 1 {
            h.fail_result.store(true, Ordering::Release);
            return;
        }
        let a = unsafe { (h.data)(src) };
        let b = unsafe { (h.data)(dst) };
        if a.is_null() || b.is_null() {
            h.fail_result.store(true, Ordering::Release);
            return;
        }
        unsafe {
            ptr::copy(a.cast::<u8>(), b.cast::<u8>(), D * K * 4);
        }
        if h.cancel_inside {
            h.cancel.store(true, Ordering::Release);
        }
        if let Some(ref gate) = h.gate {
            let mut state = gate.0.lock().unwrap();
            state.0 = true;
            gate.1.notify_all();
            let (state, timeout) = gate
                .1
                .wait_timeout_while(state, std::time::Duration::from_secs(2), |s| !s.1)
                .unwrap();
            if !state.1 || timeout.timed_out() {
                h.fail_result.store(true, Ordering::Release);
            }
        }
    }));
    if result.is_err() {
        h.fail_result.store(true, Ordering::Release);
    }
}
#[test]
fn full_graph_replay_mixture_and_views_match_reference() {
    let r = run().unwrap();
    assert_eq!(r["counts"]["candidate_evaluations"], 14);
    assert_eq!(r["counts"]["graph_builds"], 2);
    assert_eq!(r["counts"]["graph_replays_after_first"], 13);
    assert_eq!(r["counts"]["tensor_bindings"], 7);
    assert_eq!(r["counts"]["stale_view_or_evaluation_rejections"], 7);
    for c in r["cases"].as_array().unwrap() {
        assert_eq!(c["view_pointer_stability"], true);
        for k in ["comparison", "replay_comparison"] {
            assert!(c[k]
                .as_array()
                .unwrap()
                .iter()
                .all(|v| v["bit_exact"] == true));
        }
    }
    assert_eq!(r["component_plan"], 41684992);
    assert_eq!(r["cache_peak"], CACHE_BYTES);
}
#[test]
fn stale_route_gate_activation_and_native_payload_never_replay() {
    let api = Api::load().unwrap();
    let ops = Ops::new(&api).unwrap();
    let bank = ops.bank().unwrap();
    let mut provider = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = AtomicBool::new(false);
    let (route, _, _) = ops.routing_only(0, 1, &flag).unwrap();
    let b = provider.bind(&route, &flag).unwrap();
    let mut g = Graph::new(&ops, bank.clone()).unwrap();
    g.bind(b, provider.generation).unwrap();
    g.evaluate(&route, provider.generation, &flag).unwrap();
    let ticket = g.ticket().unwrap();
    let mut changed = route.clone();
    changed.epoch += 1;
    assert!(g.evaluate(&changed, provider.generation, &flag).is_err());
    changed = route.clone();
    changed.x[9] += 0.125;
    assert!(g.evaluate(&changed, provider.generation, &flag).is_err());
    changed = route.clone();
    changed.weights[0] *= 0.5;
    assert!(g.evaluate(&changed, provider.generation, &flag).is_err());
    unsafe {
        (api.data)(g.ids).cast::<i32>().write(7);
    }
    assert!(g.evaluate(&route, provider.generation, &flag).is_err());
    let slots = g.binding.as_ref().unwrap().slots;
    unsafe {
        ptr::copy_nonoverlapping(slots.as_ptr(), (api.data)(g.ids).cast(), K);
    }
    let old = unsafe { (api.data)(g.weights[0]).cast::<u8>().read() };
    unsafe {
        (api.data)(g.weights[0]).cast::<u8>().write(old ^ 1);
    }
    assert!(g.evaluate(&route, provider.generation, &flag).is_err());
    unsafe {
        (api.data)(g.weights[0]).cast::<u8>().write(old);
    }
    g.retire();
    assert!(g.view(ticket, 0).is_err());
    assert!(g.evaluate(&route, provider.generation, &flag).is_err());
    let b = provider.bind(&route, &flag).unwrap();
    g.bind(b, provider.generation).unwrap();
    g.evaluate(&route, provider.generation, &flag).unwrap();
    assert!(g.view(ticket, 0).is_err());
    drop(g);
    drop(provider);
    drop(bank);
    drop(ops);
    api.close().unwrap();
}
#[test]
fn view_ticket_rejected_across_context_rebuilds() {
    let api = Api::load().unwrap();
    let ops = Ops::new(&api).unwrap();
    let bank = ops.bank().unwrap();
    let mut provider = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = AtomicBool::new(false);
    let (route, _, _) = ops.routing_only(0, 1, &flag).unwrap();
    let mut g = Graph::new(&ops, bank.clone()).unwrap();
    let b = provider.bind(&route, &flag).unwrap();
    g.bind(b, provider.generation).unwrap();
    g.evaluate(&route, provider.generation, &flag).unwrap();
    let ticket = g.ticket().unwrap();
    g.destroy();
    assert_eq!(api.contexts.get(), 0);
    assert!(provider
        .cache
        .lease(study::key(route.layer, route.ids[0] as usize, 0))
        .is_ok());
    let mut g = Graph::new(&ops, bank.clone()).unwrap();
    let b = provider.bind(&route, &flag).unwrap();
    g.bind(b, provider.generation).unwrap();
    g.evaluate(&route, provider.generation, &flag).unwrap();
    assert!(g.view(ticket, 0).is_err());
    drop(g);
    drop(provider);
    drop(bank);
    drop(ops);
    api.close().unwrap();
}
#[test]
fn native_in_graph_cancellation_keeps_leases_until_completion() {
    let api = Api::load().unwrap();
    let ops = Ops::new(&api).unwrap();
    let bank = ops.bank().unwrap();
    let mut provider = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let (route, _, _) = ops.routing_only(0, 1, &flag).unwrap();
    let b = provider.bind(&route, &flag).unwrap();
    let mut h = TestHook::new(&api, flag.clone());
    h.cancel_inside = true;
    let mut g = Graph::construct(&ops, bank.clone(), Some(h)).unwrap();
    g.bind(b, provider.generation).unwrap();
    let calls = api.calls();
    assert!(g.evaluate(&route, provider.generation, &flag).is_err());
    assert!(flag.load(Ordering::Acquire));
    assert_eq!(api.calls(), calls + 1);
    assert_eq!(g.binding.as_ref().unwrap().leases.len(), 24);
    assert!(g.ticket().is_err());
    flag.store(false, Ordering::Release);
    assert!(g.evaluate(&route, provider.generation, &flag).is_err());
    drop(g);
    assert_eq!(api.contexts.get(), 0);
    drop(provider);
    drop(bank);
    drop(ops);
    api.close().unwrap();
}
#[test]
fn cache_eviction_and_provider_shutdown_while_cpu_callback_is_active() {
    let api = Api::load().unwrap();
    let ops = Ops::new(&api).unwrap();
    let bank = ops.bank().unwrap();
    let mut provider = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let (route, _, _) = ops.routing_only(0, 1, &flag).unwrap();
    let b = provider.bind(&route, &flag).unwrap();
    let generation = provider.generation;
    let gate = Arc::new((Mutex::new((false, false)), Condvar::new()));
    let mut h = TestHook::new(&api, flag.clone());
    h.gate = Some(gate.clone());
    let mut g = Graph::construct(&ops, bank.clone(), Some(h)).unwrap();
    #[cfg(feature = "workspace-reuse")]
    {
        g.backend = Some(workspace::Backend::new(&api).unwrap());
    }
    g.bind(b, generation).unwrap();
    let worker = std::thread::spawn(move || {
        let state = gate.0.lock().unwrap();
        let (state, timeout) = gate
            .1
            .wait_timeout_while(state, std::time::Duration::from_secs(2), |s| !s.0)
            .unwrap();
        assert!(!timeout.timed_out() && state.0);
        drop(state);
        let result = provider
            .cache
            .request(study::key(0, 0, 0), crate::Kind::Demand);
        assert_eq!(result, Err(crate::Error::LeasedBudget));
        let weak = Arc::downgrade(&provider.bank);
        drop(provider);
        assert!(weak.upgrade().is_some());
        let mut state = gate.0.lock().unwrap();
        state.1 = true;
        gate.1.notify_all();
    });
    let (out, _) = g.evaluate(&route, generation, &flag).unwrap();
    worker.join().unwrap();
    assert_eq!(out.len(), 6);
    assert_eq!(g.binding.as_ref().unwrap().leases.len(), 24);
    drop(g);
    drop(bank);
    drop(ops);
    api.close().unwrap();
}
#[test]
fn cancellation_before_evaluation_and_injected_result_failure_fail_closed() {
    let api = Api::load().unwrap();
    let ops = Ops::new(&api).unwrap();
    let bank = ops.bank().unwrap();
    let mut provider = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let (route, _, _) = ops.routing_only(0, 1, &flag).unwrap();
    let b = provider.bind(&route, &flag).unwrap();
    let h = TestHook::new(&api, flag.clone());
    h.fail_result.store(true, Ordering::Release);
    let mut g = Graph::construct(&ops, bank.clone(), Some(h)).unwrap();
    g.bind(b, provider.generation).unwrap();
    let before = api.calls();
    flag.store(true, Ordering::Release);
    assert!(g.evaluate(&route, provider.generation, &flag).is_err());
    assert_eq!(api.calls(), before);
    flag.store(false, Ordering::Release);
    assert!(g.evaluate(&route, provider.generation, &flag).is_err());
    assert_eq!(api.calls(), before + 1);
    assert_eq!(g.state, State::Failed);
    assert!(g.ticket().is_err());
    drop(g);
    drop(provider);
    drop(bank);
    drop(ops);
    api.close().unwrap();
}
#[test]
fn source_worker_failure_drains_without_evaluating_graph() {
    use crate::{Cache, Error, ExpertId, ExpertSource, LoadResult, Lru, Mode};
    use std::collections::BTreeMap;
    struct Failure(Arc<Bank>);
    impl ExpertSource for Failure {
        fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
            &self.0.sizes
        }
        fn load(&self, _: ExpertId, _: &mut [u8], _: &AtomicBool) -> LoadResult {
            LoadResult {
                completed: 0,
                error: Some(Error::Worker),
            }
        }
    }
    let api = Api::load().unwrap();
    let ops = Ops::new(&api).unwrap();
    let bank = ops.bank().unwrap();
    let mut p = Provider::new(bank.clone(), CACHE_BYTES).unwrap();
    let flag = AtomicBool::new(false);
    let (route, _, _) = ops.routing_only(0, 1, &flag).unwrap();
    p.cache = Cache::with_source(
        Arc::new(Failure(bank.clone())),
        CACHE_BYTES,
        2,
        2,
        Mode::Cache,
        Box::new(Lru),
    )
    .unwrap();
    let calls = api.calls();
    assert!(p.bind(&route, &flag).is_err());
    assert_eq!(p.cache.outstanding(), 0);
    assert_eq!(api.calls(), calls);
    drop(p);
    drop(bank);
    drop(ops);
    api.close().unwrap();
}
