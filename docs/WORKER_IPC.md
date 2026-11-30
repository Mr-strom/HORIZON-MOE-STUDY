# V1.5 completion evidence — 2 November 2026

The normal real-chat ceiling is now 384 with explicitly selected 128/256/384 choices; the **default and V1.4 benchmark remain 128**. Optional reliability builds retain their disclosed 512 test ceiling. No automatic continuation, context/thread change or worker reuse. Existing 32 KiB output / 64 KiB frame / 256-event / stderr/time/job bounds remain unchanged.

At terminal delivery, a bounded optional completion object carries raw server finish_reason, requested cap and reported generated-token count. It is saved on the chat message and emitted with the same request-ID terminal event; the acknowledged cumulative streaming path remains unchanged. Old state without metadata loads with unknown reason. Malformed/oversized/conflicting finish reasons become worker errors; unavailable/oversized token counters cannot block finalization. Transport completed is distinct from useful code completed: length is incomplete, stop is EOS-or-stop-word ambiguous, errors and cancellation keep their own labels. The nine explicitly approved real requests verified stop/length metadata and cleanup; actual 384 generation was not run. See HORIZON_V1_5_OPTIMIZATION.md for honest correctness failures and TEST_RESULTS.md for exact checks. Earlier default/ceiling descriptions below are historical.

# V1.4 bounded profiling — 31 October 2026

Protocol framing, request IDs, bounded output/stderr/events and owned job lifecycle remain unchanged. Reports add a 128-entry maximum telemetry ring at about 1 Hz, explicit enabled status, process/job CPU and logical I/O, and cached system physical-disk/page-in readings. A lightweight chat_snapshot omits resource rings and stderr, preserving the existing acknowledged cumulative chat delivery without copying profiling history at streaming cadence. The profiling UI polls sequentially at 1 Hz, receives at most two current samples plus small run summaries, and loads one bounded detailed result only on selection. No per-character telemetry events are emitted.

Runtime metadata distinguishes first content output from unknown tokenizer timing and retains server token/timing counters and finish reason. Missing benchmark metrics are marked partial. Optional sampling can be disabled; basic sampled memory safety, job limits, cancellation and cleanup remain active. Benchmark cases reuse the same controller/IPC worker, with exclusive reservation and independent case/suite deadlines. Shutdown cancels/joins the benchmark before shutting down the controller. No model was run for V1.4; fixture and OS-counter tests are recorded in TEST_RESULTS.md. See BENCHMARK_V1_4.md and MEMORY_ACCOUNTING.md for limits, reset handling and attribution caveats. Earlier faster diagnostic polling descriptions below are historical.

# V1.3.1 reliability update — 31 October 2026

A root process exit now starts a 250 ms pipe-drain deadline. Descendants retaining inherited diagnostic pipes cannot defer cleanup until the 90-second idle limit. Valid Completed plus root exit 0 remains completed while remaining descendants are cleaned; abrupt root exit becomes a single error terminal. This fixed an actual approved real-worker failure test. The existing protocol version, frame/queue/output quotas, Job Object fallback and fixture semantics remain unchanged.

Reports now include initial and final system available memory in addition to minimum sampled available memory. Final sampling occurs after cleanup but Windows cache reclamation may continue afterward; these values are observations, not attributed application residency.

The optional Cargo `reliability-tests` feature alone allows up to 512 output tokens and duplicates the owned root handle for explicit failure injection. Native test builds label that limit and expose a fixed owned-worker failure button. No PID/path/command is accepted. Normal builds retain 128 and compile out the terminating method; the command fails closed and no button is shown. Failure testing requires explicit user approval. Bounded request/queue/SSE/retained-output/time/job limits are unchanged.

Native progressive output, Stop, frozen cancelled text, history/restart and owned failure/reload were observed. Independent diagnostics controls/scrolling responded; mutating menus are deliberately disabled while busy and Settings reopened after recovery. Real chat delivery now reserves one cumulative snapshot until React commits and acknowledges its revision. Stale/future/duplicate acknowledgements cannot grant extra credit; a frozen consumer leaves at most one progressive event outstanding. Terminal chat delivery bypasses this window exactly once so cancellation/cleanup never waits for a UI acknowledgement. The actor continues consuming bounded worker output independently. This bounds the application progressive-event backlog, but does not prove total WebView memory, OS scheduling latency or a wall-clock UI latency guarantee. See the current TEST_RESULTS.md for exact evidence and remaining limits.

# Real CPU adapter update — 31 October 2026

The supervised inference wrapper reuses version-1 newline-delimited JSON IPC. It accepts a bounded Request containing validated system/user/assistant messages, max_tokens (1–128), and a trusted Rust-only probe mode. The renderer supplies neither raw IPC nor runtime arguments. Request IDs, ordered chunk sequence, single terminal state, late-output rejection and existing fail-closed queue/quota behavior are preserved. Optional **Status** (loading/ready/generating) and **Metrics** messages are accepted only for the real adapter; fixture semantics remain intact.

Inference limits: 64 KiB protocol/SSE line, 16,000 serialized input bytes, at most 30 messages, 32 KiB retained generated output, 256 KiB retained stderr and 256 queued protocol events. The stdin pipe requests 128 KiB capacity; at most one bounded Request frame (32 KiB maximum) and one small Cancel are written. Output/stderr readers are separate and bounded. The real actor permits 90 seconds idle and 120 seconds overall; the runtime health/load deadline is 75 seconds, each runtime probe 8 seconds, HTTP generation 45 seconds, and cooperative cancellation grace 250 ms. The usual 2-second IPC handshake still applies because WorkerReady precedes hashing/loading. Fixtures retain their earlier 2-second idle/8-second overall/2 MiB output defaults.

The backend-only HTTP adapter uses authenticated loopback, no proxy, no redirects, an ephemeral port, and verified listener ownership. The model's GGUF chat template is applied by llama-server's chat-completions endpoint. SSE data is bounded before parsing; `[DONE]` is required. Malformed JSON/SSE, wrong protocol IDs, exceeded quotas, pipe closure or missing completion become errors and clean up the owned job. Server stdout is separate from wrapper protocol stdout; bounded/redacted server stderr is diagnostic only.

Chat observes cumulative bounded snapshots about every 50 ms through the existing request-ID event bridge, rather than one event per character. Diagnostics poll sequentially every 250 ms. Browser event delivery itself has no explicit acknowledgement mechanism; full frontend freeze/queue saturation is not tested. Backend quotas bound production, but this is not a universal WebView memory guarantee. Cancellation sends CancelRequest; acknowledgement alone is insufficient, and unresponsive work is killed through the existing Job Object fallback. Controller shutdown joins the IPC actor while retaining its terminal report so the chat bridge can finalize partial text.

The adapter reports runtime/model integrity, device/module checks, server timing, observed SSE chunk gaps, sampled tree memory/system availability and cleanup. Chunk gaps are not guaranteed tokenizer inter-token latencies. No credentials or arbitrary endpoint controls reach React. Actual measurements and remaining unverified paths are recorded in INFERENCE_BASELINE.md and TEST_RESULTS.md. The original V1.2 protocol details below continue to apply except for these explicitly different real-worker limits.

# Worker IPC v1 — Horizon V1.2

Implemented 30 October 2026. This is a supervised fixture diagnostic, not model inference. No worker output is executed, interpreted as shell commands, or persisted as chat.

## Transport and ownership

The Windows supervisor creates three anonymous pipes. STARTUPINFOEXW with PROC_THREAD_ATTRIBUTE_HANDLE_LIST explicitly allows only the child's stdin read handle and stdout/stderr write handles to be inherited. Parent pipe ends, job/process/cancellation handles and unrelated application handles are excluded. Handle list storage and its referenced handles have stable allocations through CreateProcessW; DeleteProcThreadAttributeList is paired with successful initialization. Workers still start suspended, join the constrained Job Object, and resume only after successful setup. All V1.1 assignment-failure behavior remains intact.

One actor thread owns the supervisor, small stdin writes and protocol state. Separate stdout/stderr reader threads drain concurrently to prevent full-pipe deadlocks. Each single-reader byte pipe is checked with PeekNamedPipe before reading only the available bytes; an atomic stop flag interrupts empty-pipe polling even if job termination reports an error. Reader polling sleeps 2 ms when empty. A bounded sync_channel transports parsed stdout frames and stderr blocks to the actor. Readers use try_send: a full queue latches overflow and stops that reader. The actor detects overflow, drops its receiver and terminates the owned job. It then joins both readers after all job processes/pipe writers have been closed. EOF, malformed frames, broken pipes and startup failures become errors, not desktop panics.

At most two controller messages are written: Request and CancelRequest, each capped at 1 KiB. Together these fit the requested 4 KiB input pipe even if the fixture never reads. This bound is part of the current one-request-per-worker design; adding arbitrary interactive writes requires a new bounded writer design. stdout protocol and stderr diagnostics never share framing.

Controller owns one IPC session in a separate slot and serializes launch decisions with a fixture gate shared with the legacy supervisor API. At most one platform fixture runs across both interfaces. Actor state is independent of the chat controller lock. Start/status/cancel Tauri commands execute through the blocking task pool; long reads, waits and cancellation grace are never run in the Tauri UI command thread. Controller shutdown drops the session, signals cancellation, reaps the owned job, closes pipes and joins its thread. Explicit job termination confirms root exit plus empty membership using V1.1's five-second cleanup deadline.

## Protocol

UTF-8 JSON, one object per newline; version **1**. Raw frame size includes the trailing newline. Unknown JSON fields, invalid UTF-8/JSON, unsupported versions, missing fields and unterminated frames are rejected. Parser checks the raw bound before extending its line buffer. The serde recursion limit remains enabled. No unbounded read_line/read_to_end is used on worker output.

```json
{"version":1,"request_id":"","kind":"WorkerReady"}
{"version":1,"request_id":"179...-0","kind":"Request","text":"fixture diagnostic"}
{"version":1,"request_id":"179...-0","kind":"OutputChunk","sequence":0,"text":"Fixture chunk 000\n"}
{"version":1,"request_id":"179...-0","kind":"Completed"}
```

Kinds: WorkerReady, Request, OutputChunk, Completed, Error, CancelRequest, CancelAcknowledged. Ready is session-level and must use an empty ID with no text/sequence. The controller supplies a fresh ID; every following worker message must match it. Chunks must contain text and contiguous sequence numbers beginning at zero. Completed must contain no text/sequence. Error text becomes a bounded diagnostic failure. Unexpected kinds/order, duplicate completion or late output after completion are protocol failures. One process handles one request; it is cleaned up even if descendants outlive Completed.

Cancellation is an idempotent atomic signal. The actor sends CancelRequest with the current ID and stops retaining output as soon as it observes cancellation. It records CancelAcknowledged when supported, but requires process exit as well; acknowledgement alone is insufficient. After the grace deadline it terminates the job. Repeated cancel cannot create another terminal transition. Stale cancel IDs are rejected. After terminal publication, reports never change or accept more output. There is one actor-written terminal state/count, rather than a second terminal notification path.

## Enforced defaults and upper bounds

| Limit | Default / maximum exposed to trusted Rust callers |
|---|---|
| Raw protocol frame | 64 KiB including newline |
| Retained output | 2 MiB UTF-8 bytes |
| Retained stderr | 256 KiB decoded UTF-8 bytes |
| Reader-to-actor queue | 256 items |
| Active platform fixtures | 1 |
| Worker job commit cap | 64 MiB for IPC fixtures |
| Handshake deadline | 2 seconds |
| Output idle deadline | 2 seconds |
| Overall request deadline | 8 seconds |
| Cooperative exit grace | 250 milliseconds |
| Job cleanup | Up to 5 seconds, plus at most 50 ms to settle exited-root membership |

Trusted Rust tests may lower byte/count limits and configure deadlines up to 30 seconds; the renderer cannot change these limits. Stderr decoding uses replacement characters for invalid byte sequences and applies the quota to retained decoded bytes. Chunks/frames queued in memory remain bounded: up to 256 x 64 KiB worst-case protocol payloads, plus reader buffers, retained output, stderr and snapshot copies. These limits do not sum to a universal physical-memory guarantee.

Quota checks occur before appending retained data. Violations fail the request and clean up the job. Queue overflow is fail-fast rather than blocking reader threads indefinitely. A slow UI consumer does not accumulate an event backlog because the UI pulls the latest bounded snapshot instead of receiving every chunk. Stderr activity does not refresh the output-idle deadline. Output resets idle, but cannot extend overall. A Completed worker that does not exit gets a short grace followed by job cleanup. Early exit without a valid completion is an error.

## UI and deliberate deviations

The diagnostics sidebar contains **FIXTURE IPC · TEST ONLY**, a fixed scenario selector, Start and Cancel, progressive escaped text, reason/status, PID, exit confirmation, active process count, commit and working set. The frontend polls via fixture_ipc_status every 250 ms only after the prior poll resolves; it has no overlapping polling requests. This deliberately replaces per-chunk Tauri events with batched status commands, avoiding an unacknowledged WebView event queue. Closing diagnostics stops presentation polling; the actor still enforces quotas/deadlines. Reopening restores the session snapshot.

start_fixture_ipc accepts only a deserialized scenario enum. The binary path is always horizon-fixture.exe next to the running desktop executable, approved by trusted Rust code. No frontend path, shell command, argument string, request payload or PID is accepted. cancel_fixture_ipc requires the current request ID. Requests use fixed diagnostic text; a future model adapter will need a separately validated payload schema and executable approval policy. This is reusable transport/lifecycle infrastructure, not a drop-in llama.cpp command-line adapter.

scripts/check-desktop.cmd now builds the fixture before the desktop so both debug executables are colocated. Release installer/sidecar packaging is not implemented. Missing fixture binaries produce a visible error and no automatic compilation/download. Approval locks the selected file against write/delete during launch; this is not executable signing or protection against a malicious same-user replacement installed before approval.

## Scenarios and verified scope

Fixture scenarios: ordered stream; delayed output; cooperative or ignored cancellation; abrupt exit; invalid JSON; oversized endless line; excessive total output; finite 10,000-chunk flood; no output/hang; no handshake; stderr excess; controlled descendant; wrong request ID; duplicate completion; early pipe closure. Outputs are small and finite; waits have a ten-second failsafe. Excessive-output mode attempts about 2.4 MiB, never gigabytes. Crash/exit and tree tests affect only owned fixtures.

See TEST_RESULTS.md for actual commands/results, failures corrected, UI observations and unverified areas. All 28 V1.1 tests remain passing; the final full Rust suite has 44 passing tests. IPC parser/quota/deadline/cancellation/race/restart tests and pipe/thread handle checks were executed. Native streaming, exit confirmation and an interactive dialog were observed; no comprehensive UI latency or hang/cancel automation claim is made.

The combined approximately 4 GiB Horizon physical-memory objective is still unproven. Job commit differs from resident working sets and excludes controller, WebView2 and system file cache. No GPU/LLM execution, network service, package download, OS tuning or SSD scheduler was added. Outstanding limitations include no hostile-process sandbox, no arbitrary writer protocol, no release packaging, no cryptographic fixture identity, and no exhaustive handle-failure/OS policy fault injection. Reader-thread creation failure is not fault-injected; OS resource exhaustion is outside the tested normal lifecycle. Cleanup confirmation depends on Windows successfully terminating owned processes; explicit timeout errors preserve that uncertainty.
