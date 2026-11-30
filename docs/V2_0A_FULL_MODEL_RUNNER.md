# V2.0A — Full-model runner status

## Verdict: CONDITIONAL — runner not yet implemented

This milestone did **not** execute a 16-layer graph, generate a token, read weights, or modify the Qwen inference path. It adds an offline, checked manifest generator and tests so the next native integration has exact layer-specific shapes and byte counts. The compiled control-flow runner requested for V2.0A remains the missing deliverable; no loop over the V1.9.5F layer-0 fixture is represented as a model runner.

## Verified native architecture boundary

The locally pinned `src/models/olmoe.cpp` graph constructor contains the model’s `for (il = 0; il < n_layer; ++il)` loop. Its per-layer order is RMS attention norm; native Q/K/V construction; Q/K RMS norms; NEOX RoPE; causal attention/KV; attention residual; FFN RMS norm; native softmax top-8 MoE FFN; second residual; then the next layer consumes the resulting `inpL`. After layer 15 it applies `output_norm` and the output projection. This is source inspection, not a V2.0A execution result.

The existing Horizon experimental provider is exercised only in the V1.9.5F layer-0 harness. Its provider `stage` hook is called from `build_moe_ffn` without an explicit layer index. The full OLMoE graph has a hook point at each layer, but the current adapter, wire protocol, tensor identity checks, KV harness and tests are fixed to layer 0. It is not safe to repeatedly call that adapter and describe the outcome as full graph execution.

## Work completed in this milestone

- Added `scripts/v2_0a_manifest.py`. It reads only the previously verified cached V1.8.3 GGUF descriptor JSON; checks pinned identity, 195 unique tensor names, file bounds, non-overlap, per-layer projection identities, checked aggregate sizes, expert-axis divisibility and Q4_K/Q6_K block alignment; emits all 195 ranges to `artifacts/v2_0a/full-weight-manifest.json`.
- Added four offline tests covering identity/count, totals, layer-specific mixed quantization, vocabulary row and KV bounds.
- No model payload, checkpoint, network source, Qwen code, native runtime, saved chat or Windows setting was accessed or changed.

## Runner requirements still open

1. Build a separate native test target that instantiates the pinned `llama_model_olmoe::graph` with bounded synthetic tensors and verifies the genuine 16-layer graph executes.
2. Extend the provider contract so `layer_id`, original expert ID, projection role and slot generation are explicit. Retain a synchronization barrier between each evaluated router and its expert FFN; leases remain held until CPU backend completion.
3. Supply layer-specific KV state, route capture and provider requests for all 16 layers. Verify the stage callback is not re-entered against graph state that has been invalidated.
4. Exercise final normalization, `output.weight` logits and the pinned tokenizer/greedy sampler through the native model path.
5. Establish a bounded complete fixture before allocating it. No authentic-dimension full graph or synthetic 16-layer native run was executed here.

## Answers to the requested runner questions

- Sixteen ordered stages and hidden-state handoff: present in pinned model source; **not executed by a Horizon runner**.
- Layer-specific attention/KV/router: architecture descriptors exist for all 16; current experimental adapter is layer-0 only.
- Actual per-layer routing-driven expert loading: not wired across all layers.
- Final norm/output head: present in pinned graph source and manifest; not exercised in V2.0A.
- Deterministic decode: not wired. The future test should use the pinned native greedy sampler with its tokenizer, and record the exact tie behavior.
- Known smallest missing engineering step: a test-only native model fixture that constructs the pinned OLMoE graph and drives the existing provider callback with an explicit layer identity and a Rust cache adapter.

## Rollback

The changes are limited to `scripts/v2_0a_manifest.py`, `scripts/test_v2_0a_manifest.py`, the four V2.0A reports, `TEST_RESULTS.md`, and generated metadata-only `artifacts/v2_0a/full-weight-manifest.json`. Remove those V2.0A artifacts to roll back; do not change prior experiment artifacts or binaries. No production build was replaced.
