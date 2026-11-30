//! Pinned public C ABI, synthetic staged routing. No model APIs or GPU scheduler.
#[cfg(feature = "graph-boundary")]
pub(crate) mod boundary;
#[cfg(feature = "native-seam")]
pub(crate) mod seam;
use super::*;
use crate::exact_routing::{
    self as study, Bank, Binding, Projection, Provider, Route, ARENA, CACHE_BYTES, D, E, EXPERT, K,
    LENGTHS,
};
use crate::ffn_study::{hash, validate_blocks};
use std::collections::BTreeMap;
struct Ops<'a> {
    api: &'a Api,
    mm: Binary,
    softmax: Unary,
    top: unsafe extern "C" fn(Ptr, Ptr, i32) -> Ptr,
    reshape: unsafe extern "C" fn(Ptr, Ptr, i64, i64, i64) -> Ptr,
    rows: Binary,
    swiglu: Binary,
    q4: unsafe extern "C" fn(*const f32, Ptr, i64),
    q6: unsafe extern "C" fn(*const f32, Ptr, i64),
}
impl<'a> Ops<'a> {
    fn new(api: &'a Api) -> Result<Self, String> {
        // Also verify native block sizes, row sizes and CPU quantized-dot traits.
        let _properties = super::mixed_ffn::Native::new(api)?;
        let b = &api._modules[1];
        macro_rules! s {
            ($n:literal,$t:ty) => {
                unsafe { b.symbol::<$t>(concat!($n, "\0").as_bytes())? }
            };
        }
        Ok(Self {
            api,
            mm: s!("ggml_mul_mat", Binary),
            softmax: s!("ggml_soft_max", Unary),
            top: s!(
                "ggml_argsort_top_k",
                unsafe extern "C" fn(Ptr, Ptr, i32) -> Ptr
            ),
            reshape: s!(
                "ggml_reshape_3d",
                unsafe extern "C" fn(Ptr, Ptr, i64, i64, i64) -> Ptr
            ),
            rows: s!("ggml_get_rows", Binary),
            swiglu: s!("ggml_swiglu_split", Binary),
            q4: s!(
                "quantize_row_q4_K_ref",
                unsafe extern "C" fn(*const f32, Ptr, i64)
            ),
            q6: s!(
                "quantize_row_q6_K_ref",
                unsafe extern "C" fn(*const f32, Ptr, i64)
            ),
        })
    }
    fn context(&self, bytes: usize) -> Result<Context<'a>, String> {
        if ![1048576, ARENA].contains(&bytes) {
            return Err("fixed arena plan".into());
        }
        let ptr = unsafe {
            (self.api.init)(Init {
                bytes,
                buffer: ptr::null_mut(),
                no_alloc: false,
            })
        };
        if ptr.is_null() {
            return Err("native context".into());
        }
        self.api.contexts.set(self.api.contexts.get() + 1);
        Ok(Context { api: self.api, ptr })
    }
    pub(crate) fn bank(&self) -> Result<Arc<Bank>, String> {
        study::plan()?;
        let context = self.context(1048576)?;
        let c = context.ptr;
        let api = self.api;
        let mut parts = Vec::with_capacity(E * 3);
        let mut sizes = BTreeMap::new();
        let model_identity = hash(b"horizon synthetic olmoe native-seam fixture v2");
        let row = unsafe { (api.new2)(c, 14, D as i64, 1) };
        let p = unsafe { (api.data)(row) };
        if p.is_null() || p as usize % 16 != 0 {
            return Err("aligned row staging".into());
        }
        for expert in 0..E {
            for role in 0..3 {
                let mut values = [0f32; D];
                let mut bytes = Vec::with_capacity(LENGTHS[role]);
                for r in 0..D {
                    for (col, v) in values.iter_mut().enumerate() {
                        *v = (((expert * 19 + role * 31 + r * 13 + col * 7) % 101) as f32 - 50.)
                            / 256.;
                    }
                    unsafe {
                        (if role == 2 { self.q6 } else { self.q4 })(values.as_ptr(), p, D as i64);
                    }
                    let n = if role == 2 { 210 } else { 144 };
                    let b = unsafe { std::slice::from_raw_parts(p.cast::<u8>(), n) };
                    validate_blocks(if role == 2 { 14 } else { 12 }, b)?;
                    bytes.extend_from_slice(b);
                }
                let digest = hash(&bytes);
                sizes.insert(study::key(0, expert, role), bytes.len());
                parts.push(Projection {
                    layer: 0,
                    expert,
                    role,
                    model_identity,
                    kind: if role == 2 { 14 } else { 12 },
                    dims: [D as u64, D as u64, 1],
                    bytes: bytes.into(),
                    digest,
                });
            }
        }
        let bank = Arc::new(Bank {
            model_identity,
            layer_count: 1,
            parts,
            sizes,
        });
        bank.check()?;
        Ok(bank)
    }
    fn float(&self, c: Ptr, shape: [i64; 3], values: &[f32]) -> Result<Ptr, String> {
        if shape.iter().any(|&d| d <= 0)
            || shape.iter().product::<i64>() as usize != values.len()
            || values.len() > D * E
        {
            return Err("float input shape bound".into());
        }
        let t = unsafe { (self.api.new3)(c, F32, shape[0], shape[1], shape[2]) };
        let p = self
            .api
            .check(t, F32, [shape[0], shape[1], shape[2], 1])?
            .cast::<f32>();
        unsafe {
            ptr::copy_nonoverlapping(values.as_ptr(), p, values.len());
        }
        Ok(t)
    }
    fn x(case: usize) -> [f32; D] {
        let mut x = [0.; D];
        x[case % 4] = 1.;
        for (i, v) in x.iter_mut().enumerate().skip(4) {
            *v = ((i * 5 + case * 3) % 31) as f32 / 128. - 15. / 128.;
        }
        x
    }
    fn router(&self, c: Ptr, case: usize) -> Result<[Ptr; 5], String> {
        if case > 5 {
            return Err("routing case".into());
        }
        let mut values = vec![0f32; D * E];
        let hot = [53, 7, 41, 2, 60, 19, 33, 11];
        for expert in 0..E {
            for col in 0..4 {
                let rank = (expert * 17 + col * 11) % 64;
                values[expert * D + col] = match case {
                    2 => {
                        if let Some(r) = hot.iter().position(|&e| e == expert) {
                            1. + (8 - r) as f32 / 1048576.
                        } else {
                            -1.
                        }
                    }
                    3 => 0., // exact ties; native IDs are authoritative, not host sorted
                    _ => {
                        if col == 0 {
                            hot.iter()
                                .position(|&e| e == expert)
                                .map_or(-2., |r| 2. - r as f32 / 8.)
                        } else {
                            rank as f32 / 32. - 1.
                        }
                    }
                };
            }
        }
        let w = self.float(c, [D as i64, E as i64, 1], &values)?;
        let x = self.float(c, [D as i64, 1, 1], &Self::x(case))?;
        let logits = unsafe { (self.mm)(c, w, x) };
        self.api.check(logits, F32, [E as i64, 1, 1, 1])?;
        let probs = unsafe { (self.softmax)(c, logits) };
        self.api.check(probs, F32, [E as i64, 1, 1, 1])?;
        let ids = unsafe { (self.top)(c, probs, K as i32) };
        let idp = self.api.prefix(ids)?;
        if idp.kind != I32 || idp.ne != [K as i64, 1, 1, 1] || idp.nb[0] != 4 {
            return Err("native top-k layout".into());
        }
        let p = unsafe { (self.reshape)(c, probs, 1, E as i64, 1) };
        let weights = unsafe { (self.rows)(c, p, ids) };
        self.api.check(weights, F32, [1, K as i64, 1, 1])?;
        Ok([x, logits, probs, ids, weights])
    }
    fn execute(&self, c: Ptr, roots: &[Ptr], cancel: &AtomicBool) -> Result<u128, String> {
        if cancel.load(Ordering::Acquire) {
            return Err("cancel before evaluation".into());
        }
        let g = unsafe { (self.api.graph)(c, 128, false) };
        if g.is_null() {
            return Err("native graph".into());
        }
        for &t in roots {
            unsafe {
                (self.api.expand)(g, t);
            }
        }
        #[cfg(test)]
        if self.api.cancel_at_boundary.get() {
            cancel.store(true, Ordering::Release);
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled at native evaluation barrier".into());
        }
        let begin = Instant::now();
        self.api.calls.set(self.api.calls.get() + 1);
        let status = unsafe { (self.api.compute)(c, g, 1) };
        let ns = begin.elapsed().as_nanos();
        if status != 0 || cancel.load(Ordering::Acquire) {
            return Err("native failure/cancelled publication".into());
        }
        Ok(ns)
    }
    fn capture(&self, t: Ptr) -> Result<Vec<f32>, String> {
        let p = self.api.prefix(t)?;
        if p.kind != F32 || p.ne.iter().product::<i64>() > D as i64 * K as i64 {
            return Err("capture bounds".into());
        }
        let mut v = Vec::with_capacity(p.ne.iter().product::<i64>() as usize);
        for i2 in 0..p.ne[2] {
            for i1 in 0..p.ne[1] {
                for i0 in 0..p.ne[0] {
                    let x = unsafe { (self.api.getf)(t, i0 as i32, i1 as i32, i2 as i32, 0) };
                    if !x.is_finite() {
                        return Err("nonfinite output".into());
                    }
                    v.push(x);
                }
            }
        }
        Ok(v)
    }
    fn route(&self, nodes: [Ptr; 5], case: usize, epoch: u64) -> Result<(Route, Value), String> {
        let mut ids = [0; K];
        for (i, id) in ids.iter_mut().enumerate() {
            *id = unsafe { (self.api.geti)(nodes[3], i as i32, 0, 0, 0) };
        }
        let mut weights = [0.; K];
        weights.copy_from_slice(&self.capture(nodes[4])?);
        let r = Route {
            layer: 0,
            epoch,
            ids,
            weights,
            x: Self::x(case),
        };
        r.check()?;
        Ok((
            r,
            json!({"logits":self.capture(nodes[1])?,"probabilities":self.capture(nodes[2])?,"logit_bits":self.capture(nodes[1])?.into_iter().map(f32::to_bits).collect::<Vec<_>>(),"probability_bits":self.capture(nodes[2])?.into_iter().map(f32::to_bits).collect::<Vec<_>>(),"ids":ids,"weights":weights,"weight_bits":weights.map(f32::to_bits),"layouts":nodes.iter().map(|&p|self.api.tensor_info(p)).collect::<Result<Vec<_>,_>>()?}),
        ))
    }
    fn routing_only(
        &self,
        case: usize,
        epoch: u64,
        cancel: &AtomicBool,
    ) -> Result<(Route, Value, u128), String> {
        let ctx = self.context(1048576)?;
        let nodes = self.router(ctx.ptr, case)?;
        let ns = self.execute(ctx.ptr, &[nodes[4]], cancel)?;
        let (r, j) = self.route(nodes, case, epoch)?;
        Ok((r, j, ns))
    }
    fn reduction_diagnostic(
        &self,
        weighted: &[f32],
        expected: &[f32],
        cancel: &AtomicBool,
    ) -> Result<u128, String> {
        let ctx = self.context(1048576)?;
        let c = ctx.ptr;
        let w = self.float(c, [D as i64, K as i64, 1], weighted)?;
        let mut views = Vec::with_capacity(K);
        for i in 0..K {
            views.push(unsafe { (self.api.view2)(c, w, D as i64, 1, D * K * 4, i * D * 4) });
        }
        let mut sum = views[0];
        for &v in &views[1..] {
            sum = unsafe { (self.api.add)(c, sum, v) };
        }
        let ns = self.execute(c, &[sum], cancel)?;
        if self
            .capture(sum)?
            .iter()
            .map(|v| v.to_bits())
            .ne(expected.iter().map(|v| v.to_bits()))
        {
            return Err("isolated reduction diagnostic diverged".into());
        }
        Ok(ns)
    }
    fn experts(
        &self,
        bank: &Bank,
        case: usize,
        epoch: u64,
        binding: Option<(&Binding, u64)>,
        cancel: &AtomicBool,
    ) -> Result<(Vec<Vec<f32>>, Value, Value), String> {
        bank.check()?;
        if let Some((b, g)) = binding {
            b.check(bank, &b.route, g)?;
        }
        let construction = Instant::now();
        let ctx = self.context(ARENA)?;
        let c = ctx.ptr;
        let api = self.api;
        let count = if binding.is_some() { K } else { E };
        let mut tensors = [ptr::null_mut(); 3];
        let mut copied = 0;
        for role in 0..3 {
            let t = unsafe {
                (api.new3)(
                    c,
                    if role == 2 { 14 } else { 12 },
                    D as i64,
                    D as i64,
                    count as i64,
                )
            };
            let g = crate::gguf_manifest::layout::geometry(
                if role == 2 { 14 } else { 12 },
                &[D as u64, D as u64, count as u64],
            )?;
            let prefix = api.prefix(t)?;
            if prefix.kind != if role == 2 { 14 } else { 12 }
                || prefix.ne != [D as i64, D as i64, count as i64, 1]
                || prefix.nb.map(|x| x as u64) != g.strides
                || unsafe { (api.nbytes)(t) } != LENGTHS[role] * count
            {
                return Err("quantized stack layout".into());
            }
            let dst = unsafe { (api.data)(t) }.cast::<u8>();
            if dst.is_null() || dst as usize % 16 != 0 {
                return Err("weight alignment".into());
            }
            for slot in 0..count {
                let original = binding.map_or(slot, |(b, _)| b.slot_original[slot] as usize);
                let p = &bank.parts[original * 3 + role];
                let bytes =
                    binding.map_or(p.bytes.as_ref(), |(b, _)| b.leases[slot * 3 + role].bytes());
                if bytes != p.bytes.as_ref() {
                    return Err("lease packed bytes".into());
                }
                unsafe {
                    ptr::copy_nonoverlapping(
                        bytes.as_ptr(),
                        dst.add(slot * LENGTHS[role]),
                        bytes.len(),
                    );
                }
                copied += bytes.len();
            }
            tensors[role] = t;
        }
        let (x, ids, weights, route_nodes) = if let Some((b, _)) = binding {
            let x = self.float(c, [D as i64, 1, 1], &b.route.x)?;
            let ids = unsafe { (api.new2)(c, I32, K as i64, 1) };
            let dst = api.check(ids, I32, [K as i64, 1, 1, 1])?.cast::<i32>();
            unsafe {
                ptr::copy_nonoverlapping(b.slots.as_ptr(), dst, K);
            }
            let weights = self.float(c, [1, K as i64, 1], &b.route.weights)?;
            (x, ids, weights, None)
        } else {
            let n = self.router(c, case)?;
            (n[0], n[3], n[4], Some(n))
        };
        let input = unsafe { (self.reshape)(c, x, D as i64, 1, 1) };
        let up = unsafe { (api.mmid)(c, tensors[1], input, ids) };
        let gate = unsafe { (api.mmid)(c, tensors[0], input, ids) };
        let fused = unsafe { (self.swiglu)(c, gate, up) };
        let down = unsafe { (api.mmid)(c, tensors[2], fused, ids) };
        let weighted = unsafe { (api.mul)(c, down, weights) };
        for t in [gate, up, fused, down, weighted] {
            api.check(t, F32, [D as i64, K as i64, 1, 1])?;
        }
        // Same view offsets and LEFT-ASSOCIATED native additions as b12015 graph.
        let mut views = Vec::with_capacity(K);
        for slot in 0..K {
            views.push(unsafe { (api.view2)(c, weighted, D as i64, 1, D * K * 4, slot * D * 4) });
        }
        let mut sum = views[0];
        for &view in &views[1..] {
            sum = unsafe { (api.add)(c, sum, view) };
        }
        api.check(sum, F32, [D as i64, 1, 1, 1])?;
        let construction_ns = construction.elapsed().as_nanos();
        let before = unsafe { (api.used)(c) };
        if before > ARENA - 1048576 {
            return Err("graph scratch reserve".into());
        }
        let ns = self.execute(c, &[sum], cancel)?;
        if let Some((b, g)) = binding {
            b.check(bank, &b.route, g)?;
        }
        // Every native packed expert region must still equal its original source.
        for role in 0..3 {
            let dst = unsafe { (api.data)(tensors[role]) }.cast::<u8>();
            for slot in 0..count {
                let original = binding.map_or(slot, |(b, _)| b.slot_original[slot] as usize);
                let bytes = unsafe {
                    std::slice::from_raw_parts(dst.add(slot * LENGTHS[role]), LENGTHS[role])
                };
                if bytes != bank.parts[original * 3 + role].bytes.as_ref() {
                    return Err("native packed bytes mutated".into());
                }
            }
        }
        let output = [gate, up, fused, down, weighted, sum]
            .into_iter()
            .map(|t| self.capture(t))
            .collect::<Result<Vec<_>, _>>()?;
        let route_json = if let Some(n) = route_nodes {
            self.route(n, case, epoch)?.1
        } else {
            let b = binding.unwrap().0;
            for i in 0..K {
                if unsafe { (api.geti)(ids, i as i32, 0, 0, 0) } != b.slots[i]
                    || unsafe { (api.getf)(weights, 0, i as i32, 0, 0) }.to_bits()
                        != b.route.weights[i].to_bits()
                {
                    return Err("native slot/gate readback mismatch".into());
                }
            }
            json!({"ids":b.route.ids,"weight_bits":b.route.weights.map(f32::to_bits),"slots":b.slots,"slot_original":b.slot_original})
        };
        let metrics = json!({"cpu_ns_inclusive":ns,"construction_ns":construction_ns,"copied_bytes":copied,"arena_capacity":ARENA,"arena_used_before":before,"arena_used_after":unsafe{(api.used)(c)},"layouts":tensors.iter().map(|&t|api.tensor_info(t)).collect::<Result<Vec<_>,_>>()?,"selected_leases":binding.map_or(0,|(b,_)|b.leases.len()),"final_accumulation_ns":Value::Null,"note":"CPU interval includes reduction; standalone reference also includes router; no additive decomposition"});
        Ok((output, route_json, metrics))
    }
}
pub fn run(traced: bool) -> Result<Value, String> {
    let planned = study::plan()?;
    let api = Api::load()?;
    let ops = Ops::new(&api)?;
    let start = Instant::now();
    let bank = ops.bank()?;
    let bank_ns = start.elapsed().as_nanos();
    let trace = traced.then(|| Arc::new(crate::timing::Timing::default()));
    let mut provider = if traced {
        Provider::with_trace(bank.clone(), CACHE_BYTES, trace.clone())?
    } else {
        Provider::new(bank.clone(), CACHE_BYTES)?
    };
    let cancel = AtomicBool::new(false);
    let mut cases = Vec::with_capacity(7);
    for (ordinal, case) in [0, 0, 1, 2, 3, 4, 5].into_iter().enumerate() {
        let case_start = Instant::now();
        let epoch = ordinal as u64 + 1;
        let (reference, reference_route, reference_metrics) =
            ops.experts(&bank, case, epoch, None, &cancel)?;
        let barrier = Instant::now();
        let (route, router_json, router_ns) = ops.routing_only(case, epoch, &cancel)?;
        let readback_and_stage_ns = barrier.elapsed().as_nanos().saturating_sub(router_ns);
        if reference_route["ids"] != router_json["ids"]
            || reference_route["weight_bits"] != router_json["weight_bits"]
            || reference_route["logit_bits"] != router_json["logit_bits"]
            || reference_route["probability_bits"] != router_json["probability_bits"]
        {
            return Err("native staged routing diverged".into());
        }
        let stats = provider.cache.stats();
        let wait = provider.wait_ns;
        let begin = Instant::now();
        let bundle = provider.bind(&route, &cancel)?;
        let bind_ns = begin.elapsed().as_nanos();
        let (candidate, mapping, candidate_metrics) = ops.experts(
            &bank,
            case,
            epoch,
            Some((&bundle, provider.generation)),
            &cancel,
        )?;
        let comparisons = reference
            .iter()
            .zip(&candidate)
            .map(|(a, b)| crate::q4k_parity::errors(a, b))
            .collect::<Result<Vec<_>, _>>()?;
        if comparisons.iter().any(|v| v["bit_exact"] != true) {
            return Err("routed mixture parity mismatch".into());
        }
        let after = provider.cache.stats();
        cases.push(json!({"case":case,"epoch":epoch,"router":router_json,"mapping":mapping,"router_cpu_ns":router_ns,"stage_construction_readback_ns":readback_and_stage_ns,"binding_ns_inclusive":bind_ns,"controller_wait_ns":provider.wait_ns-wait,"hits":after.hits-stats.hits,"misses":after.misses-stats.misses,"evictions":after.evictions-stats.evictions,"reference":reference_metrics,"candidate":candidate_metrics,"comparisons":comparisons,"reference_outputs":reference,"candidate_outputs":candidate,"case_wall_ns":case_start.elapsed().as_nanos()}));
        let reduction_ns = if traced {
            Some(ops.reduction_diagnostic(&candidate[4], &candidate[5], &cancel)?)
        } else {
            None
        };
        cases.last_mut().unwrap()["isolated_reduction_diagnostic_ns"] = json!(reduction_ns);
        drop(bundle);
    }
    let stats = provider.cache.stats();
    let trace_summary=trace.as_ref().map(|t|t.snapshot().into_iter().map(|s|json!({"stage":format!("{:?}",s.stage),"count":s.count,"total_ns":s.total_ns,"max_ns":s.max_ns,"p50_bounds":s.p50,"p95_bounds":s.p95})).collect::<Vec<_>>());
    let report = json!({"native":api.identity(),"profile":"OLMoE Sept2024 semantics: softmax64/top8/no selected renormalization/scale1/post-FFN weights/left fold","d":D,"f":D,"experts":E,"top_k":K,"stages":["gate","up","fused_product","down","weighted","sum"],"cases":cases,"bank_bytes":EXPERT*E,"cache_peak":stats.peak_payload_bytes,"max_outstanding":stats.peak_outstanding,"payload_budget":CACHE_BYTES,"named_plan":planned,"named_ceiling":study::CEILING,"bank_quantization_ns":bank_ns,"cpu_graphs":api.calls(),"outstanding_end":provider.cache.outstanding(),"projection_hashes":bank.parts.iter().map(|p|crate::ffn_study::hex(&p.digest)).collect::<Vec<_>>(),"weights_or_model_reads":0});
    let mut report = report;
    report["native"]["reference_scope"]=json!("Synthetic native 64-expert router and Q4_K/Q6_K FFN mixture; not model inference or a throughput benchmark");
    report["provider_version"] = json!(1);
    report["layer"] = json!(0);
    report["peak_pending_bytes"] = json!(provider.peak_pending_bytes);
    drop(provider);
    report["trace_enabled"] = json!(traced);
    report["trace_summary"] = json!(trace_summary);
    drop(bank);
    drop(ops);
    api.close()?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_at_evaluation_barrier_has_no_native_call_or_context_leak() {
        let api = Api::load().unwrap();
        let ops = Ops::new(&api).unwrap();
        let flag = AtomicBool::new(false);
        api.cancel_at_boundary.set(true);
        assert!(ops.routing_only(0, 1, &flag).is_err());
        assert_eq!(api.calls(), 0);
        assert_eq!(api.contexts.get(), 0);
        drop(ops);
        api.close().unwrap();
    }
}
