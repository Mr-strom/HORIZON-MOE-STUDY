# V1.8.5 — future real FFN approval proposal, NOT authorized

5 November2026. Synthetic mixed-quantization FFN passed. **No real-weight requests or real full-FFN test are approved or performed in V1.8.5.** This proposal is the stopping point, not permission or an implemented downloader. The V1.8.4 gate bytes existed only in memory and are unavailable.

## Fixed identity and three proposed ranges

Repository `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`, file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`, published size4213512736. Use no branch/main fallback. The existing V1.8.3 metadata JSON/hash/native comparison remains the source of range geometry; no new metadata/header read is needed.

Exact proposed source for each request:

`https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`

All selections are layer0/expert3:

| Role /source tensor | Type | GGUF stack dimensions /strides | Inclusive absolute range | Length |
|---|---|---|---|---:|
|gate /blk.0.ffn_gate_exps.weight|Q4_K12|[2048,1024,64] /[144,1152,1179648,75497472]|268433952–269613599|1179648|
|up /blk.0.ffn_up_exps.weight|Q4_K12|same|344463904–345643551|1179648|
|down /blk.0.ffn_down_exps.weight|Q6_K14|[1024,2048,64] /[210,840,1720320,110100480]|159955488–161675807|1720320|
|**New transfer total**||||**4079616**|

Tensor-relative offsets are263112704/339142656/153012224 respectively; data base1782304. Expert-relative displacement3538944 for gate/up,5160960 for down. Each selected region has8192 complete256-value blocks and a32-byte-aligned start. Native single-expert shapes/strides change only the expert-axis extent, as verified by synthetic execution. Per-range GPU/other backend support is neither required nor approved; CPU Q4_K/Q6_K matmul at these dimensions passed with synthetic data.

## Proposed request limits

Request approval for exactly three logical HTTPS Range GETs, gate then up then down, **4079616 cumulative new body bytes**, including failed/partial transfers. Zero HEAD, metadata, verification rereads or automatic retries. Abort the whole run on any error; no automatic resume. At most3 redirects per range on the existing exact HF/CDN allowlist; no redirect bodies, credentials/cookies or unsafe hosts. Require206, exact inclusive Content-Range/full file length, Content-Length and identity encoding before body consumption. Reject200/full-file responses. Stream≤64KiB chunks, explicit deadlines and byte ledger; no persistent raw model cache. No partial expert reaches compute.

Approval must explicitly cover retrieving the gate **again**. The old approval is exhausted and cannot be reused. Gate's expected local hash from V1.8.4 is `de99b47618679ec59d53812d85609d7b84fcfe4ccb583c85b5493f3f87c754a8`; compare a future re-read against it and stop on disagreement. This is historical consistency, not independent canonical authenticity. Up/down trusted range digests remain unavailable.

Published full-file SHA `52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002` remains unverified. HTTPS, pinned revision, range headers and self-computed hashes do not substitute for independently authenticated weight bytes. A future run requires either suitable trusted range evidence or explicit approval for a **quarantined transport-provenance/local-integrity** study. Do not relabel quarantine bytes as authenticated model imports or bypass existing source checks.

## Proposed memory and execution limits

Request a fresh **48MiB named-buffer allowance** for a future two-process retrieval/parity runner, distinct from this milestone's32MiB synthetic plan. Conservative components: Python quarantine4079616; Rust immutable backing4079616; cache4079616; one sequential8MiB arena; up to8MiB bounded stdin/ownership transients;4MiB reports/captures/metadata;8MiB reserve;≤128KiB staging/input buffers. Total is below48MiB; allocator/code/native thread stacks and whole-process physical residency remain unproven. Cache payload budget stays4079616 with128 fragments/two pending loads; pending reservations are included, not added again. Native gathered weights occupy the arena, not an extra projection buffer.

Only after separately approved retrieval, validate all three identities/types/lengths/finite scales/local digests, acquire the complete lease bundle and compare one resident versus cached **unweighted** expert FFN with fixed synthetic activations at actual dimensions, one CPU thread initially. Use native fused SwiGLU, Q4_K/Q6_K indexed projections, existing error criteria and graph completion fences. No tokenizer/router/attention/KV/generation/model loading. No Qwen or saved-data changes. Keep only bounded outputs/receipts/hash evidence; release quarantines, leases, worker threads and native contexts at exit. An owned child timeout must kill/reap only that fixture; no claim of interrupting a kernel or OS read instantly.

Before presenting the actual execution request, implement/review a new fixed three-range runner and synthetic failure tests for its shared ledger, missing projection, cancellation, child cleanup and no retry behavior. The old single-range V1.8.4 script must not be repurposed by merely invoking it three times. **This runner has not been implemented and no approval question authorizing weights was sent.** No next phase begins automatically.

## Shortest route beyond this proposal

After a separately authorized real full-expert parity result, audit the **already present b12015** cache-slot/evaluation hooks for CPU support, allocation/lifetime and deferred loading. Then propose a routing-observation-only parity experiment preserving exact IDs/order/final weights. Do not build a new router/provider or start full-model inference merely because a synthetic FFN matched.
