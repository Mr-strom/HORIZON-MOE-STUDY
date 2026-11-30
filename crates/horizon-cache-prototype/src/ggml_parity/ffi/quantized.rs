//! Q4_K extension to the exact-binary V1.8 loader. Existing F32 methods unchanged.
use super::{Api, Context, Init, Ptr, F32, I32};
use crate::q4k_parity::{data::*, Fixture};
use serde_json::{json, Value};
use std::{
    alloc::{alloc_zeroed, dealloc, Layout},
    ffi::{c_char, CStr},
    ptr::{self, NonNull},
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};

pub(crate) const ARENA: usize = 262144;
/// Internal, checked input view only; implementations must retain their leases through compute.
pub(crate) trait BatchView {
    fn check(&self, dataset: &Dataset, fixture: &Fixture) -> Result<(), String>;
    fn originals(&self) -> Vec<usize>;
    fn slots(&self) -> &[i32];
    fn projection(&self, slot: usize, role: usize) -> Result<&[u8], String>;
}
#[repr(C)]
struct CpuTraits {
    from_float: Ptr,
    vec_dot: Ptr,
    vec_type: i32,
    nrows: i64,
}
pub(crate) struct Native<'a> {
    api: &'a Api,
    quantize_fn: unsafe extern "C" fn(*const f32, Ptr, i64),
    dequantize_fn: unsafe extern "C" fn(Ptr, *mut f32, i64),
    validate_fn: unsafe extern "C" fn(i32, Ptr, usize) -> bool,
    pub metadata: Value,
}
struct Aligned {
    data: NonNull<u8>,
    layout: Layout,
}
impl Aligned {
    fn new(len: usize) -> Result<Self, String> {
        if len != PROJECTION_BYTES {
            return Err("fixed quantization allocation only".into());
        }
        let layout = Layout::from_size_align(len, 32).map_err(|e| e.to_string())?;
        let data =
            NonNull::new(unsafe { alloc_zeroed(layout) }).ok_or("aligned allocation failed")?;
        Ok(Self { data, layout })
    }
    fn bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.data.as_ptr(), self.layout.size()) }
    }
}
impl Drop for Aligned {
    fn drop(&mut self) {
        unsafe {
            dealloc(self.data.as_ptr(), self.layout);
        }
    }
}
pub(crate) struct Quantized {
    pub bytes: Vec<u8>,
    pub dequantized: Vec<f32>,
    pub quantize_ns: u128,
    pub dequantize_ns: u128,
}
impl<'a> Native<'a> {
    pub fn new(api: &'a Api) -> Result<Self, String> {
        let base = &api._modules[1];
        let cpu = &api._modules[0];
        macro_rules! s {
            ($m:ident,$name:literal,$t:ty) => {
                unsafe { $m.symbol::<$t>(concat!($name, "\0").as_bytes())? }
            };
        }
        let name = s!(
            base,
            "ggml_type_name",
            unsafe extern "C" fn(i32) -> *const c_char
        );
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
        // Read-only feasibility queries only; never wrap a borrowed buffer here.
        let buffer_type = s!(
            base,
            "ggml_backend_cpu_buffer_type",
            unsafe extern "C" fn() -> Ptr
        );
        let alignment = s!(
            base,
            "ggml_backend_buft_get_alignment",
            unsafe extern "C" fn(Ptr) -> usize
        );
        let buffer = unsafe { buffer_type() };
        let external_alignment = if buffer.is_null() {
            None
        } else {
            Some(unsafe { alignment(buffer) })
        };
        let external_available = unsafe {
            base.symbol::<unsafe extern "C" fn(Ptr, usize) -> Ptr>(
                b"ggml_backend_cpu_buffer_from_ptr\0",
            )
        }
        .is_ok();
        if unsafe { CStr::from_ptr(name(Q4_K)) }.to_bytes() != b"q4_K"
            || unsafe { block(Q4_K) } != 256
            || unsafe { bytes(Q4_K) } != 144
            || unsafe { row(Q4_K, INPUT as i64) } != ROW_BYTES
        {
            return Err("installed Q4_K properties do not match fixture; no fallback".into());
        }
        let t = unsafe { traits(Q4_K) };
        if t.is_null() {
            return Err("CPU Q4_K trait unavailable".into());
        }
        let t = unsafe { &*t };
        if t.vec_dot.is_null()
            || t.vec_type != 15
            || t.nrows != 1
            || unsafe { CStr::from_ptr(name(t.vec_type)) }.to_bytes() != b"q8_K"
        {
            return Err("installed Q4_K CPU dot contract differs".into());
        }
        Ok(Self {
            api,
            quantize_fn: s!(
                base,
                "quantize_row_q4_K_ref",
                unsafe extern "C" fn(*const f32, Ptr, i64)
            ),
            dequantize_fn: s!(
                base,
                "dequantize_row_q4_K",
                unsafe extern "C" fn(Ptr, *mut f32, i64)
            ),
            validate_fn: s!(
                base,
                "ggml_validate_row_data",
                unsafe extern "C" fn(i32, Ptr, usize) -> bool
            ),
            metadata: json!({"ggml_type":Q4_K,"name":"q4_K","block_values":256,"block_bytes":144,
                "row_bytes":ROW_BYTES,"cpu_dot_activation_type":15,"cpu_dot_activation_name":"q8_K","cpu_trait_nrows":t.nrows,
                "quantizer":"quantize_row_q4_K_ref(const float*, block_q4_K*, int64_t)",
                "dequantizer":"dequantize_row_q4_K(const block_q4_K*, float*, int64_t)",
                "backend":"existing ggml-cpu-x64.dll; no backend autoload",
                "external_cpu_buffer_symbol_available":external_available,"external_cpu_buffer_alignment":external_alignment,
                "external_buffer_execution_tested":false}),
        })
    }
    pub fn quantize(&self, values: &[f32]) -> Result<Quantized, String> {
        if values.len() != INPUT * OUTPUT || values.iter().any(|v| !v.is_finite()) {
            return Err("invalid quantizer input rejected before native call".into());
        }
        let buffer = Aligned::new(PROJECTION_BYTES)?;
        let start = Instant::now();
        unsafe {
            (self.quantize_fn)(
                values.as_ptr(),
                buffer.data.as_ptr().cast(),
                values.len() as i64,
            );
        }
        let quantize_ns = start.elapsed().as_nanos();
        // Native-produced data only. Adversarial test payloads never reach this validator.
        if !unsafe { (self.validate_fn)(Q4_K, buffer.data.as_ptr().cast(), PROJECTION_BYTES) } {
            return Err("native quantizer produced invalid Q4_K data".into());
        }
        let mut dequantized = vec![0.0; values.len()];
        let start = Instant::now();
        unsafe {
            (self.dequantize_fn)(
                buffer.data.as_ptr().cast(),
                dequantized.as_mut_ptr(),
                values.len() as i64,
            );
        }
        let dequantize_ns = start.elapsed().as_nanos();
        if dequantized.iter().any(|v| !v.is_finite()) {
            return Err("nonfinite native dequantization".into());
        }
        Ok(Quantized {
            bytes: buffer.bytes().to_vec(),
            dequantized,
            quantize_ns,
            dequantize_ns,
        })
    }
    fn quant_tensor(&self, t: Ptr, n: usize) -> Result<Ptr, String> {
        let p = self.api.prefix(t)?;
        if p.kind != Q4_K
            || p.ne != [INPUT as i64, OUTPUT as i64, n as i64, 1]
            || p.nb
                != [
                    BLOCK_BYTES,
                    ROW_BYTES,
                    PROJECTION_BYTES,
                    n * PROJECTION_BYTES,
                ]
            || !unsafe { (self.api.contiguous)(t) }
            || unsafe { (self.api.nbytes)(t) } != n * PROJECTION_BYTES
        {
            return Err("native quantized shape/stride mismatch".into());
        }
        let data = unsafe { (self.api.data)(t) };
        if data.is_null() || data as usize % 16 != 0 {
            return Err("native quantized alignment mismatch".into());
        }
        Ok(data)
    }
    fn validate_weights(
        &self,
        tensors: &[Ptr],
        dataset: &Dataset,
        originals: &[usize],
        kind: i32,
    ) -> Result<(), String> {
        for (role, &t) in tensors.iter().enumerate() {
            let stride = if kind == Q4_K {
                PROJECTION_BYTES
            } else {
                INPUT * OUTPUT * 4
            };
            let data = unsafe { (self.api.data)(t) }.cast::<u8>();
            for (slot, &original) in originals.iter().enumerate() {
                let actual = unsafe { std::slice::from_raw_parts(data.add(slot * stride), stride) };
                if kind == Q4_K {
                    if actual != dataset.projection(original, role)? {
                        return Err("quantized bytes changed at native boundary".into());
                    }
                } else if digest(actual) != dataset.record(original)?.projections[role].f32_hash {
                    return Err("original F32 weights changed".into());
                }
            }
        }
        Ok(())
    }
    pub fn compute(
        &self,
        dataset: &Dataset,
        f: &Fixture,
        batch: Option<&dyn BatchView>,
        kind: i32,
        threads: i32,
        cancel: &AtomicBool,
    ) -> Result<Snapshot, String> {
        f.validate()?;
        if ![F32, Q4_K].contains(&kind)
            || ![1, 4].contains(&threads)
            || (kind == F32 && batch.is_some())
        {
            return Err("unsupported computation mode".into());
        }
        for e in 0..EXPERTS {
            dataset.record(e)?.validate()?;
        }
        if let Some(b) = batch {
            b.check(dataset, f)?;
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before construction".into());
        }
        let start = Instant::now();
        let ctx = unsafe {
            (self.api.init)(Init {
                bytes: ARENA,
                buffer: ptr::null_mut(),
                no_alloc: false,
            })
        };
        if ctx.is_null() {
            return Err("ggml context unavailable".into());
        }
        self.api.contexts.set(self.api.contexts.get() + 1);
        let context = Context {
            api: self.api,
            ptr: ctx,
        };
        let tokens = f.ids.len() / TOPK;
        let originals: Vec<usize> = batch.map_or_else(|| (0..EXPERTS).collect(), |b| b.originals());
        let n = originals.len();
        let mut tensors = Vec::with_capacity(ROLES);
        let mut copied = 0;
        let mut copy_calls = 0;
        let weight_start = Instant::now();
        for role in 0..ROLES {
            let t = unsafe { (self.api.new3)(ctx, kind, INPUT as i64, OUTPUT as i64, n as i64) };
            let dst = if kind == Q4_K {
                self.quant_tensor(t, n)?
            } else {
                self.api
                    .check(t, F32, [INPUT as i64, OUTPUT as i64, n as i64, 1])?
            };
            for (slot, &original) in originals.iter().enumerate() {
                if kind == Q4_K {
                    let bytes = if let Some(b) = batch {
                        b.projection(slot, role)?
                    } else {
                        dataset.projection(original, role)?
                    };
                    if bytes.len() != PROJECTION_BYTES {
                        return Err("quantized projection length mismatch".into());
                    }
                    unsafe {
                        ptr::copy_nonoverlapping(
                            bytes.as_ptr(),
                            dst.cast::<u8>().add(slot * PROJECTION_BYTES),
                            bytes.len(),
                        );
                    }
                    copied += bytes.len();
                    copy_calls += 1;
                } else {
                    for row in 0..OUTPUT {
                        for col in 0..INPUT {
                            unsafe {
                                dst.cast::<f32>()
                                    .add(slot * INPUT * OUTPUT + row * INPUT + col)
                                    .write(weight(original, role, row, col));
                            }
                        }
                    }
                }
            }
            tensors.push(t);
        }
        let weight_construction_ns = weight_start.elapsed().as_nanos();
        self.validate_weights(&tensors, dataset, &originals, kind)?;
        let x = unsafe { (self.api.new3)(ctx, F32, INPUT as i64, 1, tokens as i64) };
        let xp = self
            .api
            .check(x, F32, [INPUT as i64, 1, tokens as i64, 1])?
            .cast::<f32>();
        unsafe {
            ptr::copy_nonoverlapping(f.x.as_ptr(), xp, f.x.len());
        }
        let ids = unsafe { (self.api.new2)(ctx, I32, TOPK as i64, tokens as i64) };
        let ip = self
            .api
            .check(ids, I32, [TOPK as i64, tokens as i64, 1, 1])?
            .cast::<i32>();
        let id_values = batch.map_or(f.ids.as_slice(), |b| b.slots());
        unsafe {
            ptr::copy_nonoverlapping(id_values.as_ptr(), ip, id_values.len());
        }
        let weights = unsafe { (self.api.new3)(ctx, F32, 1, TOPK as i64, tokens as i64) };
        let wp = self
            .api
            .check(weights, F32, [1, TOPK as i64, tokens as i64, 1])?
            .cast::<f32>();
        unsafe {
            ptr::copy_nonoverlapping(f.weights.as_ptr(), wp, f.weights.len());
        }
        let mut actual_ids = Vec::with_capacity(id_values.len());
        let mut gate_bits = Vec::with_capacity(id_values.len());
        for (i, (&id, &weight)) in id_values.iter().zip(&f.weights).enumerate() {
            let actual =
                unsafe { (self.api.geti)(ids, (i % TOPK) as i32, (i / TOPK) as i32, 0, 0) };
            let gate =
                unsafe { (self.api.getf)(weights, 0, (i % TOPK) as i32, (i / TOPK) as i32, 0) };
            if actual != id || gate.to_bits() != weight.to_bits() {
                return Err("route/gate bits changed".into());
            }
            actual_ids.push(actual);
            gate_bits.push(gate.to_bits());
        }
        let graph = unsafe { (self.api.graph)(ctx, 64, false) };
        if graph.is_null() {
            return Err("graph unavailable".into());
        }
        let mut stages = Vec::with_capacity(ROLES * 3);
        for &t in &tensors {
            let raw = unsafe { (self.api.mmid)(ctx, t, x, ids) };
            let weighted = unsafe { (self.api.mul)(ctx, raw, weights) };
            let a = unsafe {
                (self.api.view2)(
                    ctx,
                    weighted,
                    OUTPUT as i64,
                    tokens as i64,
                    OUTPUT * TOPK * 4,
                    0,
                )
            };
            let b = unsafe {
                (self.api.view2)(
                    ctx,
                    weighted,
                    OUTPUT as i64,
                    tokens as i64,
                    OUTPUT * TOPK * 4,
                    OUTPUT * 4,
                )
            };
            let combined = unsafe { (self.api.add)(ctx, a, b) };
            self.api
                .check(raw, F32, [OUTPUT as i64, TOPK as i64, tokens as i64, 1])?;
            self.api.check(
                weighted,
                F32,
                [OUTPUT as i64, TOPK as i64, tokens as i64, 1],
            )?;
            self.api
                .check(combined, F32, [OUTPUT as i64, tokens as i64, 1, 1])?;
            stages.extend([raw, weighted, combined]);
            unsafe {
                (self.api.expand)(graph, combined);
            }
        }
        let used_before = unsafe { (self.api.used)(ctx) };
        if used_before > ARENA - 8192 {
            return Err("fixed graph lacks scratch allowance".into());
        }
        let construction_ns = start.elapsed().as_nanos();
        #[cfg(test)]
        if self.api.cancel_at_boundary.get() {
            cancel.store(true, Ordering::Release);
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before CPU graph".into());
        }
        let cpu_start = Instant::now();
        self.api.calls.set(self.api.calls.get() + 1);
        let status = unsafe { (self.api.compute)(ctx, graph, threads) };
        let cpu_ns = cpu_start.elapsed().as_nanos();
        if status != 0 {
            return Err(format!("native CPU status {status}"));
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled result suppressed".into());
        }
        let used_after = unsafe { (self.api.used)(ctx) };
        self.validate_weights(&tensors, dataset, &originals, kind)?; // Read-only arithmetic must preserve every packed byte.
        let mut outputs = Vec::with_capacity(stages.len());
        let mut output_layouts = Vec::with_capacity(stages.len());
        for &t in &stages {
            let p = self.api.prefix(t)?;
            let len = unsafe { (self.api.nbytes)(t) } / 4;
            let v = unsafe { std::slice::from_raw_parts((self.api.data)(t).cast::<f32>(), len) }
                .to_vec();
            for token in 0..p.ne[2] {
                for slot in 0..p.ne[1] {
                    for col in 0..p.ne[0] {
                        let i = (col + slot * p.ne[0] + token * p.ne[0] * p.ne[1]) as usize;
                        if v[i].to_bits()
                            != unsafe {
                                (self.api.getf)(t, col as i32, slot as i32, token as i32, 0)
                            }
                            .to_bits()
                        {
                            return Err("output accessor mismatch".into());
                        }
                    }
                }
            }
            outputs.push(v);
            output_layouts.push(self.api.tensor_info(t)?);
        }
        if used_after > ARENA {
            return Err("arena exceeded".into());
        }
        let layouts = tensors
            .iter()
            .map(|&t| self.api.tensor_info(t))
            .collect::<Result<Vec<_>, _>>()?;
        let native_tensor_payload = ROLES
            * n
            * if kind == Q4_K {
                PROJECTION_BYTES
            } else {
                INPUT * OUTPUT * 4
            }
            + 2544 * tokens;
        let input_layouts = json!({"activations":self.api.tensor_info(x)?,"ids":self.api.tensor_info(ids)?,"gate_weights":self.api.tensor_info(weights)?});
        let result = Snapshot {
            outputs,
            details: json!({"weight_type":kind,"weight_layouts":layouts,"output_layouts":output_layouts,"input_layouts":input_layouts,
            "actual_ids":actual_ids,"gate_weight_bits":gate_bits,"original_expert_ids":originals,
            "quantized_bytes_preserved_before_after":kind==Q4_K,"cpu_ns":cpu_ns,"construction_ns":construction_ns,
            "weight_construction_ns":weight_construction_ns,"expert_copy_bytes":copied,"expert_copy_calls":copy_calls,
            "gathered_weight_bytes":if batch.is_some(){n*EXPERT_BYTES}else{0},"arena_allocated":ARENA,
            "arena_used_before":used_before,"arena_used_after":used_after,"scratch_and_work_object_delta":used_after-used_before,
            "native_tensor_payload_bytes":native_tensor_payload,"input_copy_bytes":(f.x.len()+f.ids.len()+f.weights.len())*4,
            "output_capture_bytes":ROLES*(2*OUTPUT*TOPK*tokens+OUTPUT*tokens)*4,
            "initialized_original_f32_bytes":if kind==F32{ROLES*n*INPUT*OUTPUT*4}else{0}}),
        };
        drop(context);
        Ok(result)
    }
}
pub(crate) struct Snapshot {
    pub outputs: Vec<Vec<f32>>,
    details: Value,
}
impl Snapshot {
    pub fn errors_against(&self, other: &Self) -> Result<Value, String> {
        if self.outputs.len() != ROLES * 3 || other.outputs.len() != self.outputs.len() {
            return Err("missing projection result".into());
        }
        let mut stats = Vec::with_capacity(self.outputs.len());
        for (i, (a, b)) in self.outputs.iter().zip(&other.outputs).enumerate() {
            let stage = ["projection", "weighted", "combined"][i % 3];
            stats.push(json!({"role":i/3,"stage":stage,"error":crate::q4k_parity::errors(a,b)?}));
        }
        Ok(Value::Array(stats))
    }
    pub fn json(&self) -> Value {
        json!({"outputs":self.outputs,"metrics":self.details})
    }
}
