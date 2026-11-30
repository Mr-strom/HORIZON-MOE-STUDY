# V1.7 — CPU kernels, memory and storage feasibility

4 November 2026. **All model-size/traffic figures below are analytical estimates, not measurements.** No model, kernel experiment or physical-file benchmark was run. Architecture dimensions and artifact caveats are in [compatibility](V1_7_SPARSE_MOE_COMPATIBILITY.md); [tensor/routing analysis](V1_7_TENSOR_ROUTING_ANALYSIS.md) defines layouts. MiB=2^20 bytes; GiB=2^30 bytes. Decimal download GB is different.

## Existing CPU execution: usable arithmetic, missing storage boundary

Current `ggml_mul_mat_id` describes indexed matrix multiplication: weights have dimensions [input,output,E], activations carry selected slots/tokens, IDs select the expert matrices and output preserves selected slots. The operation already supports quantized expert weights; it does not require constructing a full FP32 copy of each expert. Source: [ggml operation implementation](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml.c).

The CPU implementation groups work by expert, converts activation vectors to the dot kernel's input representation when needed, and uses a pointer calculated from tensor base plus expert index times `nb[2]`. Its per-operation scratch includes activation conversion, expert/token row maps and per-thread work. Q4_K and Q6_K CPU type traits pair with Q8_K activation dot products. Thus quantized weights can remain packed, but activations/scratch still consume memory. Source: [ggml-cpu.c, type_traits_cpu and ggml_compute_forward_mul_mat_id](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-cpu/ggml-cpu.c).

Current [tiled CPU matmul](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-cpu/tiled/tiled.cpp) has another indexed expert-addressing path and bounded tile scratch. [CPU repacking](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-cpu/repack.cpp) can select different optimized representations. A provider hook covering only one scalar/stock function would be incomplete. Initially an isolated experiment should select a documented CPU path and reject unsupported repack modes; it must never silently change formats or ignore the path actually dispatched.

Ryzen6800HS is an x86-64 Zen3+ target; AVX2/FMA-oriented kernels are relevant, not Apple MLX or GPU kernels. Actual future build dispatch/CPU capabilities must be recorded, not inferred from a model label. Do not require AVX-512, enable accelerators or change CPU priority. [CPU build options](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-cpu/CMakeLists.txt) are source evidence of available implementations, not a new local instruction-set test.

**Conditional answer:** existing CPU kernels supply the required expert arithmetic when shapes, types, buffers and lifetime meet their contracts. Correct execution from Horizon leases remains unimplemented/unverified. The reference uses backend-specific quantized arithmetic and floating-point accumulation; a Python FP32 reimplementation is not an exact numeric reference for that path.

### Buffer mismatch and smallest integration choices

Separately allocated `Arc<Vec<u8>>` expert projections cannot be represented by one ordinary tensor base plus fixed expert stride. Options for a future backend extension:

| Option | Benefit | Cost / correctness concern |
|---|---|---|
|Aligned cache slot banks plus exact ID-to-slot mapping|Retain indexed matmul geometry|Needs bank-aware allocator, atomic mapping snapshot and leases; padding/empty slots count against budget; original route IDs/weights remain unchanged|
|Copy selected projections into a bounded aligned bank|Simpler first arithmetic proof; stock indexed operation|Additional copy and potentially duplicate payloads; both must be charged; not zero-copy|
|CPU expert pointer-table/provider hook|Can consume independently leased matrices|Must cover stock/tiled/repacked paths, bounds, synchronization and ABI; larger maintained patch|
|Separate 2D matmuls on leased tensor views|Small proof boundary|May change fusion/scheduling/reduction; full graph parity cannot be assumed|

The [CPU buffer API](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-cpu/ggml-cpu.cpp) and [backend alignment queries](https://github.com/ggml-org/llama.cpp/blob/master/ggml/include/ggml-backend.h) permit host-buffer designs. They do not make arbitrary Rust allocation alignment, padding, ownership or mutability safe automatically. Zero-copy is a future property to prove, not an existing feature.

The current [upstream MoE cache](https://github.com/ggml-org/llama.cpp/blob/master/src/llama-moe-cache.cpp) allocates GPU/IGPU banks for host-resident expert weights and rejects a CPU-only backend set. It is useful slot-mapping prior art, **not** a CPU SSD-cache option Horizon can turn on. The [model loader](https://github.com/ggml-org/llama.cpp/blob/master/src/llama-model-loader.cpp) still plans/loads complete tensor storage or mappings. A normal whole-model mmap relies on Windows paging; it does not establish an application-controlled resident expert cache.

## Reproducible analytical memory model

Assume one sequence,2048 KV positions, F16 K and V, no speculative model, no shared experts for these three configurations, and an explicitly resident attention/router/embedding/output trunk. Keeping these tensors resident is the recommended design assumption, not proof that every input-embedding page must physically reside at every instant.

With dimensions L,D,F,E,K,H,Hkv,A,V from the configuration table:

```
one_expert_parameters = 3*D*F
resident_matrix_parameters = L*(2*D*H*A + 2*D*Hkv*A) + 2*V*D
router_parameters = L*D*E
F16_KV_bytes = 2*L*context*Hkv*A*2
```

The matrix term covers Q,K,V,O and both untied embedding/output matrices. Routers and norms are conservatively counted F32 in every sizing case. Norm parameter counts from the per-model definitions are133,120 /210,944 /266,240 respectively; matrix counts are474,480,640 /1,528,299,520 /1,604,321,280. Parameter totals derived from these plus experts are6,919,161,856 /30,532,122,624 /46,702,792,704. These are accounting conventions, not additional learned weights or downloaded-file metadata.

| Tensor payload estimate, MiB | OLMoE | Qwen3 | Mixtral |
|---|---:|---:|---:|
|Non-expert matrices all Q4_K + F32 router/norm |263.039|868.648|865.641|
|Same matrices all Q8_0 + F32 router/norm |489.289|1597.398|1630.641|
|Same matrices F16 + F32 router/norm |913.508|2963.805|3065.016|
|Same matrices F32 |1818.508|5878.805|6125.016|
|F16 KV,2048 positions |256|192|256|
|One expert, uniform Q4_K |3.375|2.53125|94.5|
|All K selected experts in one layer, uniform Q4_K |27|20.25|189|

Q4_K and Q8_0 rows are **conditional sizing cases**, not verified inventories or universal lower/upper bounds on a named GGUF. Actual mixed-format tensors and backend padding can fall elsewhere. Router precision can differ too. No claim that the selected Q4_K_M artifacts use these particular trunk types. The actual directory is a mandatory future feasibility input; no model bytes were inspected to fill that gap.

### Whole-application planning allowances

These are deliberately visible **unmeasured engineering allowances**, not current Horizon observations or enforced partitions:

| Component excluding trunk, KV and expert-cache payload | MiB | Accounting rule |
|---|---:|---|
|Horizon desktop/controller/WebView allowance|512|Actual unique resident usage unknown; do not replace with research harness WS|
|Worker runtime/code/stacks|128|Must measure actual private/shared parts|
|Activations, graph arena, CPU scratch/repack working area|256|Assumes small prompt microbatches; actual graph planner must approve|
|Extra I/O/repack staging|16|Only buffers additional to charged final payload; no duplicate counting of pending payload|
|Manifest, leases, allocator/bookkeeping|64|Bounded descriptors/maps and allocation overhead still need measurement|
|Unallocated safety reserve|384|Not a resident allocation or measured saving|
|**Planning allowance total**|**1360**|Distinct from OS RAM/cache|

Add trunk+KV+1360 **before allocating a useful expert cache**:

| Planned pre-cache envelope, MiB | OLMoE | Qwen3 | Mixtral |
|---|---:|---:|---:|
|Conditional Q4_K trunk case|1879.039 (~1.84GiB)|2420.648 (~2.36GiB)|2481.641 (~2.42GiB)|
|Conditional Q8_0 trunk case|2105.289|3149.398|3246.641|
|F16 trunk case|2529.508|4515.805 — reject|4681.016 — reject|

At minimum the design must also accommodate the live selected expert set or prove a different sequential consumption plan. Streaming one expert at a time is not an already-supported substitute for the indexed graph. The table is a **planning envelope including reserve**, not a measured minimum physical-RAM requirement. Tensor-only trunk+KV floors are smaller; process overhead/scratch cannot be ignored to advertise those as a usable app.

Initial conditional OLMoE planning could reserve1GiB for cached+leased+pending payload: combined envelope becomes~2.84–3.06GiB for the Q4_K/Q8_0 trunk cases. This leaves uncertainty margin under4GiB on paper; it is not compliance. The current crate cannot allocate that size, and no size limit is changed here.

**Independent job-commit gate:** preserve Horizon's2560MiB worker commit limit. Conservatively charging trunk+KV+128+256+16+64 to the worker yields983.039 /1209.289MiB before experts for OLMoE Q4_K/Q8_0; adding1GiB yields2007.039 /2233.289MiB. Unknown actual allocations/padding must still fit. OLMoE's F16 case with that cache would exceed the cap. Qwen3 Q8_0 leaves only~306.6MiB before hitting the cap, Mixtral Q8_0~209.4MiB, before additional uncertainty; there is no approved practical cache configuration for them. File-backed pages may consume less commit but still consume physical RAM: exploiting that distinction is not permission to evade the physical target.

**Fail gates:** Qwen3/Mixtral F32 trunks alone exceed4096MiB; reject before any expert cache. Their F16 whole-application planning envelopes also exceed the target before caching. None of the conditional quantized trunks alone proves impossibility, but none proves fit either. Reject any actual manifest whose resident trunk+minimum live experts+KV+measured overhead/reserve fails either memory gate. Shared-expert architectures would add permanently resident expert projections and change this calculation.

### Windows memory categories remain separate

| Category | Future observation / limitation |
|---|---|
|Private committed bytes|Owned-process PrivateUsage and job accounting; not physical residency|
|Private resident pages|Need page-level working-set classification; ordinary WS includes other kinds|
|Mapped file-backed pages|May be resident without matching private commit; mmap covers virtual ranges, not a budget guarantee|
|Shared code/WebView pages|Deduplicate across processes before unique-physical claims; never sum per-process peaks as simultaneous unique RAM|
|System filesystem/standby cache|Can retain expert/model reads outside managed payload/worker commit; background apps also use it|
|System pressure|Available RAM/hard-page-in observations are machine-wide, not attributable solely to Horizon|

The prototype only bounds its payload ledger, excluding metadata/stacks/OS cache and leases surviving separate cache instances. The future ledger must span generations and include staging, repacks and kernel lifetimes. Existing [memory-accounting gaps](MEMORY_ACCOUNTING.md) remain. No Job Object commit cap enforces combined4GiB physical usage. The historical tiny-run system RAM observation is not a current inference startup approval or full-app memory measurement.

## Analytical expert traffic

Uniform Q4_K payload S=3*D*F*(144/256), with exact quantization block overhead included. Selected load opportunities per decode token are L*K. Three separate projection regions per selected expert imply up to3*L*K range requests before coalescing, **not** that many mandatory physical SSD operations.

| Derived quantity | OLMoE | Qwen3 | Mixtral |
|---|---:|---:|---:|
|Q4_K bytes / expert|3,538,944|2,654,208|99,090,432|
|Selected expert opportunities / token|128|384|64|
|Projection regions / token, no hits|384|1152|192|
|All expert Q4_K payload, MiB|3456|15,552|24,192|
|1GiB cache capacity, whole experts ignoring padding|303 of1024|404 of6144|10 of256|

This cache geometry is not a hit-rate prediction. Concentrated routes could produce high reuse; uniform independent routing, phase changes or scans could produce poor reuse. Horizon's synthetic cumulative-frequency results warn against assuming locality without measuring actual routes.

Let h be the **hypothetical byte-weighted hit fraction** for selected payload. Useful logical miss bytes B=L*K*S*(1-h), excluding padding, redundant reads, failed attempts and speculative waste:

| Logical MiB/token | h=0 | h=0.5 | h=0.9 |
|---|---:|---:|---:|
|OLMoE|432|216|43.2|
|Qwen3|972|486|97.2|
|Mixtral|6048|3024|604.8|

For illustration only, Q4_K gate/up plus Q6_K down changes S to3.890625 /2.91796875 /108.9375MiB. Uniform F16 changes it to12 /9 /336MiB, giving no-hit traffic1536 /3456 /21,504MiB/token. These are format scenarios, not bounds on every possible GGUF. The theoretical lower useful read bound is0 if all required bytes are already resident; no-cache traffic is the sum of actual selected tensor ranges. Prefetch errors and read amplification can exceed useful miss bytes. Final byte estimates must come from the trusted tensor manifest.

### Sensitivity, not a throughput forecast

If an imagined effective storage path supplies256,1024 or2048MiB/s, the **bandwidth-only service lower bounds** for the OLMoE Q4_K no-hit432MiB case are1.688 /0.422 /0.211seconds. At hypothetical90% hits they are0.169 /0.042 /0.021seconds. No such bandwidth or hit rate has been measured. These bounds exclude CPU compute, read latency/queueing, hashes, attention and synchronization; do not invert them into claimed model tokens/sec.

With ideal overlap, token time is at least the maximum of CPU-compute time, DRAM service time and external-byte service time. Actual layer dependencies expose additional misses because future exact routes require preceding activations. Advisory prefetch can overlap some waits with compute but must pay the exact fallback cost. Low queue depth may expose latency; high depth consumes pending payload and can compete with CPU memory bandwidth. Two synthetic read workers do not prove useful compute/I/O overlap.

Prompt processing differs: for T positions, each layer may select a union up to min(E,K*T). Larger batches can amortize expert reads while requiring many more simultaneous expert weights/activations, potentially all experts in a layer. Small bounded microbatches and a planner are necessary; native long context is not a safe default. KV grows with sequence length/concurrency independently of expert locality. Reusing KV requires identical model/tokenization/prefix provenance.

Cached Windows reads could produce little new device traffic; read-ahead, alignment, filesystem cache misses and background traffic can produce more. Process I/O is logical, system disk counters are not Horizon-specific, and physical/NAND attribution remains unknown. The V1.6.4 microsecond API measurements must not enter this service model as real expert/SSD latency. No cache flushing, physical benchmark or model execution was performed.

## Decision

Existing CPU arithmetic is the strongest reusable asset. The limiting unknown is safe on-demand tensor delivery into that arithmetic, followed by measured real routing locality/CPU cost under a complete memory ledger. Choose OLMoE for a future compatibility proof. Do not prioritize another synthetic eviction algorithm or claim high-quality10B–30B feasibility from these estimates. [The next boundary and acceptance gates](V1_7_INTEGRATION_PLAN.md) keep model execution behind later explicit approval.
