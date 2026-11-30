# V2.0A — First-token reference and readiness plan

## Independent correctness baseline

Preferred baseline is the same pinned llama.cpp CPU implementation at commit `a34de8618b25dfc32ee43749db47d767a9f0a25d`, loading the exact same GGUF checkpoint and tokenizer. Compare per-layer hidden states, expert IDs and gate bits, final normalized hidden vector, logits and selected token. Cache-versus-resident comparisons within the same kernel are required for provider correctness but are not independent implementation validation.

No local OLMoE checkpoint or tokenizer payload is evidenced in the V2.0A artifacts. The 195-tensor GGUF descriptor and tokenizer vocabulary count are metadata only; token strings and complete weights are not retained. Token ID 50279 is within the 50,304-entry vocabulary, but V2.0A does not prove the corresponding token spelling or run tokenizer/model code.

The pinned OLMoE tensor loader creates distinct `token_embd.weight`, `output_norm.weight` and `output.weight` tensors; it does not declare the output matrix tied to the embedding matrix. The output matrix is Q6_K `[2048, 50304]`. The final projection therefore needs its own 84,510,720-byte tensor range; it cannot be inferred from the input embedding row.

## Smallest authentic forward pass

1. Use a locally supplied, read-only checkpoint matching the pinned revision, or obtain separate approval for its acquisition. Do not use previous experiment approvals; raw ranges were discarded.
2. Pin a deterministic one-token input ID and position 0. Validate it through the exact GGUF tokenizer. Read the matching embedding row.
3. Use the native OLMoE graph and CPU backend for all 16 layers. At each layer, run attention and its layer-specific KV state, then native routing, then request only the eight selected experts for that exact layer. Preserve expert order and gate bits.
4. Apply final norm and Q6_K vocabulary output matrix; obtain logits and use the pinned native greedy sampler with documented tie behavior.
5. Compare with the conventional pinned llama.cpp reference using the same weights and token. Require layer outputs/routes, final hidden vector/logits and next token checks. Record tolerances and the first divergence.

## Memory feasibility

The metadata-only minimum ranges for a one-token pass total 253,078,656 bytes for non-expert tensors (embedding row, all layer non-experts, final norm and output matrix). The no-hit active expert payload adds 487,587,840 bytes cumulatively across layers, but only up to 32,636,928 bytes is needed for one layer’s selected eight experts at a time if eviction waits for completion. F16 KV at full 4096 context calculates to 536,870,912 bytes. Native graph/workspace, temporary quantized copies, controller/worker, allocator overhead and safety reserve remain unmeasured. These values cannot establish the 4 GiB combined physical-memory target.

The full conventional checkpoint payload is 4,211,730,432 bytes before inference state and exceeds the 4 GiB target by itself if all bytes are resident. A mmap reference may have lower resident pages, but requires the full local checkpoint and must be measured. No full-checkpoint store is evidenced. Thus no honest first-token execution approval request is ready yet.

## Exact pre-approval stop conditions

- The V2.0A 16-layer native provider runner is not compiled/executed.
- No local verified GGUF or tokenizer is available in the recorded experiment artifacts.
- Full-model graph/workspace and peak process memory have not been measured.
- The current provider hook lacks an explicit layer identity field and V1.9.5F validation is layer-0-specific.
- Independent reference acquisition/memory plan remains unresolved.

Resolve the native 16-layer synthetic provider path and acquire a verified local/reference checkpoint under a separately reviewed plan before requesting approval for a real generated token. No model or real-weight request was made here.
