# V1.9.5B — prefix adapter and approval boundary

8 November 2026. **PASS — GATE A ONLY.** After synthetic preflight, the user separately approved question `call_4224e42eb74a4269b2960e7c7053eb5f`, answer **“Approve Gate A only”**. Exactly11076736application response-body bytes were retrieved; genuine learned embedding/attention/postnorm/router executed. **19stages/34953finite values bit-exact**, max absolute/relative/RMSE0;255mask infinities compared separately. No expert FFN, complete transformer layer or full model ran. Gate B remains unapproved. Original preapproval reports retained in artifacts/v1_9_5b/preapproval-docs.

## Approved real execution

Exact checkpoint/revision/ranges and per-region integrity in [transfer/memory](V1_9_5B_GATE_A_TRANSFER_AND_MEMORY.md). `python -B scripts/run_approved_v1_9_5b_gate_a.py` ran **once**, after fsynced exact-scope approval and software/native/metadata hash checks.10logical ranges,20HTTPrequests (10redirects+10valid206), no retries/extra range,19.5914836seconds from first durable reservation to last completed transfer. Redirect bodies were not consumed; network/TLS overhead is not counted as application payload.

Native original token50279row→get-rows→2048F32input, position0/seq0/fresh KV. Real input norm, Q/K/V, flattened Q/K norms, NEOXRoPE, F16KV, causal attention, output projection, first residual, postnorm and native router passed the same stage comparisons as preflight. Both paths use identical learned bytes; original weights and native metadata remain unchanged. F16KVstore/readback/cell identity and resident/staged KV equality passed. CPU1, no GPU backend. No selected expert execution.

Original top8IDs/order **[41,13,6,53,31,18,39,47]**. Gate bits **[1032469606,1032251096,1028753174,1027427132,1025627387,1025145901,1023460949,1022140218]**. Sum of selected probabilities0.36828604340553284; no top8renormalization. All64logits/probabilities and full reference attention/router input arrays persist in `gate-a-live/native.stdout.json`. These are model-derived activations from one explicit embedding row, not a tokenized prompt or preceding transformer layer.

Real report409293bytes, SHA256 **315a9308fb6e6a8a2174d1acd2143107b4ffa762a18ee42eda2cc0d2b4d2c1d7**.5real check groups passed: resident/staged parity, original ordered route/weights, native embedding/F16KV, all packed bytes preserved, native teardown. Cancellation/corruption tests used synthetic bytes, not extra learned transfers. Live native engines/sessions end0; child exit0/reaped, no raw weight cache. Stored reports479257bytes, below8MiB.

Real native weight backing11076736, metadata used3680, KV2097152, scheduler buffer peak141120, graph used22240/max41nodes. Reference/candidate inclusive times7126100/6830800ns. Child private sample26279936, lifetime peak commitment counter31035392, WSsample30248960/peak32673792bytes. Opaque workspace remains an8MiBallowance;94,638,592component plan stayed under96MiB. Parent/shared/OSphysical attribution remains unproven. These timings are not tokens/sec or a speedup benchmark.

## Native implementation and source

Pinned native source: `ggml-org/llama.cpp` **a34de8618b25dfc32ee43749db47d767a9f0a25d**. Installed CPU/base DLLs remain the verified b12015/ggml0.28.0 artifacts. No upgrade, source retrieval or runtime replacement. The prior A executable remains SHA256 `816fa9e3cfbf35a33058ac8fe176b42d25febe649fb204935b65322277eb9762`.

New `crates/horizon-cache-prototype/native-attention/prefix_adapter.cpp` includes the preserved A harness in its translation unit, renaming its unused main; it reuses its corrected ownership/scheduler helpers. New executable and objects are separate. The exact original native `build_moe_ffn` routing-prefix statements are extracted from the locally verified pinned graph source; source-span receipt: `artifacts/v1_9_5b/router-source-receipt.json`. Fixed arguments select OLMoE, softmax,64experts/top8, no bias/group selection, no selected-weight normalization or additional scaling. Execution stops before expert cache/FFN construction.

This uses native normalization/QKV/attention/KV/model lifetimes plus native routing-prefix statements and CPU kernels. It is not a reimplementation of attention/softmax/top-k. It is also not the complete unmodified16-layer constructor, tokenizer, production llama_context or an independent model-correctness reference. Both comparison paths share source/kernels.

## Fixed quarantine and ownership

The binary accepts only `--plan`, `--synthetic-adapter`, or fixed `--quarantine-prefix` stdin. No URL, model path, arbitrary tensor descriptor or shell command. Wire version `HZNPFXB1`, followed by exactly10ordered records: little-endian u32 identity/index, u32 exact length,32-byte SHA256, fixed payload. Total payload11,076,736bytes; wire overhead408. Wrong index/length is rejected before that allocation; trailing/short input rejected. The parent maps these fixed identities to the pinned metadata/ranges, including original token50279→local row0.

Before upload: validate native type/row/block geometry, exact source length and bounds, local SHA256, finite F32 values, and finite Q4_K d/dmin or Q6_K d scales. Hashes provide local consistency, not independent source authentication. Native tensors have checked dimensions/strides/nbytes and aligned **CPU backend-owned** backing; no parent/source pointer is installed in a graph. Packed native weights are checked again after computation. No raw checkpoint data is written.

Native `ggml_get_rows` decodes the selected one-row Q4_K bank. Reference: native attention through postnorm and router in one prefix graph. Candidate: attention/first residual → synchronous compute and explicit fence → owned F32 residual → graph retirement → native postnorm/router in a fresh graph. Separate initially empty F16 KV per path, seq0/position0/capacity256. All stages are output-marked before allocation. Weights survive both paths; KV outlives its graphs. No expert leases are created at this prefix-only boundary.

## Synthetic evidence actually executed

Synthetic actual-dimension matrix/norm formulas are inherited from A. Router is F32 `(((11*i+17*expert+3)%89)-44)/8192`; embedding bank copies one synthetic Q4_K row. These are **not learned weights or an authentic token embedding**. The synthetic source goes through the same fixed metadata, binary-quarantine decoder, SHA/scale checks, CPU upload, native get-rows, attention and router adapter intended for Gate A.

Final binary SHA256 **22ec9f46e1578da06eb4759f2727789c627cafd9abd3e9121328d080a5f3b420**,314368bytes. Final raw evidence `artifacts/v1_9_5b/synthetic-3.stdout.json`,338838bytes, SHA256 **f79675a642b16cc4604b224e45da08d0ee05c463de7de01d60d1f7cdd35f51c5**. Build inputs/receipts and previous successful run remain retained.

- **38stage comparisons /69,906finite values bit-exact**; absolute/relative/RMSE0. Includes initial resident/staged comparison and fresh recovery, each19stages/34,953finite values.510mask infinities checked separately; not included in error arithmetic.
- All64router logits/probabilities,8original ordered IDs and selected probability bits agree. No renormalization. Full reference stage arrays/dimensions and gate-weight bits persist; candidate values were compared in RAM.
- **14native check groups**: wrong wire identity, binary roundtrip, corrupt SHA, wrong length, nonfinite F32, nonfinite Q4_K/Q6_K scales, resident/staged parity, original top8/weights, native embedding/F16 KV, native abort/cleanup, pre-entry cancel, fresh KV recovery, unchanged packed bytes, native teardown.
- Native abort points1/3 reject publication and drain/synchronize before owner release. Recovery uses fresh KV. Live engines/sessions end0. Existing16-evaluation guard/fallback remain unchanged.
- Final repeat: reference6,988,900ns; staged6,799,800ns, inclusive local wall times. Prior final-code repeat also passed. These tiny synthetic timings are observations, not a speedup study, token rate or model prediction.

## Earlier faults and current validation

A's three early owned-child faults remain documented and preserved. The current helper sequence is size query → checked **actual scheduler reserve** → graph assignment → input setters → synchronous compute → explicit synchronize → capture/reset/destruction. Size query alone is not allocation. The source hash excludes the earlier bad sequence. KV/backend buffers and completed-state view guards retain the verified A lifecycle.

All three B synthetic executions passed (first before additional wire/scale tests, two final-code repeats). **No new unexplained native crash.** Initial plan/synthetic invocations stopped at the3GiBavailable-RAM guard before native launch; the user freed memory and authorized retry. Threshold was not reduced. A executable was rerun unchanged:17checks,48stage/104452finite exact,61491prefill values exact. Its two-token/nonzero-position/stale-view/replay checks remain regression evidence; B's first learned proposal is position0only.

## Commands, regression and limits

Preparation/build: `python -B scripts/prepare_v1_9_5b_native.py`; `scripts/build-v1_9_5b-prefix.cmd`. Existing MSVC/SDK,12explicit translation units, exact preserved native source, CPU/base import libraries, Windows psapi/bcrypt only. No dependency install. Build1/2/3logs retained; all compiled/linked. Final code is build3.

Run: `python -B scripts/run_v1_9_5b_native.py --plan-only`, then the same command without that flag. Fixed owned child, one CPU thread,30second timeout/kill/reap, deny-write/delete locks on exact exe/DLLs, bounded report, no backend discovery. External cancellation/critical RAM kills **only that child** and suppresses late output; this is separate from tested native cooperative abort. No instantaneous kernel interruption or secure RAM erasure claimed.

New20offline tests passed;159research,142graph-feature,84core/7ignored,86reliability/8ignored,6frontend,6evaluator,9journal,11metadata-reader,11mock prior transfer checks passed. Formatting and frontend/native desktop builds passed. Counts overlap; do not sum as unique tests.254protected hashes unchanged. Exact commands/logs and skips in TEST_RESULTS.

Learned prefix output and original router selection are now verified to shared-native-kernel parity. Full transformer FFNs/second residual, token generation, desktop responsiveness, physical SSD performance, independent checkpoint numerical correctness and4GiBphysical compliance remain unverified. No real-negative-test or new native crash occurred. **Gate A approval is exhausted; do not rerun. Gate B remains prohibited.**

Rollback: stop using the nine new B code/scripts and isolated B target; retain evidence. Prior A and production binaries, source, model registry/chats and runtime DLLs remain usable and unchanged. Do not delete/restore model data or alter Windows. No production rollback is needed.
