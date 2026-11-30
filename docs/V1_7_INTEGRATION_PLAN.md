# V1.7 — proposed CPU expert-provider boundary and parity gates

4 November 2026. **Design only; none of these interfaces or experiments was implemented or executed.** The existing Qwen1.5B backend, approved runtime, worker allowlist, chat persistence, tests and builds remain unchanged. [Compatibility decision](V1_7_SPARSE_MOE_COMPATIBILITY.md), [routing/layout analysis](V1_7_TENSOR_ROUTING_ANALYSIS.md) and [CPU/memory model](V1_7_CPU_KERNEL_AND_MEMORY_FEASIBILITY.md) provide the evidence and uncertainties.

## Choose an existing backend extension

| Strategy | Correctness / implementation cost | Memory and maintenance | Decision |
|---|---|---|---|
|A: isolated CPU llama.cpp extension|Retains tokenizer, attention, RoPE, routing, KV, quantized arithmetic and sampler; still requires invasive loader/provider lifetime work|Explicit expert residency becomes possible only after changing loader/buffer ownership; maintained patch must follow upstream CPU paths|Recommended, staged and parity-gated|
|B: standalone sparse runtime using Horizon cache|Must reproduce every model's graph, quantized arithmetic, tokenization and state; highest correctness risk|More ownership control but recreates kernels/model support, numeric tests and security surface|Reject as first integration strategy|

The cache cannot be attached through llama-server's HTTP stream: that surface delivers tokens, not route barriers or weight buffers. A future research worker must embed a pinned backend build and an internal provider. Production Qwen keeps its original executable/protocol. Promote only after separate review, explicit acquisition/execution approval and parity evidence.

## Actual upstream modification boundaries

This is a source map, not a claim that an upstream extension API exists.

| Boundary / source | Required work and invariant |
|---|---|
|[llama-model.cpp](https://github.com/ggml-org/llama.cpp/blob/master/src/llama-model.cpp), per-model tensor creation|Keep tensor descriptors and all native dimensions, identify routed versus resident/shared weights; do not silently allocate full expert stacks.|
|[llama-model-loader.cpp](https://github.com/ggml-org/llama.cpp/blob/master/src/llama-model-loader.cpp), load_all_data/buffer planning|Defer expert payload allocation/loading while retaining checked shard/range metadata; avoid eager full-stack copies/touches. No ordinary mmap/RSS assumption substitutes for this.|
|[llama-graph.cpp](https://github.com/ggml-org/llama.cpp/blob/master/src/llama-graph.cpp), build_moe_ffn/build_lora_mm_id|Introduce a CPU demand-read barrier after the actual route is evaluated and before expert kernels consume weights. Preserve FFN graph, final weights and original slot order.|
|[Evaluation callback example](https://github.com/ggml-org/llama.cpp/blob/master/examples/eval-callback/eval-callback.cpp)|First use as a bounded observation mechanism; it cannot by itself supply arbitrary expert pointers or prevent loader residency.|
|[Stock CPU indexed matmul](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-cpu/ggml-cpu.c), [tiled path](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-cpu/tiled/tiled.cpp), [repack path](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-cpu/repack.cpp)|A reviewed slot bank/remap or provider-backed addressing contract; every enabled path must hold verified buffers. Do not mutate a shared tensor's data pointer while compute is in flight.|
|CPU graph completion/abort and worker controller|Release leases only after all tasks finish or are safely joined; propagate failure to exactly one terminal event. Backend abort support is not forced cancellation of a blocked file read.|

Start by proving small synthetic CPU arithmetic, not by patching all these paths at once. No backend source was fetched into a build, compiled or run in V1.7. Pin/review the complete relevant source and its license before future work; rolling web-source observations do not establish binary ABI compatibility.

## Proposed interface: HorizonExpertProviderV1

This is an internal, versioned semantic contract, not JSON tensor transport or a stable C ABI. Control remains in Rust; a small C-compatible ownership wrapper can bridge a CPU backend later. No panic/exception crosses the foreign-function boundary. No model or frontend input can select arbitrary code, paths or endpoints.

```mermaid
flowchart LR
    R[Native evaluated router] --> D[Immutable exact IDs and gate weights]
    D --> Q[Bounded demand tickets]
    H[Optional advisory hints] -. spare budget only .-> Q
    Q --> V[Checked ranges and mandatory verification]
    V --> L[Aligned immutable expert leases]
    L --> C[Existing CPU expert arithmetic]
    D --> W[Native weighted combination]
    C --> W
    C --> F[Completion fence then release]
```

| Record / operation | Required fields and semantics |
|---|---|
|ModelRevisionV1|Approved whole-model/shard SHA-256, architecture/config/tokenizer identity, source manifest version, quantization ABI, backend revision; opaque model epoch. No cache sharing merely by model name.|
|ExpertKeyV1|Model epoch/digest, layer ID, native expert ID, projection role (gate/up/down/fused), fragment index and representation revision. Checked architecture ranges.|
|TensorSpanV1|Shard identity; absolute offset/length; logical shape, storage strides; ggml type, block width/bytes, quantization version; alignment/padding; expected digest. All multiplication/addition checked before reserve/read.|
|RouteBatchV1|Request/generation/step/layer, token positions, native IDs[K,T] in original order, final gate-weight bit patterns, normalization/scaling/shared-branch descriptor. Immutable after evaluation. Optional hints are a separate type.|
|reserve/demand|Atomically reserve the needed live-set plan and issue bounded tickets; coalesce same immutable key. Busy/budget exhaustion waits within deadline or fails; never substitute or overcommit.|
|poll/await-ready|Worker-side wait only. Returns verified immutable projection leases or explicit errors. It must not run blocking file I/O on a Tauri/UI thread.|
|ExpertLeaseV1|Provenance/key/generation and backend-aligned read-only views; private construction after complete verification; lifetime owner for all projections. Raw pointers never outlive their handles.|
|compute/fence/release|CPU receives the exact selected projection views and original slots. No cache lock held through matmul. Completion fence covers all participating kernel tasks before release. Wrapper prevents double release.|
|cancel/drain/destroy|Mark tickets cancelled, prevent publication, drain outstanding work, fence compute, release owned handles. Destroy requires no active leases, or retains their charged owner until release.|

### Payload and thread ownership

Reuse actor ownership, bounded channels, LRU, immutable leases, pre-allocation reservations and late-result discard. Extend, rather than weaken, the ledger: resident+leased+queued+active+completed-pending payload, alignment padding, staging, spare pools and backend repacks all count. A second cache/model epoch cannot escape the old lease budget. Resident trunk, KV, graph/runtime, desktop and reserve have separate limits within the combined plan. The existing job commit cap and pressure guard remain independent safety checks.

The current256-descriptor/64KiB-payload/8MiB-cache limits remain unchanged. A future manifest must explain how larger expert projections/fragments are admitted without partially exposing an expert. Multi-projection acquisition needs all-or-nothing reservation or a bounded sequential plan that cannot deadlock holding some leases while waiting for impossible remaining budget. Prompt batches can require many unique experts, so reject or split the microbatch before computation; never drop selected IDs to fit.

One cache actor coordinates up to a fixed number of I/O workers. The initial CPU pool can retain four compute threads, but source workers/stacks are additional resources. Do not block every ggml compute thread waiting for tasks that require that same pool. A route barrier outside the compute pool is the initial design. Publish a read-only route-to-lease mapping snapshot only after all required weights are ready; no reentrant callbacks holding actor locks.

### Source trust and errors

Model-provider verification is a new trust boundary. Standard GGUF lacks per-expert cryptographic provenance; create a trusted checked range manifest only during a separately approved import, after full artifact identity verification. Expected range hashes must be bound to that verified revision. Read-only handles deny replacement during the active source lifetime; reopening/replacement requires a new epoch and full identity check. Do not reuse the synthetic optimization as permission to omit file verification.

Errors distinguish unsupported layout/type, invalid identity/offset/shape, short I/O, corruption, budget, cancellation, deadline, worker crash and backend failure. Corruption/identity mismatch never produces a lease or an automatic alternate expert. A bounded retry for a genuinely transient I/O failure must retain exact source identity, consume the same read/time allowance and never bypass verification. Default fail-closed behavior is preferable until retry evidence exists.

Cancellation is idempotent. Already-started OS reads may finish; their buffers/reservations remain alive and their results are discarded. Compute using leases must finish or reach a safe backend abort/fence before those buffers are freed. A hard deadline can terminate only the owned research Job Object; process death closes handles, and no result may then update a terminal request. Do not promise immediate interruption inside ReadFile or `Drop`. Partial/uncertain KV after cancellation/failure is discarded or reset before reuse. Recovery starts a new generation/epoch; old tickets cannot publish into it.

No untrusted code execution, GPU backend, pagefile tuning, global cache eviction or memory locking is needed by this contract. The experimental worker remains separately allowlisted, bounded and unprivileged. Existing authenticated loopback/IPC limits remain intact if a future control adapter uses them; expert data stays inside the worker to avoid JSON/base64 copies.

## Future parity-validation methodology — not executed

Reference A and candidate B must use identical approved artifact bytes and quantization, tokenizer/input token IDs, chat template, RoPE/context/KV settings, backend revision, CPU dispatch, thread count and sampler state. Initially compare one deterministic CPU thread, then the supported four-thread path. Do not compare a different floating-point model to a quantized candidate and call it loading parity.

At checkpoints compare source bytes/shape/type, router logits, selected ID order, final weights, each projection output, expert activation/down output, combined FFN output, residual, logits and KV state. Use teacher-forced fixed input tokens to isolate error propagation before comparing free-running generation.

| Test family | Required outcome |
|---|---|
|All-hit / all-miss / eviction / reload|Same route, bytes and expert arithmetic; no leased eviction or stale views|
|Exact and near top-k ties|Same native IDs/order under the pinned reference; no new sorting/threshold rule|
|Quantized block alignment / mixed types / fused projections|Exact range bytes and correct supported kernel contract; malformed shapes/offsets/types rejected before compute|
|Corruption / truncated reads / source replacement|Fail before lease publication; new epoch required for replacement|
|Queued/active/ready cancellation and late completion|No cancelled publication, buffer reuse before drain or double completion; live compute retains leases|
|Multiple tokens sharing experts|Coalesced loading allowed, but each activation/gate occurrence preserved; no dropped rows|
|Worst-case unique-expert microbatch|Planner fits charged live set or reduces/rejects batch before execution; no partial deadlock|
|Prediction miss|Fetch and execute actual selected expert, with identical output; wrong prefetch only affects cost|
|Long-context and repeated requests|Correct KV capacity/positions/prefix provenance; cancellation cannot preserve uncertain partial state|
|Crash/restart|Owned worker/tree/resources cleaned; old generations rejected; production chats and real backend remain intact|

Same-path loading-only parity should first demand bit-identical outputs. If an unavoidable approved kernel change alters arithmetic, preregister per-tensor tolerances and rationale before testing: for example an initial FP32 investigation threshold of absolute1e-5 plus relative1e-4, **not a validated universal threshold**. IDs, weight bytes and source identities always require exact equality. Quantized kernels/accumulation may need different justified criteria; tolerances cannot be loosened post hoc to hide a wrong expert.

Record max/RMS errors, reference scales, logit margins and divergence location. Numerical closeness does not guarantee identical argmax/sample tokens near a decision boundary. Exact token agreement does not establish broad coding quality. A separate fixed coding/instruction suite, preserved raw responses and independent correctness checks are needed later. Executing generated code still requires the separately verified isolated environment and explicit consent; this design does not enable it.

Parity failure, memory overrun, incorrect cancellation or a hidden full expert allocation blocks promotion regardless of cache-hit rate. Quality-recovery training or changed routing is not a workaround for loading errors.

## One next milestone: V1.8 synthetic expert-to-CPU parity boundary

**Propose, do not run:** a standalone in-memory fixture connecting the existing lease mechanism to pinned ggml CPU operations, with hand-authored deterministic F32 matrices, no tokenizer/learned weights/model loader. This directly tests the missing lifetime/compute contract before larger manifests or storage tuning.

Suggested fixed scope: four experts, D=8,F=8, two selected per fixture route; three256-byte projections per expert. Baseline owns the ordinary full reference stack; candidate uses verified leases plus a small explicitly charged aligned gather bank, retaining the native selected-slot order. A1536-byte cache holds exactly two768-byte expert payloads, so a route change can force eviction; all cache variants stay below4KiB. Total matrix/staging payload at most64KiB, at most two pending jobs/two source workers; bounded fixture count, at most5seconds execution and64KiB reports. These are proposed test limits, not current capabilities or a build-memory cap. A gather copy is acceptable for this first proof and must be reported; it is not zero-copy integration.

Acceptance: identical native CPU projection/SiLU/weighted-combination outputs with full tracing off, exact route/byte identity, cold-miss/hit/eviction/corruption/cancellation checks, leases held until CPU completion, zero stale publication and strict charged payload/queue limits. Synthetic top-k inputs exercise ties without pretending to reproduce a real model's router. Do not expand into Q4_K or a model if F32 fails. Passing establishes only a small CPU/provider boundary, not GGUF-model compatibility.

Prerequisite: inspect availability, pin and license-review the CPU source/toolchain. Any missing dependency/source acquisition or execution/build approval is a separate gate; the web research permission is not permission to run third-party code. Keep this separate from the production workspace dependency graph and do not replace the installed runtime. No physical expert-file read, retained-file access, model download or model execution is part of this proposed V1.8 scope. Actual model manifest inspection and full parity runs require later explicit approval.

## V1.7 review, preservation and rollback

Actual deliverables are four new Markdown reports only. Inspections used scoped `Get-Content`/`rg` on existing project sources/reports; primary documentation/source text was read through the web tool. A short trusted inline `python -B -` arithmetic calculation evaluated the displayed parameter/byte formulas; it did not read model/test data, import inference code or run a benchmark. Scoped SHA-256 checks cover103 existing source/config/test-result/binary files before and after documentation. This is a preservation check, not an executed regression suite.

An additional trusted inline `python -B -` documentation review passed: all13 local report links exist, all code fences pair, no replacement characters, and independent expert-size/no-hit-traffic/F16-KV assertions match for all three architectures. Four documents total about6,700 words. These ad hoc documentation/arithmetic checks did not add or change repository test code; no performance result was generated.

No code/test changes: regression tests, formatting/build commands, desktop interaction and inference were **not rerun**. Existing passes remain historical in TEST_RESULTS; it is intentionally not edited per this task's instruction. No claim of newly verified UI responsiveness, model parity, SSD throughput, physical-memory compliance or thermal safety.

Known-good application/helper binaries are left in place, with older source/binary rollback bundles preserved under `artifacts/v1_6_4-before` and earlier milestones. For this docs-only milestone no binary/source rollback is necessary: disregard the four V1.7 reports to return to the prior behavior. Do not restore/delete AppData, chats, models, retained synthetic data, approval sentinels or experiment evidence. Future integration rollback must keep the production adapter selectable and remove only the experimental adapter registration after preserving its evidence.
