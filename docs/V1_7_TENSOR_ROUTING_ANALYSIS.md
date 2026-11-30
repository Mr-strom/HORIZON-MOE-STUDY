# V1.7 — exact routing and expert tensor boundaries

4 November 2026. Source/design analysis, **no model loaded or model bytes inspected**. Evidence status, candidate dimensions and revision limitations are in [the compatibility decision](V1_7_SPARSE_MOE_COMPATIBILITY.md). Current upstream source is not evidence that Horizon's installed b12015 exports these interfaces.

## Exact computation to preserve

Let x be the post-attention, normalized FFN input. A router computes logits r=W_router*x, then probabilities p=softmax(r). The native top-k operation chooses ordered expert IDs I. For expert e, the three-projection gated FFN is:

```
u_e = W_up,e * x
g_e = W_gate,e * x
y_e = W_down,e * (SiLU(g_e) elementwise-multiplied-by u_e)
y_moe = native-reduction-over-selected-slots(w_e * y_e)
```

This is mathematical notation, not permission to change kernel fusion, floating-point evaluation order or tensor orientation. The router gate matrix is distinct from each expert's FFN gate projection. Attention/RoPE, normalization, residual addition, output projection and KV handling stay in the reference backend. The [Transformers OLMoE implementation](https://github.com/huggingface/transformers/blob/main/src/transformers/models/olmoe/modeling_olmoe.py) and [Mixtral implementation](https://github.com/huggingface/transformers/blob/main/src/transformers/models/mixtral/modeling_mixtral.py) provide independent readable model semantics; they are not the quantized numeric reference for a GGUF run.

| Model-specific rule | Correct preservation rule |
|---|---|
| OLMoE |Keep selected original softmax probabilities; do not divide by their selected sum. Q/K normalization is also part of its attention graph.|
| Qwen3-MoE |Normalize selected probabilities as the reference graph does. Preserve explicit head dimensions and Q/K normalization.|
| Mixtral |Normalize selected top-2 probabilities. Preserve native reduction and residual ordering.|
| Shared experts in other architectures |Execute their independent always-on branch and any shared gate exactly; they are not routed-cache substitutes. The selected three candidates have no shared expert branch.|

These distinctions are visible in llama.cpp's model graph calls: [OLMoE](https://github.com/ggml-org/llama.cpp/blob/master/src/models/olmoe.cpp), [Qwen3-MoE](https://github.com/ggml-org/llama.cpp/blob/master/src/models/qwen3moe.cpp), [Llama/Mixtral](https://github.com/ggml-org/llama.cpp/blob/master/src/models/llama.cpp). [Qwen2-MoE](https://github.com/ggml-org/llama.cpp/blob/master/src/models/qwen2moe.cpp) illustrates why Qwen-family shared-expert behavior must not be generalized from Qwen3.

### Observe, do not recompute

Current `build_moe_ffn` labels router logits, top-k IDs and selected weights; normalization/scaling has subsequent nodes. Observe `ffn_moe_topk` and the **final applicable** weights node (`ffn_moe_weights`, `_norm` or `_scaled`). The normalization path includes a small denominator clamp; reimplementing only the ideal formula could disagree. Native selected slot order must survive I/O sorting. Source: [llama-graph.cpp](https://github.com/ggml-org/llama.cpp/blob/master/src/llama-graph.cpp).

`llama_context_params.cb_eval` is an existing evaluation-observer entry point. The backend callback distinguishes a selection query from notification after a tensor is ready. Graph-construction naming callbacks alone contain no computed routes. A future observer must request the relevant nodes, wait for their evaluated CPU data and capture IDs plus final gate bit patterns with layer/token positions. Source: [llama.h](https://github.com/ggml-org/llama.cpp/blob/master/include/llama.h), [callback contract](https://github.com/ggml-org/llama.cpp/blob/master/ggml/include/ggml-backend.h), [eval-callback example](https://github.com/ggml-org/llama.cpp/blob/master/examples/eval-callback/eval-callback.cpp).

The [backend scheduler](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-backend.cpp) synchronizes observed work; observation can change splitting/fusion/timing. It must pass parity checks and bounded-overhead measurements. Callback termination must be checked through the enclosing decode result; returning false is not a complete error-reporting design. An observer is not an expert-buffer provider or a public HTTP interception API.

**Prediction has no arithmetic authority.** A guessed expert may be prefetched within spare budget. After native routing, every selected expert must be leased; misses wait or fail the generation. Never drop an expert, insert zeros, use a nearest cached expert, alter gate weights or replace an ID to meet a deadline. Ties follow the pinned backend's actual argsort output, not a new Horizon tie-breaking rule. Top-k agreement across different precisions/backends cannot be assumed.

Colibri's [route telemetry](https://github.com/JustVugg/colibri/blob/main/docs/routing-telemetry.md) is prior art for capturing selected IDs/gates without defining a second router. Its device-route observation caveats reinforce the need to check the actual path. Edge0's [prerouter installation](https://github.com/Edge0-AI/Edge0/blob/main/python/src/edge0/prerouter/install.py) can patch execution to consume predictions; that is outside Horizon's exact-routing design. Training quality back toward a reference is different from preserving its execution.

## GGUF addressability

GGUF stores named tensors with dimensions, a per-tensor ggml type and a byte offset relative to the aligned tensor-data section. `general.alignment` defaults to32 bytes. A safe index must use each shard's own data base, checked arithmetic and exact tensor type/shape. It must reject out-of-file ranges and unsupported layouts. GGUF does not standardize a trusted per-expert cryptographic hash. Source: [GGUF specification](https://github.com/ggml-org/ggml/blob/master/docs/gguf.md).

The architecture enum and tensor names are defined in [llama-arch.h](https://github.com/ggml-org/llama.cpp/blob/master/src/llama-arch.h) / [llama-arch.cpp](https://github.com/ggml-org/llama.cpp/blob/master/src/llama-arch.cpp). Current per-model loaders create the standard stacks below. Logical dimensions use ggml ordering: dimension0 is the row's input width, not a PyTorch row-major printout.

| Tensor role / typical name | Logical `ne[0],ne[1],ne[2]` | One expert slice |
|---|---|---|
| `blk.L.ffn_gate_exps.weight` |D,F,E|D-by-F quantized matrix|
| `blk.L.ffn_up_exps.weight` |D,F,E|D-by-F quantized matrix|
| `blk.L.ffn_down_exps.weight` |F,D,E|F-by-D quantized matrix|
| Conditional fused `ffn_gate_up_exps` |D,2F,E|Two projections within one expert slab, if that backend/model contract actually declares it|

For a **standard contiguous, block-row** tensor of type t with q values per block and b bytes per block:

```
row_bytes(t, n0) = (n0 / q) * b       # require n0 divisible by q
expert_stride = row_bytes(t, n0) * n1
expert_start(e) = shard_data_base + tensor_offset + e * expert_stride
expert_length = expert_stride
```

Checked 64-bit operations, e<E, dimension/count caps, tensor end, shard identity, padding and required alignment are mandatory. In-memory `nb[]` is derived for these contiguous layouts, not an extra arbitrary stride table in the GGUF directory. Validate the actual directory before applying this rule; storage and runtime-repacked strides can differ. Source: [GGUF reader](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/gguf.cpp), [ggml tensor/row sizing](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml.c).

**Answer: yes for the supported standard stacks, by three separately addressed projection ranges.** They need not be adjacent, so one whole expert is not generally one contiguous file read. Fused gate/up could reduce the number of regions to two; its ordering must come from a verified conversion/model contract. No converter is needed merely to calculate standard slice offsets. Nonstandard transposition/interleaving, split projection fragments or incompatible kernel repacks require a range list/layout adapter, or explicit rejection. Actual chosen GGUF files have not been read, so artifact-level addressability remains unverified.

### Quantization boundaries

| Type example | Values / block | Bytes / block | Effective bits / weight, including block metadata |
|---|---:|---:|---:|
| Q4_K |256|144|4.5|
| Q6_K |256|210|6.5625|
| Q8_0 |32|34|8.5|

These sizes follow [ggml block structs](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-common.h). Q4_K contains packed quantized values, scale/min metadata and half-precision superblock factors; those bytes must travel with their block. The `Q4_K_M` file label denotes a mixed tensor recipe, **not** one ggml tensor type or universally4.5-bit weights. Gate/up/down can have different types; one standard tensor's type applies to its full expert stack. Do not split inside blocks, detach scales, infer stride from filename size or requantize on load.

The source shape/type and ggml type-trait ABI must be pinned together. Quantization version, endian assumptions and backend representation form part of compatibility. Emerging IQ/other types need their own verified sizing/kernel path, not an assumed Q4 rule. File alignment does not establish runtime SIMD buffer alignment.

## Integrity and immutable ownership

Horizon currently validates deterministic file patterns; that is not model integrity verification. A future trusted import must bind model revision, whole-file/shard hashes, tensor directory and expert projection range digests. Expected digests cannot be supplied by the same unchecked read result. Read-only handles denying replacement during their lifetime reduce time-of-check/use races, but do not create authenticity or detect every hardware fault.

Verify range identity, bytes, length, quantized block boundaries and digest **before** publishing a model lease. Hold immutable, aligned storage through completion of every CPU task that references it. Bind leases to model epoch and projection role; never relabel an old completion after reload. Cache hits can rely on that sealed ownership only after an independently reviewed model-provider trust boundary exists. The V1.6.3 synthetic-only caller-rescan exemption does not establish it.

Missing bytes, corruption, unsupported metadata or inability to reserve the exact requested set fail closed. Cancellation must suppress publication yet keep read buffers and reservations alive until completion drains. Eviction cannot release bytes used by a kernel. See the [versioned interface and parity plan](V1_7_INTEGRATION_PLAN.md) for lifecycle gates.
