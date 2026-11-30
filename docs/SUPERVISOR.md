# V1.4 resource observations — 31 October 2026

The authoritative Job Object launch/assignment/cancellation architecture is preserved. Owned-process accounting now includes CPU time, peak WS, page faults and logical I/O; job accounting includes cumulative CPU time, logical I/O and page faults. Resource queries are cached about once per second plus launch/exit boundaries; lightweight membership/root-exit checks continue at the existing actor cadence. Explicit sample_now is used by tests needing a subsecond observation, not by a fast UI poll. Additional owned console helpers can appear: tree tests identify expected fixture processes by measured image basename and still reap every job member.

Benchmarks reserve the same single worker slot, launch only the fixed approved CPU adapter, and reject overlaps or previously unconfirmed cleanup. Releasing ownership joins shutdown before the suite publishes idle. No arbitrary PID/path/argument/endpoint is exposed. Commit remains 2,560 MiB for real workers, distinct from mapped/physical RAM. Optional 1 Hz pressure telemetry adds a conservative sustained low-memory/page-in stop when reliable readings exist; the existing startup/critical-memory guard remains independent. See MEMORY_ACCOUNTING.md and BENCHMARK_V1_4.md. V1.4 did not execute real model runs or real failure injection; fixture lifecycle/handle regressions were executed.

# V1.3.1 owned-failure validation — 31 October 2026

The user explicitly approved abrupt termination of only the owned inference worker. A feature-gated test helper duplicates the already owned root process handle with PROCESS_TERMINATE rights. It accepts no PID, executable or command. IpcSession owns/RAII-closes that duplicate; the actor still owns the job and reaps descendants. Normal builds compile out this handle/helper. Both normal and reliability-feature routine suites pass, including handle leak regressions.

Actual abrupt root exit revealed inherited diagnostic pipes held by descendants. A bounded 250 ms post-exit drain now leads to authoritative job cleanup, preserving success for valid Completed/root-exit-0 fixtures. Real failure/reload tests confirm one frozen error terminal, zero job members, unreachable old loopback listeners, and successful full model reload. The native test build also displayed the failure/error and zero active processes, then completed a subsequent real request. No unrelated process or controller was terminated.

The final delivered normal desktop is built without reliability-tests, with a 128-token cap and no working failure injection. Job commit remains 2,560 MiB; this remains distinct from full desktop/physical-memory accounting. See TEST_RESULTS.md for exact runs.

# Controlled real CPU worker update — 31 October 2026

The existing suspended-start/job-assignment supervisor remains authoritative. A separate crate-private executable approval capability permits only the built sibling `horizon-inference-worker.exe` in inference mode; fixture approvals cannot request the larger inference budget. The wrapper launches the fixed, hash-verified project-local llama-server as an ordinary child without breakaway. Its probes and inference server therefore inherit the same Job Object. No frontend command accepts executable paths, argument strings, ports, credentials or arbitrary endpoints.

The inference job uses **2,560 MiB committed-memory limit**, up to four processes; trusted inference configurations cannot exceed 3,072 MiB. Fixture defaults and their 16–128 MiB limits are unchanged. Worker startup requires at least 3 GiB system available memory, and the IPC actor terminates the owned job if observed available memory falls below 768 MiB. These sampled safeguards cannot guarantee avoidance of paging under concurrent system pressure. They do not establish the combined approximately 4 GiB physical-memory objective.

Model/runtime files are opened read-only, SHA-256 checked, and held denying write/delete sharing. All approved runtime DLLs and llama-server.exe are pinned by `llama-b12015-manifest.json`; unexpected DLLs fail validation. The unused RPC backend DLL was removed from the active runtime folder. CPU flags are checked against runtime help, `--list-devices` must report none, and loaded backend modules must include a CPU backend without GPU/RPC backends. Model-generated output is displayed as text, never executed.

The worker verifies the loopback listening PID with the Windows TCP owner table before sending its fresh random API key. An unauthenticated request must be rejected. Key redaction applies to captured server stderr. Credentials remain in backend process memory/arguments; this is not protection against another process running under the same Windows account. The wrapper clears inherited server environment except SystemRoot/PATH. Existing explicit pipe-handle inheritance remains restricted. Server cleanup kills/reaps its owned child; Job Object termination is the final tree-wide fallback.

Actual CPU generation and load/generation cancellation left empty job membership. Existing forced-termination/tree/handle fixture tests pass. A real-runtime forced-crash/reload test was not executed because automatic approval review hit an account usage limit. Native real-inference UI responsiveness is also unverified. Standard-user TCP ownership inspection was denied by the tool execution sandbox on the first smoke attempt; the authorized standard-user retry outside that sandbox passed without Windows elevation. Enterprise/nested-job policies can still prevent startup and must fail closed.

See [INFERENCE_BASELINE.md](INFERENCE_BASELINE.md), [WORKER_IPC.md](WORKER_IPC.md), and [TEST_RESULTS.md](TEST_RESULTS.md). Earlier milestone descriptions below are historical where they say inference/IPC is absent.

# V1.2 update — bounded IPC

The supervisor now supports explicitly restricted stdin/stdout/stderr inheritance via STARTUPINFOEXW HANDLE_LIST for fixture IPC. The original no-inheritance V1.1 launch path remains available and tested. See [WORKER_IPC.md](WORKER_IPC.md) for the current protocol, quotas, reader threads, cancellation and cleanup. Trusted Tauri commands now expose only the bundled fixture scenario enum, status polling and request-ID cancellation; no renderer executable paths or arguments are accepted. The controller gates legacy/IPC launches to one fixture total. Statements below about missing IPC or no fixture UI describe the earlier V1.1 milestone.

# Windows supervisor milestone

Implemented 30 October 2026. No inference or UI process launch capability is enabled.

`horizon_core::supervisor` uses the cached maintained `windows-sys` 0.61.2 bindings. Windows-only types use `OwnedHandle` to close job, process, thread and cancellation-event handles exactly once. `Controller` owns an optional supervisor behind a mutex and exposes trusted Rust-only launch/report/cancel methods. Controller shutdown drops the supervisor. Mock streaming and persisted Snapshot schemas are unchanged.

## Launch policy

`ApprovedFixture::approve` explicitly approves one existing `horizon-fixture.exe` path in trusted Rust code. It canonicalizes the file and holds it open denying write/delete replacement. Approval is a caller trust decision, not a signature/hash verifier: do not approve an untrusted same-named file. No Tauri command accepts an executable path, launch arguments, or process ID. No shell is used. The current fixture modes are a closed enum; limits are 16–128 MiB and at most four active processes per job.

Launch sequence: create unnamed non-inheritable Job Object; apply kill-on-close, job-memory and active-process limits; create a non-inheritable named cancellation event; call CreateProcessW with explicit application path, CREATE_SUSPENDED and CREATE_NO_WINDOW, without handle inheritance or breakaway flags; assign the suspended process to the job; resume only after assignment succeeds. The primary thread handle is then closed. Errors during assignment terminate and wait for the suspended process, reporting the original error and cleanup results. Resume failures terminate the assigned job. No unsupervised fallback is permitted.

Windows 8+ supports nested jobs subject to hierarchy restrictions. Parent job membership is queried and reported. Existing host/sandbox limits remain effective and may be more restrictive than Horizon's job. Assignment errors identify parent membership and mention nested restrictions. A deterministic zero-process job test exercises assignment failure and confirms suspended termination/wait. The owning-process-exit test exercises nested supervision and kill-on-close without Rust destructor execution. This is not exhaustive coverage of all enterprise/sandbox job policies.

## Lifecycle and accounting

`snapshot` reports root PID, current job member PIDs, root exit code/reason, cancellation/forced flags, supported job commit usage and peak, process working sets/private bytes, errors, and parent-job membership. Member IDs come from the bounded job process list; individual memory queries may return unavailable when a process exits during sampling. Root status comes from the process handle, avoiding PID-reuse ambiguity. No unrelated process is terminated.

`wait` polls with a deadline and sleeps between samples. `cancel` signals the fixture event, waits a caller-specified grace period, and terminates the entire job if necessary. `terminate` waits up to five seconds for the root exit and an empty job membership list, returning a timeout error if cleanup cannot be confirmed. Drop requests job-wide termination and waits up to five seconds for the root; closing the final non-inherited job handle also triggers kill-on-close. Drop cannot return an error, so explicit cancel/terminate should be used when cleanup confirmation is required.

The current cancel event protocol belongs to the fixture. A later llama.cpp adapter must supply verified bounded IPC and a graceful cancellation strategy before using forced job termination as fallback. The Windows job/handle/accounting primitive remains reusable; approving other executable types and argument schemas requires explicit new code. Long-running supervision belongs on a background task, never a UI thread. No blocking supervisor command is wired into Tauri in this milestone.

Job committed bytes are not physical RAM or the combined Horizon footprint. The query for current job commit uses the Windows JOBOBJECT_MEMORY_USAGE_INFORMATION layout (information class 28); unsupported queries return None. PeakJobMemoryUsed comes from extended job limits. Windows can count attempted/rejected allocation charges in its peak: observed 25,178,112 bytes under a configured 25,165,824-byte cap. The tested claim is allocation refusal, not a strict peak or physical residency guarantee. Neither UI/WebView2 memory nor system cache is covered by this worker job limit.

## Fixture and tests

`horizon-fixture.exe` requires a supervisor event and supports success, exit 7, fail-fast crash, cancellable wait, ignored cancellation, bounded allocation, a controlled descendant, and owning-process exit. Allocation is capped at 48 blocks of 1 MiB. A failed VirtualAlloc exits 42; no OOM abort loop or multi-gigabyte stress is used. Wait modes also have a ten-second failsafe. Crash tests set only the fixture's own error-dialog mode; no OS reporting policy is changed.

Run `cmd.exe /c scripts\check-core.cmd` for all Rust tests or `cmd.exe /c scripts\check-supervisor.cmd` for fixture integration tests with observations printed. The scripts use the already installed Visual Studio environment, offline Cargo and two jobs. No packages were installed or fetched.

API references: [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects), [job assignment](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-assignprocesstojobobject), [extended limits](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_extended_limit_information), [CreateProcessW](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw). API declarations were inspected in locally cached bindings; these links were not fetched during this offline milestone.

Remaining gaps: no hostile-process security sandbox, CPU-rate governor, IPC quotas/protocol, fixture hash signing, job completion-port notifications, inference adapter, or strict whole-application physical-memory limit. Named event names are process/counter based, and same-user tampering is outside this fixture test boundary. Process creation inherits the controller environment/token; no privilege elevation is requested. UI responsiveness under actual supervision was not measured; no fixture launch endpoint is exposed in the UI.
