# V1.8 — verified cache-to-ggml F32 parity

4 November 2026. **Real ggml CPU computation ran and the cache-backed results matched bit for bit.** This is a standalone synthetic tensor proof. It is not OLMoE inference, quantized parity, physical SSD streaming, a performance optimization or proof of the combined4GiB physical-memory target.

## Runtime and scope

Used the already-approved project-local b12015 runtime, not a new dependency build. The installed base DLL reports ggml **0.28.0 / a34de8618**. Only these two DLLs are explicitly loaded, with no backend discovery, llama/model API, HTTP server or GPU backend:

| Fixed runtime file | Bytes | SHA-256 |
|---|---:|---|
|`runtimes/llama-b12015/ggml-base.dll`|827,904|`61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e`|
|`runtimes/llama-b12015/ggml-cpu-x64.dll`|935,936|`ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228`|

The fixture streams each DLL hash through an8KiB stack buffer and holds read-only deny-write/delete handles while loaded. `LoadLibraryExW` restricts dependency search to the DLL directory/System32. It does not load ggml.dll's discovery layer or call a backend autoloader. The baseline x64 CPU variant is intentionally explicit; results do not characterize the optimized Ryzen inference backend. No dependency installation, new runtime compilation, model download or model access was needed.

Public API declarations were reviewed in [ggml.h](https://github.com/ggml-org/llama.cpp/blob/master/ggml/include/ggml.h) and [ggml-cpu.h](https://github.com/ggml-org/llama.cpp/blob/master/ggml/include/ggml-cpu.h). Browser retrieval of b12015-specific headers failed; no matching local headers were present. Accordingly this narrow handwritten C-ABI binding accepts **only the above exact binary hashes**, checks version/commit/tensor overhead368, validates the read-only tensor prefix against constructed shapes/strides, and cross-checks output access through exported accessors. It is not a portable header-generated binding. A future dependency update needs matching headers, fresh ABI review and new approval if acquisition/build is required. No third-party implementation source was copied; [upstream license](https://github.com/ggml-org/llama.cpp/blob/master/LICENSE) is MIT.

## Deterministic fixture

Four experts; D=F=8; three separate F32 projections/expert; K=2 selected slots; one or two token positions; maximum two distinct experts in a microbatch. Each projection is256bytes, each expert768bytes. Virtual offsets are `expert_id*768`, with role offsets0,256,512. No source file exists or is opened.

For original expert e, role r (gate0/up1/down2), output row j and input column i:

```
weight(e,r,j,i) = ((7*e + 3*r + 5*j + 11*i) mod 17 - 8) / 32
x_a[i] = (i - 3) / 8
x_b[i] = ((3*i mod 7) - 2) / 4
```

These are exact binary-fraction F32 inputs. Selected gate probabilities deliberately need not sum to1; they are not renormalized. This resembles OLMoE's selected-weight convention, but **no model router is evaluated**.

| Sequential fixture, repeated at1 and4 CPU threads | Original IDs, token by token | Gate weights | Activation |
|---|---|---|---|
|miss-reordered|[3,1]|[0.125,0.625]|x_a|
|hit-reversed-slots|[1,3]|[0.625,0.125]|x_a|
|evict-reload|[2,0]|[0.75,0.0625]|x_b|
|reload-original|[3,1]|[0.125,0.625]|x_a|
|repeated-across-tokens|[3,1], [1,3]|[0.125,0.625], [0.5,0.25]|x_a,x_b|
|zero-activation|[1,3]|[0.25,0.5]|zeros|

Current upstream explicitly warns that duplicate IDs **within one token** are not guaranteed across backends. This fixture rejects them before native execution. Reuse across token positions is tested. Negative/out-of-range IDs, nonfinite values, malformed shapes and microbatches exceeding the selected-set bound also fail before computation; `-1` is not used as a missing-expert substitute.

Independent source hashes, pinned in tests after a separate trusted Python calculation:

| Expert | SHA-256 of its768 bytes |
|---|---|
|0|`5cef6bcd848cfc32cb2fce34ca692b55bad639500d778bd158949b2603efb7a4`|
|1|`49ae8ac6349e47986d39831115b1c30311bbc911e2438bfa204b1b13e865c54a`|
|2|`13cc7ff19117c96441dae8aeca6ca52508f97737c4d5140be2b58b1ca209cfab`|
|3|`4c10021f4a5ff8b9646c56e91bd1eacdc45e59c7d837aa0053d30b6aa050f047`|

## Actual reference and candidate computation

The reference builds complete gate/up/down stacks for all four experts, with original IDs. The candidate obtains sealed verified leases from the existing generic cache, gathers the two selected experts into ggml-owned contiguous stacks and remaps IDs through a checked slot-to-original table. For [3,1], slots[0,1] map back to[3,1]; a second token's[1,3] becomes[1,0]. Neither route order nor gate values change.

Both paths execute actual `ggml_mul_mat_id` for gate, up and down; `ggml_silu`, `ggml_mul` for activation and routing weights; and `ggml_add` over two selected-slot views for the final result. Every arithmetic stage is native ggml CPU work. Raw gate/up/activation/down, weighted and combined values are retained for both paths. Native integer IDs and gate-weight bit patterns are read back and checked. An independent mathematical expected vector is an additional test, not the reference execution.

| Tensor | Actual dimensions `ne[0..3]` | Byte strides `nb[0..3]` |
|---|---|---|
|Complete expert projection|[8,8,4,1]|[4,32,256,1024]|
|Gathered projection|[8,8,2,1]|[4,32,256,512]|
|Activation input|[8,1,T,1]|[4,32,32,32*T]|
|IDs, I32|[2,T,1,1]|[4,8,8*T,8*T]|
|Gate probabilities, F32|[1,2,T,1]|[4,4,8,8*T]|
|Per-slot gate/up/activation/down/weighted output|[8,2,T,1]|[4,32,64,64*T]|
|Combined output|[8,T,1,1]|[4,32,32*T,32*T]|

The two input views to final addition have64-byte token stride, not a dense32-byte row stride. T=2 verifies that operation too. Shapes/strides are captured from the actual tensor prefix, checked for expected type/size/contiguity where required, and outputs are cross-checked with `ggml_get_f32_nd`. Native buffers are allocator-owned and checked for16-byte alignment. No Rust byte buffer is cast to an aligned F32 tensor or borrowed by ggml.

## Numerical results

Final evidence: `artifacts/v1_8-parity-final.json`,226,124bytes, empty stderr. Twelve comparisons,24 CPU graph executions, six captured stages/case: **72 stage comparisons**, all bit-exact; maximum absolute error0 and maximum relative error0. Source identities, original slot mapping and gate-weight bits all matched. Owned contexts, DLL handles and read handles closed successfully.

Tolerance fixed before the first CPU parity execution: `abs(candidate-reference) <= 1e-6 + 1e-5*abs(reference)`. Relative-error reporting divides by `max(abs(reference),1e-12)`; nonfinite values or shape mismatches fail. No tolerance was increased. Approximate tolerance passing and bitwise equality are reported separately; this run achieved both.

First actual combined result:

```
[-0.00021779541566502303, 0.002118711592629552,
  0.0011952556669712067, -0.001806093961931765,
 -0.0002560748835094273, 0.0014135370729491115,
 -0.002007711911574006, -0.0003886323538608849]
```

An independent trusted scalar calculation agrees within1e-7 on this vector; the actual cache comparison remains ggml-versus-ggml. Repeated unit/feature verification also executed the fixed CPU suite. Two standalone captures are preserved: the first `v1_8-parity.json` (221,731bytes), then the final report after adding explicit native input-bit checks and a pre-execution cancellation test. The first capture/binary hashes and first executable are retained. This was a correctness-driven rerun, not selection of a favorable timing sample.

## Memory, copying and latency observations

| Figure | Actual / interpretation |
|---|---|
|Cache resident+leased+all pending payload cap/peak|1536 /1536bytes; leases are references, not another payload copy|
|Peak pending reservations /outstanding|1536bytes /2|
|Selected payload gathered per candidate|1536bytes; three512-byte tensors, also1536 expert bytes copied|
|Active verified leases during/after compute|2 /0 after explicit release in every reported case|
|Complete reference tensor payload, including intermediates|3536bytes at T=1,4000 at T=2|
|Candidate tensor payload, including gathered weights/intermediates|2000 /2464bytes; gathered payload already included|
|ggml context arena allocation|65,536bytes, one context at a time|
|Context used memory, maximum after compute|11,792bytes; includes graph/tensor metadata, payload and work objects|
|Additional context consumption during compute|352..800bytes; aligned work object/scratch combined, not exclusive kernel scratch|
|Other explicit copies per computation|48..96 input bytes;352..704 output-capture bytes|
|Per thread configuration|6 hits,6 misses,4 evictions,6 verified768-byte source loads; final outstanding0|

Arena+cache allocation bound is67,072bytes; adding the largest two raw F32 snapshots gives a conservative68,480-byte component bound. Do **not** add gathered/intermediate/scratch bytes again: they are inside the arena. Small route vectors, manifest/allocator/Arc metadata, report values/text, DLL globals, native thread stacks and OS effects are outside this component figure. Reports are fixed12 rows and serialized output capped256KiB. Whole-process peak commit/working set and combined desktop memory were not sampled; this is not a total physical-memory bound or allocator-leak proof.

All timings use monotonic `Instant`, full cache tracing disabled. These are single observations without warm-up/repetitions/statistical performance design:

| Case |1-thread reference/candidate CPU us|4-thread reference/candidate CPU us|
|---|---:|---:|
|miss-reordered|996.0 /5.9|755.7 /22.2|
|hit-reversed-slots|3.9 /3.2|11.6 /9.2|
|evict-reload|5.5 /5.1|16.7 /12.2|
|reload-original|3.9 /4.9|57.8 /15.1|
|repeated-across-tokens|4.7 /3.4|10.8 /10.0|
|zero-activation|3.5 /2.9|14.7 /8.2|

First reference calls include cold-ish library/thread initialization, while candidates run afterward. Stack widths differ, and ordinary Windows scheduling remains uncontrolled. **No speedup claim is valid.** Candidate weight-tensor construction (three tensor allocations plus gather/copy) ranged1.2..8.5us; full fixture intervals504.7..1788.2us include both paths, cache access, validation, snapshots and diagnostic-value assembly. These are final-capture observations, not medians or isolated copy costs. The earlier capture remains separate and is not combined into a performance ratio.

No synthetic expert-data file or model weight file was read. Ordinary source/DLL/build/report filesystem activity occurred; it is not an expert-storage experiment. The earlier retained1MiB file was not opened, hashed or metadata-probed. Its old read approval was not reused.

## Verification and limits

Final ggml feature suite44 passed; combined ggml/file-latency/validation-study suite60 passed; default cache25; core84 passed/7 ignored; reliability86 passed/8 ignored; frontend6; static evaluator6. Native helpers/desktop, frontend typecheck/bundle and formatting passed. The final native build restores normal, non-reliability helper binaries. No final warnings, compiled assertion failure or numeric discrepancy. Initial compilation had unused-import/test-helper warnings, corrected; tests were rerun as implementation/tests evolved. No dependency or execution-policy change.

Tests cover source corruption and wrong identity/offset/length/hash/revision/shape, NaN/short payload, miss/hit/reload, leased eviction refusal, two gated concurrent loads, active+queued cancellation with reservation retention/restart, verified late-result discard, wrong mapping, insufficient live-set budget, cancellation before acquisition and after gather/before CPU execution, weak source teardown and lease lifetime. Original wrong-prefetch exact fallback tests still pass. No mid-kernel interruption claim: an operation already using copied weights is not unsafely torn down.

Square F32 geometry does not prove rectangular, quantized, fused, repacked or model-level correctness. Real routers, shared experts, attention/KV, tokenizer, model layouts, SSD bandwidth and model output quality remain outside scope. No desktop interaction/responsiveness test was repeated. Ignored model/runtime tests were not run in either core mode. See [integration/lifetime details and rollback](V1_8_EXPERT_LEASE_INTEGRATION.md) and [exact commands](TEST_RESULTS.md).
