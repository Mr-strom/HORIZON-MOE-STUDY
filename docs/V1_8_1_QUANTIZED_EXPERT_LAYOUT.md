# V1.8.1 — packed expert layout and lease integration

Execution4 November2026; handoff5 November2026, Asia/Calcutta. [Executed results](V1_8_1_Q4K_PARITY.md) establish cache-backed native Q4_K projection parity. This document specifies the exact synthetic layout and the remaining integration boundary. It does not implement GGUF import, a model runtime or no-copy inference.

## Used native ABI and compatibility limits

The installed exact-hash ggml0.28.0/a34de8618 libraries exported and successfully executed these bindings. Opaque block/tensor pointers below are C pointers represented as `c_void` in the handwritten Rust ABI; integer counts are64-bit, sizes are Windows-x64 usize. No matching local version-pinned headers were available; current public declarations informed review but were not taken as proof of installed behavior. Native metadata/layout/accessor checks and actual execution are the compatibility evidence for these fixed DLLs only.

| Export | Bound argument/result types /constraint |
|---|---|
|`quantize_row_q4_K_ref`|`(*const f32, *mut c_void, i64) -> ()`;4096 valid finite values/call, multiple of256|
|`dequantize_row_q4_K`|`(*const c_void, *mut f32, i64) -> ()`;valid native-produced packed data,4096 output values|
|`ggml_blck_size` /`ggml_type_size`|`(i32)->i64` /`(i32)->usize`;type12 returns256 /144|
|`ggml_type_name`|`(i32)->*const c_char`;installed12=q4_K,15=q8_K|
|`ggml_row_size`|`(i32,i64)->usize`;type12/512 columns returns288; malformed dimensions rejected in Rust first|
|`ggml_validate_row_data`|`(i32,*const c_void,usize)->bool`;called only on trusted native quantizer output|
|`ggml_get_type_traits_cpu`|Opaque trait pointer; observed Q4_K dot function present, vec_dot_type15, nrows1|
|`ggml_new_tensor_3d` /`ggml_mul_mat_id`|Existing V1.8 C ABI; Q4_K native allocation and indexed weight computation actually exercised|
|`ggml_graph_compute_with_ctx`|Existing synchronous CPU ABI `(context,graph,i32)->status`;0 success; leases/contexts live until completion|

No custom quantizer, dequantizer, dot product or emulated indexed operation was substituted. The direct reference quantizer is deterministic and does not use an importance matrix; it is not a test of every GGUF quantization recipe. Source references: [quantizer declarations](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-quants.h), [CPU API](https://github.com/ggml-org/llama.cpp/blob/master/ggml/include/ggml-cpu.h), [public tensor API](https://github.com/ggml-org/llama.cpp/blob/master/ggml/include/ggml.h). Updated DLLs are rejected until reviewed; internal CPU traits are not a stable general plugin ABI.

## Block, row, projection and expert identity

The [documented Q4_K block](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-common.h) comprises two half-precision superblock factors (scale/min),12 packed subblock scale/min bytes and128 quantized-value bytes:144bytes for256 values. Usual byte regions are0..1 d,2..3 dmin,4..15 scales/mins,16..143 packed quants. Installed block count/size/row size were independently queried. This fixture copies blocks opaquely; it neither decodes field packing itself nor assumes a filename such as Q4_K_M describes a uniform tensor type.

Each512-column row contains2 blocks/288bytes. Eight output rows give16 blocks/2304bytes per projection. Three **independent** regions give6912bytes per expert,48 blocks. Four experts give192 blocks/27,648bytes. The virtual descriptor offsets are0,2304,4608, with an expected SHA-256 for each region and the full expert. Keys retain original layer0/expert0..3, revision1, type12, block geometry, shape and role. These are memory offsets, not GGUF/file offsets.

| Tensor | Native dimensions | Native byte strides |
|---|---|---|
|Q4_K complete region|[512,8,4,1]|[144,288,2304,9216]|
|Q4_K gathered region|[512,8,2,1]|[144,288,2304,4608]|
|Original F32 complete region|[512,8,4,1]|[4,2048,16384,65536]|
|Activation input|[512,1,T,1]|[4,2048,2048,2048*T]|
|I32 IDs|[2,T,1,1]|[4,8,8*T,8*T]|
|F32 routing weights|[1,2,T,1]|[4,4,8,8*T]|
|Per-selected projection/weighted output|[8,2,T,1]|[4,32,64,64*T]|
|Combined output|[8,T,1,1]|[4,32,32*T,32*T]|

For quantized tensors `nb[0]=144` is a block stride, not bytes per scalar. Cache region boundaries never cut a block. Native graph buffers are ggml-owned and checked16-byte aligned; block144, row288 and expert2304 strides preserve that alignment. Quantizer staging uses a separately owned32-byte-aligned2304-byte allocation; its destructor frees the exact allocation. No unaligned byte Vec is cast to a native block/F32 array.

Wrong block geometry, shape, type, role, region length/order/offset, source identity or checksum is rejected before passing descriptors/buffers to ggml. Hashing includes scales and packed metadata, not just quant nibbles. Mutation injection at the documented scale/subscale regions is caught by the source hash gate; adversarial malformed blocks are **not** passed to native validators to see whether they crash. This sealed synthetic provider is not a general validator of arbitrary GGUF content.

## Ownership and copy lifecycle

The original Cache still reserves resident+leased+all queued/active/completed-pending payload before allocation. Limits and LRU/usage policies were not changed. A closed source holds the immutable packed synthetic backing bank and expected descriptors; workers copy an exact expert into its reserved buffer and verify identity/metadata/full and region hashes before publication. Cache handles cancellation and stale completion as before.

The new typed adapter acquires a complete two-expert live set or fails before loading. Each immutable lease binds the record/bytes to the original expert. Temporary native slot0/1 is checked back against original IDs for every selected token; predictions do not participate. Region role checks prevent swapping same-size tensors silently. Gate weights preserve their F32 bits, without normalization.

Before native use, the batch is checked again at the foreign-code boundary. Three native region tensors are allocated and six copies gather the selected experts. Before/after CPU evaluation, packed tensor bytes are compared to the correct source regions. These extra proof checks are intentional; this milestone does not promote V1.6.3's synthetic rescan optimization to files or native buffers.

`ggml_graph_compute_with_ctx` is synchronous. The batch is borrowed throughout evaluation/output capture; two leases remain active until the context has completed and been destroyed. Then release returns the count to0. No raw tensor pointer escapes in the report. Explicit close checks no context/owned DLL module remains; source workers join. Tests show leases remain readable if the source/cache is dropped first, and source weak references expire after join. This proves the tested owned lifetime, not a universal allocator or Windows-handle leak theorem.

Cancellation is checked before acquisition, before native construction/execution and after synchronous completion. Actor-level gated tests exercise active/queued cancellation, reservation retention, verified late-result discard and restart. A deterministic post-gather/pre-CPU signal executes no native graph and safely frees the context while retaining caller leases. An already-running kernel is not interrupted; post-kernel cancellation suppression and the watchdog kill branch were not deliberately exercised. The synchronous acquisition helper does not service an external UI event loop while draining; future production integration needs that adapter.

## Future borrowed-buffer feasibility — researched, not implemented

The installed constructor symbol exists and its CPU buffer type reports **32-byte base alignment**. Current [backend source](https://github.com/ggml-org/llama.cpp/blob/master/ggml/src/ggml-backend.cpp) wraps an externally owned pointer, does not free the payload, and checks base alignment. That is source-level guidance; this milestone only queried availability/alignment and never called the constructor or executed borrowed weights.

| Current bounded-copy boundary | Hypothetical borrowed bank |
|---|---|
|Each cached expert is a separate Arc<Vec<u8>> allocation|One backend-aligned, fixed-stride bank or reviewed pointer-provider operation|
|GGML owns its gathered tensors|Rust bank owner must outlive all tensor views and asynchronous backend tasks|
|Source bytes stay immutable; native copies may be checked/dropped|Backend mutation/repack paths must be excluded or own separately charged representations|
|Six region copies,13,824bytes/case|Potentially fewer copies, but no demonstrated benefit or compatibility guarantee|
|Leases held until synchronous return|Each slot pinned through graph/backend completion fences, abort/drain and any graph reuse|

A wrapper cannot make unrelated allocations one tensor stack. Existing indexed CPU addressing still expects base+expert×stride. A bank/remap or all-enabled-kernel provider hook is needed; changing tensor pointers while tasks run is forbidden. Merely observing that today's malloc happened to align a Vec is not a32-byte allocation guarantee. New bank capacity, free slots, staging, alignment and repacks would all need a lifetime-wide budget; none can disappear from accounting because a wrapper does not own/free it. No no-copy optimization is implemented or claimed.

## Barriers before actual GGUF/MoE

- No actual GGUF directory/shard/range was inspected. Need a checked manifest binding source hashes, tensor type/shape/relative offset/alignment and per-expert spans; reject unsupported layouts rather than guess.
- These three regions are independent512→8 projections, not a real model's gate/up/down chain. Real dimensions, shared experts, mixed per-tensor quantization and activation math need layer parity.
- Current64KiB payload/8MiB cache limits remain. Multi-MiB real experts require reviewed per-projection/fragment acquisition, atomic live-set reservation and total memory planning.
- The conventional llama.cpp loader still owns full expert stacks. Missing integration is deferred expert storage plus a CPU provider/slot-binding barrier after evaluated native routing and before expert kernels, including enabled tiled/repack paths.
- Exact real router IDs, slot ordering, gates, attention/KV and tokenizer/logit parity are untested. Q4_K source fidelity does not establish coding quality or strict4GiB physical usage.

**One next proposal, V1.8.2:** a bounded in-memory GGUF metadata→expert-range manifest test using tiny hand-authored headers and these synthetic quantized payloads. Check offsets, alignment, arithmetic overflow, missing/overlapping tensors, roles and hashes; connect extracted ranges to the already-proven cache/CPU boundary. No real GGUF/model/file I/O or model download is needed. This is proposed only; no parser or experiment was added now. No-copy tuning and real model acquisition remain separately scoped.

## Source changes, evidence and rollback

New q4k_parity data/cache/runner/tests modules, a gated binary, three check/run scripts, and a feature-gated quantized child of the existing FFI loader. Existing V1.8 loader/math methods only received internal visibility/module-declaration adjustments; no F32 algorithm/configuration change. Core/UI/Qwen, old cache algorithms, old file providers, timing and dependency locks remain unchanged. Full files/commands/tests are in TEST_RESULTS.

Before changes, `artifacts/v1_8_1-before/source.zip` and before/bin preserved source plus four app/F32-fixture executables. Hashes include current saved state, approved DLLs, old V1.8 reports/raw outputs and existing sources. Regression builds may replace current executables; exact originals remain backed up. Current raw Q4_K evidence is preserved, and final audits distinguish intended source/docs edits and rebuilt binaries from protected data. No retained1MiB expert-file probe or model read was used.

Rollback after preserving newer work: restore only matching prototype Cargo.toml/lib.rs and ggml_parity/mod.rs/ffi.rs from this archive to remove the optional Q4_K references. New unreferenced files may remain. Restore an intended backed-up executable only with Horizon closed if needed; do not restore AppData or replace model/runtime files. Never rerun old physical-file scripts or reuse an old approval. No automatic rollback/deletion is performed.
