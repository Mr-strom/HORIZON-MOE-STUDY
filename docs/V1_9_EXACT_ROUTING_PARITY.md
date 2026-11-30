# V1.9 — native exact routing and CPU mixture parity

7 November 2026, Asia/Calcutta. **Completed synthetic CPU experiment, not model inference.** Native ggml 0.28.0 / a34de8618 executed a 64-expert router, selected eight experts and computed a complete mixed-quantized mixture. The cache-backed staged path matched the conventional complete-stack graph. No checkpoint ranges, retained experimental data file, real weights or Qwen runtime were accessed. Production chat is unchanged.

## Evidence and routing semantics

Read the existing V1.7 routing analysis, V1.8.5/6 reports, cache/manifest code and locally preserved b12015 `olmoe.cpp` / `llama-graph.cpp`. The user separately approved two documentation GETs: b12015 `ggml/include/ggml.h` and `ggml/src/ggml-cpu/ops.cpp`. The fixed downloader received **548,529 body bytes** (118,452 + 430,077), two 200 responses, no redirects/retries, within the shared 1 MiB cap. Receipts/hashes/source text: `artifacts/v1_9-routing-sources`. No other new network requests.

Primary pinned sources:

- [OLMoE graph](https://github.com/ggml-org/llama.cpp/blob/b12015/src/models/olmoe.cpp): post-FFN-normalization input, router matrix, SILU, `norm_w=false`, softmax gating and configured weight scale; no shared expert in this path.
- [MoE builder](https://github.com/ggml-org/llama.cpp/blob/b12015/src/llama-graph.cpp): logits via matmul; softmax over all experts; `ggml_argsort_top_k`; reshape probabilities to `[1,E,T]`; `ggml_get_rows` preserves selected probabilities; optional configured scale; weights applied **after** expert down; views followed by left-associated additions in original selected order.
- [C declarations](https://github.com/ggml-org/llama.cpp/blob/b12015/ggml/include/ggml.h): `ggml_argsort_top_k(ctx,a,int k)`, `ggml_soft_max(ctx,a)`, `ggml_get_rows(ctx,a,b)`, `ggml_mul_mat(ctx,a,b)`, `ggml_reshape_3d(ctx,a,int64_t,int64_t,int64_t)`; indexed FFN/fused SwiGLU APIs are inherited unchanged.
- [CPU operations](https://github.com/ggml-org/llama.cpp/blob/b12015/ggml/src/ggml-cpu/ops.cpp): F32 logits/probability buffers; max subtraction, native softmax helper, `ggml_float` sum and F32 scaling. This review does not independently bind every SIMD-helper intermediate precision. Argsort compares only probability values via `std::sort`, with **no explicit secondary tie key**. No cross-version/platform stable tie-order promise.

All routing is native; no Rust softmax, sort of router scores, host top-k or alternate matrix kernel. Rust sorts only the already-selected **IDs to lay out cache slots**, then maps back to unchanged native order. Scale is explicitly 1 in this synthetic profile. The generic graph supports other configured scales; this test does not independently prove a model-loader default or reproduce a real checkpoint's router. It excludes normalization/attention/residual/KV/tokenizer/sampling and LoRA/bias/other architectures.

## Fixed fixture and execution

Before allocation, `plan()` checks the fixed component plan. D=F=256; E=64; K=8; one token and one CPU thread. Native reference quantizers generate signed deterministic Q4_K gate/up and Q6_K down weights, row by row. Weight at expert e, role p, row r, column c is `(((19e+31p+13r+7c) mod101)-50)/256`. Every 256-value block and finite scale is validated. Projection sizes are 36,864 / 36,864 / 53,760 bytes; total 127,488/expert, 8,159,232/all 64.

Router matrix `[256,64]` uses four deterministic columns; one-hot selection of one of those columns gives controlled native logits. Remaining activation coordinates contain signed binary fractions for nontrivial expert arithmetic. Case 0's clear descending winners are `[53,7,41,2,60,19,33,11]`. Case 1/5 yields `[52,3,18,33,48,63,14,29]`; case 2 has eight near-equal winners separated by 2^-20; case 3 is an exact all-score tie. The latter selected `[0,1,2,3,4,5,6,7]` on this pinned CPU build, **observed, not imposed**.

Seven successive token/request epochs use cases `[0,0,1,2,3,4,5]`, covering cold, fully warm, changed, mixed, near-tied and tied routes. Single-token epochs are not a multi-token batched scheduler.

Reference: a single native graph includes the router and all 64 accessible expert stacks, then selected FFNs, weights and sum. Candidate: a synchronous router-only graph finishes and exports original IDs/final F32 weight bits; the provider acquires the exact experts; a fresh expert graph uses gathered eight-slot tensors and remapped IDs, original weights and original reduction order. The candidate never changes a running graph's pointers. Synchronous `ggml_graph_compute_with_ctx` return is the completion barrier; contexts are freed before leases are released.

Native stages: gate/up `[256,8,1,1]`; fused SwiGLU `[256,8,1,1]`; down `[256,8,1,1]`; weighted contributions same; left-associated sum `[256,1,1,1]`. Q4 stacks use strides `[144,144,36864,36864*E_or_K]`; Q6 `[210,210,53760,53760*E_or_K]`. Exact native layouts and all outputs are retained in the report. F32 intermediate activations still use native quantized-dot handling internally, not F32 replacement weights.

## Numerical results

**Seven cases; 42 FFN/mixture stage comparisons; 73,472 values bit-exact.** Gate, up, fused activation, every selected down result, every weighted contribution and all 1,792 final-sum values matched. Maximum absolute error, relative error (floor 1e-12) and RMSE are zero. Exact-equality gates were not relaxed. Additionally all 56 selected IDs/order and weight bits, 448 logits and 448 probabilities matched bit for bit between the complete and staged native routes.

Selected-weight sums were approximately .83987034 (clear route), .25582079 (changed route), .51352026 (near ties) and .125 (ties). They are not renormalized to one. The final sum uses these original probabilities.

Raw evidence (both paths' complete stage outputs, route bits, mappings, quantized projection hashes and metrics):

- `artifacts/v1_9-routing-verified.json`, SHA-256 `9260bf2a09d34bf61e46b31ce22e78210348658ae31f5c29f68d126ebc4431fd`.
- Optional traced diagnostic `artifacts/v1_9-routing-traced-verified.json`, SHA-256 `8f2596e041c6484e4eee1bb9c96bc9aaf770b6be2b0e55bd936a6db537b8919e`.
- Both stderr files empty. Primary run 21 native graph calls; traced run 28 including seven independent reduction diagnostics. Early reports remain separate, not overwritten.

Final repeat after correcting only the new fixture's inherited F32 identity-description text: `artifacts/v1_9-routing-final.json` (3,222,700 bytes), SHA-256 `00c0d4af882976e2ab0dd8d28ffe795b11c0f770e82731e221d8ee457df4b2a9`; traced final (3,225,563 bytes), SHA-256 `c0cec479ec251f83f4e93880584b08bfdf26f034c137349d884aef9ac11e9fed`. Same seven cases/42 bit-exact comparisons, 21/28 CPU calls, zero outstanding work and empty stderr. Timing table below deliberately identifies the prior verified observation rather than silently replacing it. Shared F32 loader/older outputs were not altered.

## Timing observations, not throughput claims

Unoptimized development build, seven small cases, single run per final mode. Monotonic elapsed times; no statistically justified speedup or percentile claim. Primary native router 25.1–66.7 µs (median 28.8); combined router graph construction/readback/context teardown 172.4–223.1 µs (median 184.6). This latter value excludes the measured synchronous router call but is **not a pure hardware fence cost**.

| Epoch | Projection hits/misses | Inclusive binding µs | Controller receive/drain wait µs | Candidate expert+sum CPU µs |
|---|---|---:|---:|---:|
|1|0/24|3300.0|2082.4|529.6|
|2|24/0|946.4|0.4|511.2|
|3|3/21|3296.3|1610.9|555.1|
|4|3/21|2889.6|1502.6|505.9|
|5|6/18|3024.1|1629.5|514.6|
|6|6/18|2585.6|1284.8|500.4|
|7|3/21|2984.6|1583.9|506.2|

Wait is **inside** binding; source work can overlap between two workers. Case wall times 29.35–32.27 ms also include reference/candidate setup, repeated full-bank integrity scans, copies, native evaluation, captures and comparison. Those checks are deliberately retained; no bottleneck attribution from an unprofiled remainder. No source timing is a disk measurement.

Optional bounded tracing measured 123 projection misses: aggregate queue-delay 1,619,300 ns (mean 13.17 µs), source 10,102,900 ns including verification/copy, allocation 853,400 ns. Queue p50 histogram [8192,16383]ns, p95 [16384,32767]ns; bounds, not exact percentiles. Seven **separate** reduction-only diagnostic graphs on copied weighted leaf tensors took 3.5–4.5 µs and matched the sum exactly. They are not subtracted from the primary expert interval. Tracing and extra graphs change workload/overhead; no controlled instrumentation-overhead estimate is claimed here. Source validation is combined, not independently timed. Full tracing defaults off, retains 26 fixed aggregate metrics, no request log.

Memory, safety tests, exact commands and limitations: [CPU provider](V1_9_CPU_SLOT_PROVIDER.md), [integration gate](V1_9_NATIVE_INTEGRATION_GATE.md), [test results](TEST_RESULTS.md). No real model, storage throughput or coding-quality conclusion follows from these results.
