# V1.9.5 — proposed layer memory and transfer limits

8 November 2026. **Planning bounds, not authorized allocations or transfers.** No raw router/expert bytes from V1.9.4 or V1.8.6 remain available as a verified retained source. This plan deliberately does not rely on them. Native full-layer allocation has not been measured; the conditional source/ownership gate must be cleared first.

## Fixed source and first retrieval proposal

Every future Range GET would use exactly:

`https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`

**Gate A preferred Case B:** the nine complete layer-0 non-expert ranges in [the manifest](V1_9_5_NON_EXPERT_TENSOR_MANIFEST.md), plus embedding row144222624–144223775. Exact response-body ceiling **11,076,736 bytes**, 10 logical GETs, at most40HTTP requests including up to3redirects/range. No retries, HEAD/API/header refresh, full-table embedding, expert range or full-file fallback. Case A alone would omit1152bytes and one request, but is not an additional automatic case. Source metadata is already cached and requires no further header read.

Each response must be206 with exact inclusive Content-Range and full file total4213512736, exact expected length, identity encoding and approved HTTPS host. Reject full200responses before body consumption. Future allowed redirect hosts would be the existing six-name whitelist: huggingface.co, cas-bridge.xethub.hf.co, cdn-lfs.huggingface.co, cdn-lfs-us-1.huggingface.co, cdn-lfs.hf.co, us.aws.cdn.hf.co. No credential forwarding or unredacted signed URL logging. Approval must explicitly include the redirect policy; no request is made here.

Reuse the existing durable reservation/progress/final journal design: fsync the complete per-range reservation before issuing it; strict streaming chunk/remaining-budget checks; count all consumed bodies including failed reads; charge an uncertain interrupted request its whole reservation. No implicit restart, exhausted-approval reuse or automatic replacement range. Proposed Gate A deadline120seconds/socket10seconds, Gate B300/socket10; redirects consume request/time allowance. Cooperative cancellation between reads cannot promise instantaneous OS-read interruption.

Weights stay in a fixed owned child/parent RAM quarantine, immutable after validation. Preserve local SHA256 per region and before/after packed-byte equality. Validate finite F32 norms/router and finite quantization scales/block geometry before native calls. No raw checkpoint cache or model-file writes. Parsed traces/receipts≤8MiB per gate; keep all reports after child/handle teardown. No secure-erasure guarantee.

Pinned HTTPS and local hashes establish transport/local consistency. There is no authenticated per-range provider digest and the full published LFS digest has not been independently verified. **Independent weight authenticity remains unproven.** Stop on metadata/range/hash inconsistency rather than fetching another checkpoint.

## Separate Gate B, only after genuine Gate A routing

Gate A should finish and release raw weights before waiting for user approval. Do not hold an indefinite native graph/worker or write weights to disk to bridge the approval interval. Save the exact input recipe/embedding identity, hashes, F32 intermediate bits, mask/positions/KV policy and router trace.

Gate B must therefore separately approve **fresh copies of the same10prefix ranges** (11,076,736bytes) plus24projections for the **new eight selected original IDs** (32,636,928bytes). Proposed fresh Gate B response-body ceiling **43,713,664 bytes**, 34 logical GETs/max136HTTP requests. The final exact24expert ranges cannot be specified until Gate A executes; `selected_original_ids` and `expert_ranges` in the plan are deliberately null. V1.9.4's old list is not a substitute.

Before any expert request, fresh prefix hashes and native attention/norm/router output bits must reproduce Gate A. Stop on first difference. Only then retrieve the approved selected gate/up/down regions, no unrelated experts, retain their full original identity and verify all packed metadata locally. Across both future gates the body total would be **54,790,400 bytes** if both succeed under separate approvals. This is not a current allowance. The repeated prefix is explicitly charged again, not hidden in the earlier approval.

These are logical remote payload lengths. Neither they nor process I/O counters establish physical SSD/NAND traffic; no SSD benchmark, file-cache flush or model-file experiment is proposed.

## Gate A component plan — proposed96MiB ceiling

| Component | Bytes | Ownership/measurement status |
|---|---:|---|
|Three conservative prefix transport/handoff/quarantine copies|33230208|Metadata-derived bound; no new payload allocated.|
|Native non-expert and selected-row backing|11076736|Separate native copy; packed weights, not full embedding table.|
|Graph and CPU-scheduler metadata/context allowance|8388608|Requires native preflight, bounded graph capacity128; see below.|
|One-layer F16 KV, capacity256|2097152|Payload formula; views/allocator headers in metadata/reserve.|
|Attention/intermediate backing|8388608|Allowance, includes pads/casts/residual/checkpoint leaves; must measure reservation first.|
|Reusable native CPU work allowance|8388608|Not a measured work-buffer requirement.|
|Captures/output|2097152|Bounded binary/F32 traces; serialized output uses reserve.|
|Host/provider metadata|4194304|Allowance, no cache expert payload at this gate.|
|Safety/serialization/transients|16777216|No claimed OS/process limit.|
|**Plan /ceiling /remaining margin**|**94638592 /100663296 /6024704**|**CONDITIONAL; no execution approval.**|

Reference-prefix and candidate-prefix run sequentially with fresh KV; only one native allocation set exists at a time. The decoder's selected embedding F32 row and original residual snapshots are small and included in intermediates/captures, not extra copies of the complete embedding tensor.

The pinned scheduler constructor allocates arrays proportional to graph capacity and a context buffer of approximately `capacity × 60 × sizeof(ggml_tensor)`, plus graph/hash/index storage (`GGML_SCHED_MAX_SPLIT_INPUTS=30` in audited source). **Do not reuse the earlier131072-node arena count as scheduler capacity**: that would make scheduler metadata vastly exceed this plan. Proposed scheduler capacity128 is a strict starting bound, not an observed node count. Verify actual node+leaf/hash demand, source-matched tensor size and scheduler allocations before construction/execution. If128is insufficient, stop and revise the plan; do not silently grow it. The8MiB category is not a proof of current private allocation size.

Preflight must account for native graph metadata/arena, scheduler overhead, scheduler backend reservations and CPU workspace as distinct categories. A public reservation-size query does not by itself measure all hidden allocator/workspace memory. Use the matching pinned C++ boundary and supported opaque CPU backend; no guessed Rust cplan fields. If actual fixed-graph demand cannot be bounded within these allowances, Gate A is not ready.

## Gate B component plan — proposed384MiB ceiling

| Component | Bytes |
|---|---:|
|Four conservative copies of43,713,664-byte prefix+expert source/handoff envelope|174854656|
|Four existing cache shards incl pending/leased expert payload|32636928|
|One sequential native arena/backing allowance,96MiB|100663296|
|Graph/scheduler metadata allowance,8MiB|8388608|
|One-layer F16 KV|2097152|
|CPU workspace allowance|8388608|
|Captures/output|8388608|
|Provider/slot/lease metadata|4194304|
|Safety/serialization/transients|33554432|
|**Plan /ceiling /margin**|**373166592 /402653184 /29486592**|

All native reference and candidate contexts are sequential. The native arena includes attention/router/selected quantized tensors and intermediate activations; do not add their packed byte lengths again. The separate graph/scheduler allowance conservatively covers metadata beyond that arena. Expert-cache pending reservations and leases share payload and must not be added a second time. Four unchanged≤8MiBshards,1024fragmentleases,max2globaloutstandingloads,originalID/projection/source-generation checks remain the proposed provider geometry. No global production-cache limit is raised.

The actual learned payload for one layer is11,075,584non-expert +32,636,928selected expert = **43,712,512bytes**, plus1152for the source embedding row. This is only encoded weight payload. It is not the native peak, process commit, unique physical footprint or complete managed memory. No actual Gate A/B allocations or process measurements were taken in V1.9.5. V1.9.4 samples are historical and are not presented as a complete-layer measurement.

Future execution must check available system RAM≥3GiBbefore allocation/requests and use normal-priority CPU1with an owned fixed child/30second compute timeout. A bounded read-only pressure monitor should request cancellation below1.5GiBavailable; timeout/reap is the final owned-process fallback. These are proposed controls requiring implementation/testing, not newly verified protections. No temperatures, throttling, paging attribution or strict physical cap is invented. Existing16-evaluationguard/reconstruction fallback remain unchanged.

## Longer-term full-model accounting

Exact **encoded non-expert inventory** from the verified195descriptors:147tensors / **311,027,712bytes (about296.619MiB)**. Under a policy retaining all non-expert tensors, this is the weight-payload floor before expert caching, not a universal mathematical minimum or process-RAM measurement.

| Non-expert category | Bytes |
|---|---:|
|Token embedding Q4_K|57950208|
|Vocabulary output Q6_K|84510720|
|Final output norm F32|8192|
|64layer normalization vectors, including Q/K norms|524288|
|16routers F32|8388608|
|64attention projection matrices, actual mixed formats|159645696|
|**Total**|**311027712**|

F16 KV payload for16layers/16KVheads/head128/one sequence at2048capacity: **268,435,456bytes**; at4096: **536,870,912bytes**. Initial256capacity across16layers would be33,554,432bytes. Allocator headers/metadata are additional; one token does not imply an8KiBwhole-model cache allocation. F32 KV doubles these payload figures; alternative KV quantization is not part of this plan.

One explicitly hypothetical full-model component envelope is **2,918,967,296bytes**: non-expert311,027,712; expert cache1GiB; F16 KV256MiB; activation/scratch256MiB; pending staging8MiB; one selected native bank32,636,928; desktop256MiB; runtime128MiB; metadata16MiB; reserve512MiB. These allowances are **unmeasured**. This assumes a future bounded read-only source provider and layer-by-layer bank reuse, **not** the current all-source-in-RAM research bank or duplicate conventional whole-model reference. Keeping all experts resident would invalidate it. It is a feasibility worksheet, not a model-loading authorization or proof of fit.

Private committed bytes, mapped/file-backed residency, shared DLL/WebView pages, OS file cache/standby memory and system pressure require separate measurements. Never add process working sets and call them unique physical RAM. A Job Object commit cap cannot prove the approximate combined4GiBphysical target. Neither this arithmetic nor tiny storage experiments establish model throughput or bigger-than-RAM readiness.
