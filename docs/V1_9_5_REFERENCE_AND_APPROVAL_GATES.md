# V1.9.5 — reference, native ownership and approval decision

8 November 2026. **CONDITIONAL.** Exact non-expert ranges and fixed-input plans are prepared, but the native attention/KV/scheduler target is not yet compiled or lifetime-validated. No Gate A request or full-layer execution is approved. No real weights, source files or models were downloaded in this milestone.

## Reference and candidate

Use the same fixed native source pin and GGUF revision in [the architecture audit](V1_9_5_COMPLETE_LAYER_ARCHITECTURE.md). One native CPU thread, no GPU backend loading, LoRA/control vectors disabled through valid native objects, explicit F16 KV/non-flash causal attention, original16-layer hparams and an explicit stop after layer0's second residual. No vocabulary head or final model norm.

**Reference:** conventional resident non-expert weights and the eight dynamically selected real experts already native-resident before the Gate B layer evaluation. Maintain an explicit checked original-ID→compact-bank map. Full64expert weights are not requested; this is a selected-resident native reference, not a stock whole-checkpoint run. Selection must agree with the earlier real prefix before any expert is used.

**Candidate:** identical non-expert weights/input/mask/positions/KV policy; actual native router supplies original top8IDs/order/gate-weight bits; Horizon acquires the corresponding verified projection fragments, retains leases, copies packed bytes into selected native banks and runs the same native FFN/reduction. Preserve current native arithmetic; cache storage cannot choose routing.

Both paths share model-builder and CPU kernels, so bit parity proves this integration equivalence, not independent checkpoint correctness, training provenance or model quality. A later separately authorized stock llama_context checkpoint trace would provide a stronger baseline but requires more source/model-loading/memory scope. Official unquantized Transformers outputs would also be useful, but quantization/precision and operator ordering differ; their token/output differences cannot automatically be blamed on the provider. No such runtime/model/package or full checkpoint is requested here. Independent V1.8.3 metadata-parser agreement verifies descriptors, not numerical layer execution.

## Smallest native extension and ownership barrier

The existing actual-MoE-method seam is retained unchanged. A **new test-only layer target** should compile the original pinned OLMoE layer body and required graph/KV helpers. Candidate source strategies: the ordinary architecture translation unit needs missing`src/models/models.h`; a reduced extraction must retain exact original layer statements/helper arithmetic and an inverse-edit/method-identity audit like V1.9.3R. Do not silently replace it with an independently written transformer. Determine the final compiler/linker closure offline first; new source retrieval needs its own precise approval.

The cached code proves that public CPU scheduler compute has a synchronous wrapper and explicit synchronization, and that scheduler reset invalidates its allocated tensors. It does **not** prove the proposed extended harness has correct ownership. Required execution sequence:

1. Own immutable non-expert source/weights and external KV backing for the request. Construct a non-null **CPU-only** scheduler, native memory context, ubatch/input objects and valid no-op control-vector/LoRA containers. Do not reuse the old null scheduler/mctx FFN-only setup.
2. Use native input/slot/apply methods, then execute the native prefix through attention, first residual `r`, post-attention norm `z` and router. Synchronize scheduler and CPU before readback. Capture all required checkpoints and original IDs/weights as owned data.
3. Before clearing/resetting anything, copy `r`, `z`, exact router IDs and weights into owned persistent leaf buffers independent of scheduler allocations; retain original weights and KV. Protect these buffers by source epoch/request/generation tickets. `ggml_graph_clear` alone is not a lifetime argument. No stale intermediate tensor pointer may cross reset/reconstruction.
4. Discard the old scheduler-allocated graph views before reset. Construct the native FFN suffix/final residual from the persistent leaves in a fresh graph/context. If its native router is recomputed from the saved `z`, require exactly identical original IDs/gate bits; never use a fresh routing decision silently. No live data-pointer rebinding or GPU expert-cache substitution.
5. Acquire all1024expected fragmentleases only after exact selection and reservations. Reject a missing/wrong tensor, source epoch, projection, quantization descriptor, lease generation or insufficient budget before native expert use. Preserve original top8 even if it cannot fit; no reduction of top-k.
6. Execute native expert matmuls/SwiGLU/weighting/ordered sum, then add the saved first residual with the original arithmetic order. Synchronous compute status **and** explicit completion fence must succeed before publication/releasing leases. On abort, synchronize/drain first, suppress output, reconstruct; an unsupported immediate kernel interruption is never promised.
7. Destroy scheduler/backend resources while their tensor buffers/callback objects remain alive, then graph/views/KV/native banks, and finally leases/source. Fixed worker timeout kills/reaps only that worker if safe native completion cannot be established. Prior16-evaluationcap and context-reconstruction fallback remain; persistent multi-request replay is not part of the first layer case.

Across separate user approval turns, **do not preserve live native pointers or hold a waiting worker**. Gate A exits; Gate B's fresh prefix must reproduce saved hashes/trace before expert requests. This is why the second transfer explicitly includes prefix weights again.

Public scheduler callbacks observe evaluated tensors; returning from a scheduling/async call is not a completion fence. Do not bind weights after evaluation has already started. The reference and candidate's chosen staging may alter temporary storage without changing F32 bits, but that must be tested, not assumed.

## Stage acceptance plan

| Capture | Required comparison /special case |
|---|---|
|Input|Original token50279/source row hash and decoded2048F32bits, or separately labeled synthetic case.|
|Input norm|Unscaled RMS result and learned-scale result, stored F32 epsilon.|
|Q/K/V|Every projection value before normalization; exact packed bytes and dimensions preserved.|
|Q/K norm and RoPE|Normalized flattened2048vectors, then `[128,16,1]` rotated results; native positions/type/config captured. No per-head norm substitution.|
|KV/mask|F16stored K/V bytes, selected native views/index/sequence metadata, mask zeros/negative-infinity locations; no prior request state.|
|Attention|Scaled/masked scores, softmax probabilities, V product/recombined heads; optional internal unexposed nodes need test-only callbacks. Non-finite mask entries compare by exact intended classification, not RMSE.|
|Output projection /first residual|Full2048values each; saved residual bits must survive reconstruction.|
|Post-attention norm /router|Full normalized input,64logits/probabilities, exact8original IDs/order and gate-weight bits. No selected-weight renormalization.|
|Selected experts|Every gate/up/native SwiGLU/down/weighted contribution; hashes/types/shape/stride/slot map and lease generations.|
|Mixture/final residual|Native ordered top8sum, final2048layeroutput, no output-head norm/projection.|

Primary acceptance is bit-exact for identical pinned CPU execution and copies of identical weights/inputs. Report maximum absolute/relative error (with an explicitly stated near-zero denominator floor), RMSE and first differing stage. If arithmetic/reduction order genuinely changes, retain raw results and explain numeric variation; **do not silently relax the acceptance threshold**. F16 KV conversion is part of both reference and candidate and must not be confused with cache error. A differently quantized/precision-independent reference would need separate tolerances and cannot replace this gate.

Planned safety preflight before any learned read: missing Q/K norm or projection, invalid dimensions/strides/blocks/ranges, bad local packed scales/hash, stale source/generation, cancelled queued load, cancellation before binding and inside native compute, insufficient cache/scheduler/workspace budget, allocator failure, scheduler reset with stale views, provider shutdown, KV discard, cleanup/recovery and guard16/attempt17. Use existing trusted synthetic sources for destructive cases, not repeat learned downloads. The new native attention/KV tests **have not run** in V1.9.5.

## Separate future gates

**Source/implementation prerequisite:** recover or avoid the126257-byte missing pinned model header with reviewed scope; establish a minimal actual-layer compiler/linker target; verify scheduler memory at bounded capacity, KV ownership, completion/cancellation and cross-barrier snapshots. No source fetch, build or full-layer evaluation was performed here. A “header exists upstream” claim is not a usable local build.

**Gate A, only after that prerequisite:** present the10exact non-expert/embedding ranges, **11,076,736-byte** shared transfer cap,96MiBcomponent ceiling and fixed execution scope. Obtain explicit approval, then retrieve only these bytes and execute the attention/norm/router prefix to discover top8. Record all64scores and exact IDs/weights; no expert execution. Release raw data/worker, retain bounded receipts/trace.

**Gate B:** use genuinely evaluated new IDs to prepare24projection ranges; separately approve their32,636,928bytes plus11,076,736fresh prefix bytes = **43,713,664bytes**,34logical requests, proposed384MiBcomponent ceiling. Fresh prefix must match Gate A before any expert request. Then compare resident/candidate complete layer, release all resources and stop. A plan containing null selected IDs cannot authorize expert retrieval.

## Explicit final answers

1. **Required non-expert weights:** four norms (`attn_norm`, `attn_q_norm`, `attn_k_norm`, `ffn_norm`), Q/K/V/output attention matrices and F32 router; exact9ranges in the manifest. Optional chosen-token embedding row adds1152bytes. All are presently unavailable as retained verified payloads.
2. **Real token input:** yes in principle, via verified Q4_K row50279 and native get-rows decoding. No row or native input computation occurred now; tokenization/full-table behavior remains outside scope.
3. **Attention/KV plan:** native RMS/QKV/QK-norm/NEOX-RoPE/causal non-flash attention, F16K/V, seq0/pos0,256capacity with only slot0valid, actual native KV bookkeeping/store/views. Must compile/test its ownership first.
4. **Resident memory:** layer0encoded non-expert11,075,584bytes, optional row1152; selected8experts32,636,928plus cache/gather duplication; one-layerKV2MiB. Component proposals94,638,592under96MiBforGateA and373,166,592under384MiBforGateB. These are bounds requiring preflight, not measured process peaks.
5. **Gate A transfer:** preferred CaseB **11,076,736bytes /10ranges**, no current authorization. CaseAalone would be11,075,584/9.
6. **Selected experts:** only the actual native router on post-attention normalized activations determines them. No old expert list is embedded in this plan.
7. **Gate B:** new exact8IDs/24ranges, hashes/types checked, fresh prefix reproduction, new43,713,664-byte plan and memory/cancellation review, then separate explicit approval.
8. **Reference correctness:** pinned native selected-resident versus provider stage parity, exact source/weight/input/position/KV arithmetic, full raw captures. Shared kernels do not constitute an independent checkpoint reference; later stock-runtime comparison remains valuable.
9. **Before a first model token:** all16layers/actual propagated hidden states, tokenizer/input sequence, final norm/vocabulary logits/sampling, full-model deferred loading and scheduler integration, meaningful multi-tokenKV/positions/masks, whole-process/system memory, source integrity and quality validation. None is established by this layer plan.
10. **Safely bounded?** The proposed bytes/descriptor geometry are checked and the memory worksheet has margins; **execution readiness remains CONDITIONAL** on the missing native source/ownership/reservation preflight. Do not request or run Gate A yet.

## Verification and rollback

V1.9.5 adds only the offline planner/test, four docs and bounded planning/audit artifacts; no runtime/cache/native/Chat source change.12planning tests and the existing11offline metadata-reader tests passed. All95protected hashes (prior60plus35V1.9.4source/result assets) are checked in the final preservation report. No native numerical suite/build, Qwen generation, desktop interaction or full-layer test was rerun because no native/application implementation changed; historical successes remain historical.

Rollback needs no binary/state restoration: exclude the two new planning scripts and four docs if desired, retaining evidence. Do not rewrite source receipts, old outputs, runtime DLLs, model files or saved conversations. Existing builds, fallback, opt-in workspace and16-evaluationguard remain unchanged. No new approval is implicit. **Stop after V1.9.5.**
