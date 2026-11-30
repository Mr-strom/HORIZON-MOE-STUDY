# V1.8.5 — native single-expert mixed FFN parity

5 November2026, Asia/Calcutta. **Completed synthetic CPU parity at both tiny and actual OLMoE matrix dimensions:24 cases,48 native graphs,120 bit-exact stage comparisons; maximum absolute/relative error and RMSE0.** No real-weight request, model inference, GPU, SSD experiment or Qwen modification occurred. The former gate bytes are unavailable; only V1.8.4 reports remain.

## Verified mathematics and source review

The user separately approved four b12015 source-text GETs,1MiB shared cap, no redirects/retries. Actual transfer307846bytes; exact URLs, headers, hashes and counts in `artifacts/v1_8_5-source-review/receipts.json`. Read [OLMoE implementation](https://github.com/ggml-org/llama.cpp/blob/b12015/src/models/olmoe.cpp), [graph builder](https://github.com/ggml-org/llama.cpp/blob/b12015/src/llama-graph.cpp), [quantization declarations](https://github.com/ggml-org/llama.cpp/blob/b12015/ggml/src/ggml-quants.h), [block layouts](https://github.com/ggml-org/llama.cpp/blob/b12015/ggml/src/ggml-common.h). Text was retained for evidence, not compiled/vendored into the runtime. Installed DLL hashes/version0.28.0/a34de8618 remain authoritative for actual ABI checks; tag source alone is not binary equivalence proof.

The model declares gate/up `[D,F,E]`, down `[F,D,E]`. The separate-projection graph constructs up and gate, then uses **`ggml_swiglu_split(gate,up)`**, followed by indexed down projection. It does not require replacing this with a convenience activation. Implementation was corrected before any new FFN execution to use that native fused operator. A separate native SiLU node is captured **only as a diagnostic**; it is not substituted into the fused product or used as proof that fused/unfused arithmetic is bit-identical. No clamp is introduced by this fixture. Model-specific optional scaling/clamping paths are not exercised.

This is `down(SiLU(gate(x))*up(x))` on a supplied post-normalization input. It excludes attention, FFN normalization, router, residual, tokenizer and sampler. Source OLMoE uses softmax/top-k, passes `norm_w=false`, optionally scales configured weights, applies weights after the down operation (weight-before-FFN is the Llama4 branch), and sums selected slots in native order. None of those routing/reduction operations is replaced by this **unweighted single-expert** test.

## Fixtures and actual native operations

| Profile | D /F | Gate/up | Down | Packed backing |
|---|---|---|---|---:|
|Tiny|512 /256|Q4_K/type12|Q6_K/type14|254976bytes|
|Actual dimensions|2048 /1024|Q4_K/type12|Q6_K/type14|4079616bytes|

Both use original layer0/expert3 and explicit temporary slot0. These are synthetic native-quantized weights, not OLMoE checkpoint contents. For role r, output row j, input column i, values are `(((51+31*r+13*j+7*i+19*floor(i/256)) mod101)-50)/128 + (i mod8)/1024`. Native reference quantizers process one row at a time; no full F32 matrix is retained. Gate/up and down have distinct role descriptors/hashes.

Three inputs: signed pattern `((5*i+3) mod31-15)/128`, alternating `.0625/-.125`, and zero; index spans each token's input. Test1/2 token positions and1/4 CPU threads:12 cases/profile. Resident reference has all three single-expert projections. Candidate acquires all fragment leases and copies directly into matching native weight tensors. Both graphs use native indexed matmul, fused SwiGLU and F32 intermediate tensors; internal quantized-dot activation conversion remains native Q8_K. No handwritten matrix kernel, alternative quantizer or F32 weight substitute.

Captured stages: gate, up, separate diagnostic SiLU, fused product, down. Gate/up/SiLU/product output shapes `[F,1,T,1]`; final `[D,1,T,1]`. These shapes/types are checked before native execution. Native tensor bytes equal their source before and after graph completion. Errors use existing1e-6+1e-5*abs(reference), relative denominator floor1e-12, and **bit-exact equality gates this fixture**. No tolerance was changed.

## Results and evidence

All120 comparisons bit-exact; error maxima/RMSE0. Raw final report `artifacts/v1_8_5-ffn-final.json`,246878bytes, empty stderr, SHA-256 `92226a0d23271bb17a8f993b54e13b386063ba8f69f1876cf8d6f1f710d973a6`. It includes per-stage errors/digests for every case, layouts/copies/arena observations and full reference outputs for the first signed case/profile. Other candidate/reference raw outputs are transient, not falsely claimed retained; matching stage digests and numeric comparisons are retained. Preliminary `v1_8_5-ffn.json` is preserved, not overwritten. No model quality or inference throughput result.

Native Q6_K quantization, one-row dequantization diagnostic and Q6_K down matmul actually ran. Installed properties:256 values/block,210bytes/block, final half scale at offset208; CPU dot function available with activation type15/Q8_K,nrows1. Quantization loss versus original F32 weights is not this parity criterion and was not benchmarked.

Eight new tests cover complete native parity; invalid/missing/swapped projections, wrong IDs/types/shapes/hash/block layout/budget; lease hits/epoch separation/cache teardown; cancellation before graph evaluation; verified stale completion and reload; leased eviction protection; wrong fragment role/corrupt lease/source ownership cleanup; and controlled active/queued cancellation with retained reservations. The gated-source test uses one worker to make queuing deterministic; normal fixture has two. Malformed descriptors never reach native tensor construction. Already-running kernels are not interrupted; this fixture checks cancellation before/after and suppresses cancelled results. No physical read cancellation is claimed.

Final combined124 tests passed, zero failed/ignored. Core84 passed/7 ignored, reliability86 passed/8 ignored, frontend6 and evaluator6 passed; formatting and builds passed. Detailed exact commands, initial syntax error and limitations are in TEST_RESULTS. [Memory accounting](V1_8_5_MIXED_QUANTIZATION_AND_MEMORY.md) and [future approval plan](V1_8_5_REAL_WEIGHT_APPROVAL_PLAN.md) are separate.

## Engineering decision

The existing bounded cache remains sufficient for this one expert when a typed wrapper fragments all three projections; production limits are unchanged. All32 tiny/128 actual fragment leases survive through final native completion and context destruction. Both numerical paths matched; whole-model routing and model quality remain untested.

Source review also found **existing b12015 MoE cache-slot hooks** (`build_moe_cache_slots`, `ffn_moe_topk`, `ffn_moe_weights`, `ffn_moe_slots`, slot-aware `build_lora_mm_id`). Earlier reports implying every hook must be invented were incomplete. The reviewed code describes scheduler splits and callback uploads; CPU support, provider ownership, deferred loading, abort behavior and budget compatibility were not established. The shortest routing path is to audit those existing hooks and observe exact native IDs/final gate weights before designing another provider API. Do not infer that Horizon can already attach safely.

Rollback: preserve newer work; restore matching prototype Cargo.toml/lib.rs/FFI declarations from `artifacts/v1_8_5-before/source.zip` to remove the optional feature. New unreferenced fixture files can remain. Eight prior binaries are preserved in before/bin; restore only intentionally with Horizon closed. Do not restore chats/models/runtime or delete evidence. No automatic rollback or next phase.
