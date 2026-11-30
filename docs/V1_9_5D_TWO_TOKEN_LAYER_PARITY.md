# V1.9.5D — two-token complete-layer parity

9 November 2026, Asia/Calcutta. **READY FOR APPROVAL — synthetic complete-layer continuity passed; no real two-token execution or new network request.** Source pin `a34de8618b25dfc32ee43749db47d767a9f0a25d`, existing b12015 CPU-only DLLs and dependencies unchanged. Previous learned-weight approvals are exhausted. The original Qwen backend, chats, protected runtimes, 16-evaluation guard, optional workspace and reconstruction fallback are preserved.

## What executed

New `two_token.cpp` uses the preserved native OLMoE attention/KV helper implementation, native model lifetimes and unmodified KV class, plus the exact earlier routing-prefix extraction. The existing private provider seam still calls actual pinned `llm_graph_context::build_moe_ffn`; quantized gate/up Q4_K and down Q6_K, native fused SwiGLU, original softmax/top8 (no selected renormalization), ordered weighting/reduction and final residual are unchanged. No independently written attention/router/FFN kernel is substituted.

Authentic geometry: D2048, FFN1024,64experts/top8,16 Q/KV heads, head128, F16 KV256, original16-layer hparams with only layer0 KV allocated, RMS epsilon1e-5, NEOX RoPE128/base10000/scale1. Native `get_rows` decodes two deterministic synthetic Q4_K rows into embeddings. They are **synthetic replacements**, not learned embeddings or tokenizer evidence for IDs50279/50280. Quantization formulas are preserved from A/C; the synthetic router's fixed F32 matrix formula is `(((i*11+expert*17+3)%89)-44)/8192`. No scores are forced to reproduce old C IDs.

Native reference and staged candidate each retain their own KV owner across positions0→1. After token0 prefix/routing is emitted, the prefix child blocks for `DONE 0`. The parent executes and validates token0's full resident/provider FFNs, reduction, native final residual and completion fence **before** sending that acknowledgement. Token1 attention then reads retained token0 KV. No historical hidden state is substituted. Separate prefix/provider processes pass owned checked F32 data and original IDs; private C++ layouts never cross the ABI boundary.

Two-token causal attention prefill is also evaluated with the same embeddings/weights/positions. Its per-token states then feed the same native single-token FFN/reduction path. This proves batched-attention prefill plus per-token native FFN equivalence, **not** an unmodified monolithic stock llama_context two-token graph or a separately tested batched MoE kernel. Full-model/scheduler integration remains future work.

## Numerical results

| Comparison | Actual result |
|---|---|
|Sequential resident/provider complete layers, two tokens|**52 stage comparisons /192,787 finite F32 values**, bit-exact.|
|Native prefix internal checks, including additional fresh recovery|54 comparisons /104,724 finite values; overlaps the above.|
|Four suffix paths: sequential0/1 and prefill0/1|28 comparisons /245,760 values bit-exact, including final residual.|
|Attention prefill versus sequential observable values|61,491 bit-exact; masked future/padding raw QK is excluded as in A.|
|Full FFN intermediate/final arrays, prefill versus sequential|122,880 values bit-exact; final layer outputs4,096 values included.|
|Maximum absolute /relative error /RMSE|**0 /0 /0** for the reported same-order comparisons; no tolerance relaxed.|
|Final layer shapes|F32 `[2048,1]` for each token.|

The attention cross-scheduling diagnostic retains A's predeclared `2e-5+1e-5*abs(reference)` bound; observed results are bit-exact, so this bound was unused. Native IDs and gate bits require exact equality regardless of that diagnostic tolerance. Mask infinities are separate from finite counts. Raw standalone WO and unscaled RMS temporaries are not independently captured; their native consumers and residuals are compared. No independent checkpoint-correctness proof is claimed from shared-source/kernel parity.

Actual original routes:

- Token0: `[57, 31, 5, 10, 41, 11, 15, 29]`.
- Token1: `[59, 1, 13, 29, 55, 44, 12, 28]`.
- Different selections,15-expert synthetic union; real selections remain **unknown**.
- Gate bits token0: `[1015127205, 1015119948, 1015115530, 1015111153, 1015097587, 1015092765, 1015091535, 1015088098]`.
- Gate bits token1: `[1015135166, 1015128196, 1015128013, 1015127966, 1015117978, 1015116321, 1015115227, 1015112194]`.

All logits/probabilities/ordering/weights are cross-checked again inside the native FFN seam. Shared original expert29 has identical projection hashes across tokens. Each provider has1,024 cold fragment misses then1,024 hits on a checked warm replay, with32,636,928-byte peak, max2outstanding and1,024 leases through final CPU completion. Per-token providers reconstruct; **no cross-token expert-cache residency or reuse improvement is claimed**. KV continuity is separate and genuinely retained.

## Build, failures and evidence

Native compile command: `scripts/build-v1_9_5d.cmd`, existing MSVC x64, exact prior flags, copied pinned methods, existing import libraries and Windows psapi/bcrypt. Generated closure is verified before and after compile. Final prefix SHA256 `466b86ce418c65f09409ae719e3e197422fce298a16daac9016b83b97b5c5bca`; provider DLL `d4c286190717821e1be9749d92b9c9ee3f7739a233cf9d3872cb5e61b336896f`; Rust release worker `12f26960092c58e9341c9497f633a7651d1d8fb8c98fc4710ccb07b96062189f`. Rust uses existing exact locked packages offline, opt-level2 with debug assertions/overflow checks and unwind retained. No dependency install or source retrieval.

One initial regression launcher used forward slashes in a cmd path and never started its suite; corrected invocation passed. Wire-extension linking initially omitted existing bcrypt.lib, producing LNK2019; adding the existing OS library resolved it. No numerical mismatch or native crash occurred. Initial and pre-wire successful synthetic outputs are preserved under `initial-run` and `pre-wire-run`; final evidence is the root D result/files. Native source remained unchanged during each successful execution.

Commands and full counts are in TEST_RESULTS and the timing report. New14 acceptance tests and eight Rust worker tests in each profile pass. Synthetic native abort/fence/recovery and seven provider failure injections run in each suffix; invalid route/projection/capacity, queued cancellation, stale generations, corruption, shutdown and active leases remain tested. Prior A native capacity/position/view/replay checks also pass.

Primary files: `artifacts/v1_9_5d/synthetic-result.json`, `prefix-token0/1.json`, `sequential-token0/1.json`, `prefill-token0/1.json`, build/adaptation receipts, bounded stderr and timings. These contain synthetic outputs/digests, not learned weights. No real weights from C remain available; raw-memory owners exited and only receipt/output files were retained.

Rollback: stop invoking D scripts/targets and use preserved C/Qwen binaries. No production configuration restoration is required. No real experiment or next milestone starts automatically.
