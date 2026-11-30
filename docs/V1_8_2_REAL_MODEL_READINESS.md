# V1.8.2 — real-model feasibility gate

5 November 2026. **Go for proposing a separately approved metadata-only inspection; no-go for model loading, sparse inference or an SSD performance claim.** The implemented bridge proves supported synthetic tensor addressing plus native quantized arithmetic, not an actual checkpoint layout.

## Facts, hypotheses and unknowns

Current primary [llama.cpp OLMoE implementation](https://github.com/ggml-org/llama.cpp/blob/master/src/models/olmoe.cpp) declares gate/up expert stacks `[D,F,E]` and down `[F,D,E]`. Its graph calls the maintained MoE FFN path with softmax routing and SiLU. This supports investigating an expert-axis slice; it does not verify any downloaded artifact's types, offsets, shards or integrity. The [tensor-name map](https://github.com/ggml-org/llama.cpp/blob/master/src/llama-arch.cpp) identifies the conventional `blk.N.ffn_gate_exps.weight`, `ffn_up_exps` and `ffn_down_exps` names. This rolling source is not claimed to be identical to the installed b12015 implementation.

| Gate | Evidence and decision |
|---|---|
|First architecture|Keep OLMoE-1B-7B-0924-Instruct as the compatibility-research target: established CPU graph, explicit expert axis, modest conditional trunk. It is not established as a coding-quality upgrade.|
|Projection addressability|Proved for synthetic contiguous3D Q4_K stacks. OLMoE source shapes are compatible in principle; actual artifact naming/types/ranges remain unknown.|
|Original routing|Future exact evaluated IDs/order/gates must drive demand loads. The fixture supplies fixed IDs, not a real router. No stock HTTP/provider barrier was implemented.|
|CPU arithmetic|Existing native Q4_K indexed operations consumed gathered synthetic tensors correctly. Actual dimensions, full FFN arithmetic, CPU repacking and mixed types require further validation.|
|Temporary copies|Required now. Real selected expert copying could substantially duplicate cache payload and needs a global reservation plan. No zero-copy support is established.|
|Memory target|Conditional planning remains plausible, not verified. Whole-process unique physical residency and filesystem cache attribution remain unresolved.|
|Storage traffic|Existing V1.7 analytical zero-hit estimate is large; no new physical measurement or throughput prediction was made.|

The V1.7 estimates use OLMoE D2048/F1024,16 layers,64 experts/layer,8 selected/token and **uniform Q4_K as an assumption**. One expert's three projections require3538944 bytes (3.375MiB). That gives432MiB/token at zero hits,216MiB/token at hypothetical50% hits,43.2MiB/token at hypothetical90% hits. These are logical weight demands, not measured physical reads or token throughput. Router reuse, CPU arithmetic, batching, storage/cache overlap and Windows caching can change the result. High useful reuse is necessary for a practical SSD path; it has not been demonstrated.

Under the same conditional sizing, resident non-expert Q4_K matrices plus F32 routers/norms are about263MiB; F16 KV at2048 context about256MiB. The prior pre-cache application envelope including unmeasured allowances/reserve is about1879MiB. Neither is an actual minimum RAM measurement or a4GiB guarantee. Mixed quantization, padding/repacking, activations, worker/UI/shared pages and OS cache remain unknown. Existing64KiB/expert and8MiB/cache prototype limits cannot admit a3.375MiB whole expert. Those limits were not expanded. A future live-set plan must charge selected experts, pending loads and duplicate gathers together before any inference approval.

## What fails on an actual model today

The narrow parser intentionally rejects `olmoe`, real names, additional metadata/tokenizer arrays, different dimensions, mixed formats, shards and unsupported layouts. It currently authenticates a whole bounded buffer against the trusted fixture builder; metadata-only model inspection cannot authenticate unread weights or invent expert hashes. A model provider must bind a verified artifact/revision and separately establish trustworthy range digests. A filename or hash supplied by the same unknown payload is insufficient.

Actual llama.cpp loading still allocates/loads normal expert stacks. Horizon lacks a reviewed deferred-storage loader, a barrier after native routing and before expert computation, a checked slot-binding/provider interface covering all enabled CPU kernels, and an accounting/lifetime plan across graph reuse, cancellation and model epochs. Attention, KV, tokenization and output-quality parity remain untested. No production llama.cpp source or Qwen path was modified.

## Single recommended V1.8.3 experiment

**Inspect one explicitly authorized OLMoE GGUF artifact's metadata only.** Do not repeat more synthetic timing or implement a prefetch policy first.

Before execution, identify the exact artifact/revision/license and location, obtain fresh approval for a bounded read plan, and preserve the file unchanged. Prefer an already-present user-approved file. If none exists, propose a separately approved HTTP Range metadata-only acquisition: require byte-range responses, a strict cumulative response cap, no full-weight fallback/download, and stop if the server ignores Range. No such request or file inspection was performed now.

The future bounded inspector should parse header/KV/tensor directory into safe descriptors, verify file-size/shard consistency and identify gate/up/down types/shapes/expert-axis ranges using reviewed OLMoE naming. Large tokenizer metadata must be skipped or bounded safely rather than loaded unchecked. Compare those descriptors with primary architecture definitions and native metadata parsing where feasible. Produce a mixed-format resident-tensor inventory, per-expert logical range plan and revised memory/traffic gate. It should neither read tensor payloads nor start a runtime. If a header exceeds its approved cap, stop and report the remaining bytes needed, not expand permission automatically.

Acceptance: exact architecture and source provenance reported; all expert projection descriptors either validated or explicitly unsupported; no payload/model execution; exact read accounting within the newly approved scope; no changes to the source file/chats/Qwen; unsupported layouts fail closed. Metadata inspection alone cannot prove payload integrity, quantized numeric parity or performance. Its output should determine whether a later tiny, separately authorized expert-payload extraction test is justified. V1.8.3 has not begun.
