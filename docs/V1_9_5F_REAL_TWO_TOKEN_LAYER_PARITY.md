# V1.9.5F — Real two-token complete layer-0 parity

**Verdict: PASS — one complete real learned-weight layer-0 execution for two tokens.** This is not full OLMoE inference, token generation, or an independent checkpoint-correctness proof.

## Run identity and result

- Checkpoint: `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`, file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`.
- Native llama.cpp source: `a34de8618b25dfc32ee43749db47d767a9f0a25d`; pinned CPU-only Windows build, one CPU worker thread.
- Inputs: token IDs 50279 and 50280 at positions 0 and 1. Token 1 was run after token 0’s complete FFN and residual finished; the native prefix process retained the F16 KV state across that barrier.
- Gate B approval: user explicitly approved the exact scope digest `b9a2fabd2ce0f5f08c1e47f91adf0792eb1690e11c55cbb27ae5e4da110ae769`. The previous Gate A approval was not reused.
- Transfer: `51,874,048` response-body bytes, 41 ranges, 82 HTTP messages. See the full request table and receipts in [Gate B transfer evidence](V1_9_5F_GATE_B_TRANSFER_EVIDENCE.md).
- Both token outputs were compared resident-reference versus provider-backed, stage by stage. **52 primary stage comparisons / 192,787 finite values; bit exact, maximum absolute error 0, maximum relative error 0, RMSE 0.** Each token’s seven suffix captures compare 61,440 values. The prefix captures, route checks, and suffix comparisons are included in the primary count; prefill checks overlap and are reported separately.
- Two-token prefill versus sequential complete FFN outputs: **122,880 values exact** (reference output for each position compared with the matching sequential execution). Native prefix prefill/sequential observable checks also passed. This establishes the tested two-token case only.

## Exact native routing

Token 0 selected original expert IDs `[41, 13, 6, 53, 31, 18, 39, 47]` in native order. Its gate-weight F32 bit patterns were `[1032469606, 1032251096, 1028753174, 1027427132, 1025627387, 1025145901, 1023460949, 1022140218]`.

Token 1 independently selected `[13, 18, 41, 53, 32, 63, 6, 31]`. Its gate-weight bits were `[1031290081, 1030125182, 1028594620, 1026751481, 1024628193, 1024329062, 1023818982, 1023697801]`.

The fresh prefix run was checked against V1.9.5E before the first expert range was requested. Both route orders, gate bits, native stage snapshots and KV/source hashes matched. The final computation then recomputed the prefix from the newly retrieved bytes. Routing weights were not forced, reordered or renormalized.

Each token executed all eight of its selected experts. Thirty distinct projection ranges covered the ten-expert union; six shared experts’ source ranges were fetched once, while their per-token computations were kept separate. The route lists above are a check of native output, never a cache substitute.

## Computation and lifetime

The pinned CPU implementation performed attention/KV, post-attention normalization, routing, Q4_K gate/up, native SwiGLU, Q6_K down, ordered gate-weight reduction and final residual. The candidate gathered selected weights through the Horizon provider. The resident reference and candidate use the same native implementation and learned bytes; agreement verifies the cache/provider path preserves those computations, not independent model correctness.

The two token routes and two corresponding prefill executions each reported 1,024 fragment leases held through native completion, zero live native objects and zero outstanding loads after teardown. Per evaluation: 32,636,928-byte cache peak, 1,024 misses, 0 warm hits, at most two outstanding loads, 73,728-byte pending peak. No cross-token expert-cache reuse is claimed. Output and slot-generation checks passed; no stale or substituted expert was observed.

## Timings and interpretation

- Approved retrieval plus the fresh-prefix guard: 100.396 s inclusive. This is network-plus-validation elapsed time, not a storage-throughput result.
- Complete approved runner: 105.213 s wall time.
- Token 0 native resident/candidate FFN compute: 16.964/16.899 ms; provider binding: 94.398 ms inclusive.
- Token 1 native resident/candidate FFN compute: 17.658/16.804 ms; provider binding: 98.460 ms inclusive.
- Token 0 and token 1 staged suffix workers: 0.497/0.440 s elapsed, including worker setup, validation, comparisons and report capture. These wall times overlap broader pipeline phases and are not additive. No token-per-second claim is made.

## Limits

No attention or expert weights beyond layer 0 were loaded. No token was sampled/generated. No complete transformer layer 1–15, final norm, output head, full-model execution or 4 GiB physical-memory compliance was tested. The transfer and local hashes demonstrate bounded pinned-URL consistency; independent cryptographic authentication of the original checkpoint weights remains unproven.
