# V1.8.6 — decision and proposed exact-routing boundary

5 November2026. **Routing interface remains design only; no full-model integration.** Stock matching-release expert cache requires GPU/IGPU, so it is not a usable CPU-only switch. Existing indexed CPU kernels and graph seams remain useful. The separately approved real-weight FFN experiment completed with6144 bit-exact values in [the parity report](V1_8_6_REAL_FFN_PARITY.md). GO for proposing a synthetic routing/slot-barrier test; NO-GO for enabling the GPU-only stock cache or full model loading.

## Proposed CPU provider contract V1

Native evaluated router → immutable original IDs/final gate weights → checked slot plan → complete verified lease bundle → native CPU expert graph → completion fence → release.

| Record/operation | Required invariant |
|---|---|
|ExactRouteV1|Model/source epoch, request epoch, layer/step/token positions, original I32 IDs[K,T] in native order, final F32 gate-weight bit patterns, architecture weighting/scaling semantics. No second router or tie-breaking rule.|
|ProjectionKeyV1|Model epoch +layer +original expert +gate/up/down role +format/representation revision +fragment index; source ranges/hash provenance bound to the key.|
|reserve-and-load|Reserve entire live set including cache, staging, native gather and repacks before submission; bounded workers/queue/deadlines. A miss loads the exact selected expert or fails; predictions are advisory only.|
|publish slots|Only after all roles/bytes/identities verify. Publish a separate immutable slot tensor mapping each original selected ID to its resident native slot. Sorting I/O cannot reorder the route or pair weights with different experts.|
|bind-and-execute|Native matmuls use slot IDs; expert scales/LoRA/bias/routing branches keep original IDs as required. Borrow leases and bank ownership through all CPU tasks. No tensor pointer is changed while a graph may access it.|
|fence-and-release|Use actual synchronous completion or reviewed backend fences; only then release leases/reuse slots. A graph rebuild/replay must revalidate the model/request epoch and mapping.|
|cancel/fail|Invalidate pending publication, cancel tickets, retain reservations until work drains, suppress late results. Do not free buffers referenced by an executing kernel. No missing expert substitution, zero fill, stale map, or unrestricted process termination.|

## Required changes, not implemented

1. Add a research-only observation/barrier after the **evaluated** native top-k/final weights, preserving source-node identities and ties. CPU scheduling cannot depend blindly on the GPU copy callback.
2. Adapt the existing slot-aware build_lora_mm_id seam to a checked CPU bank/provider; retain native per-expert auxiliary branches and FFN math. No generic pointer callback without lifetime ownership.
3. Defer routed expert payload loading in model loader/buffer planning while preserving checked descriptors; stock already-host-addressable expert weights are not a bounded SSD provider.
4. Extend the ledger across source/model epochs, mapped pages, I/O, pending payload, cache, gathered weights, repacking, KV and graph scratch. Existing job commit cap remains separate from unique physical RAM.
5. Add route/slot parity tests covering ties, repeated experts, reversed selections, cache misses/eviction/reload, graph rebuild/view aliasing, delayed map publication, cancellation, corrupt/missing projections and insufficient atomic budget. Compare intermediates/logits with fixed inputs before any free-running generation.

No SSD throughput, real expert locality, production cancellation or full-model correctness can be inferred from the single FFN result. The48MiB experiment allowance is not a model configuration or4GiB proof. Signed/independent range integrity remains unresolved; quarantine studies cannot silently become authenticated imports.

## Single next milestone

With approved real FFN parity complete, propose a **synthetic native exact-router→CPU-slot mapping parity test** using the audited graph seam, without models, network or GPU. Verify original IDs and final weights survive remapping and a completion fence; inject the stale-map/view-alias failure described by prior art. Do not integrate model loading or build another cache policy. This is a proposal only; no next phase begins automatically.
