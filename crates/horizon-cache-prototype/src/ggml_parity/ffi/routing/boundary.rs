//! Fixed-address ggml-owned weight banks. No external cache pointer binding.
use super::*;
#[cfg(feature = "workspace-reuse")]
mod workspace;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
const CANDIDATE_ARENA: usize = 2 * 1024 * 1024;
const LIMIT: usize = 48 * 1024 * 1024;
const MAX_EVALUATIONS: usize = 16;
static NEXT_GRAPH: AtomicU64 = AtomicU64::new(1);
fn plan() -> Result<usize, String> {
    let n = E
        .checked_mul(EXPERT)
        .and_then(|n| {
            n.checked_add(CACHE_BYTES + ARENA + CANDIDATE_ARENA + 1048576 + 8388608 + 4194304)
        })
        .ok_or("component overflow")?;
    if n > LIMIT {
        return Err("graph boundary component ceiling".into());
    }
    Ok(n)
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Unbound,
    Bound,
    Complete,
    Failed,
}
#[derive(Clone, Copy)]
struct ViewTicket {
    graph: u64,
    generation: u64,
    epoch: u64,
}
type Clear = unsafe extern "C" fn(Ptr);
/// Context and binding both live here; Drop destroys context BEFORE leases.
struct Graph<'o, 'a> {
    ops: &'o Ops<'a>,
    context: Option<Context<'a>>,
    graph: Ptr,
    weights: [Ptr; 3],
    x: Ptr,
    ids: Ptr,
    gates: Ptr,
    stages: [Ptr; 6],
    views: [Ptr; K],
    view_parent: Ptr,
    view_parent_data: usize,
    bank: Arc<Bank>,
    binding: Option<Binding>,
    state: State,
    graph_id: u64,
    edges: bool,
    clear: Clear,
    builds: usize,
    calls: usize,
    bindings: usize,
    stale: Cell<usize>,
    addresses: [usize; 3],
    data_addresses: [usize; 3],
    construction_ns: u128,
    copied: usize,
    context_samples: Vec<(usize, usize)>,
    #[cfg(feature = "workspace-reuse")]
    backend: Option<workspace::Backend>,
    #[cfg(test)]
    hook: Option<Box<TestHook>>,
}
impl<'o, 'a> Graph<'o, 'a> {
    fn new(ops: &'o Ops<'a>, bank: Arc<Bank>) -> Result<Self, String> {
        Self::construct(
            ops,
            bank,
            #[cfg(test)]
            None,
        )
    }
    fn construct(
        ops: &'o Ops<'a>,
        bank: Arc<Bank>,
        #[cfg(test)] hook: Option<Box<TestHook>>,
    ) -> Result<Self, String> {
        plan()?;
        bank.check()?;
        let start = Instant::now();
        let api = ops.api;
        let clear = unsafe { api._modules[1].symbol::<Clear>(b"ggml_graph_clear\0")? };
        let c = unsafe {
            (api.init)(Init {
                bytes: CANDIDATE_ARENA,
                buffer: ptr::null_mut(),
                no_alloc: false,
            })
        };
        if c.is_null() {
            return Err("candidate graph context".into());
        }
        api.contexts.set(api.contexts.get() + 1);
        let context = Context { api, ptr: c };
        let mut weights = [ptr::null_mut(); 3];
        for role in 0..3 {
            let t = unsafe {
                (api.new3)(
                    c,
                    if role == 2 { 14 } else { 12 },
                    D as i64,
                    D as i64,
                    K as i64,
                )
            };
            let p = api.prefix(t)?;
            let geometry = crate::gguf_manifest::layout::geometry(
                if role == 2 { 14 } else { 12 },
                &[D as u64, D as u64, K as u64],
            )?;
            if p.kind != if role == 2 { 14 } else { 12 }
                || p.ne != [D as i64, D as i64, K as i64, 1]
                || p.nb.map(|x| x as u64) != geometry.strides
                || unsafe { (api.nbytes)(t) } != LENGTHS[role] * K
            {
                return Err("fixed native bank descriptor".into());
            }
            let data = unsafe { (api.data)(t) };
            if data.is_null() || data as usize % 16 != 0 {
                return Err("native bank alignment".into());
            }
            weights[role] = t;
        }
        let x = ops.float(c, [D as i64, 1, 1], &[0.; D])?;
        let gates = ops.float(c, [1, K as i64, 1], &[0.; K])?;
        let ids = unsafe { (api.new2)(c, I32, K as i64, 1) };
        api.check(ids, I32, [K as i64, 1, 1, 1])?;
        let up = unsafe { (api.mmid)(c, weights[1], x, ids) };
        let gate = unsafe { (api.mmid)(c, weights[0], x, ids) };
        let fused = unsafe { (ops.swiglu)(c, gate, up) };
        let down = unsafe { (api.mmid)(c, weights[2], fused, ids) };
        let weighted = unsafe { (api.mul)(c, down, gates) };
        for t in [gate, up, fused, down, weighted] {
            api.check(t, F32, [D as i64, K as i64, 1, 1])?;
        }
        // Test-only identity node: proves execution is INSIDE the native graph.
        // It copies valid F32 bytes unchanged; never replaces router/FFN math.
        #[cfg(test)]
        let reduction_input = if let Some(ref h) = hook {
            type Map = unsafe extern "C" fn(
                Ptr,
                Ptr,
                unsafe extern "C" fn(Ptr, Ptr, i32, i32, Ptr),
                i32,
                Ptr,
            ) -> Ptr;
            let map = unsafe { api._modules[1].symbol::<Map>(b"ggml_map_custom1\0")? };
            let t = unsafe {
                map(
                    c,
                    weighted,
                    test_hook,
                    1,
                    (&**h as *const TestHook).cast_mut().cast(),
                )
            };
            api.check(t, F32, [D as i64, K as i64, 1, 1])?;
            t
        } else {
            weighted
        };
        #[cfg(not(test))]
        let reduction_input = weighted;
        let mut views = [ptr::null_mut(); K];
        for (slot, v) in views.iter_mut().enumerate() {
            *v = unsafe { (api.view2)(c, reduction_input, D as i64, 1, D * K * 4, slot * D * 4) };
            let p = api.prefix(*v)?;
            if p.ne != [D as i64, 1, 1, 1] || p.nb[0] != 4 {
                return Err("view descriptor".into());
            }
            let parent = unsafe { (api.data)(reduction_input) }.cast::<u8>();
            if unsafe { (api.data)(*v) } != unsafe { parent.add(slot * D * 4) }.cast() {
                return Err("view parent/offset".into());
            }
        }
        let mut sum = views[0];
        for &v in &views[1..] {
            sum = unsafe { (api.add)(c, sum, v) };
        }
        api.check(sum, F32, [D as i64, 1, 1, 1])?;
        let graph = unsafe { (api.graph)(c, 128, false) };
        if graph.is_null() {
            return Err("graph allocation".into());
        }
        unsafe {
            (api.expand)(graph, sum);
        }
        if unsafe { (api.used)(c) } > CANDIDATE_ARENA - 262144 {
            return Err("graph reserve".into());
        }
        let graph_id = NEXT_GRAPH
            .fetch_update(AtomicOrdering::Relaxed, AtomicOrdering::Relaxed, |n| {
                n.checked_add(1)
            })
            .map_err(|_| "graph epoch overflow")?;
        let addresses = weights.map(|t| t as usize);
        let data_addresses = weights.map(|t| unsafe { (api.data)(t) } as usize);
        Ok(Self {
            ops,
            context: Some(context),
            graph,
            weights,
            x,
            ids,
            gates,
            stages: [gate, up, fused, down, weighted, sum],
            views,
            view_parent: reduction_input,
            view_parent_data: unsafe { (api.data)(reduction_input) } as usize,
            bank,
            binding: None,
            state: State::Unbound,
            graph_id,
            edges: true,
            clear,
            builds: 1,
            calls: 0,
            bindings: 0,
            stale: Cell::new(0),
            addresses,
            data_addresses,
            construction_ns: start.elapsed().as_nanos(),
            copied: 0,
            context_samples: Vec::with_capacity(MAX_EVALUATIONS),
            #[cfg(feature = "workspace-reuse")]
            backend: None,
            #[cfg(test)]
            hook,
        })
    }
    fn ptrs_stable(&self) -> bool {
        let api = self.ops.api;
        self.weights.map(|t| t as usize) == self.addresses
            && self.weights.map(|t| unsafe { (api.data)(t) } as usize) == self.data_addresses
            && unsafe{(api.data)(self.view_parent)} as usize==self.view_parent_data
            && self.views.iter().enumerate().all(|(slot,&v)|unsafe{(api.data)(v)} as usize==self.view_parent_data+slot*D*4)
    }
    fn bind(&mut self, binding: Binding, generation: u64) -> Result<u128, String> {
        if self.binding.is_some() || self.state != State::Unbound {
            return Err("retire completed binding before update".into());
        }
        binding.check(&self.bank, &binding.route, generation)?;
        if !self.ptrs_stable() {
            return Err("native pointer changed".into());
        }
        let start = Instant::now();
        let api = self.ops.api;
        for role in 0..3 {
            let dst = unsafe { (api.data)(self.weights[role]) }.cast::<u8>();
            for slot in 0..K {
                let data = binding.leases[slot * 3 + role].bytes();
                unsafe {
                    ptr::copy_nonoverlapping(
                        data.as_ptr(),
                        dst.add(slot * LENGTHS[role]),
                        data.len(),
                    );
                }
                self.copied += data.len();
            }
        }
        unsafe {
            ptr::copy_nonoverlapping(
                binding.route.x.as_ptr(),
                api.check(self.x, F32, [D as i64, 1, 1, 1])?.cast::<f32>(),
                D,
            );
            ptr::copy_nonoverlapping(
                binding.slots.as_ptr(),
                api.check(self.ids, I32, [K as i64, 1, 1, 1])?.cast::<i32>(),
                K,
            );
            ptr::copy_nonoverlapping(
                binding.route.weights.as_ptr(),
                api.check(self.gates, F32, [1, K as i64, 1, 1])?
                    .cast::<f32>(),
                K,
            );
        }
        self.binding = Some(binding);
        self.state = State::Bound;
        self.bindings += 1;
        Ok(start.elapsed().as_nanos())
    }
    fn check_bound(&self, route: &Route, generation: u64) -> Result<(), String> {
        let b = self
            .binding
            .as_ref()
            .ok_or("unbound graph; stale data must not execute")?;
        b.check(&self.bank, route, generation)?;
        if !self.edges || self.state == State::Failed || !self.ptrs_stable() {
            return Err("graph cleared/failed/pointer mismatch".into());
        }
        let api = self.ops.api;
        for i in 0..K {
            if unsafe { (api.geti)(self.ids, i as i32, 0, 0, 0) } != b.slots[i]
                || unsafe { (api.getf)(self.gates, 0, i as i32, 0, 0) }.to_bits()
                    != route.weights[i].to_bits()
            {
                return Err("stale slot or gate data".into());
            }
        }
        for i in 0..D {
            if unsafe { (api.getf)(self.x, i as i32, 0, 0, 0) }.to_bits() != route.x[i].to_bits() {
                return Err("stale activation data".into());
            }
        }
        for role in 0..3 {
            let dst = unsafe { (api.data)(self.weights[role]) }.cast::<u8>();
            for slot in 0..K {
                let got = unsafe {
                    std::slice::from_raw_parts(dst.add(slot * LENGTHS[role]), LENGTHS[role])
                };
                if got != b.leases[slot * 3 + role].bytes() {
                    return Err("stale/corrupt native weight payload".into());
                }
            }
        }
        Ok(())
    }
    fn evaluate(
        &mut self,
        route: &Route,
        generation: u64,
        cancel: &AtomicBool,
    ) -> Result<(Vec<Vec<f32>>, u128), String> {
        // The convenience API consumes arena work objects on each call in this
        // pinned runtime. Never replay indefinitely or reset a live context.
        if self.calls >= MAX_EVALUATIONS {
            self.state = State::Failed;
            return Err("bounded replay exhausted: destroy and reconstruct context".into());
        }
        if let Err(e) = self.check_bound(route, generation) {
            self.stale.set(self.stale.get() + 1);
            return Err(e);
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancel before graph evaluation".into());
        }
        let api = self.ops.api;
        let c = self.context.as_ref().ok_or("destroyed context")?.ptr;
        let begin = Instant::now();
        api.calls.set(api.calls.get() + 1);
        self.calls += 1;
        let used_before = unsafe { (api.used)(c) };
        #[cfg(feature = "workspace-reuse")]
        let status = if let Some(backend) = self.backend.as_mut() {
            backend.evaluate(self.graph, cancel)
        } else {
            unsafe { (api.compute)(c, self.graph, 1) }
        };
        #[cfg(not(feature = "workspace-reuse"))]
        let status = unsafe { (api.compute)(c, self.graph, 1) };
        let ns = begin.elapsed().as_nanos();
        self.context_samples
            .push((used_before, unsafe { (api.used)(c) }));
        if unsafe { (api.used)(c) } > CANDIDATE_ARENA - 262144 {
            self.state = State::Failed;
            return Err("native work reserve exhausted".into());
        }
        // The graph is never freed/updated during this synchronous native call.
        if status != 0 || cancel.load(Ordering::Acquire) {
            self.state = State::Failed;
            return Err("native evaluation failed or cancelled publication".into());
        }
        #[cfg(test)]
        if self
            .hook
            .as_ref()
            .is_some_and(|h| h.fail_result.load(Ordering::Acquire))
        {
            self.state = State::Failed;
            return Err(
                "injected result failure AFTER native completion, not native status".into(),
            );
        }
        self.check_bound(route, generation)?;
        self.state = State::Complete;
        let output = self
            .stages
            .iter()
            .map(|&t| self.ops.capture(t))
            .collect::<Result<Vec<_>, _>>()?;
        Ok((output, ns))
    }
    fn ticket(&self) -> Result<ViewTicket, String> {
        let b = self.binding.as_ref().ok_or("unbound")?;
        if self.state != State::Complete {
            return Err("view not ready".into());
        }
        Ok(ViewTicket {
            graph: self.graph_id,
            generation: b.generation,
            epoch: b.route.epoch,
        })
    }
    fn view(&self, ticket: ViewTicket, slot: usize) -> Result<Vec<f32>, String> {
        if slot >= K
            || self.state != State::Complete
            || self.binding.as_ref().is_none_or(|b| {
                ticket.graph != self.graph_id
                    || ticket.generation != b.generation
                    || ticket.epoch != b.route.epoch
            })
        {
            self.stale.set(self.stale.get() + 1);
            return Err("stale view ticket".into());
        }
        self.ops.capture(self.views[slot])
    }
    fn retire(&mut self) -> u128 {
        let start = Instant::now();
        self.binding.take();
        self.state = State::Unbound;
        start.elapsed().as_nanos()
    }
    fn clear_edges(&mut self) {
        unsafe {
            (self.clear)(self.graph);
        }
        self.edges = false;
        self.state = if self.binding.is_some() {
            State::Bound
        } else {
            State::Unbound
        };
    }
    fn rebuild_edges(&mut self) {
        unsafe {
            (self.ops.api.expand)(self.graph, self.stages[5]);
        }
        self.edges = true;
        self.builds += 1;
    }
    fn destroy(mut self) -> (u128, u128) {
        let start = Instant::now();
        #[cfg(feature = "workspace-reuse")]
        drop(self.backend.take());
        drop(self.context.take());
        let destroy = start.elapsed().as_nanos();
        let release = self.retire();
        (destroy, release)
    }
}
impl Drop for Graph<'_, '_> {
    fn drop(&mut self) {
        #[cfg(feature = "workspace-reuse")]
        drop(self.backend.take());
        drop(self.context.take());
        drop(self.binding.take());
    }
}

pub fn run() -> Result<Value, String> {
    run_mode(false)
}
#[cfg(feature = "workspace-reuse")]
pub fn run_workspace() -> Result<Value, String> {
    run_mode(true)
}
fn run_mode(reuse: bool) -> Result<Value, String> {
    let named = plan()?
        .checked_add(if reuse { 65536 } else { 0 })
        .ok_or("backend memory plan")?;
    if named > LIMIT {
        return Err("backend exceeds named ceiling".into());
    }
    let api = Api::load()?;
    let ops = Ops::new(&api)?;
    let bank = ops.bank()?;
    let mut provider = Provider::new(bank.clone(), CACHE_BYTES)?;
    let flag = AtomicBool::new(false);
    let mut graph = Graph::new(&ops, bank.clone())?;
    #[cfg(feature = "workspace-reuse")]
    if reuse {
        graph.backend = Some(workspace::Backend::new(&api)?);
    }
    let construction_ns = graph.construction_ns;
    let mut cases = Vec::with_capacity(7);
    let mut previous = None;
    for (ordinal, case) in [0, 0, 1, 2, 3, 4, 5].into_iter().enumerate() {
        let overall = Instant::now();
        let epoch = ordinal as u64 + 1;
        let (reference, reference_route, reference_metrics) =
            ops.experts(&bank, case, epoch, None, &flag)?;
        let (route, router, router_ns) = ops.routing_only(case, epoch, &flag)?;
        if reference_route["logit_bits"] != router["logit_bits"]
            || reference_route["probability_bits"] != router["probability_bits"]
            || reference_route["ids"] != router["ids"]
            || reference_route["weight_bits"] != router["weight_bits"]
        {
            return Err("routing parity".into());
        }
        let cleanup_ns = graph.retire();
        if let Some(ticket) = previous {
            if graph.view(ticket, 0).is_ok() {
                return Err("stale view unexpectedly published".into());
            }
        }
        let before = provider.cache.stats();
        let wait = provider.wait_ns;
        let start = Instant::now();
        let binding = provider.bind(&route, &flag)?;
        let provider_ns = start.elapsed().as_nanos();
        let binding_ns = graph.bind(binding, provider.generation)?;
        if ordinal == 3 {
            graph.clear_edges();
            if graph.evaluate(&route, provider.generation, &flag).is_ok() {
                return Err("cleared graph executed".into());
            }
            graph.rebuild_edges();
        }
        let (candidate, cpu_ns) = graph.evaluate(&route, provider.generation, &flag)?;
        let ticket = graph.ticket()?;
        for slot in 0..K {
            let v = graph.view(ticket, slot)?;
            let expected = &candidate[4][slot * D..(slot + 1) * D];
            if v.iter()
                .map(|v| v.to_bits())
                .ne(expected.iter().map(|v| v.to_bits()))
            {
                return Err("view offset mismatch".into());
            }
        }
        let (replayed, replay_ns) = graph.evaluate(&route, provider.generation, &flag)?;
        let compare = |out: &Vec<Vec<f32>>| {
            reference
                .iter()
                .zip(out)
                .map(|(a, b)| crate::q4k_parity::errors(a, b))
                .collect::<Result<Vec<_>, _>>()
        };
        let comparisons = compare(&candidate)?;
        let replay_comparisons = compare(&replayed)?;
        if comparisons
            .iter()
            .chain(&replay_comparisons)
            .any(|v| v["bit_exact"] != true)
        {
            return Err("graph boundary numerical divergence".into());
        }
        let stats = provider.cache.stats();
        cases.push(json!({"case":case,"epoch":epoch,"router":router,"reference":reference_metrics,"reference_outputs":reference,"candidate_outputs":candidate,"comparison":comparisons,"replay_comparison":replay_comparisons,"router_ns":router_ns,"provider_binding_ns":provider_ns,"materialization_wait_ns_inclusive":provider.wait_ns-wait,"tensor_binding_ns":binding_ns,"graph_compute_ns":cpu_ns,"graph_replay_ns":replay_ns,"completion_fence_extra_ns":Value::Null,"fence_note":"no additional fence call; synchronous return includes CPU completion, internal barrier time unavailable","lease_cleanup_ns":cleanup_ns,"hits":stats.hits-before.hits,"misses":stats.misses-before.misses,"view_pointer_stability":graph.ptrs_stable(),"candidate_arena_used":unsafe{(api.used)(graph.context.as_ref().unwrap().ptr)},"request_ns":overall.elapsed().as_nanos()}));
        previous = Some(ticket);
    }
    let counts = json!({"candidate_context_constructions":1,"graph_builds":graph.builds,"graph_edge_rebuilds":graph.builds-1,"candidate_evaluations":graph.calls,"graph_replays_after_first":graph.calls-1,"tensor_bindings":graph.bindings,"stale_view_or_evaluation_rejections":graph.stale.get(),"quantized_copy_bytes":graph.copied});
    let context_samples = graph.context_samples.clone();
    let last_route = graph
        .binding
        .as_ref()
        .ok_or("missing final binding")?
        .route
        .clone();
    let (destruction_ns, final_cleanup_ns) = graph.destroy();
    // A separate context rebuild at the same final route, after old destruction.
    // No two candidate arenas coexist; this is one observation, not an A/B claim.
    let rebuild_start = Instant::now();
    let mut rebuilt = Graph::new(&ops, bank.clone())?;
    #[cfg(feature = "workspace-reuse")]
    if reuse {
        rebuilt.backend = Some(workspace::Backend::new(&api)?);
    }
    let rebuilt_construction = rebuilt.construction_ns;
    let start = Instant::now();
    let new_binding = provider.bind(&last_route, &flag)?;
    let rebuilt_provider_ns = start.elapsed().as_nanos();
    let rebuilt_binding_ns = rebuilt.bind(new_binding, provider.generation)?;
    let (out, rebuilt_cpu_ns) = rebuilt.evaluate(&last_route, provider.generation, &flag)?;
    let expected = cases.last().ok_or("no case")?["reference_outputs"]
        .as_array()
        .ok_or("reference stages")?;
    let mut rebuild_comparisons = Vec::with_capacity(6);
    for (stage, actual) in expected.iter().zip(&out) {
        let reference = stage
            .as_array()
            .ok_or("reference values")?
            .iter()
            .map(|v| v.as_f64().map(|f| f as f32).ok_or("reference scalar"))
            .collect::<Result<Vec<_>, _>>()?;
        rebuild_comparisons.push(crate::q4k_parity::errors(&reference, actual)?);
    }
    if rebuild_comparisons.len() != 6 || rebuild_comparisons.iter().any(|v| v["bit_exact"] != true)
    {
        return Err("rebuilt candidate mismatch".into());
    }
    let rebuilt_wall_ns = rebuild_start.elapsed().as_nanos();
    let (rebuilt_destroy_ns, rebuilt_cleanup_ns) = rebuilt.destroy();
    let rebuild_metrics = json!({"construction_ns":rebuilt_construction,"provider_binding_ns":rebuilt_provider_ns,"tensor_binding_ns":rebuilt_binding_ns,"cpu_ns":rebuilt_cpu_ns,"wall_ns_inclusive":rebuilt_wall_ns,"destruction_ns":rebuilt_destroy_ns,"lease_cleanup_ns":rebuilt_cleanup_ns,"comparison":rebuild_comparisons,"candidate_contexts_total":2,"edge_builds_total":3,"candidate_evaluations_total":15,"tensor_bindings_total":8});
    let stats = provider.cache.stats();
    let pending = provider.peak_pending_bytes;
    drop(provider);
    drop(bank);
    drop(ops);
    let mut native = api.identity();
    native["reference_scope"] = json!(
        "Synthetic native router, mixed Q4_K/Q6_K graph replay and views; not model inference"
    );
    let report = json!({"native":native,"scope":"Synthetic installed ggml CPU graph lifecycle; NOT patched llama.cpp model graph","cases":cases,"counts":counts,"rebuilt_candidate":rebuild_metrics,"candidate_construction_ns":construction_ns,"graph_destruction_ns":destruction_ns,"final_lease_cleanup_ns":final_cleanup_ns,"component_plan":named,"component_ceiling":LIMIT,"candidate_arena":CANDIDATE_ARENA,"max_evaluations_per_context":MAX_EVALUATIONS,"replay_limit_reason":"observed work-object/context growth in convenience CPU compute; graph clear does not reclaim context allocations","reference_arena":ARENA,"bank_bytes":E*EXPERT,"cache_peak":stats.peak_payload_bytes,"pending_peak":pending,"max_outstanding":stats.peak_outstanding,"cpu_graph_calls":api.calls(),"network_or_weights_read":0,"external_cache_buffer_binding":false,"source_gap":"ggml.c and CPU graph-compute implementation not locally cached; new source review declined. No backend scheduler/abort/threadpool ABI claims."});
    let mut report = report;
    report["backend_workspace_reuse"] = json!(reuse);
    report["context_samples_before_after"] = json!(context_samples);
    #[cfg(feature = "workspace-reuse")]
    {
        report["source_gap"]=json!("V1.9.2A reviewed matching CPU public header/C implementation/backend at a34de8618; exact compiler flags and direct binary cplan layout not independently verified. Uses opaque backend ABI.");
    }
    api.close()?;
    Ok(report)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
use tests::{test_hook, TestHook};
