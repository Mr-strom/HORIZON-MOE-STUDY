# V1.8.6 — existing expert-slot mechanism audit

5 November2026, Asia/Calcutta. **Source/design audit only: no stock MoE cache instantiated, GPU backend enabled, llama.cpp modified or model loaded.** No source checkout ships in runtimes; prior downloaded graph source and separately approved release/current source text were examined. Existing CPU kernel behavior is independently supported by executed Horizon parity tests, not by RFC benchmark claims.

## Provenance and version boundaries

User approved seven source/discussion/API GETs, shared2MiB cap, no retries/redirects. Actual797379 consumed body bytes. Receipts and hashes in artifacts/v1_8_6-slot-sources. Git tag API resolves b12015 to **a34de8618b25dfc32ee43749db47d767a9f0a25d**, matching the installed ggml commit prefix/version0.28.0 and existing exact DLL hashes. This ties release-source review to the binary family, not proof that every internal C++ class is enabled/exported in the CPU build.

Observed upstream master API SHA **5a081c0a70dbc48930949f072707553c43180cf2**. The two fetched master cache files were byte-identical to the b12015 pair. They were fetched through rolling master URLs before the API lookup, so this is an observed comparison, not an atomic snapshot or full-tree comparison. No upgrade was performed.

Primary evidence: [pinned header](https://github.com/ggml-org/llama.cpp/blob/b12015/src/llama-moe-cache.h), [pinned implementation](https://github.com/ggml-org/llama.cpp/blob/b12015/src/llama-moe-cache.cpp), [pinned graph](https://github.com/ggml-org/llama.cpp/blob/b12015/src/llama-graph.cpp), [discussion28248](https://github.com/ggml-org/llama.cpp/discussions/28248).

## Concrete findings

| Mechanism | Source evidence /availability | CPU-only Horizon conclusion |
|---|---|---|
|Indexed expert execution|ggml_mul_mat_id already used by Horizon F32/Q4_K/Q6_K native fixtures|Reusable existing CPU arithmetic; no new kernel required for the tested gathered tensors|
|llama_moe_cache slot pools|Constructor enumerates GPU/IGPU device types and throws when none exists|**Cannot enable unchanged in CPU-only Windows**; merely removing the check is not a safe integration|
|Expert-ID→slot mapping|Per-layer host I32 maps; grouped tensor banks; graph retrieves slot values for original evaluated IDs|Useful design seam; keep original IDs alongside temporary slots|
|Replacement policy|Two-segment LRU; selected request IDs protected during fills; misses sorted/coalesced|Prior art, not a new Horizon algorithm; not the same as C++-independent Horizon lease ownership|
|Selective copies|copy() fills device banks from `w->data + expert*nb[2]`; copy_experts() reuses cached contiguous experts for larger batches|Host-to-device caching, not bounded CPU SSD reads or a model-file provider|
|Graph seam|build_moe_cache_slots creates GET_ROWS slot lookup; scheduler/backend assignment forces a copy callback boundary|The existing seam is valuable; CPU-only scheduling may not generate that device copy/split and needs an explicit tested barrier|
|Tensor binding|build_lora_mm_id uses ordinary weights/original IDs without slots, cache banks/slots when enabled|Can guide an isolated provider adapter while preserving original IDs for other graph operations|
|Residency/load policy|Only existing host-weight buffers are admitted; no file offset/hash/read scheduler in this cache|Does not establish deferred loading, bounded physical residency or SSD expert streaming|
|Accounting|Backend buffer breakdown includes device banks/host maps, including a CUDA safety tail slot|Not Horizon's global memory ledger; do not copy GPU budget rules into CPU working-memory claims|

The graph hook `ffn_moe_slots` depends on backend GET_ROWS support and a scheduler copy callback. Source comments describe uploads and synchronization before changing the map again. Stock pool groups layers by compatible tensor layout; mixed projection types must still have corresponding banks. Source has a CUDA overread-tail allowance and device-memory budgeting. None is a tested CPU source-storage contract.

Original IDs must not be globally overwritten with slot IDs. The reviewed graph uses original IDs for expert-specific scale selection and LoRA paths even when the main matmul consumes slots. Biases, routing weights and graph-specific branches likewise retain original semantics. Our one-expert test has no adapters/routing and cannot validate those paths.

## Discussion28248 and prior art

The discussion is an RFC describing a companion expert-pool branch, accelerator slot remapping and a scheduler barrier. Its author reports CUDA/Metal tests and performance, including a stale-table bug and an invalid server-verification round. Those are author evidence, not reproduced Horizon results. “CPU offload” there describes host weights feeding accelerator computation, not CPU-only SSD inference. The text explicitly does not supply an SSD tier. The reviewed source uses a C++ cache API rather than the RFC's described pool-registration API; no claim that the RFC was merged unchanged is justified. PR/branch ancestry beyond these files was not verified.

Reusable prior art includes ID remapping, persistent slot banks, selected-set protection, coalesced copies and map-update barriers. No novelty is claimed. Avoid accepting quality-equivalent perplexity or token divergence as a substitute for Horizon's identical-byte/numerical parity gate. The stale-table example makes publication order and graph/view boundaries mandatory test cases.

## Recommendation

**Extend at the existing graph/slot-binding seam using an isolated CPU provider adapter; do not enable the stock GPU-only cache or write a separate inference engine.** Retain native routing, attention/KV, sampler and CPU kernels. First audit/test a CPU-visible evaluation barrier and slot map on synthetic native routes. Only then consider deferred model loading and source-provider ownership. No kernel change is needed for today's gathered tensors; support for borrowed/scattered/repacked storage remains unverified. This milestone does not implement that integration.
