# V1.9.2 — reusable CPU work storage gate

7 November 2026, Asia/Calcutta. **Result: BLOCKED by missing exact CPU-plan ABI/source evidence.** Existing bounded reconstruction remains the working fallback. This does not mean the runtime lacks the feature: exported planner/compute functions exist. No candidate was implemented or called with an inferred struct layout. No network, model/weight reads, SSD experiment, dependency install or production change.

## Local inspection and exact blocker

Read AGENTS.md, the three V1.9.1 reports, TEST_RESULTS, current graph/provider/lease/FFI code and cached b12015 ggml.h/CPU ops. Scoped repository and installed-runtime inventories found no ggml-cpu.h, ggml-cpu.cpp, ggml.c or declaration/definition of `struct ggml_cplan`. The installed runtime distribution contains DLLs/executables, not the missing headers/implementation. No private-directory or unrelated-project scan. The user explicitly prohibits network requests during this milestone; earlier documentation approvals are not reused.

Installed CPU identity remains ggml0.28.0/a34de8618/b12015, using exact-hash ggml-base.dll and ggml-cpu-x64.dll. Read-only static inspection with the already-installed Visual Studio dumpbin confirms:

| API | Local evidence | Safe-use decision |
|---|---|---|
|ggml_graph_compute_with_ctx|Existing checked ABI binding, native executed baseline, exported RVA0x93A0|Continue bounded baseline|
|ggml_graph_plan|Exported RVA0x5BC0|Full signature/returned plan layout not locally verified; do not call|
|ggml_graph_compute|Exported RVA0x66D0|Plan and threadpool/abort/workspace contract unverified; do not call|
|ggml_cplan|No matching local CPU header/type definition|Cannot safely declare, size, align, populate or retain it|
|CPU backend init/threadpool/abort functions|Export names present|Names do not establish reusable backend-plan ownership or callback semantics|

The cached general header has a compute example/comment, not the CPU cplan declaration. It does declare `void * ggml_new_buffer(struct ggml_context *ctx, size_t nbytes)` and the gradient/context reset APIs. No CPU ABI was borrowed from upstream master, memory or another version. A by-value struct/hidden-result ABI, plan size, member offsets, workspace alignment, threadpool ownership and abort callback data lifetime all need exact matching evidence. Guessing an opaque-sized struct from disassembly would not satisfy that requirement.

## Allocation origin: evidence versus inference

Static binary evidence is saved in `artifacts/v1_9_2-cpu-exports.txt`, cpu-headers.txt, cpu-imports.txt and convenience-disasm-fixed.txt. This is inspection of existing bytes, not execution of downloaded code or a source replacement.

The PE preferred image base is0x180000000. The convenience function at0x1800093A0 calls0x180005BC0 (exported planner), takes a size from its stack-local result, calls IAT0x1800DE220 with the supplied context and that size, stores the returned pointer into the local plan, then calls0x1800066D0 (exported compute). The import address table begins0x1800DE108; entry35 at0x1800DE220 names **ggml_new_buffer**. The cached header independently identifies its context/byte-count signature.

This supports **per-call context-owned work-buffer allocation** as the convenience-wrapper cause. There is no graph-construction call visible in this small wrapper. It is not a proof that every byte of measured growth is workspace payload: object overhead/alignment, planner internals and CPU worker behavior remain unknown without implementation source. No unverified cplan member offsets are used in code. Exact source-level attribution is therefore incomplete, explicitly distinguished from the observed binary call sequence.

The first dumpbin range command omitted0x prefixes and failed with LNK1147 before producing a disassembly; the corrected bounded range succeeded. No executable/model/test failure resulted. Both diagnostic outputs are retained. No DLL was patched.

## One bounded baseline verification, no candidate A/B

Executed the existing V1.9.1 fixture unchanged using synthetic weights/routes. Seven epochs,14 evaluations on one persistent candidate context, one native clear/re-expansion, then a sequential fresh context. Same64 experts/top8/D=F256, native Q4_K gate/up and Q6_K down; leases, source validation and views unchanged.

| Quantity | Actual baseline | Reusable candidate |
|---|---:|---|
|Context used after2 evaluations|1,091,232 bytes|Not run|
|Context used after14 evaluations|1,134,624 bytes|Not run|
|Growth over12 calls|43,392 bytes =3,616/call|Unknown|
|Growth eliminated|**0 bytes; no path changed**|Not established|
|Cache peak|1,019,904 bytes|Not run|
|Peak pending reservations, included in cache|73,728 bytes; max2 outstanding|Not run|
|Checked named component plan|41,684,992 bytes under48MiB|No additional workspace allocated|
|Initial candidate construction|114.0µs|Not run|
|Fresh-context construction/destruction|85.5 /68.6µs|Not run|
|First candidate evaluation|502.0–691.0µs|Not run|
|Same-binding replay|490.3–641.3µs|Not run|
|Fresh-context native evaluation|525.6µs|Not run|
|Full stage parity|90 comparisons/157,440 values, bit-exact|Not run|

Maximum absolute/relative error and RMSE0. Router identities/weights, changed routing, stale view protection, leases and clean teardown remain verified by the unchanged fixture/tests. Times are monotonic single-run development-build observations; no statistical latency improvement claim. Concurrent checks can affect timings. Whole-process committed/resident memory was not sampled. The component plan includes the reference/candidate arenas, cache/pending payload, source bank, reports and reserve; it is not a4GiB physical-memory bound.

Raw baseline: `artifacts/v1_9_2-baseline.json`, **3,217,241 bytes**, SHA-256 `3def1e45adaf372242af05177e3ade105ee8d01d0c0fb5eac2c806d7d4012554`; empty stderr, exit0. Derived v1_9_2-summary.json and test-totals.json. No candidate workspace, performance result, eliminated allocation, resize behavior or planner cancellation capability is claimed.

## Correctness and skipped candidate checks

Existing142 combined-feature tests passed, including native routing, changed routes, hit/miss/eviction, views, graph reconstruction,16-call cap, cancellation inside native evaluation, leases through completion, provider shutdown during native evaluation and source-worker/result-failure handling. Normal core84/reliability86, frontend6, evaluator6, metadata11 and mocked transfer9 passed. Formatting, optional fixture/helper/native desktop and frontend builds passed. Counts overlap; ignored real-model tests remain skipped.

Reusable-plan allocation/alignment, resizing, graph compatibility invalidation, threadpool/abort callback behavior, cancellation/failure cleanup **were not tested**, because the ABI gate failed. Real native-worker crash/nonzero native status remain untested as in V1.9.1. Existing injected wrapper failure is not a backend failure. No assertion/abort-provoking malformed C calls were made.

## Minimal candidate requirements after evidence becomes available

Review locally supplied exact b12015 CPU header/implementation (or separately authorize future retrieval outside this milestone). Confirm signatures/layout, required workspace size/alignment and synchronous ownership. Only then bind the pinned API or use a reviewed native shim; keep threadpool/callback configuration identical to baseline. Allocate one bounded caller-owned aligned work buffer with checked arithmetic; retain plan/workspace/callback ownership through completion. Re-plan on graph identity/shape/edge requirements changes; replace storage only while idle; include it in the existing48MiB plan. Never shrink top-k, reset a live context, omit leases or remove the16-call cap. None of this candidate design is implemented here.

This is a narrow prerequisite for real CPU provider integration, not justification for another cache algorithm or broad parameter sweep. [Replay-cap decision](V1_9_2_REPLAY_CAP_DECISION.md) and [exact commands/results](TEST_RESULTS.md).
