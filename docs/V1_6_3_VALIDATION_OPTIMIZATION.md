# V1.6.3 — single-verification ownership study

4 November 2026, Asia/Calcutta. This plan was recorded before the A/B run. Only deterministic in-memory synthetic expert data is authorized. Qwen, model files, chats, retained experts-1mib.bin and original latency drivers are unchanged. No new physical data reads, model generation or generated Python execution.

## Original lifecycle and trust boundaries

Cache validates the requested ID against a fixed size manifest; it reserves resident+pending payload bytes before allocation, excludes leased entries from eviction and bounds queued/active/completed loads. A worker allocates, fills through a **trusted compiled ExpertSource**, accepts only a complete error-free result, then moves its Vec into an immutable Arc. Actor completion retires the reservation, rejects cancelled/errors, checks length and publishes under the requested ID. Lease access is read-only; its Arc pins the entry. Cancelled same-ID restart is blocked until completion retirement. Shutdown cancels and joins workers.

Generic Cache does NOT hash or verify arbitrary source content. SyntheticStore generates bytes but does not independently verify them. The V1.6.2 driver used its private VerifiedMemory source to rescan the pattern before success, then independently rescanned every returned lease, even on hits. The file source separately enforces offsets, counted reads and pattern verification; its original whole-file hash is a different boundary. None of those generic/file/model checks may be removed on the strength of this study.

The only redundant check is the caller's pattern rescan of the exact immutable buffer already checked by the closed synthetic source. Request ID/manifest/length checks, source validation, cancellation/late-result suppression and lifetime ownership are independent and remain. New sources, revisions, hashes, file identity or mutable data cannot inherit an old verification assertion.

## Minimal candidate and integrity scope

New opt-in validation-study feature contains VerifiedSyntheticCache, a small wrapper around the existing cache (no policy/scheduler/budget rewrite). Its constructors accept synthetic sizes/revision, never an external loader, payload, unchecked lease, path or hash. Its private frozen manifest binds ID, virtual packed offset, length, revision and SHA-256. Expected hashes are computed from the known pattern before measurement, in a 256-byte stack block, without a retained payload copy. Its private Source fully checks the pattern **and** expected SHA-256 before returning success. Both A/B variants use this identical strengthened source, so these results are not a direct before/after comparison to the old V1.6.2 binary.

Only the wrapper can create VerifiedLease. It checks requested ID and length against its pinned manifest after the underlying cache succeeds, pairs that descriptor with the existing immutable lease and exposes only &[u8]. Source and cache are private and cannot be replaced through the public wrapper. Safe Rust code cannot mutate the Arc payload after publication. No unsafe code is used in verification/ownership; the benchmark's separate Windows CPU-counter calls use documented process APIs. Memory corruption, unsafe third-party code and hardware faults after verification are outside this contract, as they were outside the original Rust cache guarantee; this is not a security boundary against malicious compiled plugins.

There is no live replacement API. Replacement requires a new cache/revision; old leases retain their old metadata/content and cannot be relabeled as new. The underlying cache serializes per-ID pending generations until retirement, so a per-load generation map is not added. New loads are always verified. Metadata/offset checking in this synthetic domain is **not** evidence of file-offset safety or real model compatibility. A future external provider must supply a separately validated trust contract, not use this capability automatically.

Baseline retains caller_rescan: the original complete deterministic pattern scan on every lease. Candidate omits only that scan. Both retain mandatory source pattern+hash checks, same metadata checks and source byte/pass counters. Counters count source verification invocations and inspected bytes separately from caller invocations; a successful source invocation inspects payload twice (pattern and SHA), while baseline caller inspects once. Generic leases are never marked verified.

## Predeclared comparison and retention gates

Fixed 4,096-byte experts, eight IDs, 12,288-byte budget (alternating misses:4,096), two worker threads and at most two outstanding loads. Traces:512 references to0;80 alternating0/1; phase20x0 then [1,2,3]x20; cyclic0..7x10;20 two-request batches over eight IDs. No-cache, LRU and cumulative usage use identical traces. Each variant gets one unreported warmup per trace/policy. Five measured pairs alternate baseline/candidate order, fresh cache per row. Full tracing is OFF for150 primary rows;30 separate traced diagnostic rows are excluded from speedup. Row serialization<=16KiB and aggregate<=2MiB. Per-request latency samples are bounded at512 and discarded after aggregate output.

Caller timing includes exact/lease acquisition, unchanged metadata assertions, optional baseline rescan and lease release. Exact timing excludes the caller scan. Total loop wall includes bounded sample bookkeeping and assertions; excludes manifest creation, thread construction/teardown, serialization and CPU-counter calls. Batch caller timing covers submission/drain plus both lease consumptions; not two independent miss samples. Monotonic Instant measures wall intervals. Exact p50/p95 nearest-rank percentiles withheld below20 samples; optional phase histograms remain coarse bucket intervals. No addition of overlapping stages.

Windows GetProcessTimes and QueryProcessCycleTime bracket each loop, include worker CPU and scheduler/counter-boundary differences. Short samples may report zero/15.625ms CPU quantization; zero is not zero work. Cycles are reported as cycles without conversion to time. Source/driver counters add the same fixed accounting overhead in both modes except the intentionally removed caller work.

Retention requires all integrity/cancellation/budget regressions pass, matched source passes/bytes/hits/misses/evictions, zero outstanding work, >=20% median hit-heavy total-loop latency reduction, and <=5% median exact-miss pipeline regression. Report all five pairs and variability; no reruns to seek a favorable outcome. Cancellation is tested deterministically, not a timed optimization workload. If speed or safety gates fail, retain baseline scanning and report the result.

## Results

One fixed comparison run completed:150 primary rows plus30 diagnostics, with30 additional unreported warmup workloads. Primary loop wall intervals sum3.7613804seconds; build, manifest setup, warmups, teardown and serialization excluded. Raw JSONL226,684bytes, below2MiB; every row below16KiB. Build is the existing **unoptimized prototype dev profile**, with sha2/dependency optimization inherited from the workspace. This is a research-harness improvement, not an inference or physical SSD throughput result. No physical expert file was opened or queried.

Raw evidence: `artifacts/v1_6_3-validation.jsonl`, SHA-256 `56171a38731821c25644085c21b67de7466b8f0cf19e6a156761b6392691942e`; independently checked/derived `v1_6_3-summary.json` and `v1_6_3-summary.txt`. The summarizer asserts all180 rows, paired/repeat identity of source counts, bytes, hits/misses/evictions, payload/queue bounds, mandatory source Verification observations, baseline-only DriverVerification observations, no FileApi observations and low-sample percentile withholding. All assertions passed. After measurement, one variable-size/layer correctness test and layout print were added; production benchmark/source logic was not changed and the benchmark was not rerun. `v1_6_3-provenance.json` records final source hashes, unchanged original drivers/lockfile and exact matching binary backups.

### Primary caller-visible measurements

Each value is a median of five row-level means or row totals, **not** a pooled distribution. Per-request caller means include the removed rescan; exact pipeline means do not. Computations use actual results:

`speedup = baseline / candidate`

`latency reduction % = 100 * (baseline - candidate) / baseline`

| LRU measurement | Baseline | Candidate | Speedup | Reduction |
|---|---:|---:|---:|---:|
| Caller cache-hit mean (511 hits/row) |93.637us|0.796us|117.65x|99.15%|
| Caller alternating-miss mean (80 misses/row) |322.876us|223.668us|1.444x|30.73%|
| Whole hit-heavy loop,512 requests including first miss |48.3281ms|0.7639ms|63.26x|98.42%|
| Whole alternating-miss loop,80 requests |25.8749ms|17.9384ms|1.442x|30.67%|

The huge hit-path ratio reflects eliminating a full4KiB debug pattern loop from every tiny hit, not an equally huge cache scheduler or model improvement. Candidate still checks lease identity/length and holds the same immutable/pinning Arc. Source generation and mandatory verification continue on every load. The measured ~99us alternating caller saving is an observation; it was not substituted with the historical79us estimate.

| Whole loop / policy | Hits/misses | Baseline ms | Candidate ms | Speedup | Reduction % | Five paired reduction range % |
|---|---|---:|---:|---:|---:|---|
| hits / none |0/512|153.8675|107.4684|1.432|30.16|28.53..32.55|
| hits / LRU |511/1|48.3281|0.7639|63.26|98.42|98.34..98.46|
| hits / usage |511/1|48.3867|0.7704|62.81|98.41|98.39..98.49|
| alternating / none |0/80|24.0905|16.6085|1.450|31.06|28.91..31.28|
| alternating / LRU |0/80|25.8749|17.9384|1.442|30.67|29.24..36.59|
| alternating / usage |0/80|25.5541|17.8468|1.432|30.16|29.49..30.75|
| phase / none |0/80|25.4264|17.7420|1.433|30.22|28.58..31.21|
| phase / LRU |76/4|8.4722|1.0368|8.172|87.76|86.92..88.34|
| phase / usage |19/61|21.1963|13.7317|1.544|35.22|34.84..36.01|
| cyclic / none |0/80|25.4467|17.7089|1.437|30.41|27.45..37.77|
| cyclic / LRU |0/80|25.5321|17.9412|1.423|29.73|29.23..31.69|
| cyclic / usage |0/80|25.6112|17.9998|1.423|29.72|28.10..30.19|
| batch / none |0/40|10.7172|6.5745|1.630|38.65|37.45..44.61|
| batch / LRU |0/40|8.8505|5.5646|1.591|37.13|33.85..41.58|
| batch / usage |0/40|9.0372|5.3646|1.685|40.64|37.08..50.97|

No-cache still reloads every request. LRU still beats cumulative usage on the phase shift; both still thrash on cyclic access. No policy was changed. Batch runs observe two outstanding loads; serial traces observe one. Cached no-cache mode only discards unleased residents; it does not bypass Windows caching or imitate physical I/O.

LRU hit p50:92.4us->0.8us; p95:96.8us->0.8us. LRU alternating caller-miss p50:314.6us->219.2us; p95:396.4us->241.0us. These are medians of the five per-row nearest-rank percentiles, with511/80 observations respectively. Timer observations land on100ns increments here; identical candidate p50/p95 is limited resolution, not a tail guarantee. One/four-source-miss rows correctly withhold individual miss percentiles. All repeat metrics and maxima remain in the JSON summary; no statistical confidence interval/generalization is asserted from five pairs.

### Miss guard and retention decision

For miss-heavy serial rows (80 or512 misses), median paired **exact pipeline** change ranges -1.44%..+1.35%, below the5% regression guard. LRU phase (four misses/row) is+3.32%; LRU hit-heavy first-load (one miss/row) is+3.84%. **Usage hit-heavy first-load is+6.54%, exceeding the literal5% guard** on that sparse population. There are only five first-load observations, no per-row miss percentile, and scheduling/first-load variability prevents attributing this difference to removed caller work. It is recorded as a guard exception, not silently averaged away or rerun. Consequently there is no unconditional all-scenario promotion claim. Keep the candidate **opt-in, synthetic-only**, with LRU as the supported measured path; keep baseline rescanning available for usage/general comparisons. Do not alter generic cache, file or inference defaults. Revisit this exception if a later scope seeks broader promotion.

### Verification work and memory

| LRU row | Mandatory source passes / pattern bytes / hash bytes, both variants | Baseline caller passes / bytes | Candidate caller passes / bytes |
|---|---|---|---|
|512-reference hit loop|1 /4096 /4096|512 /2,097,152|0 /0|
|80 alternating misses|80 /327,680 /327,680|80 /327,680|0 /0|

Counts are full successful verification invocations, not individual SHA compression blocks or proof of physical memory bandwidth. Every admitted complete load is pattern+hash verified before publication, including repeated loads; errors/cancelled partial buffers never produce a lease. Cancellation before verification need not inspect discarded bytes. Adversarial tests exercise rejection separately from benchmark success counts.

Peak cache resident+leased+pending payload is12,288bytes across the suite; alternating/hit LRU peak4,096bytes. Both variants match payload peaks exactly; no second expert buffer or mutable accessor was introduced. Max outstanding2, outstanding end0, correctness failures0 throughout. Fixed metadata is outside this payload-only bound: Descriptor64bytes, VerifiedLease104bytes versus generic Lease40bytes, wrapper384bytes on this target. Manifest has <=256 descriptors/sizes (eight here); SHA computation uses a256byte stack block plus hash state. Both A/B variants carry the same metadata. No claim of measured whole-process/physical-memory savings; stacks, maps, Arc/allocator headers, timing/sample/report buffers and Windows cache are excluded. Leases surviving an old cache while a new one is created still require a future lifetime-wide budget in production.

### CPU and diagnostic decomposition

Windows process CPU time covers all study threads. LRU hit baseline samples were46.875ms each; candidate0,0,0,0,15.625ms. This quantization cannot support precise sub-millisecond CPU savings. Process cycle-count medians153,726,581->2,757,060 support reduced CPU work; cycles are not converted to time/frequency. LRU alternating cycle medians84,723,410->58,935,367; CPU samples baseline15.625/31.25ms, candidate15.625ms. Other complete values are retained per repeat; unrelated applications still affect scheduling/frequency.

Separate single traced LRU alternating diagnostic baseline/candidate phase means: Allocation0.694/0.671us; QueueDelay15.768/16.105us; Policy0.176/0.243us; inclusive Source184.222/185.241us, nested Generation85.504/84.332us and Verification98.156/100.336us. Baseline caller verification95.944us; candidate has zero DriverVerification observations. Source now includes the identical extra pinned SHA check and revision-aware generation in **both** variants; it is deliberately different from V1.6.2's source. Do not call current223us exact misses a direct regression against the old147us run. This study measures rescan removal with source/config held constant within A/B. Diagnostic samples include tracing overhead, preemption and overlapping intervals; they are not used for primary ratios and are not additive disjoint CPU costs. No storage time/physical reads were measured.

## Correctness, safety and regression evidence

New11 tests cover independent metadata/expected-digest checks, source-side injected byte/ID/offset/length/hash/revision failures before publication, successful source versus caller pass counts, corrupted expected digest, immutable concurrent lease readers, leased eviction refusal, repeated variable-size/cross-layer loads up to64KiB, deterministic queued+active cancellation, cancellation after verified worker completion before actor commit, same-ID restart, fresh revision replacement and invalid configurations/ID mismatches. All existing cache, budget/read-loop mock, phase timing, fallback, scheduler and shutdown tests remain. A same-ID cancelled reservation remains until drain; stale verified completion is discarded rather than relabeled or cached. No arbitrary provider or generated Python is executed.

Executed final suites: default25 cache tests; optional-file25; validation-study36 (22 unit+14 integration); combined validation-study,tiny-file-io36. Core84 passed/7 ignored; reliability86 passed/8 ignored; frontend6; trusted static evaluator6. Rust formatting, frontend typecheck/bundle, compiled memory-study binary, optional file binary build-only and normal native/helper builds passed. The targeted layout test also passed. Ignored real-model/runtime/registration/failure tests were not run; no model files accessed. Native desktop was not launched or newly interacted with; UI regressions are covered by unchanged source/builds and existing tests, not a new end-to-end observation.

Two initial command attempts used forward slashes in cmd.exe script paths and did not start tests; corrected backslash commands passed. An initial formatting call preceded creation of the newly declared binary and reported that missing source file; after adding it, formatting passed. One later read-only PowerShell preservation probe had a pipeline parse error; corrected probe completed. No Rust assertion or compiled test failed. Full command/log inventory is in TEST_RESULTS.md.

## Limitations, rollback and next single milestone

This capability guarantees verification within the closed, safe-Rust synthetic source/immutable ownership contract. It is not a malicious-code execution boundary, post-verification hardware-bitflip detector, persisted-file authenticity protocol or production model-weight verifier. A real provider needs file/version/quantization identity, trustworthy expected digests, checked offsets and read lifecycle, not just this wrapper's type name. Source/caller pattern checks share the deterministic byte function; these tests validate that defined synthetic pattern, not independent model semantics. No model accuracy, throughput, SSD/NAND traffic or combined4GiB physical-memory result follows. Optimized builds and larger expert sizes could greatly change the measured ratios.

Existing latency_analysis.rs/compare.rs and all file verification remain unchanged. Use baseline rescan mode for rollback; restoring the prior prototype Cargo/lib source from artifacts/v1_6_3-before/source.zip disables the new optional feature without needing to remove new files. Preserve newer work first. Before rebuilds, all three app/helper binaries matched the before hashes and were copied to artifacts/v1_6_3-before/bin. Native/reliability builds produced new executable hashes; backups match originals. No automatic binary rollback or AppData restoration. State SHA remains09B83CD43F4121BB80E50EB4EA18ED16DCCE790F16549F5B9D389EA7B2995250. Retained test file/sentinel not opened, hashed, metadata-probed, altered or deleted.

**Next one proposal: controlled physical cached-read latency decomposition**, not a new caching algorithm. Prepare a new explicit tiny-file path and whole-experiment read/write allowance for separate approval, using existing optional timing to distinguish source validation, queue, allocation and read-API intervals. Preserve baseline integrity and instrument-off speed measurements; keep the old retained file untouched. Acceptance: deterministic bytes/offsets/hashes, bounded payload/queue/read totals, cancellation/drain, no stale data or source-verification skip, bounded logging, and source/API/queue measurements with attribution caveats. Do not infer physical NAND latency from cached API timing; do not flush caches. No such next experiment is implemented, approved or run here. Allocation/policy computation remains too small in these measurements to justify a pool or adaptive scheduler first.
