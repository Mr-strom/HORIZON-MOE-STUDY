# V1.9.1 — integration decision and remaining graph boundary

7 November 2026. **Conditional GO for bounded synthetic graph replay using the installed ggml CPU APIs. NO-GO for full-model integration or unbounded replay through the convenience function.** All primary/replay/fresh-context numerical comparisons matched. The stock GPU/IGPU MoE cache remains disabled and production Qwen unchanged.

## Recommendation: B using A, no custom CPU kernel

Retain a small isolated CPU expert-provider adapter with an explicit two-stage evaluated-router barrier (B implemented using A's existing ggml graph APIs). Keep private native arenas at fixed addresses; publish checked input/slot/binding generations only between completed calls. Maintain original router IDs and final probability bits separately from storage slots. Use bounded copies until an external-buffer contract is independently verified. Do not implement a second inference engine or enable the GPU-only cache.

For this prototype: cache leases survive all dependent computation; graph views retain native parent buffers; cancellation suppresses late output after native return; edge clear/rebuild and full-context destruction are distinct operations. Stop/reconstruct at16 evaluations because the convenience compute API consumes additional context memory per call. The hard replay cap is a valid bounded research restriction, not a production reusable-workspace solution.

Option C (native model loader/graph scheduler changes) is needed later for **deferred real expert loading**, not proven necessary for today's gathered CPU kernels. Option D (discarding the architecture) is not justified by the parity result, but a source-level plan/workspace/replay review is required before lifting the cap.

## Required production changes, not implemented

1. Add an evaluated CPU observation/provider handoff after native selected IDs and final applicable weights; construction labels alone are insufficient. Preserve ties, normalization/scaling, adapters/biases and model epochs. Existing slot-aware `build_lora_mm_id` is a useful seam, but stock GPU copy callbacks cannot be assumed to fire on CPU-only paths.
2. Establish exact ownership for a reusable CPU execution plan/workspace and scheduler completion. Cached ggml.h lacks sufficient matching CPU-plan/threadpool implementation detail; that review was declined here. Do not guess C plan layout, mutate tensor data pointers or reset a context containing live graph nodes.
3. Integrate graph-input/state generation publication and replay checks into the actual llama.cpp scheduler, including aliases/views and graph rebuilds. This milestone calls installed ggml directly and does **not** patch/instantiate the C++ OLMoE model graph or backend scheduler. Its native-boundary result cannot be relabeled as that integration.
4. Defer routed expert tensor loading while preserving authenticated metadata/ranges and exact original routing. The synthetic source still retains all64 experts. Stock preloaded host weights are not a bounded SSD source.
5. Wire controller cancellation/shutdown to the request token and retain leases until native completion. Provider destruction alone is ownership cleanup, not an automatic graph abort. The actual native nonzero-status/worker-crash path remains untested; post-completion wrapper failure and source Error::Worker are separate evidence.
6. Extend accounting/parity to actual dimensions, quantization/repacking variants, batched tokens, KV/context, resident non-expert weights, working sets and system caching. A48MiB component plan is neither a real model configuration nor4GiB physical-memory enforcement.

## Replay and error restrictions

No graph-pointer rebinding while execution is active. Retire completed binding before a changed selected set is admitted; all selected existing cache hits are pinned before misses. Failure to fit the exact eight experts fails safely. No substitution, lower top-k or predictor override. Replays require the current source/request/binding epoch and identical native input/payload checks. Do not release a lease when work is merely submitted.

Source-worker failures drain pending materialization. A synchronous native call may finish after cancellation; its result is then rejected and the graph remains failed until safely retired/rebound. Context destruction occurs only after native return. The native in-graph callback test verifies this interval without replacing model math. Native worker crashes, malformed native calls and unsafe context destruction were not deliberately triggered.

Performance: initial construction112.9µs; same-binding replay484.9–491.4µs; fresh-context construction76.1µs and CPU507.4µs in one warm observation. Copying, verification, graph lifetime and cache state differ; no statistical speedup claim. Internal completion-fence time cannot be separated from synchronous compute. No tokens/sec, SSD throughput, coding-quality or comparison-with-prior-art performance claim.

## Source/test changes and rollback

New gated `graph-boundary` feature/bin, `src/ggml_parity/ffi/routing/boundary.rs` and its tests, a module declaration in routing.rs and public fixed runner in exact_routing.rs; new `scripts/check-graph-boundary.cmd`. Old cache/source/quantizer/provider algorithms, root dependencies/lockfile and production code remain unchanged. All prior parity results preserved.

`artifacts/v1_9_1-before/source.zip` preserves the previous cache crate/check script; `before/bin` holds prior debug executables. `before/protected.json` and final preservation audit cover51 protected state/runtime/production/prior-evidence files, all unchanged. To roll back: save newer work, restore only matching optional feature/declaration additions from that archive and intentionally selected binaries with Horizon closed. Leave new unreferenced research files/evidence. Do not restore chats/models/runtime, delete evidence or replay exhausted approvals.

Tests:142 combined optional-feature Rust tests passed (125 library+3 comparison binary+14 cache integration), zero failed/ignored. Core84 passed/7ignored; reliability86 passed/8ignored; frontend6, evaluator6, offline metadata11 and mocked transfer9 passed. Formatting, optional native binary, normal native desktop/helper and frontend builds passed. Exact commands and the non-mutating context-edit error are in TEST_RESULTS. No new live model, native desktop responsiveness or physical SSD test.

**Single next proposal:** source-level review and a synthetic reusable CPU plan/work-buffer test for the exact pinned version, specifically proving stable context usage across bounded replay before integrating the C++ model-graph provider seam. Separate approval is required for the missing pinned source reads; a new build/dependency would need its own approval if necessary. No real weights, new model or next milestone started.
