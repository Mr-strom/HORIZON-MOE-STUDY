# V1.9.5E — real two-token attention/KV/routing PASS

9 November 2026, Asia/Calcutta. **PASS — GATE A ONLY.** User explicitly approved question `call_734f849e1c444fbca798288170994fde`, answer **Approve Gate A only**. Scope SHA256 `372399de6b558d517b8d49bf75c59ee408c8f552051c7ef67bbac0c57e74d10d`. Checkpoint `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`, file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`; native source `a34de8618b25dfc32ee43749db47d767a9f0a25d`. Approval is **exhausted**. No Gate B, expert weight read, complete learned two-token layer, full-model inference or generated token.

## Actual native computation

Genuine learned token50279atposition0→native embedding/RMSnorm/QKV/QKnorm/NEOXRoPE/attention/F16KV/outputprojection/residual/postnorm/router. Token50280atposition1uses **the same retained native KV** for its path. Reference/candidate own separate persistent2MiBcaches, seq0/cells0,1. Token0KVvalues remain bit-identical after token1; native F16conversion/readback and cell positions pass. Prefill uses fresh KV with identical learned weights/positions. Token1minimum probability attending token0acrossheads **0.499819785**; position1Qrotation delta **0.0502435081** is nonzero.

Native dimensions:2048hidden,16Q/16KVheads,128head/NEOXrotary,256KVcells, original16-layerhparams filtered tolayer0. Flattened Q/KRMSnorm/scale and causal attention use exact pinned model helpers, not generic replacement math. RMS epsilon1e-5/base10000/scale1; F16 K `[128,16,256,1]`, V `[256,16,128,1]`. The native helper extraction is genuine llama.cpp math/KV integration, but not an unmodified monolithic llama_context/full-model execution. No expert operation or final FFN residual runs in E.

## Numerical result

| Comparison | Observed result |
|---|---|
|Two sequential tokens, resident versus staged prefix/router|**38captured stages /69,907finite F32values bit-exact**.|
|Including additional fresh native recovery|**54comparisons /104,724values**, overlaps primary comparisons.|
|Observable two-token prefill versus sequential|**61,491finite values bit-exact**, same stored KV.|
|Maximum absolute /relative error /RMSE|**0 /0 /0**; no divergent stage or tolerance change.|
|Original router IDs/order/gate bits|Exact in reference, staged and prefill, independently selected pertoken.|
|Token0repeatability|AllCinput/19prefix stage and router bits match exactly.|
|Source bytes/types/strides|All11local hashes match transfer/native before-after.|

The54count includes extra recovery, not54independent experiments. Mask infinities are separate from finite values; primary captures contain509masked cells. Raw future/padding QK logits are excluded from the prefill/sequential comparison because prefill has already written future K, while the sequential cache has not; masked softmax/output states are compared. The original cross-scheduling diagnostic tolerance2e-5+1e-5×abs(ref)was unused: observed finite outputs are exact. Standalone raw WO/unscaled RMS intermediate tensors are not separately captured; native consumers/residuals are. Shared-kernel and historicalCrepeatability are integration evidence, **not independent checkpoint correctness**.

Reference/staged attention and norm graphs are completion-fenced, captured into owned F32vectors and reconstructed without stale KVviews. CPUabort/status/synchronize/reset order is preserved. No C++private object/view pointer crosses process boundaries. Header/API/runtime pin unchanged;16evaluation cap and optional workspace/reconstruction fallback preserved. Model weights stay immutable and alive through all native work. Cache-slot/lease mechanisms are unchanged and regression-tested, but **no learned expert leases or cache hits are measured by E**.

## Actual routes

- Token0: `[41, 13, 6, 53, 31, 18, 39, 47]`.
- Token1: `[13, 18, 41, 53, 32, 63, 6, 31]`.
- Gate bits token0: `[1032469606, 1032251096, 1028753174, 1027427132, 1025627387, 1025145901, 1023460949, 1022140218]`.
- Gate bits token1: `[1031290081, 1030125182, 1028594620, 1026751481, 1024628193, 1024329062, 1023818982, 1023697801]`.
- Sum of selected probabilities:0.3682860434and0.3466861619; native selected weights were **not renormalized**.

All64logits/probabilities, originalIDs/order/weights, router-ready states, positions, K/Vvalues and stage shapes persist in `gate-a-live/native.jsonl`. Both real embeddings were actually used. Token1was not forced to use priorC/Dexperts. No complete two-token learned layer,16layers, generated token or coding-quality claim.

## Actual timing

| Phase | Seconds |
|---|---:|
| native-build | 21.395566 |
| native-preflight | 10.011593 |
| research-tests | 53.699329 |
| core-tests | 20.957709 |
| reliability-tests | 24.731096 |
| application-build | 26.116882 |
| frontend-tests | 2.299996 |
| frontend-build | 6.058941 |
| evaluator-tests | 0.936357 |
| focused-tests-final | 1.457124 |
| approved_network | 21.601459 |
| real_native_prefix | 0.589754 |
| protected-files | 0.396646 |
| post-real-integrity | 0.339703 |
| post-real-offline-tests | 1.473014 |


| Token | Reference prefix ms | Staged prefix ms |
|---|---:|---:|
| 0 | 8.124100 | 7.216700 |
| 1 | 7.660300 | 7.303700 |


Largest measured individual command:research regression53.699329seconds. The inclusive source-inspection/modification interval also contains reasoning/tool/idle time, which cannot be separated as active CPUorI/O. Initial untimed inspection is unknown. Waiting for user-freed RAM is a separate scheduling/resource delay, not weight retrieval or SSDlatency. Native child0.589754s includes hash validation, resident/staged/prefill, abort/recovery/captures; per-token times above include graph setup/routing/capture, not pure matmul. No expert compute occurred. Weight validation is included in network/native times and was not isolated; no estimated standalone duration. Sampling/commands overlap, so totals are not additive. No SSDthroughput or modeltok/sclaim.

An initial planner name-key error was fixed offline. OldAregression initially stopped for lowRAMduringparallelbuilds, then passed whenRAMrecovered. The approved Eprelaunch was separately stopped before requests for lowRAM; user then freedmemory. A prelaunch documentation-note helper used the wrong default text encoding and failed; final reports were regenerated asUTF8, without editing source/weights or retrying requests. No native parity failure, crash or relaxed safety guard occurred.

Tests/builds/source/protected evidence and exact commands in TEST_RESULTS. Allrequiredsoftwarechecks preceded the actualread; no executed native/math/sender code changed afterward.20offline acceptance tests and source/protected audits repeated after the live run. Approval exhausted; stop before Gate B.
