# V1.8.4 — prepared real projection parity experiment

5 November2026. **Completed one explicitly approved real-weight projection experiment. Native reference/cache outputs were bit-exact.** Exact source/range, assurance limitations and memory plan: [memory/integrity](V1_8_4_MEMORY_AND_INTEGRITY.md). This is one learned linear projection, not full OLMoE inference, coding quality evidence, SSD streaming or production readiness.

New opt-in projection-study feature, isolated fragment lease adapter and fixed native Q4_K projection path reuse the existing cache and exact-hash CPU loader. Existing algorithms, per-payload64KiB limit and8MiB global cache ceiling remain unchanged. Synthetic preparation tests use only288-byte micro-payloads; full-sized buffers are gated on memory/read approval. Real-weight integrity cannot be claimed from the published whole-file hash without reading/authenticating the whole artifact or obtaining independent range evidence.

Planned comparison: one ordinary [2048,1024,1] Q4_K tensor versus the same bytes copied from32 fragment leases; native ggml_mul_mat_id with slot0 bound to original expert3, fixed input, no router/tokenizer/model execution. Reference arena closes before candidate arena opens. Raw outputs/errors/copies/arena use/CPU duration and local hashes will be retained if approved. No inference performance or model quality conclusion is valid.

## Executed evidence

User explicitly approved one layer0/expert3/gate range and32MiB named-buffer allowance, with no retries/additional reads. Before retrieval, the runner checked the saved descriptor SHA, revision/file/size, tensor name/type/dimensions, expert stride, absolute offset and inclusive end. No network revalidation/header request was made. One logical Range GET followed one approved redirect: Hugging Face302 (body not consumed), us.aws.cdn.hf.co206, exact `bytes 268433952-269613599/4213512736`, Content-Length1179648. **1179648 body bytes total**, no retries or other requests.

Quarantine/local SHA-256, matching Python and Rust:

`de99b47618679ec59d53812d85609d7b84fcfe4ccb583c85b5493f3f87c754a8`

All8192 Q4_K blocks had complete metadata and finite half-precision scale/min fields. Installed native Q4_K properties were checked through the existing exact-hash CPU loader. Both paths consumed type12 weights without dequantizing to F32. Same2048-wide deterministic input, one CPU thread, native ggml_mul_mat_id, output `[1024,1,1,1]`. Original layer0/expert3/gate maps to temporary slot0; internal fragment indices do not replace original routing semantics. No actual router ran.

| Measurement | Reference | Cache-backed |
|---|---:|---:|
|Weight shape|[2048,1024,1,1]|same|
|Byte strides|[144,1152,1179648,1179648]|same|
|Native allocation alignment|16-byte checked|same|
|Projection copy bytes/calls|1179648 /1|1179648 /32|
|Copy plus byte-check interval|297700ns|300600ns|
|CPU graph interval|1499300ns|517700ns|
|Arena allocated /used|8388608 /1198832bytes|same, sequential arenas|

These single-run durations are observations, **not a performance comparison**. Execution order/warm caches and tiny sample size confound them. No inference token throughput or physical storage metric was measured.

**1024 output values bit-exact; max absolute error0, max relative error0, RMSE0.** Existing tolerance1e-6+1e-5*abs(reference) was not changed; exact equality gated this experiment. Relative denominator floor1e-12 handles near-zero reference values. All quantized bytes compared equal to quarantine before and after native execution. Full raw outputs and layouts are in `artifacts/v1_8_4-real-projection/parity.json`, SHA-256 `0cbbdfe742fb83f6fbfd1aec251010f46db5d778c96d99e624aeb8c410cfa246`; receipts and empty native stderr are alongside it. No raw weight file remains.

Cache peak payload1179648bytes; peak outstanding1 (sequential acquisition within configured limit2). All32 fragment leases were borrowed through synchronous completion and checked afterward, then dropped; outstanding at end0. Reference context was freed before candidate allocation. Cache destruction joins source workers; Api.close verified owned native contexts/modules released. Python subprocess returned0 and was reaped; its timeout was not triggered. This is owned-lifecycle evidence, not a global process-leak census.

## Safety tests and remaining gaps

Synthetic micro-tests cover wrong original expert, wrong hash, bad block length/nonfinite scale, insufficient budget, immutable leases surviving cache teardown, leased eviction rejection, verified stale completion discard/reload, corrupted local lease and cancelled pending loads. Existing controlled queued/active cancellation tests are also included. Invalid range/response/host and failed-transfer charging tests come from the existing offline reader suite. No adversarial test spends real-weight bytes or calls malformed native buffers.

Not verified: cancellation during this actual HTTP transfer or during an executing real-sized kernel; no external cancellation flag is exposed by the fixed one-shot Python runner. Keyboard interruption/timeout cleanup is supported by ordinary finally/subprocess ownership, but those branches were not deliberately triggered. No claim of immediate OS-read/kernel interruption. Whole-process physical usage and independent canonical-weight authenticity remain unproven.

## Final decisions

1. Real learned Q4_K bytes retrieved with explicit approval: **yes**, exactly the approved range/body count.
2. Source assurance: pinned metadata/revision and validated HTTPS partial response; local consistency proven, independent artifact/range authentication **not** established.
3. Native outputs matched: **yes**,1024 bit-exact values.
4. Bytes/metadata preserved: **yes** within both native computations/local cache copies.
5. Memory/copying: peak cache1.125MiB; one8MiB arena at a time; three projection-sized copies across source→cache/reference/candidate (3538944bytes), plus transport/stdin/ownership/input/output copies. No separate Rust gathered projection. See accounting caveats.
6. Existing cache: safely managed32 fragments without increasing existing limits; it still cannot admit this as one ordinary64KiB payload.
7. Failure/unsupported: no real-run failure; source authentication, live cancellation and full-process memory remain gaps.
8. Complete FFN needs up/down, Q6_K arithmetic, SiLU/product, output reduction, additional provenance and joint live-set budgets.
9. Full-model parity needs deferred loader/provider barriers after exact routing, model-epoch ownership, attention/KV/tokenizer and logits parity.
10. Smallest next proposal: separately review a **single Q6_K down-projection parity** at the verified real dimensions, with its own provenance/read/memory approval. Do not acquire it now. V1.8.5 has not begun.
