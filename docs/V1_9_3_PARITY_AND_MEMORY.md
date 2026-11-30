# V1.9.3 — actual regression evidence and proposed native budget

7 November 2026. **There is no new native llama.cpp seam parity result.** The optional Rust bridge was compiled; the C++ hook/harness was not built or executed. The following numerical results revalidate the existing installed-ggml graph fixture only.

## Executed installed-ggml regression

Command: `target/debug/workspace_reuse.exe > artifacts/v1_9_3-ggml-regression.json 2> artifacts/v1_9_3-ggml-regression.stderr.log` (exit0, empty stderr). Raw report and `v1_9_3-ggml-regression-summary.json` retained. Backend release b12015/ggml0.28.0/commit a34de8618; CPU x64 explicitly loaded, no backend autoload.

- **90 stage comparisons, 157,440 values, all bit-exact**; maximum absolute/relative error and RMSE0.
- Seven primary bindings, 14 candidate evaluations plus one fresh-context comparison; unchanged16-call cap per context. Existing route/readback/binding/view checks remain active.
- Candidate graph-context use **1,084,000→1,084,000bytes on each of14 samples**; sum growth0. This is not a claim of no heap allocations.
- Cache peak1,019,904bytes, pending peak73,728 included, maximum outstanding2. Existing24 projection leases remain protected through synchronous computation in the tested path.
- Component plan **41,750,528bytes**, ceiling50,331,648 (48MiB). Candidate arena2MiB; reference16MiB; synthetic bank8,159,232bytes. No whole-process commit/working-set sampler was run.
- Primary candidate packed-copy total7,139,328bytes, plus1,019,904 for fresh context. No external cache-buffer binding or zero-copy integration.
- Observed candidate CPU493.7–510.7µs; replay484.2–490.2µs. Context construction104.8µs; rebuilt construction74.2µs. These are one bounded regression observation, not A/B performance evidence. Separate final-reduction or internal synchronization duration unavailable; inclusive intervals overlap.

This uses standalone ggml native operations, **not** `llm_graph_context::build_moe_ffn` from a newly compiled llama.cpp target. Native-seam router/expert timing, parity, lifetime and cancellation results remain **not run**.

## Draft native-seam allocation proposal — not executed

Fixed width256,64 experts,8 selected, one token/thread. Q4_K block256values/144bytes; Q6_K block256values/210bytes. Complete bank gate/up each2,359,296bytes and down3,440,640; selected stacks each294,912/294,912/430,080. Source/cache leases share allocations, but native copies duplicate weights.

| Proposed category | Bytes | Scope |
|---|---:|---|
|Synthetic full bank|8,159,232|Original immutable quantized bytes.|
|Cache/pending/leased payload|1,019,904|Reservations included, not added again.|
|Native context allowance|20,971,520|16MiB reference plus4MiB candidate; conservative simultaneous sum even though intended execution is sequential. Packed tensor copies/activations/graph objects must fit inside these contexts.|
|Bounded captures/JSON|8,388,608|Fixed cases; serialized report≤4MiB.|
|Safety reserve|4,194,304|Unspecified transient margin, not evidence of measured usage.|
|Native/provider metadata allowance|2,097,152|Requires actual sizeof/allocator checks.|
|CPU work allowance|65,536|Fixed-shape proposal inherited from reviewed workspace fixture; actual new graph demand must be verified.|
|**Total proposal**|**44,896,256**|Below48MiB by5,435,392; **not validated native peak memory**.|

Draft `hzn_seam_plan` intends to check arena-size formulas and metadata sizes before allocation. It has not run. Exact C++ context capacities/work buffers and all transient report/bank allocations must still be audited before fixture execution. The proposal is not a native allocator hard cap and not total-process physical memory. No actual-dimension experts or real weights are authorized.

## Test coverage and gaps

The combined offline feature suite includes cache, source identity/hash rejection, pending cancellation/stale results, manifests, F32/Q4_K/mixed FFN parity, exact routing, graph/view generations, active-lease eviction protection, provider shutdown, native abort and16-eval cap tests. One new missing-native-build test rejects before DLL loading and uses an absent isolated path; it never becomes an ambient-file-dependent skipped assertion.

Those existing tests do **not** cover the uncompiled C++ hook, scheduler callback failure propagation in an integrated provider, seam subprocess crashes, or graph-binding ABI. No native seam A/B measurements, UI responsiveness test, real-model benchmark, GPU computation, physical SSD experiment or model-generated Python execution occurred. See TEST_RESULTS for exact final counts/commands and the corrected initial Rust serialization compile failure.
