//! Two fixed synthetic mixed-quantization FFNs, native CPU execution only.
use super::*;
use crate::ffn_study::{self as study, Adapter, Bank, Bundle, Projection, ARENA};
use crate::gguf_manifest::layout;
use crate::ExpertId;
use std::alloc::{alloc_zeroed, dealloc, Layout};
#[repr(C)]
struct CpuTraits {
    from_float: Ptr,
    vec_dot: Ptr,
    vec_type: i32,
    nrows: i64,
}
struct Row {
    ptr: std::ptr::NonNull<u8>,
    layout: Layout,
}
impl Row {
    fn new(n: usize) -> Result<Self, String> {
        if !(144..=1152).contains(&n) {
            return Err("fixed row staging bound".into());
        }
        let layout = Layout::from_size_align(n, 32).map_err(|e| e.to_string())?;
        let ptr =
            std::ptr::NonNull::new(unsafe { alloc_zeroed(layout) }).ok_or("aligned allocation")?;
        Ok(Self { ptr, layout })
    }
    fn bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.layout.size()) }
    }
}
impl Drop for Row {
    fn drop(&mut self) {
        unsafe { dealloc(self.ptr.as_ptr(), self.layout) }
    }
}
pub(crate) struct Native<'a> {
    api: &'a Api,
    q4: unsafe extern "C" fn(*const f32, Ptr, i64),
    q6: unsafe extern "C" fn(*const f32, Ptr, i64),
    dq6: unsafe extern "C" fn(Ptr, *mut f32, i64),
    swiglu: Binary,
    pub properties: Value,
}
impl<'a> Native<'a> {
    pub fn new(api: &'a Api) -> Result<Self, String> {
        let base = &api._modules[1];
        let cpu = &api._modules[0];
        macro_rules! s {
            ($m:ident,$n:literal,$t:ty) => {
                unsafe { $m.symbol::<$t>(concat!($n, "\0").as_bytes())? }
            };
        }
        let block = s!(base, "ggml_blck_size", unsafe extern "C" fn(i32) -> i64);
        let bytes = s!(base, "ggml_type_size", unsafe extern "C" fn(i32) -> usize);
        let row = s!(
            base,
            "ggml_row_size",
            unsafe extern "C" fn(i32, i64) -> usize
        );
        let traits = s!(
            cpu,
            "ggml_get_type_traits_cpu",
            unsafe extern "C" fn(i32) -> *const CpuTraits
        );
        for (kind, b) in [(12, 144), (14, 210)] {
            if unsafe { block(kind) } != 256 || unsafe { bytes(kind) } != b {
                return Err("native mixed block properties".into());
            }
            for width in [256, 512, 1024, 2048] {
                if unsafe { row(kind, width) } != width as usize / 256 * b {
                    return Err("native row layout".into());
                }
            }
            let t = unsafe { traits(kind) };
            if t.is_null() {
                return Err("CPU type unsupported".into());
            }
            let t = unsafe { &*t };
            if t.vec_dot.is_null() || t.vec_type != 15 || t.nrows != 1 {
                return Err("CPU quantized-dot contract".into());
            }
        }
        Ok(Self {
            api,
            q4: s!(
                base,
                "quantize_row_q4_K_ref",
                unsafe extern "C" fn(*const f32, Ptr, i64)
            ),
            q6: s!(
                base,
                "quantize_row_q6_K_ref",
                unsafe extern "C" fn(*const f32, Ptr, i64)
            ),
            dq6: s!(
                base,
                "dequantize_row_q6_K",
                unsafe extern "C" fn(Ptr, *mut f32, i64)
            ),
            swiglu: s!(base, "ggml_swiglu_split", Binary),
            properties: json!({"q4_type":12,"q6_type":14,"block_values":256,"q4_block_bytes":144,"q6_block_bytes":210,"q6_scale_offset":208,"cpu_dot_input_type":15,"native_quantizers":true,"product_operator":"ggml_swiglu_split","silu_capture":"separate diagnostic, not a de-fused replacement"}),
        })
    }
    pub fn bank(&self, d: usize, f: usize) -> Result<Arc<Bank>, String> {
        if ![(512, 256), (2048, 1024)].contains(&(d, f)) {
            return Err("fixed dimensions only".into());
        }
        // The complete allocation plan precedes all weight allocations.
        let total = (d * f / 256) * (144 * 2 + 210);
        if total * 2 + ARENA + 8 * 1024 * 1024 + 65536 > study::LIMIT {
            return Err("allocation plan".into());
        }
        let mut projections = Vec::with_capacity(3);
        for role in 0..3 {
            let (width, rows, kind) = if role == 2 { (f, d, 14) } else { (d, f, 12) };
            let g = layout::geometry(kind, &[width as u64, rows as u64, 1])?;
            let staging = Row::new(g.strides[1] as usize)?;
            let mut packed = Vec::with_capacity(g.bytes as usize);
            let mut values = vec![0f32; width];
            for r in 0..rows {
                for (c, v) in values.iter_mut().enumerate() {
                    *v = (((3 * 17 + role * 31 + r * 13 + c * 7 + (c / 256) * 19) % 101) as f32
                        - 50.0)
                        / 128.0
                        + (c % 8) as f32 / 1024.0;
                }
                unsafe {
                    (if kind == 12 { self.q4 } else { self.q6 })(
                        values.as_ptr(),
                        staging.ptr.as_ptr().cast(),
                        width as i64,
                    );
                }
                study::validate_blocks(kind, staging.bytes())?;
                if role == 2 && r == 0 {
                    let mut reconstructed = vec![0f32; width];
                    unsafe {
                        (self.dq6)(
                            staging.ptr.as_ptr().cast(),
                            reconstructed.as_mut_ptr(),
                            width as i64,
                        );
                    }
                    if reconstructed.iter().any(|x| !x.is_finite()) {
                        return Err("native Q6_K dequantization diagnostic".into());
                    }
                }
                packed.extend_from_slice(staging.bytes());
            }
            let digest = study::hash(&packed);
            projections.push(Projection {
                role,
                kind,
                dims: [width as u64, rows as u64, 1],
                bytes: packed.into(),
                digest,
            });
        }
        let bank = Arc::new(Bank {
            d,
            f,
            original: ExpertId { layer: 0, index: 3 },
            projections,
        });
        bank.plan()?;
        Ok(bank)
    }
    pub fn compute(
        &self,
        bank: &Bank,
        bundle: Option<&Bundle>,
        pattern: usize,
        tokens: usize,
        threads: i32,
        cancel: &AtomicBool,
    ) -> Result<Snapshot, String> {
        bank.plan()?;
        if pattern > 2
            || ![1, 2].contains(&tokens)
            || ![1, 4].contains(&threads)
            || cancel.load(Ordering::Acquire)
        {
            return Err("invalid/cancelled evaluation".into());
        }
        if let Some(b) = bundle {
            b.check(bank)?;
        }
        let api = self.api;
        let ctx = unsafe {
            (api.init)(Init {
                bytes: ARENA,
                buffer: ptr::null_mut(),
                no_alloc: false,
            })
        };
        if ctx.is_null() {
            return Err("arena unavailable".into());
        }
        api.contexts.set(api.contexts.get() + 1);
        let context = Context { api, ptr: ctx };
        let mut weights = Vec::with_capacity(3);
        let mut copies = 0;
        for p in &bank.projections {
            let t =
                unsafe { (api.new3)(ctx, p.kind as i32, p.dims[0] as i64, p.dims[1] as i64, 1) };
            let prefix = api.prefix(t)?;
            let g = layout::geometry(p.kind, &p.dims)?;
            if prefix.kind != p.kind as i32
                || prefix.ne != [p.dims[0] as i64, p.dims[1] as i64, 1, 1]
                || prefix.nb.map(|x| x as u64) != g.strides
                || unsafe { (api.nbytes)(t) } != p.bytes.len()
            {
                return Err("native quantized shape/stride".into());
            }
            let dst = unsafe { (api.data)(t) }.cast::<u8>();
            if dst.is_null() || dst as usize % 16 != 0 {
                return Err("native weight alignment".into());
            }
            let mut at = 0;
            if let Some(b) = bundle {
                for bytes in b.regions(p.role) {
                    let end = at + bytes.len();
                    if end > p.bytes.len() {
                        return Err("fragment overflow".into());
                    }
                    unsafe {
                        ptr::copy_nonoverlapping(bytes.as_ptr(), dst.add(at), bytes.len());
                    }
                    at = end;
                    copies += 1;
                }
            } else {
                unsafe {
                    ptr::copy_nonoverlapping(p.bytes.as_ptr(), dst, p.bytes.len());
                }
                at = p.bytes.len();
                copies += 1;
            }
            if at != p.bytes.len()
                || unsafe { std::slice::from_raw_parts(dst, at) } != p.bytes.as_ref()
            {
                return Err("native packed weights differ".into());
            }
            weights.push(t);
        }
        let x = unsafe { (api.new3)(ctx, F32, bank.d as i64, 1, tokens as i64) };
        let xp = api
            .check(x, F32, [bank.d as i64, 1, tokens as i64, 1])?
            .cast::<f32>();
        for i in 0..bank.d * tokens {
            let value = match pattern {
                0 => ((i * 5 + 3) % 31) as f32 / 128.0 - 15.0 / 128.0,
                1 => {
                    if i % 2 == 0 {
                        0.0625
                    } else {
                        -0.125
                    }
                }
                _ => 0.0,
            };
            unsafe {
                xp.add(i).write(value);
            }
        }
        let ids = unsafe { (api.new2)(ctx, I32, 1, tokens as i64) };
        let ip = api.check(ids, I32, [1, tokens as i64, 1, 1])?.cast::<i32>();
        for i in 0..tokens {
            unsafe {
                ip.add(i).write(0);
            }
        }
        let up = unsafe { (api.mmid)(ctx, weights[1], x, ids) };
        let gate = unsafe { (api.mmid)(ctx, weights[0], x, ids) };
        let silu = unsafe { (api.silu)(ctx, gate) };
        let product = unsafe { (self.swiglu)(ctx, gate, up) };
        let down = unsafe { (api.mmid)(ctx, weights[2], product, ids) };
        let stages = [gate, up, silu, product, down];
        for (i, &t) in stages.iter().enumerate() {
            api.check(
                t,
                F32,
                [
                    if i == 4 { bank.d } else { bank.f } as i64,
                    1,
                    tokens as i64,
                    1,
                ],
            )?;
        }
        let graph = unsafe { (api.graph)(ctx, 64, false) };
        if graph.is_null() {
            return Err("graph allocation".into());
        }
        unsafe {
            (api.expand)(graph, down);
            // Diagnostic only: native production FFN uses fused SwiGLU above.
            (api.expand)(graph, silu);
        }
        let used_before = unsafe { (api.used)(ctx) };
        if used_before > ARENA - 1024 * 1024 {
            return Err("scratch reserve".into());
        }
        #[cfg(test)]
        if api.cancel_at_boundary.get() {
            cancel.store(true, Ordering::Release);
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before CPU graph".into());
        }
        api.calls.set(api.calls.get() + 1);
        let start = Instant::now();
        let status = unsafe { (api.compute)(ctx, graph, threads) };
        let cpu_ns = start.elapsed().as_nanos();
        if status != 0 || cancel.load(Ordering::Acquire) {
            return Err("CPU failed/cancelled result suppressed".into());
        }
        if let Some(b) = bundle {
            b.check(bank)?;
        }
        for (p, &t) in bank.projections.iter().zip(&weights) {
            let bytes =
                unsafe { std::slice::from_raw_parts((api.data)(t).cast::<u8>(), p.bytes.len()) };
            if bytes != p.bytes.as_ref() {
                return Err("weights changed during CPU graph".into());
            }
        }
        let mut output = Vec::with_capacity(5);
        for (i, &t) in stages.iter().enumerate() {
            let len = if i == 4 { bank.d } else { bank.f } * tokens;
            let data =
                unsafe { std::slice::from_raw_parts((api.data)(t).cast::<f32>(), len) }.to_vec();
            if data.iter().any(|v| !v.is_finite()) {
                return Err("nonfinite FFN output".into());
            }
            output.push(data);
        }
        let used_after = unsafe { (api.used)(ctx) };
        let layouts = weights
            .iter()
            .map(|&t| api.tensor_info(t))
            .collect::<Result<Vec<_>, _>>()?;
        drop(context);
        Ok(Snapshot {
            output,
            metrics: json!({"arena_capacity":ARENA,"arena_used_before":used_before,"arena_used_after":used_after,"scratch_work_delta":used_after-used_before,"copy_bytes":bank.total(),"copy_calls":copies,"cpu_ns":cpu_ns,"layouts":layouts,"fragment_leases":bundle.map_or(0,|b|b.count()),"output_shapes":[[bank.f,1,tokens,1],[bank.f,1,tokens,1],[bank.f,1,tokens,1],[bank.f,1,tokens,1],[bank.d,1,tokens,1]],"original_layer":0,"original_expert":3,"temporary_slot":0}),
        })
    }
}
pub(crate) struct Snapshot {
    pub output: Vec<Vec<f32>>,
    pub metrics: Value,
}
pub fn run() -> Result<Value, String> {
    let api = Api::load()?;
    let native = Native::new(&api)?;
    let cancel = AtomicBool::new(false);
    let mut rows = Vec::with_capacity(24);
    let mut banks = Vec::with_capacity(2);
    for (d, f) in [(512, 256), (2048, 1024)] {
        let bank = native.bank(d, f)?;
        let mut cache = Adapter::new(bank.clone(), bank.total())?;
        for pattern in 0..3 {
            for tokens in [1, 2] {
                for threads in [1, 4] {
                    let reference =
                        native.compute(&bank, None, pattern, tokens, threads, &cancel)?;
                    let bundle = cache.acquire(&cancel)?;
                    let candidate =
                        native.compute(&bank, Some(&bundle), pattern, tokens, threads, &cancel)?;
                    let comparisons = reference
                        .output
                        .iter()
                        .zip(&candidate.output)
                        .map(|(a, b)| crate::q4k_parity::errors(a, b))
                        .collect::<Result<Vec<_>, _>>()?;
                    if comparisons.iter().any(|v| v["bit_exact"] != true) {
                        return Err("mixed FFN parity mismatch".into());
                    }
                    let digests = |s: &Snapshot| {
                        s.output
                            .iter()
                            .map(|v| {
                                study::hex(&study::hash(
                                    &v.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>(),
                                ))
                            })
                            .collect::<Vec<_>>()
                    };
                    rows.push(json!({"d":d,"f":f,"pattern":pattern,"tokens":tokens,"threads":threads,"stages":["gate","up","silu","product","down"],"comparison":comparisons,"reference":reference.metrics,"candidate":candidate.metrics,"reference_stage_hashes":digests(&reference),"candidate_stage_hashes":digests(&candidate),"first_case_reference_outputs":if pattern==0&&tokens==1&&threads==1{json!(reference.output)}else{Value::Null}}));
                    drop(bundle);
                }
            }
        }
        let s = cache.cache.stats();
        banks.push(json!({"d":d,"f":f,"backing_bytes":bank.total(),"named_plan_bytes":bank.plan()?,"cache_peak":s.peak_payload_bytes,"peak_pending_reservations":cache.peak_pending,"max_outstanding":s.peak_outstanding,"hits":s.hits,"misses":s.misses,"source_transfer_bytes":s.bytes_transferred,"outstanding_end":cache.cache.outstanding(),"projection_hashes":bank.projections.iter().map(|p|study::hex(&p.digest)).collect::<Vec<_>>()}));
        drop(cache);
    }
    let report = json!({"native":api.identity(),"quantization":native.properties,"banks":banks,"cases":rows,"cpu_graphs":api.calls(),"real_weight_reads":0});
    drop(native);
    api.close()?;
    Ok(report)
}
