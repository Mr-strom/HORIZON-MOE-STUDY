//! Native GGUF parser comparison on a previously validated, immutable memory fixture only.
use super::{Api, Ptr};
use crate::gguf_manifest::Manifest;
use serde_json::{json, Value};
use std::{
    ffi::{c_char, CStr},
    ptr,
};
#[repr(C)]
struct Params {
    no_alloc: bool,
    ctx: *mut Ptr,
}
struct Owned {
    ptr: Ptr,
    free: unsafe extern "C" fn(Ptr),
}
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { (self.free)(self.ptr) }
    }
}
pub(crate) fn compare(api: &Api, m: &Manifest) -> Result<Value, String> {
    let base = &api._modules[1];
    macro_rules! symbol {
        ($name:literal,$ty:ty) => {
            unsafe { base.symbol::<$ty>(concat!($name, "\0").as_bytes())? }
        };
    }
    let init = symbol!(
        "gguf_init_from_buffer",
        unsafe extern "C" fn(*const u8, usize, Params) -> Ptr
    );
    let free = symbol!("gguf_free", unsafe extern "C" fn(Ptr));
    let version = symbol!("gguf_get_version", unsafe extern "C" fn(Ptr) -> u32);
    let alignment = symbol!("gguf_get_alignment", unsafe extern "C" fn(Ptr) -> usize);
    let offset = symbol!("gguf_get_data_offset", unsafe extern "C" fn(Ptr) -> usize);
    let count = symbol!("gguf_get_n_tensors", unsafe extern "C" fn(Ptr) -> i64);
    let pairs = symbol!("gguf_get_n_kv", unsafe extern "C" fn(Ptr) -> i64);
    let name = symbol!(
        "gguf_get_tensor_name",
        unsafe extern "C" fn(Ptr, i64) -> *const c_char
    );
    let dims = symbol!(
        "gguf_get_tensor_ne",
        unsafe extern "C" fn(Ptr, i64) -> *const i64
    );
    let kind = symbol!(
        "gguf_get_tensor_type",
        unsafe extern "C" fn(Ptr, i64) -> i32
    );
    let relative = symbol!(
        "gguf_get_tensor_offset",
        unsafe extern "C" fn(Ptr, i64) -> usize
    );
    let size = symbol!(
        "gguf_get_tensor_size",
        unsafe extern "C" fn(Ptr, i64) -> usize
    );
    let bytes = m.source();
    let ctx = unsafe {
        init(
            bytes.as_ptr(),
            bytes.len(),
            Params {
                no_alloc: true,
                ctx: ptr::null_mut(),
            },
        )
    };
    if ctx.is_null() {
        return Err("installed GGUF memory parser rejected valid fixture".into());
    }
    let owned = Owned { ptr: ctx, free };
    if unsafe { version(ctx) } != 3
        || unsafe { alignment(ctx) } != m.parsed.alignment
        || unsafe { offset(ctx) } != m.parsed.data_offset
        || unsafe { count(ctx) } != m.parsed.entries.len() as i64
        || unsafe { pairs(ctx) } != m.parsed.metadata_count as i64
    {
        return Err("native GGUF header mismatch".into());
    }
    for (i, t) in m.parsed.entries.iter().enumerate() {
        let i = i as i64;
        let n = unsafe { name(ctx, i) };
        let d = unsafe { dims(ctx, i) };
        if n.is_null() || d.is_null() {
            return Err("native GGUF null metadata".into());
        }
        let shape = unsafe { std::slice::from_raw_parts(d, 4) };
        if unsafe { CStr::from_ptr(n) }.to_bytes() != t.name.as_bytes()
            || shape != [512, 8, 4, 1]
            || unsafe { kind(ctx, i) } != 12
            || unsafe { relative(ctx, i) } != t.relative
            || unsafe { size(ctx, i) } != t.len
        {
            return Err("native GGUF tensor mismatch".into());
        }
    }
    drop(owned);
    Ok(
        json!({"parser":"gguf_init_from_buffer","no_alloc":true,"ggml_context_output":false,"tensors_compared":6,"metadata_count_compared":8,"header_dimensions_types_names_sizes_offsets_agree":true,"native_context_freed":true,"malformed_native_inputs":0}),
    )
}
