# V1.9.5A — native Gate A preflight decision

8 November 2026. **READY FOR A SEPARATELY APPROVED GATE A EXPERIMENT**, limited to this native CPU prefix and the existing metadata plan. This is not authorization to retrieve bytes. **Do not request or execute Gate A/B automatically.** Native synthetic preflight passed; learned prefix execution and its eventual transport/quarantine adapter still require the separate gated experiment and software checks before any read.

## Explicit answers

1. **Matching models.h recovered? Yes.** One newly approved official pinned GET:126257bytes, exact Git blob/length, SHA2567d28f36ce485af64557f45e28871e6cfdfdc795362ce5188b63226639ae9b337. Receipt complete, no retries/redirects/additional network.50upstream files verified/staged; exact empty-vocabulary lifetime extraction avoids an unneeded Unicode/tokenizer dependency.
2. **Genuine native attention compiled? Yes.** Original OLMoE attention-prefix statements, native llm_graph_context normalization/QKV/attention helpers and unmodified native KV implementation compile/link against the existing pinned CPU/base libraries. Explicit scope: a test wrapper, not the full stock model constructor/production llama_context or an independently written attention engine.
3. **One-token pass? Yes.** Native continuous reference versus synchronized/staged residual/postnorm candidate is bit-exact at pos0.
4. **Two-token KV and nonzero positions? Yes.** Sequential pos0→1, F16stores/readback, causal mask/cell identity, position1NEOX rotation, prior-token contribution and two-token prefill comparison passed. No long-context guarantee.
5. **Router-ready state? Yes.** F32 `[2048,1]` post-attention normalized state matches the reference exactly, including reconstruction and recovery. No learned router was executed now and **no new real selected expert IDs exist**.
6. **Cancellation safe? Tested prefix paths pass.** Pre-entry cancellation, native abort, completion fence, stale-view/premature-release guards, discarded cancelled KV and fresh recovery passed. No full production scheduler crash/replay or desktop Stop test is implied.
7. **Actual memory?** Native weight backing10551296bytes, KV2097152, backend intermediate peak280640, used graph context peak20032.80MiBnamed plan under96MiB; process peak commit counter20201472/peak WS21594112bytes. Workspace isolated size unavailable; planned allowance and physical-accounting gaps remain explicit.
8. **Ranges/budget correct? Yes, metadata-only revalidation.** The nine tensors plus one1152-byte embedding row total **11,076,736bytes/10ranges**, below. No payload integrity for unread tensors is invented.
9. **Can Gate A be separately approved? Yes, the native preflight blocker is cleared for the stated prefix.** Future approval must explicitly cover the exact transfer/memory plan and contingent software/quarantine checks. It must not be inferred from the source-only approval or earlier closed weight reads.
10. **Before real complete-layer execution?** Separately approve/run the non-expert prefix, discover its actual new top8route, derive/approve their exact projection ranges with a recalculated memory/transfer plan, then compare learned FFNs+final residual. Full16layers/tokenizer/head/sampling and full-model RAM remain later work.

## Exact proposed Gate A read set — still unauthorized

Checkpoint tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF, revision **e26cdcd7368f20a8d5eb5926e07242ac69844819**, file OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf,4213512736bytes. One fixed URL for every Range GET:

`https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`

| Tensor /selection | Type /dimensions | Inclusive range | Bytes |
|---|---|---|---:|
|blk.0.attn_norm.weight|F32 [2048]|146618912–146627103|8192|
|blk.0.attn_q.weight|Q4_K [2048,2048]|148986400–151345695|2359296|
|blk.0.attn_k.weight|Q4_K [2048,2048]|144251424–146610719|2359296|
|blk.0.attn_v.weight|Q6_K [2048,2048]|151353888–154794527|3440640|
|blk.0.attn_q_norm.weight|F32 [2048]|151345696–151353887|8192|
|blk.0.attn_k_norm.weight|F32 [2048]|146610720–146618911|8192|
|blk.0.attn_output.weight|Q4_K [2048,2048]|146627104–148986399|2359296|
|blk.0.ffn_norm.weight|F32 [2048]|340916768–340924959|8192|
|blk.0.ffn_gate_inp.weight|F32 [2048,64]|340392480–340916767|524288|
|token_embd.weight, original token50279|Q4_K source [2048,50304], selected [2048,1]|144222624–144223775|1152|
|**Total**|||**11076736**|

Existing approved metadata snapshot SHA256e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8 is rechecked. Token50279is within50304vocabulary; source row stride1152 and original-to-local row0mapping are explicit. It is an explicitly selected recorded BOS/EOS-ID row, not automatic BOS insertion or a claim about a redacted token string. Source starts32-byte aligned; Q4_K256/144 and Q6_K256/210block layout/row geometry preserved. Native destination buffers must remain CPU-owned; arbitrary source Vec pointers are not bound into graphs.

A future source adapter must verify all shapes/strides/ranges/counts and finite F32/scales before native use, enforce the96MiBcomponent plan including transport copies, then run fresh software/memory checks **before network**. Current synthetic target accepts no weights or model paths, so it cannot accidentally start that real experiment. The real adapter is future Gate A work, not claimed implemented here.

Transfer conditions remain: hard cumulative11076736body bytes;10logicalGETs/max40HTTPrequests including3explicitly approved HF/CDN redirects each; no retries/HEAD/API/other ranges/full-file fallback. Strict206/exact Content-Range/length/file total/encoding before body reads, durable reservations and incomplete-full-charge policy.120-second transfer/10-second sockets proposed. The six-host redirect whitelist, bounded quarantine/report limits and full96MiBmemory plan remain in V1_9_5_LAYER_MEMORY_AND_TRANSFER_PLAN. Future approval must include those conditions; none is exercised now.

The historical local router SHA256b7607b07b18122a7badf26a4f49cee24cf6df282dba95b5a2c3bfeef83c87cac can check cross-run consistency of that exact slice. Other proposed payload hashes are unknown until retrieval. Pinned HTTPS/local SHA preservation **does not independently authenticate whole-checkpoint weights**. Do not replace missing assurance with ETag/Content-Range claims.

Gate A should stop after actual attention/norm/router, record all64scores and new8IDs/weight bits, then release raw data/worker before user review. No expert request. Gate B requires fresh exact IDs and24gate/up/downregions plus any approved prefix re-read. **43,713,664bytes is still only the old preliminary estimate**, not a current allowance or final range plan; recalculate it from actual routing/provenance/ownership requirements. Never reuse V1.9.4's expert list. No FFN/final residual/token proceeds automatically.

## Preservation and next step

Final regression evidence is in TEST_RESULTS:159combined research,142graph-feature configuration,84core/7ignored,86reliability/8ignored,6frontend,6evaluator; source/journal/metadata/transport checks, formatting and native/frontend builds pass. These overlapping configurations are not summed as unique tests.103protected hashes unchanged. No Qwen/state/runtime modification or new model read. Native failures were isolated and retained, not hidden as passes.

**Single next experiment:** a separately reviewed/approved Gate A learned non-expert prefix using the exact10ranges and native path above, with a fixed bounded adapter/preflight before retrieval. This report does not ask for that approval or begin it. Preserve all prior binaries, failed/successful native evidence and source receipts. Stop after V1.9.5A.
