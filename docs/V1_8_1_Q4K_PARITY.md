# V1.8.1 — native Q4_K expert-cache parity

Execution4 November 2026; handoff5 November 2026, Asia/Calcutta. Raw capture completed4 November23:45:18 local (18:15:18UTC); normal native build finished23:49:20. **Genuine ggml CPU Q4_K execution passed: all108 quantized-reference versus cache-backed stage comparisons were bit-exact, with maximum absolute/relative error0.** Quantization error against the original F32 computation was measured separately and is nonzero. This is an isolated memory fixture, not model inference, an SSD experiment, zero-copy or physical-memory compliance.

## Installed implementation, not an alternative math kernel

Reused V1.8's exact-hash loader for the installed b12015 ggml0.28.0 / `a34de8618` CPU libraries. SHA-256 and read-only deny-write/delete handles are checked before load; only ggml-base.dll and ggml-cpu-x64.dll are explicitly loaded. No backend discovery, GPU backend, llama model/server API, installation or new dependency build. Cached sha2/serde_json are reused. No local matching headers were found; the header-only inventory's rg exit1 meant no matches, not unavailable native support.

| Installed observation | Actual |
|---|---|
|Type12 name /quantized block|q4_K /256 values /144bytes|
|512-column native row size|288bytes|
|CPU trait|Non-null Q4_K dot function, activation type15=q8_K, nrows1|
|Native quantizer/dequantizer|Both exported and actually executed on valid synthetic arrays|
|Weight operation|ggml_mul_mat_id, using actual type12 weight tensors|
|CPU borrowed-buffer API|Constructor symbol available; CPU buffer type advertises32-byte alignment; borrowed execution **not tested**|

The DLL hashes remain `61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e` (base) and `ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228` (CPU x64). The loader also retains version/commit/tensor-overhead368 checks. Public [quantization declarations](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-quants.h), [tensor declarations](https://github.com/ggml-org/llama.cpp/blob/master/ggml/include/ggml.h) and [CPU traits](https://github.com/ggml-org/llama.cpp/blob/master/ggml/include/ggml-cpu.h) guided the bindings. Pinned-header browser retrieval again failed. Rolling source is **not** claimed to match this binary: metadata queries, checked layouts and successful calls establish this narrow exact-binary fixture's compatibility. No replacement library was downloaded or built. Future DLL changes fail the hash gate and require fresh review.

## Synthetic data and reference

Four experts, two selected per token, one/two token positions. Each expert has **three distinct independent linear projection regions**, each512 input columns×8 output rows. These exercise projection identity/ordering; they are not a composed gate/up/down FFN. A real Q4_K down projection from an8-wide intermediate would violate the256-value row requirement; a full FFN needs larger widths and a separately scoped layout/budget plan. V1.8's complete F32 FFN remains available unchanged.

For expert e, region r, output row j, input column i:

```
W(e,r,j,i) = ((17*e +31*r +13*j +7*i +19*floor(i/256)) mod101 -50)/128
             + (i mod8)/1024
x_a[i] = ((5*i+3) mod31 -15)/128
x_b[i] = ((11*i) mod37 -18)/256
```

Both signs occur; inputs are exact F32 binary fractions. Each512-value row contains two native Q4_K blocks; each projection16 blocks/2304bytes; each expert48 blocks/6912bytes. All four immutable quantized source payloads total27,648bytes. Native `quantize_row_q4_K_ref` quantizes the original values in memory, without importance weights/training/model conversion. Native `dequantize_row_q4_K` is used only for reconstruction-error diagnostics, never to substitute F32 weights into the Q4_K reference/candidate.

Six fixed cases at1 and4 CPU threads: miss IDs[3,1], hit with reversed IDs[1,3], eviction to[2,0], reload[3,1], two tokens[3,1]/[1,3], and zero activations. Nonuniform gate weights are respectively[.125,.625], [.625,.125], [.75,.0625], [.125,.625], [.125,.625]/[.5,.25], [.25,.5]. They are copied bitwise, not renormalized. Repeated IDs across token positions are supported; duplicates within one token are rejected at the Rust boundary because upstream does not guarantee them across backends.

Three executions per case:

1. Original F32: complete512×8×4 stacks filled directly from the original formula, verified against original F32 checksums.
2. Q4_K reference: complete packed512×8×4 stacks copied from the native-quantized backing bank.
3. Q4_K candidate: two exact experts obtained through verified cache leases; packed regions copied into512×8×2 stacks, with checked slot-to-original mapping.

All three paths use native indexed matmul, gate multiplication and selected-slot addition. Each region's raw per-selected-expert output, weighted output and final combination is captured. No handwritten matrix multiplication is a reference. IDs/gate bits are read back through native accessors; every Q4_K byte in native tensors is compared against its expected source region before **and after** execution. Projection/block metadata and immutable lease hashes are also verified before crossing the native boundary.

## Comparison A — integration correctness

Final raw report: `artifacts/v1_8_1-q4k.json`,377,755bytes, empty stderr, SHA-256 `a42f29ea9e9efb2ec509138f763ef4a94c82e2edae1d2250e6c30092b2699173`. It contains all packed source bytes as hex, per-region/original-F32/expert checksums, shapes/strides, routes, gate bits, activations and all numerical outputs. Derived consistency checks/aggregates: `artifacts/v1_8_1-summary.json`.

| Original expert | SHA-256 of its6912 packed bytes |
|---|---|
|0|`55584c292b1150336346e83bd9c55fff782a11c4f7978d097b73bf458cf9e5b3`|
|1|`ff818060b91ad3d4f16387c4235f6b015be7b0ee0a7849856473ec52ef90bb4f`|
|2|`0a8cf83f835383c3724531f88ed00075781f6d0af2536d25e597f9fe1c467a01`|
|3|`a9795d039fc2b45ec4c37773bc3aae0e064bc78ee81997a34efee82a2b4d4b26`|

Twelve cases×three regions×three stages=**108 comparisons**, all bit-exact. Maximum absolute error0, maximum relative error0. The captured run executed36 CPU graphs (F32+Q4_K reference+Q4_K candidate per case), plus12 quantizer and12 diagnostic dequantizer calls. Fixed parity tolerance, selected before first execution: `abs(candidate-reference)<=1e-6+1e-5*abs(reference)`. No tolerance adjustment or output substitution. No primary comparison failed.

Full parity tests also run inside the feature suites; these are repeated correctness verification, not benchmark repetitions. One standalone Q4_K result capture was performed after the final code checks. Later combined-feature builds can replace target/debug executables; post-regression executable hashes are identified as such, **not** claimed to be launch-time fingerprints. Exact DLL identities and capture command are recorded.

## Comparison B — quantized execution differs from F32

These aggregate statistics include all three regions, both thread settings and the fixed repeated/hit/zero cases. They are measurements of this synthetic dataset, not model-quality estimates. Relative error uses `max(abs(F32),1e-12)`; relative L2 uses the complete reference energy, avoiding a single near-zero denominator.

| Stage | Scalar observations | Max absolute | Max relative | MAE | RMSE | Relative L2 |
|---|---:|---:|---:|---:|---:|---:|
|Projection output|672|0.0490336120|1.83625|0.0122267561|0.0166709195|0.197718|
|Weighted output|672|0.0298759853|1.83625|0.00464262567|0.00742260230|0.178085|
|Combined output|336|0.0313928910|6.84273|0.00866881822|0.0115374156|0.208134|

Original weights versus native dequantized reconstruction,49,152 values: maximum absolute error0.0265173912, RMSE0.0135489653, relative L2~0.0594751. Output comparison B includes weight quantization, the CPU path's Q8_K activation representation and native arithmetic; it does not isolate their individual contributions. Weight-reconstruction diagnostics are the separate weight-only measurement.

The output difference is material in this fixture. For the first region's first combined vector, F32's final element is−0.0294551849 whereas Q4_K yields+0.0019377060. Small cancellation-dominated reference outputs can magnify relative error and change sign. Both Q4_K paths agree on these values; this is not a cache-mapping discrepancy. No source/formula/tolerance was changed to make loss look smaller. This result provides **no assurance that uniform Q4_K preserves a particular model's coding quality**; Q4_K_M mixed tensor recipes and model evaluation are outside scope.

## Memory, copies and timings

| Component /counter | Actual |
|---|---|
|Immutable synthetic backing bank, outside cache|27,648bytes; all synthetic packed weights remain resident by design|
|Resident+leased+pending cache payload budget/peak|13,824 /13,824bytes; leased references are not extra payload copies|
|Peak pending reservations /outstanding jobs|13,824bytes /2|
|Candidate gathered weights|13,824bytes, six region copies/computation; already inside ggml arena|
|Q4_K reference initialization copies|27,648bytes,12 region copies/computation|
|Cache-source copies per thread setting|41,472bytes over6 verified misses;6 hits and4 evictions|
|Initial quantized-bank construction copies|55,296bytes,24 copies; native aligned output→owned bytes→expert blob|
|Native arena allocation|262,144bytes; one live context at a time|
|Q4_K reference tensor payload /max used arena|30,192..32,736 /45,232bytes|
|Q4_K candidate tensor payload /max used arena|16,368..18,912 /31,152bytes|
|Original F32 tensor payload /max used arena|199,152..201,696 /212,976bytes|
|Added Q4_K scratch/work-object consumption|Reference1120..2016bytes; candidate992..1760; combined aligned-work delta, not exclusive CPU scratch|
|Lease count|2 throughout candidate computation;0 after release|

The arena includes tensors, gather duplication, graph/tensor metadata, alignment and work objects. Do not add those payload/scratch figures to262,144 again. Per-tensor internal packed sizes/strides have no extra data padding; native object/inter-tensor alignment overhead cannot be separated from graph metadata with the current API. Quantizer output requests2304bytes at32-byte alignment with no layout-size padding. During construction, one16KiB original projection and one16KiB dequantized projection are transient, not a full retained F32 backing bank.

An independent report review summed all captured weight/input/output `ggml_nbytes` values (excluding alias views) and matched the payload totals in all36 computations. This validates the fixed geometry counters; it still does not measure allocator rounding or process physical pages.

Arena+immutable bank+cache+three largest960-byte raw snapshots+4096-byte activation vector sum to **310,592bytes of named components**. This excludes small routing vectors, manifests/allocator/Arc headers, JSON/report values/text, DLL globals, thread stacks and OS effects. Serialization is bounded to512KiB/fixed12 rows. Whole-process commit/working-set peaks and combined desktop physical memory were not sampled. This is neither a total-process cap nor proof of4GiB compliance. Cache budget excludes both ggml and the synthetic backing bank; the source is deliberately not out-of-core.

Monotonic single-observation CPU-graph intervals: Q4_K candidate11.3..23.0us, Q4_K reference13.9..26.4us. Candidate weight construction6.1..10.8us includes native allocations and six copies. Quantizer wall intervals sum4.0772ms over12 calls; dequantizer intervals sum0.0373ms. These are not exclusive CPU times or a controlled performance A/B; first-touch/thread initialization, fixed execution order, different stack widths, validation and reporting affect interpretation. No inference speed, SSD throughput or speedup claim.

## Safety, tests, preservation

Final suites: Q4_K feature58 passed; combined74; original F32 feature44; default cache25; core84 passed/7 ignored; reliability86 passed/8 ignored; frontend6; trusted static evaluator6. Formatting, frontend typecheck/bundle and normal native/helper builds passed. Initial compilation failed on a JSON macro's indexed array expression; corrected before any test in that attempt. All compiled tests/native parity checks passed. No numerical gate was relaxed. Exact commands/failures/skips are in TEST_RESULTS.

Tests reject wrong hashes, scale/packed-scale corruption, block sizes, dimensions, IDs, lengths, revision, region order and missing projection **before native execution**. Tests cover hit/miss/reload, leases, two bounded concurrent loads, queued/active cancellation with retained reservations, verified late-result discard, insufficient budget, pre-CPU cancellation and clean teardown. Malformed test payloads never reach native quantization/row-validation/matmul. The synchronous acquisition helper is not a production cancellation event loop; no in-kernel interruption or watchdog kill was exercised.

V1.8 raw evidence/docs and its closed F32 source remain unchanged; shared-loader edits are internal visibility/gated-extension declarations only. Original application/F32 helper binaries and source are preserved in `artifacts/v1_8_1-before`; regression builds produce new binaries. Production sources, approved runtime DLLs, dependency locks and saved state remain unchanged. No model/GGUF weights, retained1MiB expert file or physical SSD experiment was accessed. Ordinary source/DLL/compiler/report and existing regression-fixture I/O occurred. No new desktop responsiveness test, GPU execution, generated-Python execution or OS change.

See [layout, no-copy feasibility, rollback and one next proposal](V1_8_1_QUANTIZED_EXPERT_LAYOUT.md).
