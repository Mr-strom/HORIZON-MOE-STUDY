//! Public opaque CPU backend only. No Rust ggml_cplan or backend struct layout.
use super::*;
type Abort = Option<unsafe extern "C" fn(Ptr) -> bool>;
pub(super) struct Backend {
    ptr: Ptr,
    compute: unsafe extern "C" fn(Ptr, Ptr) -> i32,
    abort: unsafe extern "C" fn(Ptr, Abort, Ptr),
    free: unsafe extern "C" fn(Ptr),
    pub last_status: i32,
}
unsafe extern "C" fn cancelled(p: Ptr) -> bool {
    unsafe { &*p.cast::<AtomicBool>() }.load(Ordering::Acquire)
}
impl Backend {
    pub fn new(api: &Api) -> Result<Self, String> {
        let cpu = &api._modules[0];
        let base = &api._modules[1];
        let init =
            unsafe { cpu.symbol::<unsafe extern "C" fn() -> Ptr>(b"ggml_backend_cpu_init\0")? };
        let threads = unsafe {
            cpu.symbol::<unsafe extern "C" fn(Ptr, i32)>(b"ggml_backend_cpu_set_n_threads\0")?
        };
        let abort = unsafe {
            cpu.symbol::<unsafe extern "C" fn(Ptr, Abort, Ptr)>(
                b"ggml_backend_cpu_set_abort_callback\0",
            )?
        };
        let compute = unsafe {
            base.symbol::<unsafe extern "C" fn(Ptr, Ptr) -> i32>(b"ggml_backend_graph_compute\0")?
        };
        let free = unsafe { base.symbol::<unsafe extern "C" fn(Ptr)>(b"ggml_backend_free\0")? };
        let ptr = unsafe { init() };
        if ptr.is_null() {
            return Err("CPU backend allocation".into());
        }
        unsafe {
            threads(ptr, 1);
        }
        Ok(Self {
            ptr,
            compute,
            abort,
            free,
            last_status: 0,
        })
    }
    pub fn evaluate(&mut self, graph: Ptr, cancel: &AtomicBool) -> i32 {
        // Matching CPU source completes before returning; unregister borrowed token.
        unsafe {
            (self.abort)(
                self.ptr,
                Some(cancelled),
                (cancel as *const AtomicBool).cast_mut().cast(),
            );
        }
        let status = unsafe { (self.compute)(self.ptr, graph) };
        self.last_status = status;
        unsafe {
            (self.abort)(self.ptr, None, ptr::null_mut());
        }
        status
    }
}
impl Drop for Backend {
    fn drop(&mut self) {
        unsafe {
            (self.free)(self.ptr);
        }
    }
}
