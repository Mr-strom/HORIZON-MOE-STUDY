# V1.8.2 — bounded in-memory GGUF manifest

5 November 2026. **The supported synthetic GGUF v3 profile passed Rust validation, agreed with the installed native GGUF memory parser, and reproduced native Q4_K computation through cache leases.** This is not an actual model import, a general-purpose GGUF loader, or sparse-model inference. No checkpoint, retained expert file, or synthetic data file was read or written.

## Format and installed compatibility

Reviewed the primary [GGUF specification](https://github.com/ggml-org/ggml/blob/master/docs/gguf.md) and [public GGUF declarations](https://github.com/ggml-org/ggml/blob/master/include/gguf.h). The fixture uses little-endian v3, length-prefixed strings, typed key/value metadata, a tensor directory and aligned data. Tensor offsets are relative to that data section. Standard GGUF does not supply cryptographic expert hashes or arbitrary stored byte strides. Horizon derives strides only for its explicitly supported contiguous layout.

No matching installed headers/source were found in the scoped runtime inventory. Reused the exact-hash b12015 ggml **0.28.0 / a34de8618** CPU libraries from V1.8.1. Rolling upstream declarations are guidance, not proof that master equals these DLLs. The actual exported memory parser and getters were bound and executed successfully:

| Binding, Windows x64 | Executed contract |
|---|---|
|`gguf_init_from_buffer`|`(const void*, size_t, Params) -> context*`|
|`Params`, C layout|`bool no_alloc; ggml_context** ctx`; true/null used; no weight context requested|
|`gguf_free`|`(context*) -> void`; RAII release on success/error|
|`gguf_get_version`|`(context*) -> u32`; observed 3|
|`gguf_get_alignment`, `gguf_get_data_offset`|`(context*) -> size_t`|
|`gguf_get_n_kv`, `gguf_get_n_tensors`|`(context*) -> i64`|
|`gguf_get_tensor_name`, `gguf_get_tensor_ne`|`(context*,i64) -> const char* / const i64*`; four padded dimensions inspected|
|`gguf_get_tensor_type`|`(context*,i64) -> i32`|
|`gguf_get_tensor_offset`, `gguf_get_tensor_size`|`(context*,i64) -> size_t`|

The comparison checks header fields, metadata **count**, six tensor names/shapes/types/sizes/relative offsets. It does not independently compare every native KV value. Only Rust-validated, fixed-profile buffers reach native parsing. Malformed cases remain entirely in safe Rust. Native parsing accepts the synthetic architecture as format metadata; this does not mean llama.cpp can instantiate it. No library download, installation, compilation or upgrade was needed. Existing DLL fingerprints are unchanged.

## Exact fixture

The **56,064-byte** buffer exists only in memory: header/directory/alignment area **768 bytes**, data **55,296 bytes**. No `.gguf` fixture file is created. Source SHA-256:

`9c35d8031d7c280414239fe16059773cccf207ca294851944a7c7ae0d6843b04`

Eight metadata pairs:

| Key | Type/value |
|---|---|
|`general.architecture`|STRING `horizon_synthetic_moe_v1`|
|`general.alignment`|UINT32 32|
|`horizon.layers` / `horizon.experts`|UINT32 2 / 4|
|`horizon.input` / `horizon.output`|UINT32 512 / 8|
|`horizon.layout`|STRING `stacked`|
|`horizon.block`|ARRAY of UINT32 `[1,256,144]`: custom profile revision/block consistency check|

That custom array is not a standard GGUF quantization field. Type12 Q4_K still determines the block layout; native V1.8.1 queries independently verify it. Each tensor has dimensions `[512,8,4]`, padded native dimensions `[512,8,4,1]`, byte strides `[144,288,2304,9216]`. Six tensors:

| Synthetic tensor | Relative offset | Absolute offset | Length |
|---|---:|---:|---:|
|`hzn.layer.0.gate.weight`|0|768|9216|
|`hzn.layer.0.up.weight`|9216|9984|9216|
|`hzn.layer.0.down.weight`|18432|19200|9216|
|`hzn.layer.1.gate.weight`|27648|28416|9216|
|`hzn.layer.1.up.weight`|36864|37632|9216|
|`hzn.layer.1.down.weight`|46080|46848|9216|

The same V1.8.1 native-quantized synthetic weights are deliberately repeated in both layers. Layer identity remains distinct even when bytes/hashes match. These are three **independent linear projections**, not a composed OLMoE FFN. Names and down-projection geometry are explicitly synthetic. No actual OLMoE directory was inspected.

## Parser boundary and memory

The parser permits only this architecture/profile: v3 little-endian, UINT32/STRING/ARRAY_UINT32 metadata, rank3 contiguous expert-axis Q4_K tensors and the six expected unique names. Unknown types/keys/layouts, other ranks/types, empty/non-ASCII strings, shards and big-endian data are unsupported and rejected. This intentional subset will reject real OLMoE files today.

Limits are checked before corresponding allocations: input at most1MiB, tensor/metadata counts at most16 each, strings at most128 bytes, arrays at most16 u32 elements. Header dimensions/size/offset multiplication and addition use checked arithmetic before fixed geometry acceptance. Names/keys must be unique; every tensor fits the source; overlaps are forbidden. No unchecked slice or native pointer is returned to callers.

Measured container capacities on the valid fixture:

| Component | Bytes / meaning |
|---|---:|
|Immutable source buffer|56064|
|Parser live container storage|1513; metadata vector/strings/array plus tensor vector/names at parser completion|
|Manifest object + vector/string capacities|2374, excluding shared source and allocator/Arc headers|
|Parser requested-storage allowance|16384; conservative profile allowance, **not** an allocator/private-commit enforcement mechanism|
|Cache payload peak, including pending reservations|13824; peak pending also13824, not an additional allocation|
|Selected expert temporary native weights|13824, already inside the native arena|
|Native ggml arena allocation|262144 per synchronous computation, never both reference/candidate arenas simultaneously|
|Other retained native-quantized source bank|27648, outside the cache budget|

Counts/capacities bound dynamic input-driven storage; these are not instrumented malloc peaks. Parser temporary formatting, allocator padding, native GGUF context allocations, library/code pages, worker stacks, reports and JSON serialization are not included in the capacity figure. Native GGUF allocation sizes were unavailable; it saw only six tensors/eight metadata pairs and was freed before arithmetic. Buffer construction temporarily owns its bounded vector while creating the immutable Arc copy. Reports retain at most12 rows and serialize to a capped256KiB output. See the range report for computation memory details. No total-process or4GiB physical-memory claim follows.

## Evidence, changes and rollback

Final raw evidence: `artifacts/v1_8_2-manifest-final.json` (with empty stderr). It records all tensor/range hashes, offsets, layouts, routes, outputs and comparison errors. The earlier `v1_8_2-manifest.json` is retained as preliminary evidence; its `metadata_pairs_compared` label meant count only and was corrected in final output. Original V1.8/V1.8.1 transcripts remain unchanged. Exact commands, report checksum and suite counts are in TEST_RESULTS.

The optional `gguf-manifest` feature adds the parser, fixture, manifest, cache adapter, native parser comparison, tests and fixed runner. A small internal `BatchView` allows the existing Q4_K engine to read checked projection slices; its arithmetic graph, quantizer, expected bytes, CPU selection and tolerances were not rewritten. Original source-provider checks and cache algorithms remain.

Before changes: `artifacts/v1_8_2-before/source.zip`, five executables in `before/bin`, protected-data/runtime and application-source hashes. To roll back after preserving newer work, restore only the corresponding prototype files from this archive (Cargo.toml, lib.rs, Q4_K module/cache and quantized FFI, FFI module declarations). New unreferenced fixture files may remain. Restore backed-up binaries only with the application closed if needed. Do not restore chats, model files or runtime libraries. Nothing is automatically deleted or rolled back.
