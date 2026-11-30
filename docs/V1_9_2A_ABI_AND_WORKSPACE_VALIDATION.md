# V1.9.2A — public CPU backend workspace validation

7 November2026. **PASS, scoped to bounded synthetic CPU-backend reuse.** Source/provenance gate and qualifications are in [the audit](V1_9_2A_SOURCE_PROVENANCE.md). No internal C/C++ structures are transmuted. The16-evaluation cap remains active for baseline and candidate.

## Minimal supported interface and allocation origin

Installed-commit CPU header declares cplan (work_size/work_data, thread count/threadpool, abort callback/data, use_ref), graph_plan and graph_compute. CPU C source confirms convenience evaluation calls graph_plan, then **ggml_new_buffer(ctx,cplan.work_size)** every call, then compute. This resolves the prior binary-only allocation-origin inference: work storage is context-owned on the convenience path; measured deltas include allocation overhead/padding, not just workspace payload.

Three options reviewed:

| Option | Decision |
|---|---|
|Convenience + capped reconstruction|Preserved unchanged as baseline/fallback|
|Public CPU backend synchronous graph_compute|**Implemented opt-in**; native backend owns work storage and replans each call|
|Direct cplan / C shim|Not required; no Rust struct representation or guessed binary offsets|

Exact public bindings: CPU init()->opaque handle; set_n_threads(handle,int); set_abort_callback(handle,bool(*)(void*),void*); base graph_compute(handle,graph*)→int status; base free(handle). C declarations are extern-C; callbacks use C ABI/one pointer. Constructor resolves all symbols before allocation, uses the pinned CPU init only, then sets one thread. No autoload/GPU backend.

CPU C++ graph_compute obtains a fresh native plan each call. It replaces its `new uint8_t[]` work storage only if required work_size grows; otherwise it reuses it. It supplies that storage, abort token and use_ref, then calls CPU compute. The backend destructor deletes work storage/context/backend. A persistent graph-plan object was deliberately avoided: its source shallow-copies cgraph with a FIXME, posing view/graph ownership risks. Native backend remains opaque.

Threadpool defaultsNULL, as in convenience mode; matching C implementation creates/frees the disposable pool per call. This experiment reuses **workspace, not the pool or entire plan**. Native plan is recalculated for each graph/edge change, so no old graph plan is retained. CPU use_ref defaultsfalse in matching source, same baseline behavior. Workspace alignment/allocation remain native-backend responsibility through its established allocator; no cache Vec is cast to native scratch.

Each compute registers a borrowed AtomicBool abort token, performs synchronous native compute, then unregisters the callback before token lifetime ends. The graph's exclusive mutable evaluation and lease ownership persist throughout. Backend is destroyed before the native context, then leases. No threadpool struct or cplan crosses the Rust boundary. Source CPU compute returns after native work/disposable pool cleanup; no asynchronous scheduler assumption.

## Fixed resource plan and limits

Same synthetic64 experts/top8/D=F256, Q4_K gate/up and Q6_K down. All source/hash/identity/slot/view checks remain. Added **64KiB planned backend/workspace/metadata allowance** to the original41,684,992-byte plan: **41,750,528 under50,331,648 (48MiB)**, checked before fixture allocation. Existing4MiB reserve remains. Source-driven fixed graph dimensions/thread count constrain workspace requirements; baseline convenience growth bounds the corresponding scratch payload below its3,616-byte total allocation delta. 64KiB is a conservative fixed-fixture allowance, **not a native allocator hook or general backend cap**. Arbitrary larger graphs are not exposed; another shape/backend requires its own plan/review.

Exact private backend workspace size/address/allocation-count are not exposed by this public API and were not read through private offsets. Thus workspace retention is supported by exact source plus flat graph-context measurements, not a heap-allocation trace. Source resizes native work_data as necessary. Threadpool/runtime heap allocations can still occur each call. Whole-process memory, unique resident RAM and4GiB compliance remain unmeasured. Native work size/alignment were not fabricated; plan includes a conservative allowance instead of claiming a direct exact-size sensor.

## One retained bounded A/B batch

After the ABI/source gate, executed baseline and candidate CLI once each, identical seven deterministic routing traces and synthetic quantized bytes. Each path14 primary candidate calls plus one sequential fresh-context comparison; all graph contexts capped16. Existing synthetic unit tests are separate validation, not additional performance samples.

| Metric | Convenience baseline | Public backend candidate |
|---|---:|---:|
|Context before first call|1084000|1084000|
|Context after14 calls|1134624|1084000|
|Growth/call|3616 bytes|**0 observed**|
|Total14-call growth|50624 bytes|**0 observed**|
|Peak cache /pending|max1019904 /73728|same|
|Outstanding /live leases|max2 /24|same|
|Named plan bytes|41684992|41750528|
|First-evaluation CPU µs range|493.7–512.7|499.0–522.9|
|Same-binding replay µs range|485.2–497.3|485.1–497.6|
|Graph construction µs|105.5|111.9|
|Fresh graph construction µs|81.8|77.9|

Each of14 before/after candidate context samples equals1084000. Baseline samples rise by3616 every call. **50624 bytes of repeated graph-context consumption eliminated** in the tested sequence; native work storage moved outside that context and is retained, not eliminated altogether. No statistically justified latency speedup; sequential warm-cache effects/scheduling confound single observations. Graph construction numbers exclude backend initialization. Internal backend plan/work-buffer allocation sizes/time are not separately measured.

Both modes: **90 stage comparisons /157440 values bit-exact**, max absolute/relative error/RMSE0. All primary candidate arrays also agree across modes; source projection hashes/route bits unchanged. Reordered routes, hit/miss/mixed states, graph clear/re-expand and new context remain numerically exact. Raw records:

- artifacts/v1_9_2a-baseline.json, SHA256 `432fe7e2d0c7dabd6ec2c2b781dcfb2823f2093b677b831bd0e027043656308c`.
- artifacts/v1_9_2a-reuse.json, SHA256 `96f7d7cb19d7f893898cf5ceabc89ee18822dc2c65bed57ed534fb59e22c6419`.
- Both stderr empty/exit0; summaries/cross-mode comparison retained. No SSD/model throughput claim.

Retained raw A/B files inherit V1.9.1's stale source_gap text saying CPU-source review was declined. Approved receipts/audit **supersede that historical description**. Final code corrects the new feature's field; captured raw evidence/hashes remain unchanged. No extra A/B run solely to refresh metadata. Numerical and allocation paths were unchanged by this descriptive correction.

## New correctness tests and limits

Four new tests: complete native reference/reuse parity with all14 context deltas zero; actual nonzero native abort after a test-only identity node sets cancellation with24leases retained;16 successful flat evaluations then attempt17 blocked even after edge clear/rebuild; one backend used first on a small F32 add graph then a different quantized graph after old context destruction, validating replanning and successful increased-work-demand handling without stale context references. Exact private workspace reallocation count is **not** measured by the last test.

Existing in-native-callback eviction/provider-shutdown test also runs with backend reuse when the feature is enabled, and remains baseline-only without it. Backend free/context destroy ordering, old-view rejection, cache integrity, failed-source draining and cancellation-before-materialization tests preserved. Native abort is not arbitrary worker-crash recovery; no worker crash was induced. No mid-kernel memory release; native abort checks between operation boundaries.

Combined optional tests146passed, baseline feature tests142passed; normal core84/reliability86; frontend6/evaluator6/metadata11/mocked-transfer9 passed; format/builds passed. Full commands/counts/exclusions in TEST_RESULTS. No production behavior or default feature changed.
