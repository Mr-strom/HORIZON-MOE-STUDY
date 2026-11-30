//! Fixed real-shape Q4_K projection. Never called by production inference.
use super::*;
use crate::projection_study::{self as study, ProjectionLease, BYTES};
pub(crate) fn compute(
    api: &Api,
    source: &[u8],
    lease: Option<&ProjectionLease>,
    cancel: &AtomicBool,
) -> Result<Value, String> {
    study::structure(source)?;
    if source.len() != BYTES || cancel.load(Ordering::Acquire) {
        return Err("shape/cancellation".into());
    }
    if let Some(l) = lease {
        l.check()?;
    }
    let ctx = unsafe {
        (api.init)(Init {
            bytes: 8 * 1024 * 1024,
            buffer: ptr::null_mut(),
            no_alloc: false,
        })
    };
    if ctx.is_null() {
        return Err("projection arena unavailable".into());
    }
    api.contexts.set(api.contexts.get() + 1);
    let context = Context { api, ptr: ctx };
    let w = unsafe { (api.new3)(ctx, 12, 2048, 1024, 1) };
    let p = api.prefix(w)?;
    if p.kind != 12
        || p.ne != [2048, 1024, 1, 1]
        || p.nb != [144, 1152, BYTES, BYTES]
        || unsafe { (api.nbytes)(w) } != BYTES
    {
        return Err("native projection geometry".into());
    }
    let dst = unsafe { (api.data)(w) }.cast::<u8>();
    if dst.is_null() || dst as usize % 16 != 0 {
        return Err("weight alignment".into());
    }
    let start = Instant::now();
    let mut copied = 0;
    if let Some(l) = lease {
        for b in l.regions() {
            if copied + b.len() > BYTES {
                return Err("gather overflow".into());
            }
            unsafe {
                ptr::copy_nonoverlapping(b.as_ptr(), dst.add(copied), b.len());
            }
            copied += b.len();
        }
    } else {
        unsafe {
            ptr::copy_nonoverlapping(source.as_ptr(), dst, BYTES);
        }
        copied = BYTES;
    }
    if copied != BYTES || unsafe { std::slice::from_raw_parts(dst, BYTES) } != source {
        return Err("packed byte mismatch".into());
    }
    let copy_ns = start.elapsed().as_nanos();
    let x = unsafe { (api.new3)(ctx, F32, 2048, 1, 1) };
    let xp = api.check(x, F32, [2048, 1, 1, 1])?.cast::<f32>();
    for i in 0..2048 {
        unsafe {
            xp.add(i)
                .write(((i * 5 + 3) % 31) as f32 / 128.0 - 15.0 / 128.0);
        }
    }
    let ids = unsafe { (api.new2)(ctx, I32, 1, 1) };
    let ip = api.check(ids, I32, [1, 1, 1, 1])?.cast::<i32>();
    unsafe {
        ip.write(0);
    }
    let y = unsafe { (api.mmid)(ctx, w, x, ids) };
    let yp = api.check(y, F32, [1024, 1, 1, 1])?.cast::<f32>();
    let graph = unsafe { (api.graph)(ctx, 64, false) };
    if graph.is_null() {
        return Err("graph unavailable".into());
    }
    unsafe {
        (api.expand)(graph, y);
    }
    if cancel.load(Ordering::Acquire) {
        return Err("cancelled before compute".into());
    }
    let start = Instant::now();
    let status = unsafe { (api.compute)(ctx, graph, 1) };
    let cpu_ns = start.elapsed().as_nanos();
    if status != 0 || cancel.load(Ordering::Acquire) {
        return Err("CPU failure/cancelled output suppressed".into());
    }
    if unsafe { std::slice::from_raw_parts(dst, BYTES) } != source {
        return Err("native weights mutated".into());
    }
    let output = unsafe { std::slice::from_raw_parts(yp, 1024) }.to_vec();
    if output.iter().any(|v| !v.is_finite()) {
        return Err("nonfinite projection output".into());
    }
    let used = unsafe { (api.used)(ctx) };
    if let Some(l) = lease {
        l.check()?;
    }
    let info = api.tensor_info(w)?;
    drop(context);
    Ok(
        json!({"output":output,"layout":info,"original_layer":0,"original_expert":3,"projection":"gate","temporary_slot":0,"arena_bytes":8388608,"arena_used":used,"copy_bytes":copied,"copy_calls":if lease.is_some(){32}else{1},"copy_ns":copy_ns,"cpu_ns":cpu_ns,"leases_borrowed_through_synchronous_completion":lease.is_some()}),
    )
}
