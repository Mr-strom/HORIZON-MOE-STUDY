# V1.6.4 — file-path latency experiment preparation

4 November 2026, Asia/Calcutta. **One newly approved retained-file experiment completed.** The scope/method below were recorded before approval; actual results follow. User explicitly answered “Approve this one bounded run.” No prior approval was reused. Counted data reads7,344,128bytes<=8,388,608, data writes0, both SHA checks match, all integrity/cancellation/lease/cleanup assertions passed. These are buffered cache-likely file-path measurements, **not verified physical SSD latency or inference results**. No follow-up run is authorized or performed.

## Preserved architecture and actual changes

Inspected AGENTS.md, V1.6/V1.6.1/V1.6.2/V1.6.3 reports, memory accounting, TEST_RESULTS, current cache/sources/tracing, read-budget helper, original worker and test/launch scripts. The cache reserves resident+leased+queued/active/completed-pending bytes before allocation, excludes leased victims, dispatches through bounded fixed workers and only publishes successful complete loads. Cancellation retains reservations until drain and suppresses late results. Exact routing remains authoritative. No policy/scheduler/lease changes or Qwen/desktop/core modifications.

- New opt-in `file-latency` feature, fixed `file_latency` binary and pure `file_latency_plan` geometry module. Original and V1.6.3 synthetic paths remain available; this experiment uses **generic Cache + FileSource + LRU with the original full caller rescan**, never VerifiedSyntheticCache/VerifiedLease. Merely enabling other crate features does not select them.
- `tiny_file.rs`: new explicit `open_retained` factory (read-only, deny-write/delete sharing, reparse/length checks, never creates/replaces data), held-handle metadata report, bounded pattern-check/successful-byte/failure counters. Existing per-read timing/pattern checks/read charging remain. Original create_once and hash semantics retained; no automatic caller selects the new factory.
- New build-only and separately gated one-run scripts. New bounded JSON analysis script reads only owned reports. Existing fixed file experiment and synthetic optimization sources preserved in `artifacts/v1_6_4-before/source.zip`; original main/helper/tiny-file/study binaries backed up under before/bin with before hashes. No Git repository or automatic destructive rollback.

Default/unknown arguments and --plan print constants/path strings only; they do not call FileSource or touch its path. --memory uses only generated memory bytes. Only --run-approved-v1-6-4-once enters retained-file code; a trusted operator must have obtained the new approval first. The flag/sentinel is not cryptographic proof of consent and is never exposed to Chat/UI/model output. No arbitrary executable, source, path, arguments or network endpoint is accepted.

## Exact recorded scope, subsequently approved

**Read only:** `C:\Users\pkuma\projects\HORIZON\artifacts\v1_6_1-physical\experts-1mib.bin`.

Expected length1,048,576bytes;16 experts x65,536bytes, layer0/index0..15, offset=index*65536. Expected SHA-256 `583fd36bcc001f09ed8d6c9f99d43916cef868471dabc2a32906b3f9680059c6` was historical provenance during preparation and was subsequently verified before/after the approved run. A missing/redirected/wrong-size/hash-mismatched file fails; there is no replacement-file fallback. No model or chat file is opened by the experiment.

**Data writes:0. Maximum cumulative submitted data-read lengths:8,388,608bytes (8MiB) for the entire invocation.** One shared atomic ReadBudget charges before every actual seek_read, including both hash passes, all cases, cancellation, partial/failed calls and internal short-read attempts. Never refund. Exhaustion fails before another API call. Reports/builds are ordinary separate filesystem activity, not data-file reads or physical-NAND accounting.

| Fixed phase | Planned submitted reads without short/error reads |
|---|---:|
| Initial whole-file SHA,4KiB counted chunks |1,048,576bytes|
|32 repeated ID0 requests, one trace-off/on pair;1 miss each |131,072bytes|
| Phase `[0,0,0,0]+[1,2,3]x4`,16 demands;4 misses/mode |524,288bytes|
| Cyclic0..7x3,24 demands;24 misses/mode |3,145,728bytes|
| Four two-ID batches `[0,1]...[6,7]`,8 demands;8 misses/mode |1,048,576bytes|
| Lease/pending byte-bound check,4 full loads |262,144bytes|
| Active load gated after4KiB plus queued cancellation |4,096bytes; queued0|
| Full-read cancellation before publication plus clean reload |131,072bytes|
| Final whole-file SHA through the same allowance |1,048,576bytes|
| **Expected complete run** |**7,344,128bytes**|
| Shared guard margin for internal short-read attempts; not more cases |1,044,480bytes|
| **Hard cap** |**8,388,608bytes**|

Expected normal API calls1793, each at most4KiB. No file warmup or repeated statistical trials; the mandatory prehash itself warms all1MiB. Exactly one trace-off/on pair per case; order off/on for hits/cyclic, on/off for phase/batch. Both modes use identical cache/source/caller validation. No optimization candidate, usage-policy sweep, no-cache sweep, prefetch or later experiment is included. Unexpected submitted totals (e.g. short-read retry), integrity/I/O/quota errors or assertions fail the attempt rather than silently expanding it. The shared cap still bounds any internal attempts before that failure. No process rerun to complete missing cases or consume margin.

**Resource bounds:**192KiB resident+leased+reserved pending payload, at most two outstanding jobs and two fixed background threads (one for deterministic cancellation cases). Outstanding includes completions waiting for the actor, not just executing reads. Two workers bound concurrent read API calls, but peak simultaneous kernel calls/storage overlap is not directly measured. Hashing uses one4KiB stack buffer with no active cache. Optional Timing storage14,144bytes plus Arc/allocator, fixed16-entry source metadata, bounded32-request sample arrays and eight row reports are additional overhead, not part of the192KiB payload cap. OS file cache, process code/stacks/allocator and report buffers remain outside that bound. Process private commit/WS/peak WS and system available RAM are separately observed; no full-process/combined4GiB cap or expected exact physical-memory footprint is asserted.

**Writes and permissions:** no write handle to the data file and no attribute/timestamp/cache tuning. Runtime reports only in `C:\Users\pkuma\projects\HORIZON\artifacts\v1_6_4-file-latency\`, plus `artifacts\v1_6_4-run.stdout.log` / .stderr.log. Total experiment+analysis report/sentinel/log content<=262,144bytes (256KiB). Runtime portion<=128KiB: result JSON<=112KiB, best-effort read-budget receipt<=1KiB, marker<1KiB, fixed bounded stdout/error/panic messages<8KiB. One derived analysis JSON under artifacts/v1_6_4-file-summary.json<=64KiB and optional redirected analysis stdout<=64KiB use the remaining128KiB. No derived-report overwrite/repeated execution. Report writes do not bound filesystem metadata, journaling, paging or other applications' physical writes. Build/preparation logs and normal source/documentation edits are separate from this experiment's reporting allowance. Ordinary read permission on the retained file and create/write permission on these new artifact paths only; no admin/install/driver/OS changes.

**Cleanup:** drain/drop cache, release all leases, join workers, close source/read handles; final read-only exclusive reopen/length query (no data read) checks handle release. Keep the unchanged old data and all new reports. No deletion, old-sentinel removal, repair, automatic retry or replacement. A new create-only report directory/attempt marker blocks replay. A30-second launcher watchdog can kill only its directly owned fixed childless experiment process, then wait up to10seconds. This branch is not yet exercised; it does not kill arbitrary PIDs or interrupt an individual kernel read. On normal error/unwind a best-effort bounded receipt records consumed reads/last phase; forced process kill cannot run destructors and may leave only the attempt marker/partial report. That is an incomplete attempt requiring review/new approval, not permission to retry.

## Measurement methodology and stage definitions

All wall timing uses monotonic Instant. Full phase tracing stays disabled by default and is selected only for four diagnostic rows and controlled correctness cases. Metrics use the existing26-stage fixed histograms, count/total/max and coarse power-of-two p50/p95 buckets only for N>=20. No event log or full payload copy is added. Direct caller latency arrays are bounded32/request class; nearest-rank p50/p95 withheld below20. With only one file pair per case, there are no reliable run-level confidence intervals or repeated-run speedup claims.

| Requested component | Actual timing / interpretation |
|---|---|
| Lookup | Two manifest/resident-pending map subspans per request; not entire Request |
| Admission / eviction | Admission includes make-room/candidate removal and nested victim Policy; includes deallocation as it occurs |
| Queue wait | Just-before-send to worker receipt, including channel/send/OS scheduling; cannot isolate pure queue occupancy |
| Worker scheduling | Dispatch after receipt times bookkeeping/cancel decision; actual scheduler CPU/context-switch cost unavailable |
| Buffer acquisition | Allocation plus zero initialization; not allocator-only and no pool/copy stage |
| File API | Each4KiB seek_read interval, existing clock stops before histogram recording; includes filesystem/cache/blocking/preemption, never proven SSD latency |
| Source integrity | Full per-expert pattern check before source success; always enabled. Source includes reads/checks/helpers. Per-expert SHA is not added |
| Whole-file SHA | Pre/post separately timed inclusive full-file read+hash+helper wall; exclusive SHA CPU/update cost not isolated |
| Result publication | Worker send call plus separate overlapping ready-to-actor DeliveryDelay; never add both blindly |
| Caller access | Exact hit/miss through lease plus additional full caller pattern scan/lease release; DriverVerification remains enabled |
| Cancellation / cleanup | Signal, signal-to-retirement, actor discard and worker Assembly disposal; deliberate gates separated from performance rows |

Caller_wall covers the loop including caller rescans/sample bookkeeping, excluding worker construction/teardown, serialization and process observation calls. Pipeline sums serial exact calls excluding caller scan; batches measure submit+drain, so their scope differs. Row_including_setup_teardown additionally includes cache construction/join. Leaf FileApi/Verification spans are measured wall, not exclusive CPU time. Source contains both; Request/Admission/Policy/Exact and lease lifetime overlap other stages. Parent-minus-child residuals, if displayed, are unclassified helper/probe/preemption time, not a new measured phase. Snapshots follow full drain/join/lease release. Do not add all stages into total elapsed.

GetProcessIoCounters, GetProcessMemoryInfo and GlobalMemoryStatusEx sample only the owned research process/system, before/after each case and run. Each sample records observation cost outside caller/pipeline timing. Private commit != WS; peak WS is the process peak up to observation, while max sampled private commit may miss transient peaks; final serialization can add memory afterward. System available memory is affected by other applications. Fault counts combine soft/hard, not disk traffic. Live job memory/desktop/WebView accounting is not involved in this standalone tool.

## Memory-only calibration actually executed

Build/test and --memory branches do not instantiate FileSource or probe the retained file. Fixed64KiB generated experts, same192KiB cache and cases, source pattern validation and retained caller scan, two workers/max2 jobs. Five alternating off/on pairs per case, one excluded warmup pair/case:40 recorded rows, eight excluded warmup rows. Primary calibration excludes overlapping regression/build commands. An initial calibration overlapped regression work; it is preserved as `v1_6_4-memory-initial-concurrent.jsonl` and not used for the final estimates. The second run addressed that measurement concern, not a failed performance acceptance threshold. It is still subject to ordinary background Windows activity.

Final `artifacts/v1_6_4-memory.jsonl` / memory-summary.json: all40 rows validated identical routes/hits/misses/transfers/bounds, mandatory source and caller scans, no FileApi observations, zero failures/outstanding. Raw94,003bytes; summed caller loop intervals1.6391188seconds (excludes warmup/build/serialization). Exact command outcomes are recorded in TEST_RESULTS.

| Memory case | Median off/on pipeline us | Median paired pipeline overhead | Five paired range % | Median paired caller-wall overhead |
|---|---:|---:|---|---:|
| hits |2045.700 /2058.300|0.62%|0.04..0.85|0.29%|
| phase |7886.100 /8027.400|0.44%|-7.83..9.98|1.09%|
| cyclic |47495.800 /47721.300|1.08%|-4.30..2.93|0.86%|
| batch |8032.600 /8019.200|1.35%|-1.44..8.47|0.35%|

Ratios are paired medians, not ratios of displayed medians. Negative values are scheduling/noise, not a tracing optimization. In the hit case, median exact-hit mean825.806ns off versus1525.806ns on (~85% increase); full-row source/caller validation masks this substantial tiny-path probe overhead. Phase hit means1141.667/1766.667ns, with only12 hits/row. Do not claim universal1% overhead. Memory calibration includes no per-read FileApi histogram calls, so it cannot quantify those extra probes on a real file. Existing coarse per-read clocks/counters remain active even with full tracing off. File measurements require new approval and cannot be inferred from this table.

## Approval, execution and actual measurements

Fresh approval was obtained after publishing this concrete plan and passing preparation checks. Before launch, executable/script hashes matched the prepared fingerprints. `powershell.exe -NoProfile -File ...` was refused by Windows PowerShell AuthorizationManager **before the script started**. Checks confirmed no new attempt directory or run logs existed. No setting/bypass was changed; the same unchanged script was then invoked with `& .\scripts\run-approved-file-latency.ps1` in the already-running PowerShell7.6.5 shell. **Exactly one experiment child ran**, exited0 normally and did not trigger its watchdog. This was not a second file run. The script was not retried after child execution.

`python -B scripts/analyze-file-latency.py --results` independently validated the one completed report, budget receipt, eight rows, predicted misses/reads/checks, byte bounds, zero errors, matched hashes/metadata and stage consistency; it produced one bounded derived JSON/text report. Original results.json and old V1.6.1 evidence remain unchanged. The nested results.plan.status is the frozen preparation label “PLAN ONLY”; the top-level completed status, successful receipt and recorded fresh user approval describe actual execution. Do not interpret the embedded proposal label as another approval request or edit the raw report.

| Whole new experiment | Actual |
|---|---:|
| Submitted / completed data reads |7,344,128 /7,344,128bytes|
| Hard cap / unused allowance |8,388,608 /1,044,480bytes|
| Read API calls |1793|
| New data-file writes |0|
| Successful source pattern checks / bytes |80 /5,242,880bytes|
| Integrity failures |0|
| Peak resident+leased+pending payload |196,608bytes|
| Peak outstanding jobs |2|
| Sum timed read API intervals / maximum individual |8.7542ms /316.8us|
| Experiment wall before serialization |326.3596ms|
| All runtime/analysis/audit/provenance report contents |125,156bytes<262,144byte cap (primary outputs122,383bytes)|
| System-wide / Horizon-attributed physical SSD bytes |Unavailable /Unavailable|

No short/error reads occurred; expected totals matched exactly. The1,044,480byte margin is **not permission for another run**. Raw1793 read calls include both whole-file hashes and all correctness cases. Process I/O delta happened to match7,344,128 read bytes/1793 operations;0 write-byte delta covers the observed data interval, excluding the marker before the first sample and report/receipt/stdout writes afterward. Process counters are logical and not NAND traffic. Preserved raw results SHA-256: `60f1693a747064cf39346c639725c0bb9e1dfd03d80c7a5b4ccc946ed83bf539`; approval/run fingerprint audit is artifacts/v1_6_4-approval-and-results.json.

### Primary original-path timings

One pair per case, identical routes/data/cache/source/caller checks. Unoptimized prototype dev build, inherited optimized SHA dependencies. Caller includes the intentionally retained full caller scan; pipeline excludes that scan. Off/on differences include scheduling/noise and are not statistically established overhead or speedup.

| Case | Hits/misses per mode | Trace-off/on caller ms | Trace-off/on pipeline ms | Off-mode file reads |
|---|---|---:|---:|---:|
| hits |31/1|40.4991 /40.6763|1.6165 /1.4928|65,536bytes|
| phase |12/4|24.8240 /24.9476|5.3839 /5.6406|262,144bytes|
| cyclic |0/24|60.5372 /60.7236|31.4670 /31.5648|1,572,864bytes|
| batch |0/8|15.5488 /15.5067|5.8226 /5.8625|524,288bytes|

Trace-off exact-hit mean0.784us over31 hits; p50/p95 0.7/1.8us. With its full caller rescan the same hit is1.2144ms mean, p50/p95 1.2013/1.2743ms. Trace-off cyclic exact-miss mean1.3111ms (24 observations), p50/p95 1.3014/1.3809ms; caller-visible mean2.5216ms, p50/p95 2.5165/2.6048ms. Sparse first-load/phase misses and batches do not qualify for individual request percentiles; batch scope covers two requests together. These are within-run observations, not repeated-run confidence bounds.

### Matched traced cyclic breakdown:24 serial misses,64KiB each

| Metric | Mean us | Scope |
|---|---:|---|
| MissExact |1314.954|inclusive through lease|
| Source |1259.579|inclusive reads/helpers/pattern check|
| Source Verification |1203.888|child pattern-check span|
| FileApi sum per expert |49.179|16 separate4KiB calls; child of Source|
| Individual FileApi call |3.074|384 call observations|
| QueueDelay |18.983|submit/send/scheduling combined|
| Allocation+zero |6.767|24 allocations, first touches included|
| Admission |7.025|includes nested policy/eviction work|
| Policy |0.652|21 victim selections|
| Lookup |0.417|48 map subspans, not whole request|
| Dispatch |0.125|tiny bookkeeping interval, probe-limited|
| Assembly |0.813|Arc/result assembly, no payload copy|
| Publication |5.396|send; overlaps delivery|
| DeliveryDelay |12.638|ready-to-actor interval|
| Completion |4.433|actor processing|
| LeaseAcquire /Release |0.388 /0.146|probe-limited tiny spans|
| Caller DriverVerification |1213.317|after Exact, separate full pattern rescan|

Source is95.79% of inclusive Exact; QueueDelay1.44%, allocation0.51%. Within Source, API-call wall sums3.90% and source pattern verification95.58%; child populations align and are sequential here. The remaining source residual is unclassified helper/probe/bookkeeping/preemption, not an exclusive measured “scheduler” stage. Source+Caller check spans are disjoint for these serial requests and account for about95.57% of their matched traced caller interval. **Do not add all rows of this overlapping table.** In particular Source already includes FileApi/Verification, Admission includes Policy and delivery overlaps publication.

Coarse diagnostic p50/p95 bucket ranges: FileApi [2.048,4.095]us /[8.192,16.383]us; QueueDelay [16.384,32.767]us /[32.768,65.535]us; Allocation [2.048,4.095]us /[32.768,65.535]us. Parent Source/MissExact and verification ranges are broad[1048.576,2097.151]us. They are not precise percentiles. Single first-hit-row allocation58.3us versus cyclic mean6.77us shows first-touch variability; no pool optimization conclusion from it. Timers show roughly100ns quantization, so tiny0.1us dispatch/release/policy values are not accurate isolated CPU costs.

Initial hash elapsed3.8557ms, including2.9527ms summed API intervals; final hash1.4266ms, including0.6572ms API intervals. Do not label their difference cold-SSD versus hot-SSD or subtract the residual as exact SHA CPU. No exclusive SHA-update timer or physical cache-hit sensor exists. Across all calls the average API interval was4.882us, including hash/correctness populations; it is not comparable to the384-call cyclic mean without that population distinction.

### Integrity, cancellation, scheduling and cleanup actually checked

Both full hashes matched the pinned digest and before/after file size/last-write/attribute metadata matched. The file's Windows read-only **attribute was false and left unchanged**; every experiment handle requested read-only access and denied write/delete sharing. No data write-open or attribute update was attempted. All160 row-returned leases plus five correctness-returned leases were fully caller-checked; every successful complete source load was pattern-checked before success. Per-expert SHA was not introduced; whole-file SHA before/after is the separate provenance check.

- Three simultaneous leased/reserved experts reached192KiB; further admission was refused while pending/all leased. Releasing one allowed replacement, with remaining leases byte-correct. Four source loads, all full caller/source checks.
- One worker paused after a completed4KiB chunk while another request remained queued. Repeated cancellation retained reservations until drain; active read4KiB, queued0, neither lease visible, payload/outstanding returned0. Mean explicit cancel-to-retirement42.55us, maximum43.7us (N=2, no percentile). This barrier does not prove interruption inside a kernel read.
- Full64KiB read paused before source verification/publication, then cancellation discarded the result. Restart reloaded/verified the exact expert successfully; cancelled lease never appeared. Cancel-to-retirement1268.4us (N=1), including retained source verification/dispatch/drain; no latency SLO claim.

Two-request batches exercised two outstanding jobs with correct IDs/offset bytes and no deadlock. All workers joined/leases released and final exclusive read-only reopen succeeded; child exited0, no watcher kill or experiment child remained. At most two workers bounds API concurrency; simultaneous kernel-call/storage overlap and arbitrary stalled-kernel termination are not directly proven. No malformed real file, hardware error, forced crash or watchdog termination was injected; existing in-memory mocks cover errors/short reads/quota behavior. No V1.6.3 optimization was enabled for file-backed data.

### Resource monitoring and uncertainty

Owned research process peak WS up to last observation6,098,944bytes (~5.82MiB); sampled private commit maximum1,376,256bytes (~1.31MiB). Initial/final current WS5,009,408 /5,984,256bytes; initial/final private commit745,472 /1,376,256bytes. These exclude later serialization peaks and are not whole-Horizon/WebView/model figures. System available physical bytes:2,257,600,512 before; minimum2,256,482,304;2,257,489,920 after (~2.1026 /2.1015 /2.1025GiB), affected by all background apps. No memory pressure was induced.

Eighteen observation calls recorded447,700ns (~0.448ms,0.137% of pre-serialization wall). This is the measured observation interval, not a complete CPU-overhead upper bound; later JSON assembly/serialization is outside some clocks. Full tracing increased exact-hit means0.784->1.377us in the file pair, consistent with intrusive tiny-path probes; whole-row validation masks it. One pair cannot establish a reliable per-read-probe overhead. Negative off/on pipeline differences are noise, not optimization. Source validation's unoptimized deterministic pattern loop is not representative of optimized production cryptographic hashing or CPU tensor kernels.

### Answers to the nine analysis questions

1. **Read API:** cyclic ~3.074us per4KiB call /49.179us summed per64KiB expert in diagnostics;8.7542ms summed over all1793 calls, with different hash/correctness populations. These are buffered API wall intervals.
2. **Validation:** dominant in this harness: source~1.204ms plus caller~1.213ms/expert in matched diagnostics. All checks deliberately retained; no permission to skip file trust-boundary checks is implied.
3. **Queue:** ~18.983us serial-miss diagnostic mean; includes channel/send/OS scheduling. Not pure queue occupancy or measured scheduler CPU.
4. **Allocation:** mean6.767us (~0.51% of inclusive Exact) with large first-touch variability. No evidence to prioritize a pool now.
5. **Hits versus misses:** untraced cache-only hit~0.784us versus cyclic miss~1.311ms; full caller access~1.214ms versus~2.522ms. Retained rescan dominates hits.
6. **Scheduler correctness:** bounded admission, two outstanding jobs, actual exact bytes, leases, cancellation/drain/restart and exit checks passed for this workload. No universal performance/blocked-kernel guarantee.
7. **Physical SSD latency:** not established. Full prehash, normal Windows caching/read-ahead, no physical attribution/sensor and one tiny workload prevent that conclusion. No standby/cache/pagefile changes.
8. **Probe-dominated metrics:** sub-microsecond hit/control/dispatch/release spans and their histograms are materially distorted; source/caller millisecond spans are larger but still debug/preemption affected. Full tracing stays off by default.
9. **Larger experts:** pattern validation and4KiB call count could scale with bytes, but no larger size/kernel/model was tested. Layout, quantization, real hashes/CPU kernels, OS cache and memory budget could change the bottleneck entirely. No throughput/10B–30B extrapolation.

## Regressions, rollback and next decision

Current preparation verification:41 cache/tool tests passed with file-latency+validation-study (24 library,3 new binary,14 integration); default25 and original optional-file25 passed; core84 passed/7 ignored; frontend6 and trusted static evaluator6 passed. Rust formatting and the new standalone/native research binary builds passed. Launcher parsed without execution; current process policy was read-only observed RemoteSigned, no bypass/configuration change. New tests cover fixed plan totals/actual generic trace misses, bounded memory rows/percentiles, owned-process observations and all previous shared quota/short-read/error/lease/cancellation/stale-delivery/verification behavior. All compiled tests passed. Two edits initially failed apply_patch context matching and made no change; corrected patches applied. No runtime compile/test failure.

App/inference/fixture binaries and production state remained byte-identical; original research tiny-file/study executables were rebuilt by feature tests and differ from before, with matching originals preserved in before/bin. Cargo.lock, original synthetic drivers/verified source, old file driver, read_budget and timing implementations compare byte-identical to the before archive. Existing full frontend/native builds and reliability86 results from V1.6.3 remain historical; no new desktop UI/model check or native app rebuild claimed. New normal file-source open/read/hash/cancellation/drain/cleanup paths passed the approved run; watchdog/error/corrupt-file behavior remains unexercised against real data. Exact commands/log inventory: TEST_RESULTS.md.

Rollback after preserving newer work: restore matching prototype/Cargo sources from v1_6_4-before/source.zip; the old paths and optimized synthetic source are preserved. Restore backed-up binaries only if needed while no owned app/worker is running; do not replace AppData, model files or retained test data. New files can remain unreferenced after feature declarations are reverted; no automatic deletion required. Existing older source/binary bundles remain intact.

**Next single milestone: compatible sparse MoE tensor layouts and exact routing/CPU-kernel interfaces, without model downloads or loads.** This is a source/design compatibility study, not an engine implementation. File-path correctness now has a tiny controlled baseline; more synthetic policy/pool tuning would target small or nonrepresentative costs while model compatibility remains unresolved. Preserve all source/file verification until a separately justified trust-boundary proposal. No next milestone is run automatically. Neither cache-hit improvements nor a cached read proves a path to10B–30B under4GiB. No model-quality or physical-memory claim follows.
