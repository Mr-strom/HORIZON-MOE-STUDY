# V1.9.3 — staged CPU provider contract and gated draft

7 November 2026. **Draft only: C++ target not configured, compiled, linked or executed; native source patch not applied.** The Rust optional bridge compiles and its missing-build rejection is tested. It is not proof that the C++ callbacks or graph split are correct. [Audit](V1_9_3_NATIVE_SEAM_AUDIT.md).

## Version 1 experimental contract

Fixed synthetic fixture: layer0, 64 experts, top8, input/FFN width256, Q4_K gate/up, Q6_K down, one CPU thread. No model loader is invoked, no real weights supplied, no network/I/O provider, no public UI entry point. Provider placement changes residency only.

1. Build the pinned native MoE router, preserving logits, full softmax, native top-k ordering and selected weight bits.
2. Expand/evaluate the router prefix using the public opaque CPU backend; synchronize before any readback.
3. Read and validate exactly eight original IDs and weights. Reject bounds, duplicate/stale identity, incompatible shape/type/source metadata or missing projection; never lower top-k or substitute experts.
4. Resolve exact `(source identity, layer, original expert, projection, generation)` through existing immutable verified cache jobs. Keep pending reservations within the unchanged payload allowance; at most two loads outstanding.
5. Hold 24 projection leases. Copy bounded packed bytes into three owned contiguous eight-slot tensors; mapping preserves original selected order. Gate/up each294,912bytes; down430,080bytes; total1,019,904. Original IDs remain separate from slots.
6. Construct/evaluate native FFN suffix using the same `build_moe_ffn`/`build_lora_mm_id` arithmetic and original gate weights/reduction order. Do not mutate live tensor data pointers.
7. Confirm CPU completion, validate every projection byte and source/generation mapping again, publish only complete successful output, then release leases and contexts. Cancellation suppresses output but does not itself prove CPU termination.

Reference path uses full64-expert resident stacks and the same native builder. Candidate must capture router logits/IDs/weights plus six FFN/reduction tensors. Expected comparison count is not a result until native target execution succeeds.

## Ownership and fences

| Resource | Owner / lifetime |
|---|---|
|Immutable synthetic bank|Rust Arc bank, shared verification source, no mutable caller access.|
|Pending/cache payload|Existing byte-budgeted cache; leases share payload ownership and protect eviction.|
|Original identity/slot generation|Checked Rust binding, request epoch, source identity; never interpret local slot as original expert.|
|Gathered tensors|Native context owns packed copies; no borrowed cache pointers, no zero-copy claim.|
|Native graph/view|Private C++ result/context; prefix and suffix must share live parents. No pointer crosses into public application state.|
|CPU work storage|Opaque backend, one active evaluation, abort callback scoped to live state, synchronization before teardown.|
|Rust callbacks|Synchronous C call only, panic caught and translated to error. No C++ exception may cross the C ABI.|
|Lease release|After native synchronous return/fence, including error/cancel unwinding. Actual seam lifetime tests remain unexecuted.|

Keep the16-evaluation guard; the draft disables graph reuse for non-null providers rather than guessing validity from shapes alone. Reusable-workspace support stays optional and context reconstruction remains fallback. A future scheduler implementation must carry explicit provider-error and completed-output flags: callback termination can otherwise masquerade as success.

## Prepared files and gates

- `crates/horizon-cache-prototype/native-seam/seam.cpp`: uncompiled native-builder reference/provider harness, six stage captures, abort/fence/count checks and allocation proposal.
- `native-seam/CMakeLists.txt`: isolated same-source static CPU build proposal; disables GPU/RPC/network/build-tool features, disconnected FetchContent, no install. No CMake configure/build ran. Intended scope links native llama code but does not instantiate/load a model.
- `scripts/patch-v1_9_3-native-seam.py`: not run; demands complete380-file receipt and original blob hashes before editing only copied source. Adds default-null interface, constructor field, reuse guard and slot/matmul hook. No production patch.
- Rust optional `native-seam` feature, fixed `native_seam` binary, `exact_routing` runner and `ggml_parity/ffi/routing/seam.rs`: bridge compiled, not native execution. It requires a fixed-path `native-build.json`, exact revision, bounded record, DLL length/hash and component preflight. **No build record or target DLL exists.** Missing build is rejected before bank construction or native DLL loading. Do not manufacture this record.
- `scripts/check-native-seam-preflight.cmd`: offline Rust tests/build only. Its success does not configure or validate the C++ target.

The exact source plan, retrieval/audit scripts and partial copied tree are retained for review. No source-recovery request ran after the byte receipt was lost. Future source retrieval is a new separately bounded approval decision, not permission to restart an exhausted/unfinished job.

## Unverified work before enabling execution

Compile-time API/field correctness; reviewed transitive CMake dependencies and offline build; result-arena capacity versus actual tensor allocations; static library/link/compiler behavior; C callback ABI integration; prefix/suffix node dependencies; native arena/graph preflight before assertion-capable allocation; exact stage capture layouts; native cancel/failure unwinding; reference/provider numerical parity and all requested stale-view/lease cases. Existing ggml tests do not prove these new properties.

No C++ code is on the normal desktop build path. Keep this draft disabled until those gates pass. Do not expand into loader or full-model work to bypass the missing seam result.
