# V1.9 — native integration decision

7 November 2026. **GO for the isolated synthetic routing/cache/CPU mixture boundary. NO-GO for full sparse-model execution.** Native routing and all eight selected mixed-quantized FFNs plus weighted native reduction reproduced the complete reference graph. This does not load OLMoE, inspect new model bytes, prove a memory target or validate a production scheduler.

## What is implemented

A version-1 CPU provider with an explicit evaluated-router barrier. The reference graph computes routing and expert arithmetic end to end with 64 complete expert stacks. Candidate stages routing, retains the exact original IDs/probability bits, acquires verified cache leases, builds an eight-slot expert graph and releases only after synchronous completion. Original IDs/order remain distinct from sorted storage slots. No kernel, production llama.cpp graph or Qwen controller was changed.

## Choose A: explicit staged provider barrier

| Choice | Correctness and cost | Decision |
|---|---|---|
|A. Native router graph → evaluated CPU provider barrier → expert graph|Explicit lifetime and publication boundary; easy cancellation/error gating; repeated graph setup/readback/gather copies; must preserve aliases and auxiliary original-ID paths when integrating|**Recommended first integration architecture**, demonstrated standalone only|
|B. Persistent CPU slot banks bound within production scheduler/graph callbacks|Potentially less rebuilding, but map publication, view aliases, graph replay and CPU scheduler split/fences need new guarantees; stock GPU copy callback may never run on a same-host path|Do not implement yet; no proof simply removing the GPU guard would work|

Stock b12015 `llama_moe_cache` still requires GPU/IGPU and host-resident weights. V1.8.6's audit remains applicable; no unfamiliar pool integration or competing cache algorithm was introduced. Slot ID mapping, selected-set protection, publication/completion barriers and bounded copies are prior-art concepts, not a novelty claim or comparison against Colibri/Edge0 performance.

## Exact source changes still needed for real inference

1. Add an experimental CPU provider barrier after evaluated `ffn_moe_topk` and the **final applicable** weights node in `build_moe_ffn`. Observe, never recompute the native route. Construction callbacks alone are insufficient. Retain native tie behavior, optional scale, token layout and source/request epoch.
2. Use the existing slot-aware `build_lora_mm_id` seam for CPU gathered expert stacks. Keep original IDs for per-expert scales, biases, adapters/LoRA and any model-specific auxiliary operation. The current synthetic profile has none of those auxiliary branches.
3. Establish a real scheduler split or reviewed graph-stage handoff; do not bind tensor pointers after tasks have begun. Map publication must precede all dependent views/matmuls; graph replay/rebuild must revalidate epochs. Release ownership only at actual CPU completion/fence.
4. Modify model-loader residency planning to keep validated descriptors without first allocating/mapping all routed expert weights. Current synthetic source deliberately retains every expert; stock host tensors/cache are not an out-of-core source.
5. Extend accounting to full resident non-expert tensors, eight actual-dimension experts, pending/staging/repacking, attention/KV, activation scratch, desktop and mapped/cache physical effects. Do not reuse this 40 MiB synthetic plan for real dimensions. Canonical checkpoint-weight authenticity and original exact layouts must remain separate from local consistency.
6. Parity must expand to actual-dimension native graph routing, intermediate results/logits, batched tokens, long-context state, cancellation/replay and model quality before sampling claims. This milestone's single-token epochs/one thread do not prove those paths.

Pinned hooks: [OLMoE](https://github.com/ggml-org/llama.cpp/blob/b12015/src/models/olmoe.cpp), [graph builder and slot seam](https://github.com/ggml-org/llama.cpp/blob/b12015/src/llama-graph.cpp), [GPU-only cache](https://github.com/ggml-org/llama.cpp/blob/b12015/src/llama-moe-cache.cpp). These were reviewed from locally preserved source; no upstream-master equivalence assumption or dependency upgrade.

## Answers and limitations

Native CPU routing ran; all 56 selected IDs and their weight bits matched; all 42 expert/mixture stage comparisons were bit-exact. Stale/corrupt/wrong-epoch mappings were rejected, and leases survived completion/context teardown. Accounted component plan 39,587,840 bytes; whole-process physical memory remains unmeasured. Primary router staging construction/readback/teardown was 172.4–223.1 µs, with cache binding separately .946–3.300 ms including verification/loading; this is not a minimal hardware fence benchmark. No real SSD throughput, model tokens/sec or coding-quality improvement is claimed.

**Single next proposed milestone:** a source-level synthetic integration test at the pinned llama.cpp CPU graph seam, testing view/alias and replay-safe router→provider staging with existing synthetic bytes. It would require separate approval before building/downloading any new native dependency or source checkout. No weight request or full-model run is justified by this result alone. V1.9 stops here; this next work has not begun.
