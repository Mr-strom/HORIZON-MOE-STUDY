# V1.9.5F — Full-model readiness after first complete layer

## Gate result

**Layer-0 two-token correctness gate passed.** Two token IDs, 50279 and 50280, were processed with fresh pinned checkpoint ranges, native CPU attention/KV, independent native routing, all eight selected learned expert FFNs for each token, ordered weighted reduction and final residual. Sequential resident-reference and Horizon-provider outputs matched bit-for-bit; two-token prefill comparison also passed for the observed outputs. Details: [real parity](V1_9_5F_REAL_TWO_TOKEN_LAYER_PARITY.md), [transfer table and receipts](V1_9_5F_GATE_B_TRANSFER_EVIDENCE.md), [memory and ownership](V1_9_5F_MEMORY_AND_KV_OWNERSHIP.md).

This verifies one decoder layer only. It is not a complete model forward pass or generated token.

## Work remaining for a first model token

1. Extend the exact native layer/provider boundary across layers 1–15, including each layer’s attention, normalization, router and dynamically selected expert payloads. Preserve layer-specific tensor descriptors, native routing and per-layer KV state; build the complete authorized byte/range and cache-residency plan before retrieval.
2. Execute hidden-state propagation in native order so each later layer receives the output of its predecessor. Validate stage-level parity against the pinned resident reference, including cache misses, evictions, cancellation and leases for all layer identities.
3. Add the final model normalization and output projection/head, then native logits and the existing tokenizer/sampler path. Verify vocabulary mapping and token selection against a conventional resident reference. No token was generated in V1.9.5F.
4. Establish a complete model-level memory plan: resident embeddings and non-expert tensors, all required layer/router metadata, expert cache, KV for the chosen context, arenas/workspaces, staging copies, inference worker and desktop/controller. The V1.9.5F 384 MiB named-component ceiling applies only to this two-token layer experiment. The combined 4 GiB physical-memory research target remains unproven.
5. Define one separately approved complete-model experiment with exact source ranges/transfer budget, integrity limits, CPU-only worker controls, output correctness criteria and cleanup. Do not infer full-model quality, coding competence or tokens/second from layer parity.

## Preserved constraints

No layer beyond 0 was loaded in this milestone; no model download beyond the 41 approved ranges, no full checkpoint, no GPU, no physical SSD benchmark, no Qwen/chat/runtime change, and no increase to the 16-evaluation guard. Independent cryptographic authentication of the original checkpoint weights remains unresolved. Stop here; full 16-layer execution requires a new reviewed plan and explicit approval.
