# V1.8.6 — approved real learned-weight single-expert FFN parity

5 November2026. **Completed one separately approved real-weight experiment: both native CPU FFN paths agreed bit for bit.** Source audit is independent; [audit](V1_8_6_EXPERT_SLOT_AUDIT.md) and [integration decision](V1_8_6_INTEGRATION_DECISION.md) contain static findings. No GPU/cache mechanism integrated, dependencies upgraded or Qwen/chats changed. No whole-model inference or independently authenticated checkpoint import is claimed.

## Exact pinned plan

Source for all three logical GETs:

`https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`

File length4213512736; original layer0/expert3; three separate projections. Existing descriptor snapshot SHA `e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8` is rechecked locally before requests. Byte lengths are independently recomputed from dimensions/block sizes and compared with stored strides, offsets/file bounds and the Rust constants.

| Role | Type /GGUF stack dimensions | Byte strides | Inclusive range | Bytes |
|---|---|---|---|---:|
|gate|Q4_K12 /[2048,1024,64]|[144,1152,1179648,75497472]|268433952–269613599|1179648|
|up|Q4_K12 /[2048,1024,64]|same|344463904–345643551|1179648|
|down|Q6_K14 /[1024,2048,64]|[210,840,1720320,110100480]|159955488–161675807|1720320|
|**Total**||||**4079616**|

Tensor names are `blk.0.ffn_gate_exps.weight`, `blk.0.ffn_up_exps.weight`, `blk.0.ffn_down_exps.weight`. Each selected region contains8192 complete256-value blocks and starts32-byte aligned. The source data base1782304 and tensor-relative offsets263112704/339142656/153012224 agree with the approved V1.8.3 native parser. Single-expert native tensors keep an expert-axis extent1 with slot0 explicitly bound to original expert3.

Approved cap: **4079616 new consumed response-body bytes total**, no retries, extra headers/verification reads, full-file fallback or additional weights. Exactly three logical ranges, at most3 redirects/range (12 HTTP requests maximum). HTTPS hosts restricted to existing explicit HF/CDN allowlist. Require206, exact Content-Range/file total/Content-Length and identity encoding before consuming a body; abort on200, malformed partials, unsafe redirect or failure. Socket timeout10seconds, whole transfer120seconds,≤64KiB streaming chunks. No credentials/cookies forwarded. No raw checkpoint/weight writes, only bounded receipts/outputs under artifacts/v1_8_6-real-ffn. Existing directory refuses rerun/overwrite.

## Integrity and cancellation

Published full-file SHA `52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002` is unverified. Gate must also match the prior approved local SHA `de99b47618679ec59d53812d85609d7b84fcfe4ccb583c85b5493f3f87c754a8`. Up/down have no independently trusted range digest. **Approval explicitly accepted pinned-HTTPS provenance plus local consistency, not independently authenticated checkpoint weights.** Range headers/ETags/self-hashes do not resolve that gap.

All three byte ranges must complete and validate before the source is frozen into immutable quarantine bytes and sent to one fixed native child. Child rechecks the compiled descriptor manifest/ranges, exact input length/types, local block structure and gate historical hash before any native graph. Native source/copy hashes are checked before/after; parent compares all returned projection digests. Existing synthetic and production source policies are not weakened.

Ctrl+C/Break sets a cooperative cancellation event: checked before requests, between reads and after an active read returns; received bytes stay charged even when discarded. Already-blocked OS reads may take the socket timeout to return. All connections close in finally. After native launch, parent waits for the synchronous child or15s owned-child timeout; cancellation suppresses publication after reaping. No instant kernel/read interruption claim. No unrelated process termination. Python subprocess.run timeout kills/waits only its owned fixture. Live timeout/cancellation branches will not be claimed exercised merely from mocked tests.

## Named-buffer ceiling

**48MiB (50331648bytes)**, distinct from process physical/commit limits. Conservative plan41730048bytes includes three4079616-byte logical stores (Python quarantine, Rust immutable source, cache), one sequential8MiB native arena,8MiB stdin/ownership transient allowance,4MiB outputs/reports/metadata,8MiB safety reserve and128KiB staging. Pending reservations are already inside cache. Reference/candidate weights and scratch occupy their arena; do not count them again. Native reference arena is freed before candidate allocation. No separate Rust contiguous gather;128 leased fragments copy directly to native gate/up/down tensors.

Input allocation is fixed4079616bytes; projection ownership copies complete before stdin Vec is dropped and native arena opens. Parent mutable→immutable conversion may duplicate the total briefly before child launch; included in the transient allowance. Allocator/code/DLL/thread stacks, mapped/shared pages and whole-process peaks are outside component accounting. No global4GiB enforcement claim.

Native computation reuses V1.8.5 unchanged: one signed synthetic activation vector, one token/CPU thread, Q4_K gate/up, native fused SwiGLU, Q6_K down. Separate native SiLU is diagnostic; final expert output is the unweighted down result. Compare every captured stage and its outputs with exact equality; no tolerance relaxation. No tokenizer/router/attention/KV/model execution.

## Prepared implementation and preflight

Optional real-ffn-study feature, fixed stdin native binary, quarantined three-projection constructor using the existing typed bank/lease adapter, shared capped transfer ledger and local metadata preflight. No production dependency or changed numerical kernel. Offline tests use tiny mocked transfers, validate response guards/no retries, shared byte charging, cancellation before/during reads, historical digest rejection, unsafe redirects, missing projections, report identity and child-timeout publication suppression. Native inherited tests preserve synthetic full-FFN/leases/parity. Subsequent separately approved execution is recorded below.

Preflight executed:126 Rust tests passed (inherited124 plus two new range/constructor checks), zero failed/ignored; nine offline transfer tests passed; fixed native binary build and formatting passed. The shared native engine ran synthetic data only. Source audit completed independently; no checkpoint requests were made. Exact commands and pending broader regressions are recorded in TEST_RESULTS.

## Approved execution and checksums

After the explicit Phase5 approval, invoked `python -B scripts/run-approved-real-ffn.py` **once**. The runner revalidated the pinned endpoint, local snapshot hash, manifest identity and all range arithmetic before retrieval. Three logical GETs each followed one allowlisted redirect: three Hugging Face302 (bodies not consumed) and three us.aws.cdn.hf.co206 with exact ranges/lengths listed above. **4079616 response-body bytes**, no retries, unrelated requests or extra headers. Counts are application-consumed bytes, not TLS/header/socket-read-ahead or physical NIC traffic. This exhausts the approved weight-transfer scope.

| Projection | Local SHA-256, matching transport/native source |
|---|---|
|gate|`de99b47618679ec59d53812d85609d7b84fcfe4ccb583c85b5493f3f87c754a8`|
|up|`a397502a48379568669c79606277fab45dc422dc6edd15a7ff9478e777832a28`|
|down|`7d42551138435913ca9409520b536000e9736aaf97616086d0a024c3df583895`|

All24576 blocks passed local structural/finite-scale checks. Same packed bytes were checked before/after native execution. Gate local hash and all1024 gate reference outputs also match the preserved V1.8.4 result. This is historical consistency with the same backend, not another independently authenticated source or math engine. No quantization/dequantization or model loading was performed on the learned weights; the reused native capability record describes available quantizers, not calls made in this run.

## Real numerical result

One fixed signed F32 activation vector, one token/one CPU thread, original layer0/expert3 with temporary slot0. Both graphs use actual Q4_K gate/up and Q6_K down through the unchanged V1.8.5 native engine. Captured five stages include a separate SiLU diagnostic; the product/down path uses native fused SwiGLU. Final output is unweighted down, not a router-weighted top-k reduction.

| Stage | Output shape | Compared values | Result |
|---|---|---:|---|
|gate|[1024,1,1,1]|1024|bit-exact|
|up|[1024,1,1,1]|1024|bit-exact|
|SiLU diagnostic|[1024,1,1,1]|1024|bit-exact|
|fused product|[1024,1,1,1]|1024|bit-exact|
|down /final expert output|[2048,1,1,1]|2048|bit-exact|

**Five comparisons,6144 values, maximum absolute error0, relative error0, RMSE0.** Final output is the same down tensor and is not double-counted. Existing exact-equality gate and1e-6+1e-5*abs(reference) reporting tolerance/relative denominator floor1e-12 were unchanged. Full reference/candidate stage outputs, layouts, properties and errors are retained in artifacts/v1_8_6-real-ffn/parity.json,273245bytes, SHA-256 `2ca5aa30125b1881d14e45cc66e912f5dccd4deb75aa9479770ca1878e6b244c`. Receipts are2744bytes; native stderr empty; raw weights are absent. A legacy `native.reference_scope` string inherited from the original loader says F32; actual per-tensor type12/type14/layout/property evidence establishes this run's mixed arithmetic, not F32 weight substitution.

## Actual memory, copies and cleanup

Native stdin capacity4079616bytes, released before either arena. Immutable source4079616, cache peak4079616, peak pending73728 (inside cache), maximum two outstanding loads,128 fragment leases held through final synchronous completion/checks. Bundle released; outstanding at end0. Both arenas allocated8388608bytes sequentially, used4118832 before evaluation/4121488 afterward;2656-byte work-object/scratch delta is inside arena capacity. Parent retained one4079616-byte immutable quarantine while child ran; earlier mutable→immutable and stdin→Arc ownership transients did not overlap native arenas by construction.

Observed major live components during candidate: source+cache+arena+parent quarantine20627456bytes (~19.67MiB). This excludes metadata/output/allocator/runtime; **not a measured whole-process peak**. The checked component plan41730048bytes fits the approved50331648-byte named ceiling, but does not intercept arbitrary runtime allocations or enforce4GiB physical memory. No process/private-commit/unique-resident sampler was run.

Reference copied4079616 weight bytes in3 calls; candidate copied4079616 in128 calls; cold cache population derives another4079616bytes. Weight-related copy volume therefore12238848bytes, excluding transport/pipe/ownership/input/output copies. No separate Rust gather buffer. Reference/candidate CPU intervals2671200/1639000ns are single-run observations, **not speedup evidence**; order/warm-cache effects confound them.

The fixed owned child exited0 and was reaped; Source cache workers joined, native contexts/modules closed through the existing API lifecycle. No raw input files or background server/port were created. Cancellation flag remained false; actual read/kernel cancellation and live watchdog kill were not exercised. Offline tests cover cancellation after a read completes (bytes charged), stale results, connection-finally closure and mocked timeout report suppression. Do not claim instant OS read interruption, global leak freedom or a tested live timeout merely from these checks.

Final regression outcomes:126 combined Rust tests,84 normal core,86 reliability,6 frontend,6 evaluator,11 metadata-reader and9 new transfer tests passed; ignored real-model tests remained skipped. Builds/format passed; no runtime/build/test failure in V1.8.6. All49 protected hashes unchanged. The milestone meets single real-expert parity under the explicitly approved provenance limits; whole-model correctness, coding quality, SSD speed and strict physical-memory compliance remain unproven.

Rollback archive artifacts/v1_8_6-before/source.zip and nine executables preserve previous code/binaries. Restore only matching prototype feature/declaration changes and bounded HTTP helper after saving newer work; leave unreferenced research files. Never restore chats/models or re-run old approved transfers automatically. Actual test commands/results are in TEST_RESULTS.
