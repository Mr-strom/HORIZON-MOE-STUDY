# V1.6.1 — tiny file-I/O validation

2 November 2026, Asia/Calcutta. **One explicitly approved tiny cached-file experiment completed.** The original plan below was recorded before implementation/run; actual results and limits follow. Real Qwen inference and generated-Python execution remain unchanged. No follow-up run is authorized or performed.

## Current implementation, inspected before modification

V1.6 Cache owns resident Arc<Vec<u8>> payloads, leased references and reserved pending bytes. It reserves before scheduling, counts queued/active/completed-but-unconsumed work, and only evicts an unleased resident. Cancellation retains reservations until acknowledgement and discards obsolete completed payloads. One/two background workers use bounded input/reply channels; duplicate IDs coalesce. Policies receive only eligible victims; LRU and cumulative frequency are interchangeable. No-cache discards unleased data before the next request. Exact routing never substitutes predictions. Current store generates deterministic bytes in memory; current worker Drop joins finite generation loops. This does not yet establish safe cancellation or bounded shutdown of a Windows file read.

Payload budget excludes channel/map/thread/allocator overhead and OS file cache. Leases may outlive Cache. Wait-one has a2-second receive timeout, but Drop can still join a worker: real blocking I/O requires explicit drain/watchdog handling rather than assuming the synthetic loop guarantee. Existing fifteen tests and V1.6 traces are historical evidence, not physical-I/O results.

## Concrete approval proposal

- Sole data path: `C:\Users\pkuma\projects\HORIZON\artifacts\v1_6_1-physical\experts-1mib.bin`. Checked absent during preparation. Create-new only; fail if it already exists or the path/parent is redirected. No replacement, truncation or automatic retry. Newly created test directory only; no user-selected/model/source/database path.
- Exactly16 synthetic experts, each65,536bytes, total **1,048,576bytes (1MiB)**. Offset expert_index×65536, layer0/index0..15. Byte at local offset j: `(index*17+j)%251`. Expected SHA-256 computed solely in memory before file creation; expected digest: 583fd36bcc001f09ed8d6c9f99d43916cef868471dabc2a32906b3f9680059c6.
- Maximum completed payload writes **1,048,576bytes**, one initial creation only; no rewrite, repair, timestamp/attribute tuning or writeback. Then close writer and reopen read-only, denying concurrent write/delete sharing on Windows for the whole experiment. No write handles in the cache. Metadata and bounded experiment report writes are separate: at most64KiB of reports/sentinel data, excluding ordinary compiler/regression logs.
- **8,388,608bytes (8MiB) maximum cumulative submitted application file-read lengths**, shared by the hash verifier, every policy/cache instance, correctness tests, cancellations, short-read retries and any other experiment read. This is one whole-experiment allowance, never per run/policy. Charge before each API call; track completed bytes separately. Never refund cancelled/failed/short reads, and never read after exhaustion. No buffered read-ahead layer above the counted API. No automatic rerun or follow-up.
- Same **196,608byte (192KiB)** cache+pending payload budget for every policy, at most2 outstanding loads, fixed background workers. No prefetch predictions in policy comparisons. No new adaptive policy enabled.
- Retain the small test file and reports after closing all owned read handles/workers. **No automatic deletion**. This preserves review evidence and avoids a destructive cleanup action. A failed partial creation is retained and blocks rerun pending review/new consent. Cleanup means draining/cancelling/closing owned work, not deleting unrelated files.
- Ordinary user permissions to create/write this new artifact and read it afterward only. No admin, raw disk, new dependency download, OS setting change, unbuffered flags, cache flush, priority boost, GPU or model load.

## Whole-experiment budget proof

| Phase | Maximum submitted reads |
|---|---:|
| One full-file SHA-256 verification, chunked into existing reserved buffers | 1,048,576bytes |
| Three policies × two16-token traces below;32 demands per policy, worst-case all misses | 6,291,456bytes (96×65536) |
| Correctness/cancellation/lease/offset checks, at most12 full-expert read equivalents including their partial calls | 786,432bytes |
| Shared guard margin for bounded short-read/error handling; not extra cases/repeats | 262,144bytes |
| **Hard total across all consumers** | **8,388,608bytes** |

Comparison traces (fresh cache per trace/policy, exactly one pass): phase-change `[0,0,0,0] + [1,2,3] repeated4 times` (16 demands); cyclic `[0,1,2,3,4,5,6,7] repeated2 times` (16 demands). All three policies receive byte-identical traces. Counts are fixed before measurement; do not add repeats to obtain nicer timing. Runtime guard is authoritative even if retries reduce the number of completed planned tests; report partial/failed results rather than increase allowance.

Correctness slot plan: leased resident/no-eviction + pending bound (up to4 expert reads), offset/end-of-file identity (2), queued cancellation (up to2), active cancellation/drain (up to2), restart/late-result rejection (up to2). Faults such as unknown ID/overflow/invalid descriptor are tested in memory and should issue no read. Short-read/error behavior is additionally unit-tested with a bounded trusted mock reader, not by truncating the approved file. Report the actual consumed budget and any skipped slots. A second full-file hash would consume another1MiB and is **not** part of this plan; instead the held read-only deny-write handle and per-result deterministic byte checks preserve provenance during the run.

## Implementation approach recorded before the run

Introduce a narrow store boundary in the standalone cache only; retain the current SyntheticStore behavior/tests. Read approved exact offsets into the already-reserved payload, without a second full-expert staging buffer. Use normal cached, read-only Windows file handles on bounded background workers. All reads (including initial hash) go through the shared precharged budget. Validate lengths/offsets with checked arithmetic and reject unsupported/missing/corrupt records. Capture per-call monotonic duration, completed bytes, queue/wait timing, data verification and cancellation/discard evidence.

Cooperative cancellation checks before admission/each chunk and after completion are required. A synchronous OS read already executing may finish normally: **do not claim cancellation interrupts it immediately**. Keep buffers/reservations alive until it drains; suppress stale delivery. Deterministic diagnostic barriers can demonstrate cancellation requested while a read operation is owned/active, but cannot prove the SSD was busy at that instant. If this buffered file read unexpectedly stalls, use an explicitly owned bounded experiment process/watchdog rather than freeing live buffers or terminating an arbitrary thread. Deadlines/drain behavior must be documented from actual evidence before accepting the backend. No changes to the real inference worker/controller.

Record process I/O counters if available and optional low-rate system disk samples; label missing/too-short sampling windows unavailable. Bound report/log growth; collect operation timings at most for the fixed case count. Monitoring overhead is measured separately and not silently included in a claimed SSD latency. A short cache-warm test may be too brief for meaningful one-second system counters.

## Interpretation and future policy

Keep distinct: accepted demand bytes, submitted file-API lengths, completed file-API bytes, process I/O counters (including non-file operations), machine-wide physical-disk activity, and specifically Horizon-attributable physical SSD bytes (likely unavailable). No logical count is NAND traffic. Creation/hash verification warm Windows cache; no cold-read or device-throughput claim, standby flush, pagefile change or privileged tracing. Small hit-rate differences do not establish model tok/s.

Adaptive ideas reviewed, **not implemented**: bounded frequency decay may adapt to phase shifts but loses stable-hot history; scan-resistant admission may protect hot experts but reject newly useful ones; recency/frequency hybrids add tuning/metadata; cost-aware eviction needs trustworthy miss cost; predictive prefetch spends memory/read budget and can increase wasted traffic. Choose at most **one future candidate: LRU with bounded, periodically decayed demand counts**, tested first in memory against the frozen hot-scan/phase-shift/cyclic traces. Evaluate hits, bytes, evictions, overhead and cases worse than LRU; rollback to plain LRU. No learned prediction, new prefetch or automatic policy sweep here. A concrete future candidate would use saturating8-bit per-expert counts, halve them every16 accepted demands, and choose the lower-count victim among the two oldest unleased residents (LRU for ties). It needs a bounded demand-observation hook; today's victim-only policy interface cannot reconstruct those counts by itself. Test only that fixed candidate against the frozen three V1.6 in-memory traces, recording hits/bytes/evictions/CPU and every regression; keep LRU if gains do not justify added complexity. This is a design hypothesis, not an implemented improvement or permission to run another file test.

## Approval and actual run

The user explicitly approved this single bounded experiment, retaining the file. No additional model, Python execution or file experiment was approved. Before edits, prototype source/Cargo files were archived in artifacts/v1_6_1-before/source.zip and current desktop/helper/state hashes recorded. The existing15 in-memory cache tests passed before changes. Built/tested the optional feature first; --plan printed its limits and confirmed no experimental directory existed. Then invoked scripts/run-approved-tiny-file-io.ps1 exactly once. The owned executable exited0 without watchdog termination. All results below are from that run, not predictions or extra repeats.

Data file retained at the approved exact path:1,048,576bytes. Full-file hash verified once through the shared read budget:583fd36bcc001f09ed8d6c9f99d43916cef868471dabc2a32906b3f9680059c6. No second data/hash pass after the experiment. Each returned expert was also checked against the deterministic pattern. Final exclusive read-only reopen/metadata check succeeded after worker/cache/source drops, confirming release of owned file handles; the file wasn't read again by that check. No automatic deletion, truncation or read-only attribute change. Read-only Windows handles denied a write-open attempt during the experiment; file attributes are distinct from access/share permissions.

Actual source changes:

- crates/horizon-cache-prototype/src/lib.rs: narrow trusted ExpertSource boundary and with_source constructor; buffer allocated only after existing reservation. Synthetic source preserved. Storage failures are propagated independently from cancellation, release reservations and do not publish stale data; load/wait wall-time counters added. No new cache policy or prediction.
- src/read_budget.rs: one atomic precharged read allowance;4096-byte chunked counted-read helper, no refunds after short/error/cancel, mock/atomic/overflow tests.
- src/tiny_file.rs: optional Windows-only fixed-path create-new writer, held read-only file handle, per-read API counters/timing, known-offset checks, hash pass, deterministic diagnostic gates and read-only cleanup. Reads are ordinary cached FileExt::seek_read on bounded worker threads.
- src/bin/tiny_file_io.rs: --plan default versus explicit --run-approved-once, fixed traces/correctness assertions, process I/O snapshots and bounded result serialization. No arbitrary path/model/command input.
- Cargo.toml/lock: optional tiny-file-io feature reuses already installed/cached sha2 and serde_json; Cargo was offline, no dependency download/install or existing package version change.
- scripts/build-tiny-file-io.cmd and run-approved-tiny-file-io.ps1: separate compile/test and one-run launch. PowerShell watchdog waits30s then kills only its owned, childless experiment if necessary; no VM/system settings or unrelated process termination. The timeout branch was not exercised.

This remains a standalone research binary, not a Tauri command or inference backend. ExpertSource implementations are trusted compiled Rust, not arbitrary plugins, and must honor the declared buffer/manifest contract. Cache's payload bound still excludes metadata, allocator rounding/thread stacks and Windows cache. Default tests/normal app startup never create/open the experiment file. Replay is blocked by existing directory and run logs; no replay attempt was made.

Full raw report: artifacts/v1_6_1-physical/results.json; owned stdout/stderr logs are artifacts/v1_6_1-run.stdout.log / .stderr.log. Report+sentinel+stdout/stderr writes totaled8,187bytes<=65,536. Ordinary compilation/source/document/regression logs are outside the instrumented experiment data/report writes. These distinctions do not imply zero other machine SSD activity.

## Actual bounds and I/O accounting

| Measurement | Observed |
|---|---:|
| Data payload writes | 1,048,576bytes |
| Shared data-file submitted lengths | 6,885,376bytes |
| Shared data-file completed bytes | 6,885,376bytes |
| Hard read cap | 8,388,608bytes |
| Unspent allowance (not reused) | 1,503,232bytes |
| Read API calls, including hash and correctness | 1681 |
| Correctness phase submitted/completed | 528,384bytes in129 calls |
| Peak resident+leased+pending payload | 196,608bytes<=192KiB |
| Observed maximum outstanding loads | 2 (queued/active correctness scenario) |
| Process read-counter delta | 6,885,376bytes /1681 operations |
| Process write-counter delta before result JSON/stdout | 1,048,640bytes /17 operations (data plus64-byte sentinel) |
| System-wide physical disk activity | Unavailable in this standalone subsecond run |
| Horizon-attributable physical SSD/NAND bytes | Unavailable |
| Two process-counter snapshot call time total | 75,100ns |
| Experiment elapsed up to result serialization | 275.8666ms |

Process read counters happened to match counted data reads in this isolated process interval, but that does not convert either metric into NAND traffic. Process write snapshot excludes later JSON/stdout writes; report sizes above account for those separately. Metadata/handle operations are not payload reads. No BufReader/read-ahead layer bypasses the shared charge point. All cache instances and initial hash share the same Atomic read allowance. No short reads/errors occurred on the real file; mock tests cover budget consumption on these paths. Completed bytes never exceeded submitted bytes. No corruption or cancellation failure was reported.

## Actual policy comparison

Each row used exactly16 demands and1,048,576 logical demand bytes; caches were fresh per row. Fixed order no-cache, LRU, usage; one pass only. Creation/hash had already warmed the entire file. No speculative prefetch in comparisons. All repeats beyond this approved single pass remain unrun.

| Trace | Policy | Hits/misses | Evictions/discards | Completed file bytes | Elapsed ms | Mean4KiB read API us | Receive wait total ms |
|---|---|---|---:|---:|---:|---:|---:|

| phase-change | no-cache | 0/16 | 15 | 1,048,576 | 40.8768 | 3.480 | 20.7659 |
| cyclic | no-cache | 0/16 | 15 | 1,048,576 | 40.8304 | 3.343 | 20.9613 |
| phase-change | lru | 12/4 | 1 | 262,144 | 25.0927 | 3.205 | 5.4010 |
| cyclic | lru | 0/16 | 13 | 1,048,576 | 41.2154 | 3.494 | 21.0757 |
| phase-change | usage | 3/13 | 10 | 851,968 | 37.2645 | 3.262 | 17.3258 |
| cyclic | usage | 0/16 | 13 | 1,048,576 | 40.9142 | 3.282 | 20.8907 |

No-cache removals are unleased-entry discards; final entry disappears on teardown and isn't an eviction statistic. All comparison traces observed at most1 outstanding load because exact demands were serial; the separate cancellation fixture observed2 (one active multi-chunk load, one queued). This does not measure parallel-device I/O scaling. Payload peaks were64KiB for no-cache and192KiB for LRU/usage. LRU adapted better than cumulative usage on the short phase-change trace (12 versus3 hits), while both thrashed cyclically. These shorter traces differ from V1.6's80-token phase trace; do not conflate12/16 with76/80.

Across the entire run, timed read API calls summed5.7431ms with42us maximum; cache policy rows show means3.205..3.494us per4KiB call. These are cached API durations, including call/timing overhead, not physical SSD service times. Rows include thread creation/join, allocations and extensive deterministic byte validation. Test barriers add controlled waiting only in correctness fixtures, not policy rows. No throughput or statistical speedup inference is justified from a single subsecond pass. Peak working set/private commit were not newly measured; payload accounting is not total memory accounting.

## Correctness, cancellation and cleanup actually verified

Four recorded assertion groups passed:

1. Hold two expert leases, admit a third pending buffer and reach exactly192KiB. A fourth demand backpressures while pending, then refuses when all three are leased. Releasing one lease permits exact replacement; remaining leased bytes are unchanged. Reservations cover pending allocation before scheduling.
2. Correct IDs/offsets for the final expert and another distant expert; every byte matches. Unknown ID is rejected without any file read.
3. A single worker pauses after the first4KiB chunk of expert8 while expert9 is queued. Cancel both (repeat cancellation on9); reserved bytes remain until drain. Expert9 issues zero file bytes; expert8 completes only4KiB then stops. Neither lease becomes visible; pending/resident payload returns to zero.
4. Pause expert10 after all64KiB have been read but before actor commit; cancellation discards it without publication. Drain releases reservation; a fresh exact request reloads the correct bytes successfully.

These establish cancellation of an **active multi-chunk load** and safe completion/drain, not forced interruption of an executing kernel ReadFile. The barriers deliberately occur after completed chunks; there is no proof that an OS call was active at the instant of cancellation. Buffers/reservations stay owned until completion. No CancelSynchronousIo/CancelIoEx/TerminateThread or cache bypass was used. [Rust FileExt](https://doc.rust-lang.org/std/os/windows/fs/trait.FileExt.html) documents positioned reads and possible short returns; [Microsoft cancellation documentation](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelsynchronousio) explains why cancellation can race normal completion and must be drained. Those API facts are not claims that this prototype invoked OS cancellation.

All workers joined, caches drained, final exclusive read-only reopen succeeded and the owned process exited0. Watchdog forced termination, kernel-stalled reads, process crashes, true hardware short/error reads and broad concurrent access were not injected. Storage error/restart, EOF/short reads, budget exhaustion, concurrent precharge and overflow were tested in memory without modifying the real test file. No model file, chat or registry path was opened by the experiment.

## Regression, preservation and next question

Feature and default cache suites each passed21 tests (7 unit +14 integration); this includes all previous15 plus five budget/read-loop tests and one storage-error/restart test with three error subcases. Six frontend checks and six trusted evaluator utility tests passed. Cargo formatting passed. No generated Python, model generation or follow-up file experiment occurred. Current state.json and all three known-good desktop/inference/fixture executables remained byte-identical to before the milestone. Original C/D transcripts are retained unexecuted. Existing whole source/binary rollback bundles remain untouched; new source-before archive supports reversing this standalone prototype change. Normal native builds and full84/86 core suites were not rerun for this standalone-only change, avoiding replacement of preserved application binaries; previous results remain historical, not new passes.

The bounded, cached-file data/lease/cancellation contract worked for the approved tiny workload. Full SSD attribution, actual device latency, prompt quality and sparse-kernel correctness remain unverified. The remaining8MiB allowance is not permission for another run.

**Next bottleneck question:** separate byte-verification, allocation, scheduling and driver costs from cached-read time. Only5.7431ms of275.8666ms run elapsed was inside timed read APIs; this test was dominated by other work/cache effects and cannot expose cold SSD throughput. Profile these costs in memory before proposing another physical run. The one future adaptive candidate above should likewise be evaluated first in memory against frozen LRU baselines; no new policy or prefetch has been implemented. A larger file/model, cache flushing or broader sweep is not justified by this result.

Rollback: restore artifacts/v1_6_1-before/source.zip's prototype/Cargo files as a matching source set after preserving newer work; do not overwrite AppData/models or delete the retained test file automatically. Existing application executables are unchanged. A future physical run needs a new exact path/budget/approval, not removal of this experiment's sentinel.
