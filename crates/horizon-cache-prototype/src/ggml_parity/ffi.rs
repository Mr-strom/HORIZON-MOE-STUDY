//! Deliberately small C ABI binding to TWO fixed, hashed, already-installed DLLs.
//! No backend discovery, model API, arbitrary path or downloaded library.
use super::*;
#[cfg(feature = "gguf-manifest")]
pub(crate) mod gguf;
#[cfg(feature = "ffn-study")]
pub(crate) mod mixed_ffn;
#[cfg(feature = "projection-study")]
pub(crate) mod projection;
#[cfg(feature = "q4k-parity")]
pub(crate) mod quantized;
#[cfg(feature = "exact-routing")]
pub(crate) mod routing;
use sha2::{Digest, Sha256};
use std::{
    cell::Cell,
    ffi::{c_char, c_void, CStr},
    fs::File,
    io::Read,
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt},
    path::PathBuf,
    ptr,
    sync::{Mutex, MutexGuard},
};

type Ptr = *mut c_void;
const ARENA_BYTES: usize = 65536;
const F32: i32 = 0;
const I32: i32 = 26;
static LIBRARY_LOCK: Mutex<()> = Mutex::new(());
#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryExW(path: *const u16, file: Ptr, flags: u32) -> Ptr;
    fn FreeLibrary(module: Ptr) -> i32;
    fn GetProcAddress(module: Ptr, name: *const u8) -> Ptr;
    fn GetLastError() -> u32;
    fn GetModuleHandleW(name: *const u16) -> Ptr;
}
#[repr(C)]
struct Init {
    bytes: usize,
    buffer: Ptr,
    no_alloc: bool,
}
// Read-only prefix ONLY; never allocate/mutate/assume the full ggml_tensor size.
// Exact runtime hashes+version+tensor_overhead are checked before first access.
#[repr(C)]
struct TensorPrefix {
    kind: i32,
    buffer: Ptr,
    ne: [i64; 4],
    nb: [usize; 4],
}

struct Module(Ptr);
impl Module {
    fn load(path: &std::path::Path) -> Result<Self, String> {
        let wide: Vec<_> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        // DLL_LOAD_DIR | SYSTEM32: no current-directory or PATH backend search.
        let module = unsafe { LoadLibraryExW(wide.as_ptr(), ptr::null_mut(), 0x1100) };
        if module.is_null() {
            Err(format!("fixed CPU DLL load failed: {}", unsafe {
                GetLastError()
            }))
        } else {
            Ok(Self(module))
        }
    }
    unsafe fn symbol<T: Copy>(&self, name: &'static [u8]) -> Result<T, String> {
        let p = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if p.is_null() || std::mem::size_of::<T>() != std::mem::size_of::<Ptr>() {
            return Err(format!(
                "missing pinned symbol {}",
                String::from_utf8_lossy(name)
            ));
        }
        // Every call site supplies one reviewed extern-C function pointer type.
        Ok(unsafe { std::mem::transmute_copy(&p) })
    }
}
impl Drop for Module {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}
type Binary = unsafe extern "C" fn(Ptr, Ptr, Ptr) -> Ptr;
type Unary = unsafe extern "C" fn(Ptr, Ptr) -> Ptr;
pub(crate) struct Api {
    init: unsafe extern "C" fn(Init) -> Ptr,
    free: unsafe extern "C" fn(Ptr),
    used: unsafe extern "C" fn(Ptr) -> usize,
    new3: unsafe extern "C" fn(Ptr, i32, i64, i64, i64) -> Ptr,
    new2: unsafe extern "C" fn(Ptr, i32, i64, i64) -> Ptr,
    data: unsafe extern "C" fn(Ptr) -> Ptr,
    nbytes: unsafe extern "C" fn(Ptr) -> usize,
    contiguous: unsafe extern "C" fn(Ptr) -> bool,
    mmid: unsafe extern "C" fn(Ptr, Ptr, Ptr, Ptr) -> Ptr,
    silu: Unary,
    mul: Binary,
    add: Binary,
    view2: unsafe extern "C" fn(Ptr, Ptr, i64, i64, usize, usize) -> Ptr,
    graph: unsafe extern "C" fn(Ptr, usize, bool) -> Ptr,
    expand: unsafe extern "C" fn(Ptr, Ptr),
    compute: unsafe extern "C" fn(Ptr, Ptr, i32) -> i32,
    getf: unsafe extern "C" fn(Ptr, i32, i32, i32, i32) -> f32,
    geti: unsafe extern "C" fn(Ptr, i32, i32, i32, i32) -> i32,
    calls: Cell<usize>,
    contexts: Cell<usize>,
    #[cfg(test)]
    pub cancel_at_boundary: Cell<bool>,
    _modules: [Module; 2], // CPU closes before base; contexts borrow Api and close first.
    _files: [File; 2],     // Read-only, deny-write/delete handles pin verified bytes while loaded.
    _guard: MutexGuard<'static, ()>, // Isolate ggml globals from parallel test loads/unloads.
}
fn verified_file(path: &std::path::Path, expected: &str, len: u64) -> Result<File, String> {
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(path)
        .map_err(|e| e.to_string())?;
    if file.metadata().map_err(|e| e.to_string())?.len() != len {
        return Err("pinned DLL length mismatch".into());
    }
    let mut hash = Sha256::new();
    let mut buffer = [0; 8192];
    loop {
        let n = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    if format!("{:x}", hash.finalize()) != expected {
        return Err("pinned DLL SHA-256 mismatch".into());
    }
    Ok(file)
}
impl Api {
    pub fn load() -> Result<Self, String> {
        let guard = LIBRARY_LOCK
            .lock()
            .map_err(|_| "ggml fixture lock poisoned")?;
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../runtimes/llama-b12015")
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let base_path = root.join("ggml-base.dll");
        let cpu_path = root.join("ggml-cpu-x64.dll");
        let base_file = verified_file(
            &base_path,
            "61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e",
            827904,
        )?;
        let cpu_file = verified_file(
            &cpu_path,
            "ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228",
            935936,
        )?;
        let base = Module::load(&base_path)?;
        let cpu = Module::load(&cpu_path)?;
        macro_rules! s {
            ($m:ident,$name:literal,$t:ty) => {
                unsafe { $m.symbol::<$t>(concat!($name, "\0").as_bytes())? }
            };
        }
        let version = s!(
            base,
            "ggml_version",
            unsafe extern "C" fn() -> *const c_char
        );
        let commit = s!(base, "ggml_commit", unsafe extern "C" fn() -> *const c_char);
        let overhead = s!(
            base,
            "ggml_tensor_overhead",
            unsafe extern "C" fn() -> usize
        );
        if unsafe { CStr::from_ptr(version()) }.to_bytes() != b"0.28.0"
            || unsafe { CStr::from_ptr(commit()) }.to_bytes() != b"a34de8618"
            || unsafe { overhead() } != 368
        {
            return Err("pinned ggml ABI identity mismatch".into());
        }
        let cpu_init = s!(cpu, "ggml_cpu_init", unsafe extern "C" fn());
        unsafe {
            cpu_init();
        }
        Ok(Self {
            init: s!(base, "ggml_init", unsafe extern "C" fn(Init) -> Ptr),
            free: s!(base, "ggml_free", unsafe extern "C" fn(Ptr)),
            used: s!(base, "ggml_used_mem", unsafe extern "C" fn(Ptr) -> usize),
            new3: s!(
                base,
                "ggml_new_tensor_3d",
                unsafe extern "C" fn(Ptr, i32, i64, i64, i64) -> Ptr
            ),
            new2: s!(
                base,
                "ggml_new_tensor_2d",
                unsafe extern "C" fn(Ptr, i32, i64, i64) -> Ptr
            ),
            data: s!(base, "ggml_get_data", unsafe extern "C" fn(Ptr) -> Ptr),
            nbytes: s!(base, "ggml_nbytes", unsafe extern "C" fn(Ptr) -> usize),
            contiguous: s!(
                base,
                "ggml_is_contiguous",
                unsafe extern "C" fn(Ptr) -> bool
            ),
            mmid: s!(
                base,
                "ggml_mul_mat_id",
                unsafe extern "C" fn(Ptr, Ptr, Ptr, Ptr) -> Ptr
            ),
            silu: s!(base, "ggml_silu", Unary),
            mul: s!(base, "ggml_mul", Binary),
            add: s!(base, "ggml_add", Binary),
            view2: s!(
                base,
                "ggml_view_2d",
                unsafe extern "C" fn(Ptr, Ptr, i64, i64, usize, usize) -> Ptr
            ),
            graph: s!(
                base,
                "ggml_new_graph_custom",
                unsafe extern "C" fn(Ptr, usize, bool) -> Ptr
            ),
            expand: s!(
                base,
                "ggml_build_forward_expand",
                unsafe extern "C" fn(Ptr, Ptr)
            ),
            compute: s!(
                cpu,
                "ggml_graph_compute_with_ctx",
                unsafe extern "C" fn(Ptr, Ptr, i32) -> i32
            ),
            getf: s!(
                cpu,
                "ggml_get_f32_nd",
                unsafe extern "C" fn(Ptr, i32, i32, i32, i32) -> f32
            ),
            geti: s!(
                cpu,
                "ggml_get_i32_nd",
                unsafe extern "C" fn(Ptr, i32, i32, i32, i32) -> i32
            ),
            calls: Cell::new(0),
            contexts: Cell::new(0),
            #[cfg(test)]
            cancel_at_boundary: Cell::new(false),
            _modules: [cpu, base],
            _files: [base_file, cpu_file],
            _guard: guard,
        })
    }
    pub fn identity(&self) -> Value {
        json!({"version":"0.28.0","commit":"a34de8618","release":"b12015",
        "dlls":["ggml-base.dll","ggml-cpu-x64.dll"],"backend":"explicit CPU x64, no backend autoload",
        "reference_scope":"F32 indexed FFN, baseline CPU variant; not inference performance"})
    }
    pub fn calls(&self) -> usize {
        self.calls.get()
    }
    pub fn close(self) -> Result<(), String> {
        if self.contexts.get() != 0 {
            return Err("ggml context remains live".into());
        }
        drop(self._modules);
        // The global fixture lock is still held here; no other test can load these DLLs.
        for name in ["ggml-cpu-x64.dll", "ggml-base.dll"] {
            let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
            if !unsafe { GetModuleHandleW(wide.as_ptr()) }.is_null() {
                return Err("owned ggml module still loaded".into());
            }
        }
        Ok(()) // verified file handles and fixture lock close on scope exit.
    }
    fn prefix(&self, t: Ptr) -> Result<&TensorPrefix, String> {
        if t.is_null() {
            return Err("ggml returned null tensor".into());
        }
        // Only pointers created by this exact pinned ggml context enter this method.
        Ok(unsafe { &*t.cast::<TensorPrefix>() })
    }
    fn check(&self, t: Ptr, kind: i32, shape: [i64; 4]) -> Result<Ptr, String> {
        let p = self.prefix(t)?;
        let nb = [
            4,
            4 * shape[0] as usize,
            4 * (shape[0] * shape[1]) as usize,
            4 * (shape[0] * shape[1] * shape[2]) as usize,
        ];
        if p.kind != kind
            || p.ne != shape
            || p.nb != nb
            || !unsafe { (self.contiguous)(t) }
            || unsafe { (self.nbytes)(t) } != shape.iter().product::<i64>() as usize * 4
        {
            return Err("ggml tensor ABI/shape/stride mismatch".into());
        }
        let data = unsafe { (self.data)(t) };
        if data.is_null() || data as usize % 16 != 0 {
            return Err("ggml owned buffer alignment mismatch".into());
        }
        Ok(data)
    }
    fn tensor_info(&self, t: Ptr) -> Result<Value, String> {
        let p = self.prefix(t)?;
        Ok(
            json!({"type":p.kind,"ne":p.ne,"nb":p.nb,"bytes":unsafe{(self.nbytes)(t)},
            "contiguous":unsafe{(self.contiguous)(t)},"owned_data_aligned_16":unsafe{(self.data)(t)} as usize%16==0}),
        )
    }
    pub(super) fn compute(
        &self,
        f: &Fixture,
        batch: Option<&Batch>,
        threads: i32,
        cancel: &AtomicBool,
    ) -> Result<Snapshot, String> {
        f.validate()?;
        if ![1, 4].contains(&threads) {
            return Err("fixed thread count only".into());
        }
        if let Some(b) = batch {
            b.check(f)?;
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before compute construction".into());
        }
        let construction = Instant::now();
        let ctx = unsafe {
            (self.init)(Init {
                bytes: ARENA_BYTES,
                buffer: ptr::null_mut(),
                no_alloc: false,
            })
        };
        if ctx.is_null() {
            return Err("ggml context allocation failed".into());
        }
        self.contexts.set(self.contexts.get() + 1);
        let context = Context {
            api: self,
            ptr: ctx,
        };
        let tokens = f.ids.len() / K;
        let experts = batch.map_or(E, |b| b.leases.len());
        let mut w = [ptr::null_mut(); 3];
        let mut copied = 0usize;
        let weight_start = Instant::now();
        for (role, t) in w.iter_mut().enumerate() {
            *t = unsafe { (self.new3)(ctx, F32, D as i64, F as i64, experts as i64) };
            let data = self
                .check(*t, F32, [D as i64, F as i64, experts as i64, 1])?
                .cast::<u8>();
            for e in 0..experts {
                if let Some(b) = batch {
                    let bytes = &b.leases[e].bytes()[role * D * F * 4..(role + 1) * D * F * 4];
                    unsafe {
                        ptr::copy_nonoverlapping(
                            bytes.as_ptr(),
                            data.add(e * D * F * 4),
                            bytes.len(),
                        );
                    }
                    copied += bytes.len();
                } else {
                    for row in 0..F {
                        for col in 0..D {
                            unsafe {
                                data.cast::<f32>()
                                    .add(e * D * F + row * D + col)
                                    .write(weight(e, role, row, col));
                            }
                        }
                    }
                }
            }
        }
        let weight_construction_ns = weight_start.elapsed().as_nanos();
        let x = unsafe { (self.new3)(ctx, F32, D as i64, 1, tokens as i64) };
        let xdata = self
            .check(x, F32, [D as i64, 1, tokens as i64, 1])?
            .cast::<f32>();
        unsafe {
            ptr::copy_nonoverlapping(f.x.as_ptr(), xdata, f.x.len());
        }
        let ids = unsafe { (self.new2)(ctx, I32, K as i64, tokens as i64) };
        let idata = self
            .check(ids, I32, [K as i64, tokens as i64, 1, 1])?
            .cast::<i32>();
        let id_values = batch.map_or(f.ids.as_slice(), |b| b.slots.as_slice());
        unsafe {
            ptr::copy_nonoverlapping(id_values.as_ptr(), idata, id_values.len());
        }
        let weights = unsafe { (self.new3)(ctx, F32, 1, K as i64, tokens as i64) };
        let rdata = self
            .check(weights, F32, [1, K as i64, tokens as i64, 1])?
            .cast::<f32>();
        unsafe {
            ptr::copy_nonoverlapping(f.weights.as_ptr(), rdata, f.weights.len());
        }
        let mut actual_ids = Vec::with_capacity(f.ids.len());
        let mut actual_gate_bits = Vec::with_capacity(f.ids.len());
        for (i, (expected_id, expected_weight)) in id_values.iter().zip(&f.weights).enumerate() {
            let slot = (i % K) as i32;
            let token = (i / K) as i32;
            let actual_id = unsafe { (self.geti)(ids, slot, token, 0, 0) };
            let actual_weight = unsafe { (self.getf)(weights, 0, slot, token, 0) };
            if actual_id != *expected_id || actual_weight.to_bits() != expected_weight.to_bits() {
                return Err("ggml ID/gate bits changed".into());
            }
            actual_ids.push(actual_id);
            actual_gate_bits.push(actual_weight.to_bits());
        }
        // Every arithmetic stage below executes in ggml, including weighting and reduction.
        let gate = unsafe { (self.mmid)(ctx, w[0], x, ids) };
        let up = unsafe { (self.mmid)(ctx, w[1], x, ids) };
        let silu = unsafe { (self.silu)(ctx, gate) };
        let act = unsafe { (self.mul)(ctx, silu, up) };
        let down = unsafe { (self.mmid)(ctx, w[2], act, ids) };
        let weighted = unsafe { (self.mul)(ctx, down, weights) };
        for t in [gate, up, silu, act, down, weighted] {
            self.check(t, F32, [D as i64, K as i64, tokens as i64, 1])?;
        }
        let row_stride = D * K * 4;
        let a = unsafe { (self.view2)(ctx, weighted, D as i64, tokens as i64, row_stride, 0) };
        let b = unsafe { (self.view2)(ctx, weighted, D as i64, tokens as i64, row_stride, D * 4) };
        let combined = unsafe { (self.add)(ctx, a, b) };
        self.check(combined, F32, [D as i64, tokens as i64, 1, 1])?;
        let graph = unsafe { (self.graph)(ctx, 32, false) };
        if graph.is_null() {
            return Err("ggml graph allocation failed".into());
        }
        unsafe {
            (self.expand)(graph, combined);
        }
        let used_before = unsafe { (self.used)(ctx) };
        if used_before > ARENA_BYTES / 2 {
            return Err("fixed graph exceeds planned construction allowance".into());
        }
        let construction_ns = construction.elapsed().as_nanos();
        #[cfg(test)]
        if self.cancel_at_boundary.get() {
            cancel.store(true, Ordering::Release);
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before CPU execution".into());
        }
        let cpu_start = Instant::now();
        // Documented synchronous API. All ggml tasks complete before this returns.
        self.calls.set(self.calls.get() + 1);
        let status = unsafe { (self.compute)(ctx, graph, threads) };
        let cpu_ns = cpu_start.elapsed().as_nanos();
        if status != 0 {
            return Err(format!("ggml CPU graph status {status}"));
        }
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled result suppressed after CPU completion".into());
        }
        let used_after = unsafe { (self.used)(ctx) };
        if used_after > ARENA_BYTES {
            return Err("ggml context bound exceeded".into());
        }
        let tensors = [gate, up, act, down, weighted, combined];
        let mut outputs = Vec::with_capacity(tensors.len());
        let mut info = Vec::with_capacity(tensors.len());
        for t in tensors {
            let p = self.prefix(t)?;
            let n = unsafe { (self.nbytes)(t) } / 4;
            let ptr = unsafe { (self.data)(t) }.cast::<f32>();
            let values = unsafe { std::slice::from_raw_parts(ptr, n) }.to_vec();
            // Independent exported accessor checks the prefix layout/data interpretation.
            for token in 0..p.ne[2] {
                for slot in 0..p.ne[1] {
                    for col in 0..p.ne[0] {
                        let i = (col + slot * p.ne[0] + token * p.ne[0] * p.ne[1]) as usize;
                        let actual =
                            unsafe { (self.getf)(t, col as i32, slot as i32, token as i32, 0) };
                        if values[i].to_bits() != actual.to_bits() {
                            return Err("ggml accessor/stride disagreement".into());
                        }
                    }
                }
            }
            outputs.push(values);
            info.push(self.tensor_info(t)?);
        }
        let input_info = json!({"expert_gate":self.tensor_info(w[0])?,"expert_up":self.tensor_info(w[1])?,
            "expert_down":self.tensor_info(w[2])?,"x":self.tensor_info(x)?,"ids":self.tensor_info(ids)?,"routing_weights":self.tensor_info(weights)?});
        let mut input_info = input_info;
        input_info["actual_ids"] = json!(actual_ids);
        input_info["actual_routing_weight_bits"] = json!(actual_gate_bits);
        let snapshot = Snapshot {
            outputs,
            info,
            input_info,
            cpu_ns,
            construction_ns,
            weight_construction_ns,
            copied,
            gathered: if batch.is_some() {
                3 * experts * D * F * 4
            } else {
                0
            },
            used_before,
            used_after,
            native_tensor_bytes: experts * EXPERT_BYTES + 464 * tokens,
            input_copy_bytes: (f.x.len() + f.weights.len() + f.ids.len()) * 4,
            output_copy_bytes: (5 * D * K * tokens + D * tokens) * 4,
        };
        drop(context); // No tensor pointers escape; source leases still live at caller.
        Ok(snapshot)
    }
}
struct Context<'a> {
    api: &'a Api,
    ptr: Ptr,
}
impl Drop for Context<'_> {
    fn drop(&mut self) {
        unsafe {
            (self.api.free)(self.ptr);
        }
        self.api.contexts.set(self.api.contexts.get() - 1);
    }
}
pub(super) struct Snapshot {
    pub outputs: Vec<Vec<f32>>,
    info: Vec<Value>,
    input_info: Value,
    cpu_ns: u128,
    construction_ns: u128,
    weight_construction_ns: u128,
    copied: usize,
    gathered: usize,
    used_before: usize,
    used_after: usize,
    native_tensor_bytes: usize,
    input_copy_bytes: usize,
    output_copy_bytes: usize,
}
impl Snapshot {
    pub fn compare(&self, other: &Self) -> Result<Value, String> {
        let mut result = serde_json::Map::new();
        for ((name, a), b) in [
            "gate",
            "up",
            "activation",
            "raw_down",
            "weighted",
            "combined",
        ]
        .into_iter()
        .zip(&self.outputs)
        .zip(&other.outputs)
        {
            result.insert(name.into(), super::compare(a, b)?);
        }
        Ok(Value::Object(result))
    }
    pub fn json(&self) -> Value {
        json!({"outputs":{"gate":self.outputs[0],"up":self.outputs[1],"activation":self.outputs[2],"raw_down":self.outputs[3],"weighted":self.outputs[4],"combined":self.outputs[5]},
            "output_layouts":self.info,"input_layouts":self.input_info,"cpu_operation_ns":self.cpu_ns,
            "construction_ns":self.construction_ns,"copied_expert_bytes":self.copied,"gathered_tensor_bytes":self.gathered,
            "weight_tensor_construction_ns":self.weight_construction_ns,"native_tensor_payload_bytes":self.native_tensor_bytes,
            "input_copy_bytes":self.input_copy_bytes,"output_capture_copy_bytes":self.output_copy_bytes,
            "context_arena_bytes":ARENA_BYTES,"context_used_before_compute":self.used_before,"context_used_after_compute":self.used_after,
            "scratch_context_delta":self.used_after-self.used_before,"scratch_note":"includes aligned work object; thread stacks/DLL globals excluded"})
    }
}
