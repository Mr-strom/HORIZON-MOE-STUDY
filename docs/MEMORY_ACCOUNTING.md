# V1.5 measurement note — 2 November 2026

The approved nine-request Qwen1.5B batch sampled worker WS sum up to 1,779,081,216 bytes and direct job peak commit up to 888,356,864 bytes, with system available no lower than 4,310,630,400 bytes. This used a Rust test harness, not concurrent full desktop/WebView2 accounting. Do not add its ~15 MB harness WS as a stand-in for the app. All cache/shared-page/physical attribution gaps below remain. Detailed raw reports and output-quality failures are in artifacts/v1_5-evaluation and HORIZON_V1_5_OPTIMIZATION.md. The 4 GiB combined physical target remains unproven; no OS settings, cache policy or commit cap changed.

# Horizon V1.4 memory accounting

31 October 2026. **The approximate combined 4 GiB physical-memory research target is neither proven nor enforced.** The user requested profiling implementation only and will initiate model benchmarks later. No new real-model memory result is reported here.

## Measurements and ownership

| Figure | Source / meaning | Limits of interpretation |
|---|---|---|
| Worker private committed bytes | `GetProcessMemoryInfo`, `PROCESS_MEMORY_COUNTERS_EX.PrivateUsage`, per currently owned job PID | Private commitment, not resident RAM. Missing process measurement makes the corresponding aggregate unavailable. |
| Job current / peak committed bytes | `QueryInformationJobObject`, extended limit information | Direct Windows job accounting. Peak survives process exit; small residual current commit can remain after job membership becomes empty. |
| Worker working set / peak working set | Windows process counters, per owned PID | Resident pages include shared and mapped pages. Summing processes can count shared pages repeatedly. Sum of individual lifetime peaks is not a simultaneous peak. |
| Observed worker WS/private peak sum | Maximum of periodic sums | Sampled, may miss short peaks or short-lived children; not a unique physical-page count. |
| Controller working set / private bytes | Current Rust desktop process counters | Excludes WebView2 renderer/utility/GPU processes, system cache, and other apps. In fixture tests “controller” is the test executable, not the desktop. |
| System available physical bytes | `GlobalMemoryStatusEx` | System-wide available RAM, affected by every app and reclaimable pages. A before/after difference cannot be attributed exclusively to Horizon. |
| Job page faults | Job basic accounting | Cumulative soft **and** hard faults; not a disk-read or paging-rate measurement. |
| System pages input/sec | Local PDH Memory counter | Machine-wide hard page-in activity; may include mapped-file traffic. Not proof that Horizon is swapping to the pagefile. |
| Unique private resident pages / mapped-file resident share | Unavailable | No working-set page enumeration or shared-page deduplication is implemented. |

Every resource sample includes owned PIDs, available individual process measurements, monotonic elapsed time and source freshness. Regular accounting is limited to about once per second, with explicit launch/exit boundary observations. Membership/lifecycle checks still run at the existing actor cadence. Measurements race process exits; unavailable remains null. CPU usage is a delta of cumulative job kernel+user CPU time divided by monotonic interval and available logical CPUs. Four configured inference threads do not mean the process has exactly four OS threads.

## What Horizon controls

- One supervised worker reservation across chat, diagnostics and benchmark. Each benchmark case starts and unloads the existing fixed, verified CPU runtime/model.
- The existing 2,560 MiB **job commit** cap, maximum owned process count and kill-on-close job remain authoritative. These do not bound mapped model-file residency, full desktop physical RAM, or Windows cache.
- IPC frame/output/stderr/event quotas; 128 retained telemetry samples per request; 12 saved benchmark runs and a 4 MiB serialized history cap. Chat persistence retains its separate existing limits.
- The model is accessed through verified read-only handles denying write/delete sharing during inference. The file's Windows read-only **attribute** is reported separately; it need not be set for the read-only handle policy to apply. V1.4 does not change file attributes.

Windows can cache model weights and the integrity scan outside private process commitment. File-backed pages can appear in process working sets and later remain in standby/file cache. Adding controller WS to worker WS would still double-count some pages and omit WebView2/cache/driver allocations. No “total Horizon physical RAM” number is synthesized from those sums.

## Safety and overhead

The existing 3 GiB minimum available RAM before real startup and sampled stop below 768 MiB remain active when optional profiling is off. Detailed monitoring warns below 1.5 GiB available. With monitoring enabled, three fresh distinct one-second samples combining <1.5 GiB available and >1,024 system pages input/sec request safe job termination. This is a conservative machine-pressure heuristic, not a Horizon-specific paging diagnosis. Missing/stale/reset counters cannot trigger that paging rule. No OS tuning, cache eviction, elevated priority, driver, firmware or pagefile change is used.

One background PDH reader holds only the latest cached result. Provider calls never run on a Tauri command handler. Optional queries close on the next sampler tick after monitoring is disabled. If a Windows provider stalls, data expires rather than spawning replacement threads; a blocked provider cannot be forcibly repaired by Horizon. Temperatures/frequency/SSD health are unavailable; no thermal protection is claimed. Unit tests exercise thresholds without creating real pressure. The real pressure-stop path has not been validated by exhausting RAM.

Collection cost fields report local observation duration, not an upper bound on total profiling overhead. Real inference overhead, combined desktop memory and physical-page attribution await user-started runs. Builds/tests themselves use RAM and disk and are not inference measurements.

## Result against 4 GiB

Under a definition of **worker job commit**, Windows enforces the existing 2.5 GiB cap. Under the intended definition of **combined application/inference physical working memory**, coverage is incomplete and the result is **unknown**. Historical V1.3 measurements are retained in INFERENCE_BASELINE.md; they do not establish the combined target. No larger-than-RAM readiness claim follows from this milestone.

API references: [job accounting](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-queryinformationjobobject), [English PDH counters](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhaddenglishcounterw), [formatted PDH values](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhgetformattedcountervalue).
