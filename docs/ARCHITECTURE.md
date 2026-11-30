# Architecture

Update: the fixture-only Windows supervisor is implemented in `crates/horizon-core/src/supervisor.rs`; see `SUPERVISOR.md`. The CPU inference adapter remains disabled.

```mermaid
flowchart LR
  UI[React / TypeScript window] <-->|Typed commands and request-scoped events| TAURI[Tauri Rust commands]
  TAURI --> CORE[Controller / bounded domain state]
  CORE --> REPO[Repository trait]
  REPO --> JSON[Local JSON state]
  TAURI --> MOCK[Dedicated mock thread / cancellation signal]
  MOCK --> CONTRACT[Backend trait]
  CONTRACT --> STUB[Disabled llama.cpp CPU adapter]
  TAURI --> INSPECT[24-byte read-only GGUF header inspector]
  TAURI --> DIAG[Windows memory APIs]
```

The UI never invokes a shell or receives unrestricted filesystem capabilities. It sends a selected model path to the Rust inspector, which validates and reads it without loading tensors. Registry writes reinspect the path instead of trusting a renderer-supplied model record. The only plugin permission beyond core Tauri functions is the user-initiated open-file dialog.

`crates/horizon-core` has no Tauri dependency. Modules separate domain validation, persistence, controller transitions, model inspection, backend contracts and diagnostics. `src-tauri/src/main.rs` wires commands to the core. Blocking controller/storage operations use Tauri's blocking task pool. Stream generation runs on a named dedicated thread. No inference worker process exists yet.

## Lifecycle

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> Prepared: Validate / save prompt and pending response
  Prepared --> Streaming: Frontend installs ticket then starts worker
  Prepared --> Cancelled: Cancel before worker starts
  Streaming --> Stopping: Cancellation signal
  Stopping --> Cancelled: Worker wakes / saves partial output
  Streaming --> Complete: Save output
  Streaming --> Error: Adapter or event failure
  Cancelled --> Idle
  Complete --> Idle
  Error --> Idle
```

Preparation and start are separate commands so a fast worker cannot send events before the frontend knows its request ID. Events contain request, session and message IDs and cumulative text. The UI discards events for stale requests. The controller rejects concurrent generations, stale final results, session deletion and configuration changes during a request. A condition variable wakes the mock worker immediately on cancellation; it does not wait for the next demo interval. Exit signals cancellation and joins the mock thread. This join is suitable for the bounded built-in mock only, not a future potentially hung inference engine.

Backend contract: inspect, load, stream_generate, cancel, unload, metrics, shutdown. `MockBackend` implements deterministic chunks and an explicit load/unload state. `LlamaCppCpuBackend` performs basic inspection, but refuses load and generate with `Unsupported`. No CPU runtime flags are guessed or executed.

## Persistence

`Repository` defines load/save. JSON is real local persistence, selected because Rust serde/JSON crates were cached while a complete Rust SQLite adapter was not. Snapshot writes are capped, synchronized and replaced within one directory. Write failures preserve the prior persisted snapshot. Mutations become active only after successful saves, except final response text remains available in memory after a reported completion-save failure. A Windows no-sharing file lock serializes app instances. There is no database migration beyond explicit schema version 1 validation.

## Diagnostics

`GetProcessMemoryInfo` reports the Rust controller working set and private usage. `GlobalMemoryStatusEx` reports physical system total/available memory. Measurements exclude WebView2 descendants, mapped-file attribution and OS cache, so no combined Horizon footprint is claimed. Unsupported values use null/Unavailable. No mock token-speed or TTFT metric is emitted. UI refresh is every three seconds.

## Future process-supervisor boundary — design only

Before enabling `LlamaCppCpuBackend`, introduce a separate Windows supervisor with these independently tested behaviors:

1. Validate a user-selected local CPU-only binary against a pinned supported version, help and backend inventory. Runtime flags must be supported; `-ngl 0` alone is insufficient evidence. No launch command from message text.
2. Create a restricted unprivileged process, assign it to a kill-on-close Job Object before workload execution, inherit only required IPC handles and use no network listener by default.
3. Enforce documented process commit/time/output limits, while measuring private bytes, working sets, process tree and system pressure separately. Never label a Job Object commit limit a global physical RAM guarantee.
4. Bound stdout/stderr and requests. On stop, signal graceful cancellation, wait a short deadline, terminate the Job Object if needed, reap all handles/processes, and persist the terminal state.
5. Verify this first with harmless fixture workers (normal exit, hangs, crash, child spawn, malformed protocol). Only then request approval for a short test with a selected small model.

No custom SSD engine, kernel driver or training component belongs in this V1 foundation.
