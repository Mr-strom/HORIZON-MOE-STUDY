//! Test-only C bridge to the compiled pinned llm_graph_context, not another router.
//! V1.9.3R isolated pinned native-method build; never used by production inference.
use super::*;
use std::path::PathBuf;
type Ref = unsafe extern "C" fn(Ptr, i32, i32, i32, *mut u8, usize) -> i32;
type Bind = unsafe extern "C" fn(
    Ptr,
    i32,
    i32,
    *const i32,
    *const f32,
    *mut i32,
    *mut u8,
    usize,
    *mut u8,
    usize,
    *mut u8,
    usize,
) -> i32;
type BindLayered = unsafe extern "C" fn(
    Ptr,
    i32,
    i32,
    i32,
    *const i32,
    *const f32,
    *mut i32,
    *mut u8,
    usize,
    *mut u8,
    usize,
    *mut u8,
    usize,
) -> i32;
type Cancel = unsafe extern "C" fn(Ptr) -> i32;
type Run = unsafe extern "C" fn(
    i32,
    i32,
    i32,
    Ref,
    Bind,
    Cancel,
    Ptr,
    *mut f32,
    usize,
    *mut i32,
    *mut f32,
    *mut f32,
    *mut u64,
    usize,
) -> i32;
type RunLayered = unsafe extern "C" fn(
    i32,
    i32,
    i32,
    Ref,
    BindLayered,
    Cancel,
    Ptr,
    *mut f32,
    usize,
    *mut i32,
    *mut f32,
    *mut f32,
    *mut u64,
    usize,
) -> i32;
struct Native {
    run: Option<Run>,
    run_layered: Option<RunLayered>,
    live: unsafe extern "C" fn() -> u64,
    info: [u64; 5],
    _module: Module,
    _file: File,
}
impl Native {
    fn load() -> Result<Self, String> {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../artifacts/v1_9_3r/native")
            .canonicalize()
            .map_err(|e| e.to_string())?;
        Self::load_from_root(&root)
    }
    fn load_from_root(root: &std::path::Path) -> Result<Self, String> {
        let receipt = root.join("native-build.json");
        let path = root.join("build/bin/horizon_native_seam.dll");
        Self::load_verified(&receipt, &path, false)
    }
    #[cfg(test)]
    fn load_execution_time() -> Result<Self, String> {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../artifacts/v2_0a_r/native")
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let receipt = root.join("execution-time-build.json");
        let path =
            root.join("build-provider-fixed2/exec-time-bin/Release/horizon_native_seam_exec.dll");
        Self::load_verified(&receipt, &path, true)
    }
    fn load_verified(
        receipt: &std::path::Path,
        path: &std::path::Path,
        execution_time: bool,
    ) -> Result<Self, String> {
        if std::fs::metadata(&receipt)
            .map_err(|e| e.to_string())?
            .len()
            > 16384
        {
            return Err("build record bound".into());
        }
        let record: Value =
            serde_json::from_str(&std::fs::read_to_string(receipt).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        if record["revision"] != "a34de8618b25dfc32ee43749db47d767a9f0a25d" {
            return Err("native build pin".into());
        }
        let file = verified_file(
            &path,
            record["dll_sha256"].as_str().ok_or("native build digest")?,
            record["dll_bytes"].as_u64().ok_or("native build length")?,
        )?;
        let module = Module::load(&path)?;
        let plan = unsafe { module.symbol::<unsafe extern "C" fn() -> u64>(b"hzn_seam_plan\0")? };
        let (run, run_layered) = if execution_time {
            (
                None,
                Some(unsafe { module.symbol::<RunLayered>(b"hzn_seam_run_layered\0")? }),
            )
        } else {
            (
                Some(unsafe { module.symbol::<Run>(b"hzn_seam_run\0")? }),
                None,
            )
        };
        let live = unsafe { module.symbol::<unsafe extern "C" fn() -> u64>(b"hzn_seam_live\0")? };
        let n = unsafe { plan() };
        if n == 0 || n > 48 * 1024 * 1024 {
            return Err("native component preflight".into());
        }
        let info_fn = unsafe {
            module.symbol::<unsafe extern "C" fn(*mut u64, usize) -> i32>(b"hzn_seam_info\0")?
        };
        let mut info = [0; 5];
        if unsafe { info_fn(info.as_mut_ptr(), info.len()) } != 0 || info[0] != n {
            return Err("native layout preflight".into());
        }
        Ok(Self {
            run,
            run_layered,
            live,
            info,
            _module: module,
            _file: file,
        })
    }
}
struct State {
    bank: Arc<Bank>,
    provider: Provider,
    held: Option<Binding>,
    flag: AtomicBool,
    epoch: u64,
    pattern: usize,
    error: Option<String>,
    materialize_ns: u128,
    fail_bind: bool,
    peak_leases: usize,
    #[cfg(test)]
    fault: Fault,
    #[cfg(test)]
    abort_checks: std::sync::atomic::AtomicUsize,
    #[cfg(test)]
    abort_leases: std::sync::atomic::AtomicUsize,
}
#[cfg(test)]
#[derive(Clone, Copy, PartialEq)]
enum Fault {
    None,
    AfterBinding,
    DuringCompute,
    StaleGeneration,
    WrongProjection,
    Shutdown,
    LeasePressure,
}
unsafe fn state<'a>(p: Ptr) -> &'a mut State {
    unsafe { &mut *p.cast::<State>() }
}
unsafe extern "C" fn cancelled(p: Ptr) -> i32 {
    let s = unsafe { &*p.cast::<State>() };
    #[cfg(test)]
    if s.fault == Fault::DuringCompute && s.held.is_some() {
        let n = s.abort_checks.fetch_add(1, Ordering::AcqRel) + 1;
        s.abort_leases
            .store(s.held.as_ref().unwrap().leases.len(), Ordering::Release);
        if n >= 2 {
            s.flag.store(true, Ordering::Release);
        }
    }
    s.flag.load(Ordering::Acquire) as i32
}
unsafe extern "C" fn reference(
    p: Ptr,
    phase: i32,
    expert: i32,
    role: i32,
    dst: *mut u8,
    len: usize,
) -> i32 {
    let s = unsafe { state(p) };
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> {
            if dst.is_null()
                || !(0..64).contains(&expert)
                || !(0..3).contains(&role)
                || ![0, 1].contains(&phase)
                || len != LENGTHS[role as usize]
            {
                return Err("reference descriptor".into());
            }
            let source = &s.bank.parts[expert as usize * 3 + role as usize];
            if hash(&source.bytes) != source.digest {
                return Err("reference source hash".into());
            }
            if phase == 0 {
                unsafe {
                    ptr::copy_nonoverlapping(source.bytes.as_ptr(), dst, len);
                }
            }
            if unsafe { std::slice::from_raw_parts(dst, len) } != source.bytes.as_ref() {
                return Err("native reference bytes".into());
            }
            Ok(())
        }));
    match result {
        Ok(Ok(())) => 1,
        Ok(Err(e)) => {
            s.error = Some(e);
            0
        }
        Err(_) => {
            s.error = Some("reference callback panic contained".into());
            0
        }
    }
}
unsafe extern "C" fn bind_layered(
    p: Ptr,
    phase: i32,
    epoch: i32,
    layer: i32,
    ids: *const i32,
    weights: *const f32,
    slots: *mut i32,
    gate: *mut u8,
    ng: usize,
    up: *mut u8,
    nu: usize,
    down: *mut u8,
    nd: usize,
) -> i32 {
    let s = unsafe { state(p) };
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> {
            if ids.is_null()
                || weights.is_null()
                || slots.is_null()
                || gate.is_null()
                || up.is_null()
                || down.is_null()
                || [ng, nu, nd] != LENGTHS.map(|n| n * K)
                || epoch as u64 != s.epoch
                || !(0..16).contains(&layer)
                || ![0, 1].contains(&phase)
            {
                return Err("staged native descriptor".into());
            }
            let mut route = Route {
                layer: layer as usize,
                epoch: s.epoch,
                ids: [0; K],
                weights: [0.; K],
                x: Ops::x(s.pattern),
            };
            unsafe {
                ptr::copy_nonoverlapping(ids, route.ids.as_mut_ptr(), K);
                ptr::copy_nonoverlapping(weights, route.weights.as_mut_ptr(), K);
            }
            route.check()?;
            if phase == 0 {
                if s.fail_bind {
                    return Err("injected provider failure".into());
                }
                let start = Instant::now();
                s.held = Some(s.provider.bind(&route, &s.flag)?);
                s.peak_leases = s.peak_leases.max(s.held.as_ref().unwrap().leases.len());
                s.materialize_ns = start.elapsed().as_nanos();
                #[cfg(test)]
                match s.fault {
                    Fault::StaleGeneration => s.provider.generation += 1,
                    Fault::WrongProjection => s.held.as_mut().unwrap().leases.swap(0, 1),
                    _ => {}
                }
            }
            let b = s.held.as_ref().ok_or("missing binding")?;
            b.check(&s.bank, &route, s.provider.generation)?;
            if phase == 0 {
                unsafe {
                    ptr::copy_nonoverlapping(b.slots.as_ptr(), slots, K);
                }
            }
            if unsafe { std::slice::from_raw_parts(slots, K) } != b.slots {
                return Err("native original/slot mapping".into());
            }
            for (role, dst) in [gate, up, down].into_iter().enumerate() {
                for slot in 0..K {
                    let bytes = b.leases[slot * 3 + role].bytes();
                    let target = unsafe { dst.add(slot * LENGTHS[role]) };
                    if phase == 0 {
                        unsafe {
                            ptr::copy_nonoverlapping(bytes.as_ptr(), target, bytes.len());
                        }
                    }
                    if unsafe { std::slice::from_raw_parts(target, bytes.len()) } != bytes {
                        return Err("staged quantized payload changed".into());
                    }
                }
            }
            #[cfg(test)]
            if phase == 0 {
                match s.fault {
                    Fault::AfterBinding => s.flag.store(true, Ordering::Release),
                    Fault::Shutdown => {
                        let replacement = Provider::new(s.bank.clone(), CACHE_BYTES)?;
                        drop(std::mem::replace(&mut s.provider, replacement));
                    }
                    Fault::LeasePressure => {
                        let other = (0..E).find(|e| !route.ids.contains(&(*e as i32))).unwrap();
                        if s.provider
                            .cache
                            .request(crate::exact_routing::key(0, other, 0), crate::Kind::Demand)
                            .is_ok()
                        {
                            return Err("leased cache unexpectedly admitted another expert".into());
                        }
                    }
                    _ => {}
                }
            }
            Ok(())
        }));
    match result {
        Ok(Ok(())) => 1,
        Ok(Err(e)) => {
            s.error = Some(e);
            0
        }
        Err(_) => {
            s.error = Some("provider callback panic contained".into());
            0
        }
    }
}
unsafe extern "C" fn bind(
    p: Ptr,
    phase: i32,
    epoch: i32,
    ids: *const i32,
    weights: *const f32,
    slots: *mut i32,
    gate: *mut u8,
    ng: usize,
    up: *mut u8,
    nu: usize,
    down: *mut u8,
    nd: usize,
) -> i32 {
    unsafe {
        bind_layered(
            p, phase, epoch, 0, ids, weights, slots, gate, ng, up, nu, down, nd,
        )
    }
}
struct Snapshot {
    out: Vec<Vec<f32>>,
    ids: [i32; K],
    weights: [f32; K],
    logits: [f32; E],
    metrics: [u64; 16],
    wall: u128,
}
impl Native {
    fn evaluate(&self, s: &mut State, staged: bool) -> Result<Snapshot, String> {
        if s.held.is_some() {
            return Err("prior binding not retired".into());
        }
        let mut flat = vec![0f32; 10496];
        let mut ids = [0; K];
        let mut weights = [0.; K];
        let mut logits = [0.; E];
        let mut metrics = [0; 16];
        let start = Instant::now();
        let args = (
            staged as i32,
            s.pattern as i32,
            s.epoch as i32,
            reference,
            cancelled,
            (s as *mut State).cast(),
            flat.as_mut_ptr(),
            flat.len(),
            ids.as_mut_ptr(),
            weights.as_mut_ptr(),
            logits.as_mut_ptr(),
            metrics.as_mut_ptr(),
            metrics.len(),
        );
        let code = unsafe {
            if let Some(run) = self.run {
                run(
                    args.0, args.1, args.2, args.3, bind, args.4, args.5, args.6, args.7, args.8,
                    args.9, args.10, args.11, args.12,
                )
            } else if let Some(run) = self.run_layered {
                run(
                    args.0,
                    args.1,
                    args.2,
                    args.3,
                    bind_layered,
                    args.4,
                    args.5,
                    args.6,
                    args.7,
                    args.8,
                    args.9,
                    args.10,
                    args.11,
                    args.12,
                )
            } else {
                -99
            }
        };
        let wall = start.elapsed().as_nanos();
        // Native call is synchronous and destroys owned contexts before return.
        if unsafe { (self.live)() } != 0 {
            // This isolated research process must not unwind/free callback state or
            // leases after a broken native completion contract. Never used by Chat.
            eprintln!("fatal native completion invariant; terminate isolated fixture");
            std::process::abort();
        }
        drop(s.held.take());
        if code != 0 || s.flag.load(Ordering::Acquire) {
            return Err(s
                .error
                .take()
                .unwrap_or(format!("native seam error {code}")));
        }
        if flat
            .iter()
            .chain(&weights)
            .chain(&logits)
            .any(|v| !v.is_finite())
        {
            return Err("nonfinite native capture".into());
        }
        let mut at = 0;
        let out = (0..6)
            .map(|stage| {
                let n = if stage == 5 { D } else { D * K };
                let v = flat[at..at + n].to_vec();
                at += n;
                v
            })
            .collect();
        Ok(Snapshot {
            out,
            ids,
            weights,
            logits,
            metrics,
            wall,
        })
    }
}
pub fn run() -> Result<Value, String> {
    // Refuse an incomplete native build before constructing any synthetic bank.
    let api = Api::load()?;
    let native = Native::load()?;
    let ops = Ops::new(&api)?;
    let bank = ops.bank()?;
    let mut s = State {
        bank: bank.clone(),
        provider: Provider::new(bank.clone(), CACHE_BYTES)?,
        held: None,
        flag: AtomicBool::new(false),
        epoch: 1,
        pattern: 0,
        error: None,
        materialize_ns: 0,
        fail_bind: false,
        peak_leases: 0,
        #[cfg(test)]
        fault: Fault::None,
        #[cfg(test)]
        abort_checks: std::sync::atomic::AtomicUsize::new(0),
        #[cfg(test)]
        abort_leases: std::sync::atomic::AtomicUsize::new(0),
    };
    let mut cases = Vec::with_capacity(7);
    for (ordinal, pattern) in [0, 0, 1, 2, 3, 4, 5].into_iter().enumerate() {
        s.epoch = ordinal as u64 + 1;
        s.pattern = pattern;
        s.bank.check()?;
        let reference = native.evaluate(&mut s, false)?;
        let before = s.provider.cache.stats();
        let wait_before = s.provider.wait_ns;
        let staged = native.evaluate(&mut s, true)?;
        let after = s.provider.cache.stats();
        if reference.ids != staged.ids
            || reference.weights.map(f32::to_bits) != staged.weights.map(f32::to_bits)
            || reference.logits.map(f32::to_bits) != staged.logits.map(f32::to_bits)
        {
            return Err("native routing mismatch".into());
        }
        let comparison = reference
            .out
            .iter()
            .zip(&staged.out)
            .map(|(a, b)| crate::q4k_parity::errors(a, b))
            .collect::<Result<Vec<_>, _>>()?;
        if comparison.iter().any(|v| v["bit_exact"] != true) {
            return Err("actual native seam parity mismatch".into());
        }
        cases.push(json!({"case":pattern,"epoch":s.epoch,"ids":staged.ids,"weight_bits":staged.weights.map(f32::to_bits),"logits":staged.logits.as_slice(),"comparison":comparison,"reference_outputs":reference.out,"staged_outputs":staged.out,"reference_metrics":reference.metrics,"staged_metrics":staged.metrics,"reference_wall_ns":reference.wall,"staged_wall_ns":staged.wall,"materialization_ns":s.materialize_ns,"queue_wait_ns_inclusive":s.provider.wait_ns-wait_before,"hits":after.hits-before.hits,"misses":after.misses-before.misses,"evictions":after.evictions-before.evictions}));
    }
    let stats = s.provider.cache.stats();
    let report = json!({"scope":"actual pinned llm_graph_context build_moe_ffn + experimental CPU provider hook; synthetic only","revision":"a34de8618b25dfc32ee43749db47d767a9f0a25d","cases":cases,"cache_peak":stats.peak_payload_bytes,"pending_peak":s.provider.peak_pending_bytes,"max_outstanding":stats.peak_outstanding,"outstanding_end":s.provider.cache.outstanding(),"peak_leases":s.peak_leases,"source_to_cache_bytes":stats.bytes_transferred,"native_live_after_return":unsafe{(native.live)()},"native_cpu_build":"isolated pinned native-method closure linked to verified installed ggml CPU/base DLLs; not production replacement","native_preflight":native.info,"weights_read":0});
    drop(s);
    drop(native);
    drop(bank);
    drop(ops);
    api.close()?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn two_layer_bank(source: &Bank) -> Arc<Bank> {
        let mut parts = Vec::with_capacity(2 * E * 3);
        let mut sizes = BTreeMap::new();
        for layer in 0..2 {
            for p in &source.parts {
                parts.push(Projection {
                    layer,
                    expert: p.expert,
                    role: p.role,
                    model_identity: p.model_identity,
                    kind: p.kind,
                    dims: p.dims,
                    bytes: p.bytes.clone(),
                    digest: p.digest,
                });
                if [52, 3, 18, 33, 48, 63, 14, 29].contains(&(p.expert as i32)) {
                    sizes.insert(study::key(layer, p.expert, p.role), p.bytes.len());
                }
            }
        }
        Arc::new(Bank {
            model_identity: source.model_identity,
            layer_count: 2,
            parts,
            sizes,
        })
    }

    fn bind_layer(s: &mut State, layer: i32) -> Vec<crate::ExpertId> {
        let ids = [52, 3, 18, 33, 48, 63, 14, 29];
        let weights = [0.2_f32, 0.1, 0.15, 0.12, 0.11, 0.09, 0.13, 0.1];
        let mut slots = [0_i32; K];
        let mut gate = vec![0_u8; LENGTHS[0] * K];
        let mut up = vec![0_u8; LENGTHS[1] * K];
        let mut down = vec![0_u8; LENGTHS[2] * K];
        let rc = unsafe {
            bind_layered(
                (s as *mut State).cast(),
                0,
                s.epoch as i32,
                layer,
                ids.as_ptr(),
                weights.as_ptr(),
                slots.as_mut_ptr(),
                gate.as_mut_ptr(),
                gate.len(),
                up.as_mut_ptr(),
                up.len(),
                down.as_mut_ptr(),
                down.len(),
            )
        };
        assert_eq!(rc, 1, "{:?}", s.error);
        let binding = s.held.as_ref().expect("callback must retain leases");
        assert_eq!(binding.route.layer, layer as usize);
        assert!(binding
            .leases
            .iter()
            .all(|lease| lease.id().layer == layer as u16));
        let identities = binding.leases.iter().map(|lease| lease.id()).collect();
        s.held.take();
        identities
    }

    #[test]
    fn incomplete_native_build_fails_closed_before_loading_a_dll() {
        let root = std::env::temp_dir().join(format!(
            "horizon-absent-build-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        assert!(!root.exists());
        assert!(Native::load_from_root(&root).is_err());
    }
    fn fixture(f: impl FnOnce(&Native, &mut State)) {
        let api = Api::load().unwrap();
        let native = Native::load().unwrap();
        let ops = Ops::new(&api).unwrap();
        let bank = ops.bank().unwrap();
        let mut s = State {
            bank: bank.clone(),
            provider: Provider::new(bank.clone(), CACHE_BYTES).unwrap(),
            held: None,
            flag: AtomicBool::new(false),
            epoch: 1,
            pattern: 0,
            error: None,
            materialize_ns: 0,
            fail_bind: false,
            peak_leases: 0,
            fault: Fault::None,
            abort_checks: std::sync::atomic::AtomicUsize::new(0),
            abort_leases: std::sync::atomic::AtomicUsize::new(0),
        };
        f(&native, &mut s);
        assert_eq!(unsafe { (native.live)() }, 0);
        assert!(s.held.is_none());
        assert_eq!(s.provider.cache.outstanding(), 0);
        drop(s);
        drop(bank);
        drop(ops);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn compiled_llama_native_router_provider_and_mixture_match() {
        let report = run().unwrap();
        let cases = report["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 7);
        assert_eq!(cases[1]["hits"], 24);
        assert_eq!(report["outstanding_end"], 0);
        assert!(cases.iter().all(|c| c["comparison"]
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v["bit_exact"] == true)));
    }

    #[test]
    fn layered_ffi_uses_distinct_cache_identities_for_same_experts() {
        let api = Api::load().unwrap();
        let ops = Ops::new(&api).unwrap();
        let original_bank = ops.bank().unwrap();
        let bank = two_layer_bank(&original_bank);
        bank.check().unwrap();
        let mut s = State {
            bank: bank.clone(),
            provider: Provider::new(bank.clone(), CACHE_BYTES).unwrap(),
            held: None,
            flag: AtomicBool::new(false),
            epoch: 101,
            pattern: 1,
            error: None,
            materialize_ns: 0,
            fail_bind: false,
            peak_leases: 0,
            fault: Fault::None,
            abort_checks: std::sync::atomic::AtomicUsize::new(0),
            abort_leases: std::sync::atomic::AtomicUsize::new(0),
        };
        let layer0 = bind_layer(&mut s, 0);
        let layer1 = bind_layer(&mut s, 1);
        assert_ne!(layer0, layer1);
        assert_eq!(layer0.len(), K * 3);
        assert_eq!(layer1.len(), K * 3);
        for expert in [52_usize, 3, 18, 33, 48, 63, 14, 29] {
            for role in 0..3 {
                assert_ne!(study::key(0, expert, role), study::key(1, expert, role));
            }
        }
        assert!(s.held.is_none());
        assert_eq!(s.provider.cache.outstanding(), 0);
        drop(s);
        drop(bank);
        drop(original_bank);
        drop(ops);
        api.close().unwrap();
    }
    #[test]
    fn execution_time_resolver_runs_after_native_routing_with_real_rust_cache() {
        let api = Api::load().unwrap();
        let native = Native::load_execution_time().unwrap();
        let ops = Ops::new(&api).unwrap();
        let bank = ops.bank().unwrap();
        let mut s = State {
            bank: bank.clone(),
            provider: Provider::new(bank.clone(), CACHE_BYTES).unwrap(),
            held: None,
            flag: AtomicBool::new(false),
            epoch: 71,
            pattern: 1,
            error: None,
            materialize_ns: 0,
            fail_bind: false,
            peak_leases: 0,
            fault: Fault::None,
            abort_checks: std::sync::atomic::AtomicUsize::new(0),
            abort_leases: std::sync::atomic::AtomicUsize::new(0),
        };
        let stats_before = s.provider.cache.stats();
        let reference = native.evaluate(&mut s, false).unwrap();
        let staged = native.evaluate(&mut s, true).unwrap();
        let stats_after = s.provider.cache.stats();
        assert_eq!(reference.ids, staged.ids);
        assert_eq!(
            reference.weights.map(f32::to_bits),
            staged.weights.map(f32::to_bits)
        );
        assert_eq!(
            reference.logits.map(f32::to_bits),
            staged.logits.map(f32::to_bits)
        );
        assert!(reference.out.iter().zip(&staged.out).all(|(a, b)| a == b));
        assert_eq!(
            staged.metrics[10], 1,
            "resolver callback must run in graph evaluation"
        );
        assert_eq!(staged.metrics[8], 1, "one scheduled CPU graph");
        assert_eq!(s.peak_leases, 24);
        assert_eq!(
            staged.metrics[9],
            (LENGTHS.iter().sum::<usize>() * K) as u64
        );
        assert!(s.held.is_none());
        assert_eq!(s.provider.cache.outstanding(), 0);
        assert_eq!(unsafe { (native.live)() }, 0);
        eprintln!(
            "execution-time resolver: ids={:?} gate_bits={:?} plan={} arena={} ctx_used={} graph_ns={} provider_ns={} copied={} private={} working_set={} cache_hits={} cache_misses={} peak_leases={}",
            staged.ids,
            staged.weights.map(f32::to_bits),
            staged.metrics[0],
            staged.metrics[1],
            staged.metrics[2],
            staged.metrics[5],
            staged.metrics[7],
            staged.metrics[9],
            staged.metrics[14],
            staged.metrics[15],
            stats_after.hits - stats_before.hits,
            stats_after.misses - stats_before.misses,
            s.peak_leases
        );

        s.fault = Fault::DuringCompute;
        assert!(native.evaluate(&mut s, true).is_err());
        assert!(s.abort_checks.load(Ordering::Acquire) >= 2);
        assert_eq!(s.abort_leases.load(Ordering::Acquire), 24);
        assert!(s.held.is_none());
        assert_eq!(s.provider.cache.outstanding(), 0);
        s.fault = Fault::None;
        s.flag.store(false, Ordering::Release);
        s.epoch += 1;
        assert!(native.evaluate(&mut s, true).is_ok());
        assert!(s.held.is_none());
        assert_eq!(s.provider.cache.outstanding(), 0);
        drop(s);
        drop(bank);
        drop(ops);
        drop(native);
        api.close().unwrap();
    }
    #[test]
    fn native_seam_cancel_before_binding_queued_and_before_expert_evaluation() {
        fixture(|n, s| {
            s.flag.store(true, Ordering::Release);
            assert!(n.evaluate(s, true).is_err());
            s.flag.store(false, Ordering::Release);
            s.provider.cancel_on_queue = true;
            assert!(n.evaluate(s, true).is_err());
            s.provider.cancel_on_queue = false;
            s.flag.store(false, Ordering::Release);
            s.fault = Fault::AfterBinding;
            assert!(n.evaluate(s, true).is_err());
            s.fault = Fault::None;
            s.flag.store(false, Ordering::Release);
            s.epoch += 1;
            assert!(n.evaluate(s, true).is_ok());
        });
    }
    #[test]
    fn native_seam_abort_inside_cpu_evaluation_retains_twenty_four_leases() {
        fixture(|n, s| {
            s.fault = Fault::DuringCompute;
            assert!(n.evaluate(s, true).is_err());
            assert!(s.abort_checks.load(Ordering::Acquire) >= 2);
            assert_eq!(s.abort_leases.load(Ordering::Acquire), 24);
            s.fault = Fault::None;
            s.flag.store(false, Ordering::Release);
            s.epoch += 1;
            assert!(n.evaluate(s, true).is_ok());
        });
    }
    #[test]
    fn native_seam_leases_block_eviction_and_snapshots_survive_context_reconstruction() {
        fixture(|n, s| {
            let original = n.evaluate(s, false).unwrap();
            s.fault = Fault::LeasePressure;
            let first = n.evaluate(s, true).unwrap();
            assert!(first.out == original.out);
            let saved = first.out.clone();
            s.pattern = 1;
            s.epoch += 1;
            s.fault = Fault::None;
            let next = n.evaluate(s, true).unwrap();
            assert_ne!(next.ids, first.ids);
            assert_eq!(first.out, saved); // owned captures, no native view escapes
            assert_eq!(s.peak_leases, 24);
        });
    }
    #[test]
    fn native_seam_rejects_provider_failure_stale_generation_wrong_projection_and_shutdown() {
        fixture(|n, s| {
            s.fail_bind = true;
            assert!(n.evaluate(s, true).is_err());
            s.fail_bind = false;
            for fault in [
                Fault::StaleGeneration,
                Fault::WrongProjection,
                Fault::Shutdown,
            ] {
                s.fault = fault;
                s.epoch += 1;
                assert!(n.evaluate(s, true).is_err());
                assert_eq!(unsafe { (n.live)() }, 0);
            }
            s.fault = Fault::None;
            s.epoch += 1;
            assert!(n.evaluate(s, true).is_ok());
            assert!(Provider::new(s.bank.clone(), CACHE_BYTES - 1).is_err());
        });
    }
}
