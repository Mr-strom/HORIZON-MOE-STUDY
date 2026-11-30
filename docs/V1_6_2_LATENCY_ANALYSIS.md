# V1.6.2 — latency instrumentation and in-memory analysis

2 November 2026, Asia/Calcutta. Plan recorded before instrumentation; handoff finalized3 November 2026. No new physical-I/O run is authorized. Retained experts-1mib.bin will not be opened, hashed, modified or cleaned up. Only existing JSON/report evidence is read. Qwen's backend, IPC, Job Objects, chats and application commands remain unchanged.

Current lifecycle: request validates manifest, optionally purges no-cache entries, checks resident/pending maps, makes room through unleased policy victims, reserves bytes, enqueues. A worker receives, checks cancellation, allocates/zero-fills Vec, calls source (synthetic generation or cached-file reads plus pattern verification), wraps the buffer in Arc and sends completion. Actor receives, retires reservation, discards cancelled/error data or publishes resident entry. Lease clones the read-only Arc and release decrements it. Exact helper waits for completion before leasing. Cancellation marks a token; no buffer/reservation is freed until completion/drain. All previous byte/queue limits remain authoritative.

Existing counters before changes: request/actor-completion inclusive controller wall ns; allocation+source+assembly load wall ns; blocking receive wall ns; file API cumulative/max duration and bytes in V1.6.1 report. Queue, allocation, verification, lease and dispatch breakdowns did not exist. Do not reconstruct them by subtracting unmatched aggregate elapsed intervals.

Design: optional timing attached at cache construction only, disabled by default; monotonic Instant, fixed26-stage aggregates with65-bin power-of-two nanosecond histograms. Count/total/mean/max always available; p50/p95 bucket ranges only at count>=20. Histograms use all observations, not an unbounded event log. Bucket widths are coarse, not precise percentiles. Snapshot after workers and leases drain. Timing metadata is outside the payload-only byte cap and will be reported separately.

Inclusive metrics: request; admission (policy nested); source (generation/API/verification nested); actor completion (cancel cleanup nested); exact hit/miss helper; submitted-load-to-resident; lease lifetime; cancellation-to-retirement. These must not be summed as exclusive work. Queue delay starts just before send and ends at worker receipt, including send/scheduling; delivery delay spans ready-to-send through actor receive, overlapping publication. Worker dispatch/allocation/source/Arc assembly are sequential, but recording overhead and scheduler preemption remain outside or inside different intervals. Blocking receive includes work on another thread and is not additive to it. Lease release records Arc decrement/deallocation, not whole lifetime. No payload copy stage exists: Vec moves into Arc without copying its buffer.

Evaluation plan: fixed verified in-memory sources, LRU and unchanged cumulative usage; hit-heavy, alternating misses, phase-change, cyclic, bounded concurrent batches and deterministic pending cancellation. Paired instrumentation-off/on repeats with alternating order; same bytes/routes/cancellation outcomes. Record overhead/noise, source versus queue timing and allocation/verification costs. No adaptive policy or performance optimization implemented. Preserve before-source and current application/state hashes. Results and exact tests will be appended after execution.

## Implemented instrumentation and phase definitions

Changes are confined to the standalone cache crate and research scripts. timing.rs supplies26 fixed aggregates, each with count/total/max and65 logarithmic histogram counters. sizeof(Timing) is14,144bytes of metric storage (plus Arc allocator/header); no growing event list or payload copy. Default constructors attach None. New per-job timestamps and lease metadata are bounded by existing limits and are not charged as expert payload; the payload cap still excludes metadata/stacks/allocator/OS cache. Optional tracing is selected when constructing the cache and cannot be switched inconsistently while its workers run. Existing V1.6.1 coarse timers remain enabled in both comparison modes.

lib.rs adds timed construction, stage scopes and per-job monotonic stamps; leases explicitly release their Arc under a release timer. Source::load_traced defaults to the old trusted load function; SyntheticStore optionally times generation. Existing cancellation/error/budget semantics remain. tiny_file.rs has optional API/verification hooks that **compiled but were not exercised against a file**. They do not authorize reopening the retained file. latency_analysis.rs compiles only the memory source for its recorded command, fills deterministic bytes and verifies them before publication; the driver also does the same full-byte check after every successful lease, matching the redundant checks in the earlier file driver. Neither candidate source nor the benchmark opens a file/model/network connection.

| Stage | Definition / overlap |
|---|---|
| Lookup | Two map subspans per accepted request: manifest, then resident/pending lookup. Mean is per subspan, not whole request |
| Request | Inclusive public request call, including map work, admission, send and stats |
| Admission | Make-room/reservation work; no-cache purge is an additional span. Includes candidate collection/removal and nested Policy |
| Policy | Only victim selection; excludes candidate construction and eviction/deallocation |
| Enqueue | Submission-call interval; may overlap QueueDelay when worker wakes before send returns |
| QueueDelay | Just-before-send to worker receipt; includes send and OS scheduling, not pure channel occupancy |
| Dispatch | Worker receipt bookkeeping/cancellation decision before allocating |
| Allocation | Vec allocation plus zero initialization, combined; allocator versus zero-fill not isolated |
| Source | Inclusive source call; contains generation or file API/helper work and integrity verification, plus any diagnostic barrier |
| Generation | In-memory deterministic byte construction, not physical storage |
| FileApi | Actual positioned read interval, using the previous timer when applicable; no observations in this milestone |
| Verification | Full source-side pattern validation before publishing valid data |
| Assembly | Result checks/Arc wrapping, or disposing a cancelled/failed buffer. No expert-payload copy; moves preserve the Vec buffer |
| Publication | Worker send call, possibly blocking/scheduling; overlaps ready-to-receive |
| DeliveryDelay | Ready-before-send timestamp to actor receive; includes send/queue/scheduling |
| Completion | Actor reservation retirement, errors/cancellation or resident insertion; inclusive of cleanup/counters |
| MissReady | Admission-start through successful resident insertion; includes admission/source/delivery/actor work |
| HitExact / MissExact | Inclusive serial exact helper through successful lease; concurrent request/drain workload has no Exact observations |
| LeaseAcquire | Lease attempt, including failed attempts; Arc reference acquisition on success |
| LeaseRelease | Explicit payload Arc decrement/deallocation; trace-Arc destruction afterwards is outside this span |
| LeaseLifetime | Inclusive hold time, includes driver work, not additive to acquisition/release |
| CancelSignal | Explicit cancel call, including repeated idempotent calls |
| CancelCleanup | Actor cancelled-result discard after reservation removal; worker buffer disposal is Assembly |
| CancelLatency | First explicit cancel mark to actor retirement/discard; includes pending source/queue/drain |
| DriverVerification | Caller full-byte validation after exact/lease returns; outside pipeline Exact timing |

Implicit prefetch/drop cancellation keeps its safety behavior; only explicit cancel calls establish CancelLatency timestamps. Worker storage failure and receive-timeout paths retain prior behavior. Metrics do not create a hard deadline or prove kernel cancellation. Atomic relaxed snapshot fields are consistent after drain/join; live snapshots are approximate. Publication may finish recording after receive, so summaries are taken after cache/worker teardown and lease release.

Counts, total, mean and maximum are direct monotonic wall observations, including preemption and probe cost. Histogram percentiles are **bucket intervals**, not exact percentiles: e.g. [65536,131071]ns. They are withheld below20 samples; neither20 samples nor five repetitions gives a strong tail guarantee. No saturation/overflow, absent phase or low-sample percentile is replaced with an invented zero reading. The sums are not a disjoint timeline: Source contains children, Admission contains Policy, Exact contains stages, publication/delivery overlap and workers can run concurrently. Do not sum the table into run elapsed or subtract intervals with different populations.

## Fixed synthetic runs and reproducibility

Command: scripts/analyze-cache-latency.cmd, offline/two compilation jobs. New latency-analysis feature enables only already cached serde_json; not tiny-file-io. Fixed4096byte experts,8 IDs, three-expert12,288byte budget except alternating (one-expert4096byte budget to force misses). At most2 outstanding jobs/2 workers; cancellation fixture uses1 worker to make a queued job deterministic. No changes to LRU or cumulative frequency. Five pairs per workload/policy alternate off/on order.120 final rows;222,094byte JSONL, capped at1MiB by driver and checked on review. Each row is capped at16KiB. Source/driver always validate the same bytes regardless of tracing. Only report/ordinary build I/O occurred, no expert-file reads.

Workloads:501 references to0 (one miss +500 hits);80 alternating0/1 misses;20 old-hot0 then [1,2,3]×20;0..7×10 cyclic;20 two-request batches spanning8 experts; one deterministic active/queued cancellation plus clean restart. Cancellation's in-memory barrier deliberately pauses an active source after generation and before delivery; no OS/file cancellation assertion. Its timing is controlled-wait combined and is excluded from overhead/bottleneck interpretation. Concurrent batch client timing measures submit+drain, excluding lease acquisition/driver checking; serial timing sums exact calls. All rows drain outstanding work, validate returned bytes and check payload/queue bounds. Trace-independent counters match all repeats/on/off modes.

An initial120-row run is retained as v1_6_2-latency-initial.jsonl. Before final measurements, the Assembly scope was corrected to include explicit disposal of cancelled buffers, and a lifetime/consistency test was added. Final results are v1_6_2-latency.jsonl and v1_6_2-summary.json. No preliminary result was substituted for a final observation. All final workload elapsed intervals summed1.9306876seconds, excluding build, output serialization and reporting. Profile is unoptimized prototype dev; optimized Rust/real CPU kernels may differ substantially.

### Tracing-off / full tracing comparison

Values are medians of five rows; overhead is median of the five **paired** percent differences, so it need not equal the ratio of the displayed medians. Pipeline timing excludes driver verification and lease release for serial cases; total row wall time includes them and worker teardown. The baseline is the new code with optional phase tracing disabled, **not** the pre-V1.6.2 binary: dormant metadata/branch overhead relative to the previous version was not separately isolated.

| Workload | Policy | Hits/misses | Off pipeline us | On pipeline us | Median paired overhead |
|---|---|---|---:|---:|---:|
| hits | lru | 500/1 | 525.400 | 849.800 | 63.45% |
| hits | usage | 500/1 | 520.700 | 826.800 | 65.62% |
| alternating | lru | 0/80 | 11555.100 | 11804.100 | 2.17% |
| alternating | usage | 0/80 | 11526.800 | 11738.600 | 1.92% |
| phase | lru | 76/4 | 667.000 | 737.100 | 11.85% |
| phase | usage | 19/61 | 8957.200 | 9125.400 | 1.46% |
| cyclic | lru | 0/80 | 11695.700 | 11821.900 | 1.54% |
| cyclic | usage | 0/80 | 11648.200 | 11855.500 | 0.24% |
| bounded_batch | lru | 0/40 | 3117.900 | 3019.800 | -3.15% |
| bounded_batch | usage | 0/40 | 3045.300 | 3084.300 | 3.39% |
| cancellation | lru | 0/3 | 720.300 | 718.300 | 0.68% |
| cancellation | usage | 0/3 | 717.000 | 720.800 | -0.21% |

Full tracing is **not low relative overhead on hits**: roughly0.65us amortized difference per call in the hit-heavy LRU row (one warmup miss included), median paired63.45%; paired range54.85..98.43%. Usage-hit paired overhead65.62% (35.51..70.69%). Many tiny clock/atomic/Arc operations distort the sub-microsecond path. Keep this opt-in diagnostic mode disabled for speed measurements; do not claim tracing is free or subtract this rough difference from individual samples.

Miss-heavy LRU paired overhead was2.17% (0.60..2.96%); usage1.92% (-1.16..3.22%). Batch/cancellation jitter crosses zero; negative overhead is noise/scheduling, not a tracing optimization. Cancellation rows have deliberate barriers and are not valid overhead estimators. Total row elapsed is heavily affected by driver full-byte checks, so pipeline comparison is more informative about probe overhead. Per-stage clock granularity and atomic overhead can dominate Policy, Dispatch and Release; those numbers are useful order-of-magnitude observations only. Sampling fewer hit probes could lower cost, but would require separate design/testing; not silently enabled in these measurements.

### Measured breakdown: alternating misses, LRU

Medians across five traced row means,80 source loads/misses per row; Policy79 (no eviction on first fill); Lookup160 subspans. All durations below are **wall time**, not measured thread CPU time.

| Phase | Median mean us | Relation |
|---|---:|---|
| MissExact | 147.336 | inclusive |
| MissReady | 145.514 | inclusive |
| QueueDelay | 11.162 | see definitions / overlaps above |
| Dispatch | 0.076 | see definitions / overlaps above |
| Allocation | 0.468 | see definitions / overlaps above |
| Source | 119.505 | inclusive |
| Generation | 43.002 | see definitions / overlaps above |
| Verification | 76.264 | see definitions / overlaps above |
| Assembly | 0.268 | see definitions / overlaps above |
| Publication | 3.301 | see definitions / overlaps above |
| DeliveryDelay | 8.453 | see definitions / overlaps above |
| Completion | 1.939 | see definitions / overlaps above |
| Admission | 2.953 | inclusive |
| Policy | 0.168 | see definitions / overlaps above |
| Lookup | 0.177 | see definitions / overlaps above |
| Enqueue | 3.794 | see definitions / overlaps above |
| LeaseAcquire | 0.193 | see definitions / overlaps above |
| LeaseRelease | 0.061 | see definitions / overlaps above |
| DriverVerification | 79.231 | see definitions / overlaps above |

An exact miss averaged about147.336us: queue interval11.162us (~7.6% of inclusive miss) and verified synthetic source119.505us (~81.1%). Source generation43.002us and source verification76.264us are sequential children; their recording/dispatch bookkeeping leaves a small unassigned residual. Delivery8.453us overlaps publication3.301us; do not add both. Allocation0.468us and Policy0.168us are small relative to this miss. Driver verification adds another79.231us after the miss returns, and also runs after every hit; it is outside147.336us. This is an in-memory generated/verified source, **not a measurement of SSD source time**.

Example histogram ranges from the middle LRU alternating row: MissExact p50/p95[131072,262143]ns; Source[65536,131071]ns; QueueDelay[8192,16383]ns; Verification[65536,131071]ns; Allocation p50[256,511], p95[512,1023]ns. These are coarse buckets from80 observations, not exact147us or76us tail guarantees. Complete ranges, counts, means/min/max across repeats are in the summary. Small-count hit-row source and cancellation phases correctly withhold percentiles.

LRU/usage alternating victim selection means0.168/0.170us at one/three eligible residents; no defensible significant policy-compute latency difference. Phase-changing **miss counts**, however, differ76/4 versus19/61, reproducing old policy weakness. Both cyclic policies have0/80 hits. A frequency policy can increase source work without its victim function itself being expensive. Results at these tiny victim counts do not establish cost for large real expert sets.

## Existing physical-I/O evidence — no rerun

V1.6.1 directly recorded6,885,376 submitted/completed data bytes,1681 API calls,5.7431ms sum API duration,42us maximum API duration and275.8666ms full run to serialization; source-load/receive/controller aggregate intervals and individual policy elapsed were also recorded. It did **not** record queue, allocation, verification, publication or lease phase times. Do not label the unassigned270ms as validation or allocation, and do not transfer this4KiB synthetic breakdown onto that64KiB file workload. Its creation/hash warmed Windows cache; system/Horizon-attributed SSD bytes and device service time were unavailable. The new optional FileApi/Verification hooks require a separately approved new file run to validate those actual paths and compare them with allocation/queue phases. The old file, sentinel and original JSON report remain untouched.

## Ranked priorities and one future candidate

1. **Redundant full-byte verification in the research driver.** Directly measured about79us per lease, even on cache hits, plus mandatory source verification about76us per loaded4KiB. Largest avoidable test-harness overhead; not a reason to remove source/file integrity checks or report a product-inference speedup.
2. **Source generation/validation work.** About119.5us/miss; here it is synthetic CPU loops, not model loading or disk bandwidth. Investigate optimized-profile behavior before extrapolation. Keep correctness gating.
3. **Queue/delivery/controller scheduling.** About11.2us submit-to-worker and8.5us ready-to-receive; intervals include scheduler/send costs. Two-worker batches demonstrate bounded work, not compute/I/O overlap or a new scheduler win. Their jitter prevents precise overhead claims.
4. **Allocation reuse:**4KiB allocation+zeroing about0.47us here; too small to justify adding a pool now. Much larger buffers could change this ranking; pooling would need free/leased/pending buffers in one budget and cancellation tests.
5. **Policy code/lower controller cost:** victim selection ~0.17us, Admission~2.95us, nested/instrumented. Keeping LRU avoids the demonstrated stale-frequency miss penalty. No evidence justifies adaptive-policy complexity as the first latency optimization.
6. **Compute/I/O overlap:** no model kernel exists in this prototype. Cannot evaluate it from CPU-generated bytes or equate two synthetic workers with a faster MoE decoder.

**Choose one future A/B only:** eliminate the *redundant caller rescan* of already verified immutable synthetic payloads in the benchmark driver. Baseline keeps full per-lease scans; candidate retains mandatory full source-side verification before admission, checks ID/size and immutable ownership on every lease, and tests corruption rejection before publication. This proposal changes only the trusted synthetic research driver, not Horizon Chat, generic unchecked sources, real-file verification, model hashing or kernel inputs. No candidate is implemented or run in V1.6.2. No new physical reads are needed.

Acceptance for that separately scoped experiment: fixed current workloads/policies/budgets,4096byte sources, five alternating-order pairs with phase tracing disabled for speed; identical routes/hits/misses/completed bytes/cancellation outcomes; every fully admitted source load still verified; injected malformed source data rejected; all current tests and lease/drop/budget invariants pass; no new buffers/log growth/leaked workers. Require at least20% median total-row wall improvement on hit-heavy workloads, no>5% median regression of the comparable pipeline intervals on miss workloads, and report every pair/noise range. Use enabled tracing only to confirm stage populations, not to claim speed. If gates fail, keep the original full-rescan driver. Gains would describe test-harness efficiency, **not real inference throughput**.

## Future model relevance — extrapolation only

Real sparse experts may be orders of magnitude larger than4KiB. Allocation/zeroing, alignment, verification/hash and CPU-kernel repacking can scale with size; pooled buffers consume budget even when idle and must account for outstanding leases/reads. Current sizes are capped64KiB; no larger payload/model experiment was run. Required logical miss traffic is routed miss bytes per token, while achievable physical throughput depends on file cache, storage bandwidth/latency, alignment, queue depth and shared OS activity. No Windows cache flush or commit cap solves attribution.

Real routes activate several experts/layers, may be predictable or shift suddenly, and cannot be replaced by predictions for a better hit rate. Exact fallback and byte correctness must remain. Shared trunk, expert cache, staging, KV/context, activations, quantization scratch, desktop/WebView and OS caches need separate measurement; this prototype does not enforce a combined4GiB physical limit. Larger contexts change KV costs independent of cache hits. Real CPU matmul/attention can dominate source/controller costs and may overlap some loading only with explicit kernel/route synchronization. No compute engine was added here.

Model accuracy requires unchanged exact expert selection/quantization and resident-reference logit/coding parity. This synthetic task exercises memory/lifetime/timing contracts, not coding intelligence, routing quality, physical SSD behavior or10B–30B feasibility.

## Validation, preservation and limitations

Twenty-five cache tests passed in default and optional-file configurations (11 unit +14 integration). New tests cover low-sample percentile suppression, histogram bounds/saturation, disabled collection, and timed-pipeline/weak-reference lease cleanup. All prior budget/cancellation/error tests pass.120 final rows passed automated consistency checks: counters identical on/off/repeats, source children bounded by source inclusive time, serial queue+source bounded by inclusive miss, expected lease-release and cancellation counts, zero outstanding work and byte/queue bounds. Histogram occupancy is fixed and logs capped. This validates owned lifetime/accounting; it is not a universal Windows allocator/handle leak proof.

Core Rust library21 tests, frontend6 checks and trusted evaluator6 tests passed; no model generation or untrusted-code execution. Core full84/86 integration suites/native desktop build were not rerun because app/inference source and dependencies are unchanged; prior passes remain historical. Current application/state hash preservation is recorded separately. No native UI latency claim. Exact commands/files and rollback are in TEST_RESULTS.md. Restore the preserved prototype/Cargo source archive after preserving newer work to undo instrumentation; don't replace AppData or alter/delete the retained file.
