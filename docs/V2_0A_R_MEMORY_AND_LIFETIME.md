# V2.0A-R — Memory and lifetime

## Continuation audit (2026-11-09)

No native runtime allocation or working-set measurement was possible because
there is no linkable pinned llama.cpp model runtime locally. This audit did
not change the previous synthetic fixture budget or the 384 MiB ceiling. No
network requests or model-weight reads occurred. Source recovery remains
approval-gated; see `V2_0A_R_SOURCE_CLOSURE_RECOVERY.md`.

## Measurement status

No 16-layer runner was executed, so there is no measured runtime component peak, process private-byte peak, or working-set peak for V2.0A-R. The 384 MiB ceiling was not allocated against or validated. Compilation used ordinary compiler processes; their peak memory was not sampled.

The only V2.0A-R allocations measured directly are the two output object files: 1,915,990 bytes for `llama-graph.obj` and 61,402 bytes for `olmoe.obj`. File size is not runtime memory usage.

## Existing metadata planning (not a runtime result)

The V2.0A metadata report estimates 4,211,730,432 bytes of all checkpoint tensors, 311,027,712 bytes of non-expert tensors, and 3,900,702,720 bytes of expert stacks. At 256 KV cells it estimates 32 MiB for F16 KV across all 16 layers; 4096 cells would be 512 MiB. These are descriptor-derived values, not resident-page measurements.

The V2.0A-R 384 MiB synthetic runner envelope is **unvalidated** because no complete synthetic model runtime was built. It must account for all-layer graph/work buffers, 16 independent KV stores, non-expert backing, currently selected expert payloads, staging/copy buffers, final Q6_K output matrix, logits, context metadata and safety reserve before execution.

## Ownership properties not established

- No two-layer KV contexts were instantiated.
- No provider leases were acquired by the new pinned graph hook.
- No completion fence or provider shutdown path ran.
- No graph reconstruction between MoE stages ran.
- No generation-based slot reuse occurred.
- No cancellation was injected into the full graph.

Existing Rust cache and native-seam lifetime tests passed, but cannot substitute for these missing full-runner lifetime tests.

## Safety decision

Do not infer that the full model fits 384 MiB, 4 GiB, or physical RAM from existing component estimates. Do not relax the 16-evaluation cap or release leases based on graph construction or scheduling return. The next native executable must first provide observable CPU completion and a checked per-layer resource plan.

## Continuation measurement

The bounded native 16-MoE-stage fixture measured a peak working set of
10,653,696 bytes and current private bytes of 2,146,304 bytes at the sample
point. Each active `llm_graph_result` used 3,344,848 bytes of graph metadata;
the native graph allocator reported 2,080 bytes resident, 544 bytes for the
provider router phase, and 1,536 bytes for its candidate phase. The selected
F32 gate/up/down copies totaled 24,576 bytes, with eight mock leases per
candidate stage held until CPU synchronization. This is a test-only mock lease
counter, not an observation of Rust cache leases. See
`V2_0A_R_RUNTIME_RECOVERY_RESULT.md`; these figures do not establish the
384 MiB complete-model or 4 GiB system target.
