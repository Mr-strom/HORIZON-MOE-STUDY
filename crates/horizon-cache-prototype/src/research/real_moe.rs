//! Isolated fixed V1.9.4 worker. Public bounded cache API; no production callers.
use horizon_cache_prototype::{
    Cache, Error, ExpertId, ExpertSource, Kind, Lease, LoadResult, Lru, Mode,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    ffi::{c_void, CString},
    io::{Read, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    ptr,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Instant,
};
const IDS: [i32; 8] = [16, 41, 9, 20, 61, 38, 5, 35];
const LEN: [usize; 3] = [1179648, 1179648, 1720320];
const TOTAL: usize = 33161216;
const R: usize = 524288;
const EXPERT: usize = 4079616;
const CACHE: usize = 32636928;
const PLAN: u64 = 256507904;
const CEILING: u64 = 268435456;
type P = *mut c_void;
unsafe extern "system" {
    fn LoadLibraryExW(p: *const u16, f: P, flags: u32) -> P;
    fn GetProcAddress(h: P, n: *const i8) -> P;
    fn FreeLibrary(h: P) -> i32;
}
struct Module(P);
impl Module {
    fn load(p: &Path) -> Result<Self, String> {
        let w = p
            .as_os_str()
            .to_string_lossy()
            .encode_utf16()
            .chain(Some(0))
            .collect::<Vec<_>>();
        let h = unsafe { LoadLibraryExW(w.as_ptr(), ptr::null_mut(), 0x1100) };
        if h.is_null() {
            Err("fixed module load".into())
        } else {
            Ok(Self(h))
        }
    }
    unsafe fn symbol<T: Copy>(&self, n: &str) -> Result<T, String> {
        let n = CString::new(n).map_err(|e| e.to_string())?;
        let p = unsafe { GetProcAddress(self.0, n.as_ptr()) };
        if p.is_null() || std::mem::size_of::<T>() != std::mem::size_of::<P>() {
            return Err("missing C symbol".into());
        }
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
fn hash(b: &[u8]) -> [u8; 32] {
    Sha256::digest(b).into()
}
fn hex(b: &[u8]) -> String {
    b.iter().map(|v| format!("{v:02x}")).collect()
}
fn blocks(role: usize, b: &[u8]) -> Result<(), String> {
    let size = if role == 2 { 210 } else { 144 };
    if b.is_empty() || b.len() % size != 0 {
        return Err("block size".into());
    }
    let scales: &[usize] = if role == 2 { &[208] } else { &[0, 2] };
    for c in b.chunks_exact(size) {
        for &i in scales {
            if u16::from_le_bytes([c[i], c[i + 1]]) & 0x7c00 == 0x7c00 {
                return Err("nonfinite quant scale".into());
            }
        }
    }
    Ok(())
}
fn pinned(p: &Path, sha: &str, n: u64) -> Result<std::fs::File, String> {
    let mut f = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(p)
        .map_err(|e| e.to_string())?;
    if f.metadata().map_err(|e| e.to_string())?.len() != n {
        return Err("DLL size".into());
    }
    let mut h = Sha256::new();
    let mut b = [0; 8192];
    loop {
        let n = f.read(&mut b).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&b[..n]);
    }
    if hex(&h.finalize()) != sha {
        return Err("DLL hash".into());
    }
    Ok(f)
}
type Bind = unsafe extern "C" fn(
    P,
    i32,
    *const i32,
    *const f32,
    *mut u8,
    usize,
    *mut u8,
    usize,
    *mut u8,
    usize,
    *mut i32,
) -> i32;
type Cancel = unsafe extern "C" fn(P) -> i32;
type Run = unsafe extern "C" fn(
    i32,
    i32,
    *const u8,
    usize,
    Bind,
    Cancel,
    P,
    *mut f32,
    usize,
    *mut i32,
    *mut f32,
    *mut u32,
    usize,
    *mut u64,
    usize,
) -> i32;
struct Native {
    run: Run,
    available: unsafe extern "C" fn() -> u64,
    live: unsafe extern "C" fn() -> u64,
    q4: unsafe extern "C" fn(*const f32, P, i64),
    q6: unsafe extern "C" fn(*const f32, P, i64),
    modules: Vec<Module>,
    _files: Vec<std::fs::File>,
}
impl Native {
    fn load() -> Result<Self, String> {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let mut files = Vec::new();
        let mut modules = Vec::new();
        for (name, sha, n) in [
            (
                "ggml-base.dll",
                "61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e",
                827904,
            ),
            (
                "ggml-cpu-x64.dll",
                "ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228",
                935936,
            ),
        ] {
            let p = root.join("runtimes/llama-b12015").join(name);
            files.push(pinned(&p, sha, n)?);
            modules.push(Module::load(&p)?);
        }
        let record_path = root.join("artifacts/v1_9_4/moe-native/build.json");
        if record_path.metadata().map_err(|e| e.to_string())?.len() > 16384 {
            return Err("build record bound".into());
        }
        let v: Value =
            serde_json::from_slice(&std::fs::read(record_path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        if v["revision"] != "a34de8618b25dfc32ee43749db47d767a9f0a25d"
            || v["named_plan"] != PLAN
            || v["named_ceiling"] != CEILING
        {
            return Err("native pin/plan".into());
        }
        let p = root.join("artifacts/v1_9_4/moe-native/bin/horizon_real_moe.dll");
        files.push(pinned(
            &p,
            v["dll_sha256"].as_str().ok_or("DLL digest")?,
            v["dll_bytes"].as_u64().ok_or("DLL bytes")?,
        )?);
        let m = Module::load(&p)?;
        let plan = unsafe { m.symbol::<unsafe extern "C" fn() -> u64>("hzn194_moe_plan")? };
        if unsafe { plan() } != PLAN {
            return Err("native allocation preflight".into());
        }
        let run = unsafe { m.symbol("hzn194_moe")? };
        let available = unsafe { m.symbol("hzn194_moe_available")? };
        let live = unsafe { m.symbol("hzn194_moe_live")? };
        let q4 = unsafe { modules[0].symbol("quantize_row_q4_K_ref")? };
        let q6 = unsafe { modules[0].symbol("quantize_row_q6_K_ref")? };
        modules.push(m);
        Ok(Self {
            run,
            available,
            live,
            q4,
            q6,
            modules,
            _files: files,
        })
    }
    fn memory(&self) -> Result<u64, String> {
        let n = unsafe { (self.available)() };
        if n < 2 * 1024 * 1048576 {
            return Err(format!(
                "Available RAM {n} below2GiB; no large allocation/read"
            ));
        }
        Ok(n)
    }
}
impl Drop for Native {
    fn drop(&mut self) {
        while let Some(m) = self.modules.pop() {
            drop(m);
        }
    }
}
#[derive(Clone)]
struct Fragment {
    expert: i32,
    role: usize,
    number: usize,
    offset: usize,
    len: usize,
    digest: [u8; 32],
}
struct Bank {
    raw: Arc<Vec<u8>>,
    fragments: Vec<Fragment>,
    digests: Vec<String>,
    synthetic: bool,
}
impl Bank {
    fn new(raw: Vec<u8>, synthetic: bool) -> Result<Arc<Self>, String> {
        if raw.len() != TOTAL || raw.capacity() > TOTAL {
            return Err("fixed stdin reservation".into());
        }
        if !synthetic
            && hex(&hash(&raw[..R]))
                != "b7607b07b18122a7badf26a4f49cee24cf6df282dba95b5a2c3bfeef83c87cac"
        {
            return Err("Gate A router consistency".into());
        }
        let mut fragments = Vec::with_capacity(1024);
        let mut digests = vec![hex(&hash(&raw[..R]))];
        for (ordinal, &expert) in IDS.iter().enumerate() {
            let mut at = R + ordinal * EXPERT;
            for role in 0..3 {
                let bytes = &raw[at..at + LEN[role]];
                blocks(role, bytes)?;
                digests.push(hex(&hash(bytes)));
                let n = if role == 2 { 64 } else { 32 };
                let size = LEN[role] / n;
                for number in 0..n {
                    let offset = at + number * size;
                    fragments.push(Fragment {
                        expert,
                        role,
                        number,
                        offset,
                        len: size,
                        digest: hash(&raw[offset..offset + size]),
                    });
                }
                at += LEN[role];
            }
        }
        Ok(Arc::new(Self {
            raw: Arc::new(raw),
            fragments,
            digests,
            synthetic,
        }))
    }
    fn synthetic(native: &Native) -> Result<Vec<u8>, String> {
        native.memory()?;
        let mut raw = vec![0; TOTAL];
        let col = (0..2048)
            .find(|i| (37 * i + 11) % 127 == 64)
            .ok_or("activation fixture")?;
        for e in 0..64 {
            let score = IDS
                .iter()
                .position(|v| *v == e)
                .map_or(-1., |i| 16. - i as f32);
            let offset = (e as usize * 2048 + col) * 4;
            raw[offset..offset + 4].copy_from_slice(&(score * 64.).to_le_bytes());
        }
        for (ordinal, &expert) in IDS.iter().enumerate() {
            let mut at = R + ordinal * EXPERT;
            for role in 0..3 {
                let values = std::array::from_fn::<f32, 256, _>(|i| {
                    (((i * 7 + expert as usize * 13 + role * 17) % 41) as f32 - 20.) / 1024.
                });
                let mut aligned = [0u64; 27];
                unsafe {
                    (if role == 2 { native.q6 } else { native.q4 })(
                        values.as_ptr(),
                        aligned.as_mut_ptr().cast(),
                        256,
                    );
                }
                let n = if role == 2 { 210 } else { 144 };
                let b = unsafe { std::slice::from_raw_parts(aligned.as_ptr().cast::<u8>(), n) };
                blocks(role, b)?;
                for dst in raw[at..at + LEN[role]].chunks_exact_mut(n) {
                    dst.copy_from_slice(b);
                }
                at += LEN[role];
            }
        }
        Ok(raw)
    }
}
struct Source {
    bank: Arc<Bank>,
    fragments: Vec<Fragment>,
    sizes: BTreeMap<ExpertId, usize>,
}
impl ExpertSource for Source {
    fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
        &self.sizes
    }
    fn load(&self, id: ExpertId, out: &mut [u8], cancel: &AtomicBool) -> LoadResult {
        let fail = |e| LoadResult {
            completed: 0,
            error: Some(e),
        };
        if cancel.load(Ordering::Acquire) {
            return fail(Error::Cancelled);
        }
        let Some(f) = self.fragments.get(id.index as usize) else {
            return fail(Error::Integrity);
        };
        if id.layer != 0 || out.len() != f.len {
            return fail(Error::Integrity);
        }
        out.copy_from_slice(&self.bank.raw[f.offset..f.offset + f.len]);
        if hash(out) != f.digest || blocks(f.role, out).is_err() {
            return fail(Error::Integrity);
        }
        LoadResult {
            completed: out.len(),
            error: None,
        }
    }
}
struct Held {
    source: Arc<Source>,
    lease: Lease,
    index: usize,
}
struct Bundle {
    generation: u64,
    parts: Vec<Held>,
}
impl Bundle {
    fn check(&self, bank: &Arc<Bank>, generation: u64) -> Result<(), String> {
        if self.generation != generation || self.parts.len() != 1024 {
            return Err("stale generation/incomplete bundle".into());
        }
        for (h, expected) in self.parts.iter().zip(&bank.fragments) {
            let f = &h.source.fragments[h.index];
            if !Arc::ptr_eq(bank, &h.source.bank)
                || h.lease.id()
                    != (ExpertId {
                        layer: 0,
                        index: h.index as u16,
                    })
                || f.expert != expected.expert
                || f.role != expected.role
                || f.number != expected.number
                || h.lease.bytes().len() != f.len
                || hash(h.lease.bytes()) != f.digest
            {
                return Err("fragment source/original identity/hash".into());
            }
        }
        Ok(())
    }
}
struct Provider {
    bank: Arc<Bank>,
    sources: Vec<Arc<Source>>,
    caches: Vec<Cache>,
    generation: u64,
    peak_pending: usize,
    max_outstanding: usize,
    #[cfg(test)]
    cancel_on_queue: bool,
}
impl Provider {
    fn new(bank: Arc<Bank>) -> Result<Self, String> {
        let mut sources = Vec::new();
        let mut caches = Vec::new();
        for pair in 0..4 {
            let fragments = bank.fragments[pair * 256..(pair + 1) * 256].to_vec();
            let sizes = fragments
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    (
                        ExpertId {
                            layer: 0,
                            index: i as u16,
                        },
                        f.len,
                    )
                })
                .collect::<BTreeMap<_, _>>();
            let budget = sizes.values().sum::<usize>();
            if budget > 8 * 1048576 || sizes.len() != 256 {
                return Err("unchanged shard limits".into());
            }
            let source = Arc::new(Source {
                bank: bank.clone(),
                fragments,
                sizes,
            });
            let c = Cache::with_source(source.clone(), budget, 2, 1, Mode::Cache, Box::new(Lru))
                .map_err(|e| format!("cache {e:?}"))?;
            sources.push(source);
            caches.push(c);
        }
        Ok(Self {
            bank,
            sources,
            caches,
            generation: 1,
            peak_pending: 0,
            max_outstanding: 0,
            #[cfg(test)]
            cancel_on_queue: false,
        })
    }
    fn acquire(&mut self, flag: &AtomicBool) -> Result<Bundle, String> {
        let mut parts = Vec::with_capacity(1024);
        for s in 0..4 {
            for first in (0..256).step_by(2) {
                if flag.load(Ordering::Acquire) {
                    return Err("cancel before batch".into());
                }
                let mut bytes = 0;
                for i in first..first + 2 {
                    self.caches[s]
                        .request(
                            ExpertId {
                                layer: 0,
                                index: i as u16,
                            },
                            Kind::Demand,
                        )
                        .map_err(|e| format!("request {e:?}"))?;
                    bytes += self.sources[s].fragments[i].len;
                }
                self.max_outstanding = self.max_outstanding.max(self.caches[s].outstanding());
                #[cfg(test)]
                if self.cancel_on_queue {
                    flag.store(true, Ordering::Release);
                }
                if self.caches[s].outstanding() > 0 {
                    self.peak_pending = self.peak_pending.max(bytes);
                }
                if flag.load(Ordering::Acquire) {
                    for i in first..first + 2 {
                        self.caches[s].cancel(ExpertId {
                            layer: 0,
                            index: i as u16,
                        });
                    }
                }
                self.caches[s].drain().map_err(|e| format!("drain {e:?}"))?;
                if flag.load(Ordering::Acquire) {
                    return Err("cancel materialization".into());
                }
                for i in first..first + 2 {
                    let lease = self.caches[s]
                        .lease(ExpertId {
                            layer: 0,
                            index: i as u16,
                        })
                        .map_err(|e| format!("lease {e:?}"))?;
                    parts.push(Held {
                        source: self.sources[s].clone(),
                        lease,
                        index: i,
                    });
                }
            }
        }
        let b = Bundle {
            generation: self.generation,
            parts,
        };
        b.check(&self.bank, self.generation)?;
        Ok(b)
    }
    fn cleanup(&mut self) {
        for c in &mut self.caches {
            for i in 0..256 {
                c.cancel(ExpertId { layer: 0, index: i });
            }
            let _ = c.drain();
        }
    }
}
impl Drop for Provider {
    fn drop(&mut self) {
        self.cleanup();
    }
}
struct State {
    provider: Provider,
    held: Option<Bundle>,
    flag: AtomicBool,
    error: Option<String>,
    gates: Option<[u32; 8]>,
    bind_ns: u128,
    peak_leases: usize,
    fault: u8,
    abort_checks: std::sync::atomic::AtomicUsize,
    abort_leases: std::sync::atomic::AtomicUsize,
}
unsafe extern "C" fn cancelled(p: P) -> i32 {
    let s = unsafe { &*p.cast::<State>() };
    if s.fault == 2 && s.held.is_some() {
        let n = s.abort_checks.fetch_add(1, Ordering::AcqRel) + 1;
        s.abort_leases
            .store(s.held.as_ref().unwrap().parts.len(), Ordering::Release);
        if n >= 2 {
            s.flag.store(true, Ordering::Release);
        }
    }
    s.flag.load(Ordering::Acquire) as i32
}
unsafe extern "C" fn bind(
    p: P,
    phase: i32,
    ids: *const i32,
    gates: *const f32,
    gate: *mut u8,
    ng: usize,
    up: *mut u8,
    nu: usize,
    down: *mut u8,
    nd: usize,
    slots: *mut i32,
) -> i32 {
    let s = unsafe { &mut *p.cast::<State>() };
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> {
        if ![0, 1].contains(&phase)
            || ids.is_null()
            || gates.is_null()
            || slots.is_null()
            || gate.is_null()
            || up.is_null()
            || down.is_null()
            || [ng, nu, nd] != LEN.map(|v| v * 8)
        {
            return Err("native binding descriptor".into());
        }
        if unsafe { std::slice::from_raw_parts(ids, 8) } != IDS {
            return Err("original IDs changed".into());
        }
        let gb = std::array::from_fn(|i| unsafe { *gates.add(i) }.to_bits());
        if phase == 0 {
            if s.fault == 5 {
                return Err("injected provider failure".into());
            }
            s.gates = Some(gb);
            let t = Instant::now();
            s.held = Some(s.provider.acquire(&s.flag)?);
            s.bind_ns = t.elapsed().as_nanos();
            s.peak_leases = s.held.as_ref().unwrap().parts.len();
            if s.fault == 3 {
                s.provider.generation += 1;
            }
            if s.fault == 4 {
                s.held.as_mut().unwrap().parts.swap(0, 32);
            }
        } else if s.gates != Some(gb) {
            return Err("gate-weight bits changed".into());
        }
        let b = s.held.as_ref().ok_or("missing leases")?;
        b.check(&s.provider.bank, s.provider.generation)?;
        for (h, f) in b.parts.iter().zip(&s.provider.bank.fragments) {
            let ordinal = IDS
                .iter()
                .position(|id| *id == f.expert)
                .ok_or("expert identity")?;
            let dst = [gate, up, down][f.role];
            let target = unsafe { dst.add(ordinal * LEN[f.role] + f.number * f.len) };
            if phase == 0 {
                unsafe {
                    ptr::copy_nonoverlapping(h.lease.bytes().as_ptr(), target, f.len);
                }
            }
            if unsafe { std::slice::from_raw_parts(target, f.len) } != h.lease.bytes() {
                return Err("native packed bytes changed".into());
            }
        }
        for i in 0..8 {
            if unsafe { *slots.add(i) } != i as i32 {
                return Err("slot mapping changed".into());
            }
        }
        if phase == 0 && s.fault == 1 {
            s.flag.store(true, Ordering::Release);
        }
        if phase == 0 && s.fault == 6 {
            s.provider.caches.clear();
            s.provider.generation += 1;
        }
        if phase == 1 && s.fault == 7 {
            return Err("injected post-evaluation failure".into());
        }
        Ok(())
    }));
    match r {
        Ok(Ok(())) => 1,
        Ok(Err(e)) => {
            s.error = Some(e);
            0
        }
        Err(_) => {
            s.error = Some("callback panic contained".into());
            0
        }
    }
}
fn errors(a: &[f32], b: &[f32]) -> Result<Value, String> {
    if a.len() != b.len() {
        return Err("stage shape".into());
    }
    let exact = a.iter().zip(b).all(|(a, b)| a.to_bits() == b.to_bits());
    let mut absolute = 0f64;
    let mut relative = 0f64;
    let mut sum = 0f64;
    for (&a, &b) in a.iter().zip(b) {
        if !a.is_finite() || !b.is_finite() {
            return Err("nonfinite stage".into());
        }
        let d = (a as f64 - b as f64).abs();
        absolute = absolute.max(d);
        relative = relative.max(d / (a as f64).abs().max(1e-12));
        sum += d * d;
    }
    Ok(
        json!({"count":a.len(),"bit_exact":exact,"max_absolute_error":absolute,"max_relative_error":relative,"rmse":(sum/a.len()as f64).sqrt()}),
    )
}
fn evaluate(
    n: &Native,
    s: &mut State,
    candidate: bool,
) -> Result<(Vec<f32>, [i32; 8], [f32; 8], [u64; 16], [u32; 128]), String> {
    if s.held.is_some() {
        return Err("old binding still live".into());
    }
    if s.provider.bank.raw.len() != TOTAL {
        return Err("native real-shape boundary".into());
    }
    let mut out = vec![0.; 59392];
    let mut ids = [0; 8];
    let mut gates = [0.; 8];
    let mut metrics = [0; 16];
    let mut route_bits = [0; 128];
    let raw = s.provider.bank.raw.clone();
    let code = unsafe {
        (n.run)(
            candidate as i32,
            s.provider.bank.synthetic as i32,
            raw.as_ptr(),
            raw.len(),
            bind,
            cancelled,
            (s as *mut State).cast(),
            out.as_mut_ptr(),
            out.len(),
            ids.as_mut_ptr(),
            gates.as_mut_ptr(),
            route_bits.as_mut_ptr(),
            route_bits.len(),
            metrics.as_mut_ptr(),
            metrics.len(),
        )
    };
    if unsafe { (n.live)() } != 0 {
        std::process::abort();
    }
    drop(s.held.take());
    if code != 0 || s.flag.load(Ordering::Acquire) {
        s.provider.cleanup();
        return Err(s.error.take().unwrap_or(format!("native failure {code}")));
    }
    Ok((out, ids, gates, metrics, route_bits))
}
pub fn main_run() -> Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let n = Native::load()?;
    let available = n.memory()?;
    if args == ["--plan"] {
        println!(
            "{}",
            json!({"named_plan":PLAN,"ceiling":CEILING,"available_physical":available,"native_preflight":true})
        );
        return Ok(());
    }
    let synthetic = args == ["--synthetic-preflight"];
    if !synthetic && !args.is_empty() {
        return Err("fixed fixture arguments".into());
    }
    let raw = if synthetic {
        Bank::synthetic(&n)?
    } else {
        let mut b = vec![0; TOTAL];
        std::io::stdin()
            .read_exact(&mut b)
            .map_err(|e| e.to_string())?;
        let mut extra = [0];
        if std::io::stdin()
            .read(&mut extra)
            .map_err(|e| e.to_string())?
            != 0
        {
            return Err("extra stdin".into());
        }
        b
    };
    let bank = Bank::new(raw, synthetic)?;
    let provider = Provider::new(bank.clone())?;
    let mut state = State {
        provider,
        held: None,
        flag: AtomicBool::new(false),
        error: None,
        gates: None,
        bind_ns: 0,
        peak_leases: 0,
        fault: 0,
        abort_checks: std::sync::atomic::AtomicUsize::new(0),
        abort_leases: std::sync::atomic::AtomicUsize::new(0),
    };
    let start = Instant::now();
    let (reference, ri, rw, rm, rr) = evaluate(&n, &mut state, false)?;
    let (candidate, ci, cw, cm, cr) = evaluate(&n, &mut state, true)?;
    if ri != ci || ri != IDS || rw.map(f32::to_bits) != cw.map(f32::to_bits) || rr != cr {
        return Err("router/weight mismatch".into());
    }
    let mut comparison = Vec::new();
    let mut at = 0;
    for size in [8192, 8192, 8192, 16384, 16384, 2048] {
        comparison.push(errors(
            &reference[at..at + size],
            &candidate[at..at + size],
        )?);
        at += size;
    }
    if comparison.iter().any(|e| e["bit_exact"] != true) {
        return Err(format!(
            "first divergent stage {:?}",
            comparison.iter().position(|e| e["bit_exact"] != true)
        ));
    }
    let stats = state
        .provider
        .caches
        .iter()
        .map(Cache::stats)
        .collect::<Vec<_>>();
    let report = json!({"scope":"real routed MoE block with synthetic activations; not transformer layer/model/token","synthetic_weights":synthetic,"original_layer":0,"expert_ids":ci,"gate_weights":cw,"gate_weight_bits":cw.map(f32::to_bits),"projection_sha256":bank.digests,"reference_outputs":reference,"candidate_outputs":candidate,"comparison":comparison,"reference_metrics":rm,"candidate_metrics":cm,"named_plan":PLAN,"named_ceiling":CEILING,"native_wall_ns":start.elapsed().as_nanos(),"binding_ns":state.bind_ns,"cache_peak":stats.iter().map(|s|s.peak_payload_bytes).sum::<usize>(),"cache_hits":stats.iter().map(|s|s.hits).sum::<u64>(),"cache_misses":stats.iter().map(|s|s.misses).sum::<u64>(),"bytes_source_to_cache":stats.iter().map(|s|s.bytes_transferred).sum::<u64>(),"max_outstanding":state.provider.max_outstanding,"pending_peak":state.provider.peak_pending,"peak_leases":state.peak_leases,"live_native_end":unsafe{(n.live)()},"outstanding_end":state.provider.caches.iter().map(Cache::outstanding).sum::<usize>(),"available_before":available,"reference_limit":"selected eight-expert resident reference, shared native source/kernels; not independent full-model proof"});
    let mut report = report;
    report["reference_router_bits"] = json!(rr.as_slice());
    report["candidate_router_bits"] = json!(cr.as_slice());
    if synthetic {
        let mut safety = Vec::new();
        for fault in 1..=7 {
            state.provider = Provider::new(bank.clone())?;
            state.fault = fault;
            state.flag.store(false, Ordering::Release);
            state.abort_checks.store(0, Ordering::Release);
            state.abort_leases.store(0, Ordering::Release);
            if evaluate(&n, &mut state, true).is_ok() {
                return Err(format!("synthetic fault{fault} did not fail closed"));
            }
            if fault == 2 && state.abort_leases.load(Ordering::Acquire) != 1024 {
                return Err("abort did not retain1024leases".into());
            }
            if state.held.is_some()
                || unsafe { (n.live)() } != 0
                || state.provider.caches.iter().any(|c| c.outstanding() != 0)
            {
                return Err("fault cleanup incomplete".into());
            }
            safety.push(json!({"fault":fault,"rejected":true,"live_native":0,"abort_lease_count":state.abort_leases.load(Ordering::Acquire)}));
        }
        state.fault = 0;
        state.flag.store(false, Ordering::Release);
        state.provider = Provider::new(bank.clone())?;
        if evaluate(&n, &mut state, true).is_err() {
            return Err("recovery after synthetic failures".into());
        }
        report["synthetic_safety_tests"] = json!(safety);
    }
    if !synthetic && report["cache_peak"] != CACHE {
        return Err("aggregate live payload mismatch".into());
    }
    drop(state);
    drop(bank);
    let text = serde_json::to_string(&report).map_err(|e| e.to_string())?;
    if text.len() > 8 * 1048576 {
        return Err("bounded report".into());
    }
    std::io::stdout()
        .write_all(text.as_bytes())
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tiny() -> Arc<Bank> {
        let mut raw = Vec::new();
        let mut fragments = Vec::new();
        for &expert in &IDS {
            for role in 0..3 {
                for number in 0..if role == 2 { 64 } else { 32 } {
                    let len = if role == 2 { 210 } else { 144 };
                    let offset = raw.len();
                    raw.resize(offset + len, 0);
                    fragments.push(Fragment {
                        expert,
                        role,
                        number,
                        offset,
                        len,
                        digest: hash(&raw[offset..]),
                    });
                }
            }
        }
        Arc::new(Bank {
            raw: Arc::new(raw),
            fragments,
            digests: vec![],
            synthetic: true,
        })
    }
    #[test]
    fn four_shards_respect_original_limits_and_keep_all_fragment_identities() {
        let b = tiny();
        let mut p = Provider::new(b.clone()).unwrap();
        let flag = AtomicBool::new(false);
        let held = p.acquire(&flag).unwrap();
        held.check(&b, 1).unwrap();
        assert_eq!(held.parts.len(), 1024);
        assert!(p.max_outstanding <= 2);
        assert!(p.caches.iter().all(|c| c.payload_bytes() <= 8 * 1048576));
        drop(held);
        p.cleanup();
        assert!(p.caches.iter().all(|c| c.outstanding() == 0));
    }
    #[test]
    fn cancellation_before_and_during_queued_loads_drains_and_recovers() {
        let mut p = Provider::new(tiny()).unwrap();
        let flag = AtomicBool::new(true);
        assert!(p.acquire(&flag).is_err());
        flag.store(false, Ordering::Release);
        p.cancel_on_queue = true;
        assert!(p.acquire(&flag).is_err());
        p.cleanup();
        assert!(p.caches.iter().all(|c| c.outstanding() == 0));
        flag.store(false, Ordering::Release);
        p.cancel_on_queue = false;
        assert!(p.acquire(&flag).is_ok());
    }
    #[test]
    fn stale_generation_wrong_projection_and_cross_source_are_rejected() {
        let bank = tiny();
        let mut p = Provider::new(bank.clone()).unwrap();
        let mut b = p.acquire(&AtomicBool::new(false)).unwrap();
        assert!(b.check(&bank, 2).is_err());
        assert!(b.check(&tiny(), 1).is_err());
        b.parts.swap(0, 32);
        assert!(b.check(&bank, 1).is_err());
    }
    #[test]
    fn corrupted_source_invalid_id_and_nonfinite_scale_fail_before_native() {
        let bank = tiny();
        let mut raw = bank.raw.as_ref().clone();
        raw[4] = 1;
        let bad = Arc::new(Bank {
            raw: Arc::new(raw),
            fragments: bank.fragments.clone(),
            digests: vec![],
            synthetic: true,
        });
        let p = Provider::new(bad).unwrap();
        let mut out = vec![0; 144];
        let flag = AtomicBool::new(false);
        assert_eq!(
            p.sources[0]
                .load(ExpertId { layer: 0, index: 0 }, &mut out, &flag)
                .error,
            Some(Error::Integrity)
        );
        assert_eq!(
            p.sources[0]
                .load(
                    ExpertId {
                        layer: 0,
                        index: 999
                    },
                    &mut out,
                    &flag
                )
                .error,
            Some(Error::Integrity)
        );
        let mut q = vec![0; 144];
        q[0..2].copy_from_slice(&0x7c00u16.to_le_bytes());
        assert!(blocks(0, &q).is_err());
        assert!(blocks(2, &q).is_err());
    }
    #[test]
    fn insufficient_shard_capacity_never_reduces_expert_count() {
        let mut p = Provider::new(tiny()).unwrap();
        let budget = p.sources[0].sizes.values().sum::<usize>();
        p.caches[0] = Cache::with_source(
            p.sources[0].clone(),
            budget - 1,
            2,
            1,
            Mode::Cache,
            Box::new(Lru),
        )
        .unwrap();
        assert!(p.acquire(&AtomicBool::new(false)).is_err());
        p.cleanup();
        assert!(p.caches.iter().all(|c| c.outstanding() == 0));
    }
    #[test]
    fn provider_shutdown_cannot_invalidate_live_lease_payloads() {
        let bank = tiny();
        let mut p = Provider::new(bank.clone()).unwrap();
        let b = p.acquire(&AtomicBool::new(false)).unwrap();
        drop(p);
        b.check(&bank, 1).unwrap();
        assert_eq!(b.parts.len(), 1024);
    }
    #[test]
    fn missing_projection_or_extra_payload_is_rejected_without_native() {
        assert!(Bank::new(vec![0; TOTAL - 1], false).is_err());
        let mut q = vec![0; 144];
        q.push(0);
        assert!(blocks(0, &q).is_err());
        assert!(PLAN < CEILING);
        assert_eq!(CACHE, 4 * 8159232);
    }
}
