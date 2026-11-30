# V1.3.1 validation update

Native real streaming, Stop, persistence/restart and explicitly approved owned-worker failure/reload were tested. The optional reliability-tests build labels a bounded 512-token request limit and a fixed owned-worker failure control; normal builds compile out termination and retain 128 tokens. Existing Job Objects, CPU-only verification, authenticated loopback, read-only hashes, quotas and pressure checks remain authoritative. A small fixture verifies file locks deny write/delete; the actual model SHA-256 is unchanged after testing. No new packages/models, external network calls, system settings or GPU computation were introduced.

Physical SSD attribution, thermal sensors, strict whole-desktop 4 GiB residency and a universal UI latency or total WebView memory proof remain unresolved. Real progressive chat delivery is now constrained to one unacknowledged cumulative update; terminal delivery stays independent of that credit. Native observations support responsive interaction in these runs, not universal latency guarantees. V1.4 may profile only the same approved small baseline with bounded runs; bigger-than-RAM experiments remain unauthorized and unsupported.

# Controlled CPU baseline update — 31 October 2026

The user explicitly approved the pinned official Qwen GGUF and llama.cpp CPU runtime downloads. A bounded asynchronous real adapter now runs these fixed artifacts under the existing Windows Job Object, with hashes, read-only sharing, CPU device/module verification, authenticated backend-only loopback, output/time/memory safeguards and cancellation. Mock remains explicitly simulated. No model output is executed; no GPU, OS configuration, priority, training or SSD engine changes were made. The legacy synchronous llama.cpp placeholder remains Unsupported.

This is a small real-inference baseline. It does not prove a strict combined 4 GiB physical-memory cap, physical SSD streaming performance, hostile-process isolation or readiness for larger-than-RAM experiments. Native real-inference UI responsiveness, real-runtime forced-crash recovery and repeated full load/unload endurance remain unverified. See INFERENCE_BASELINE.md for exact verified measurements and safety gaps. Historical V1-only statements below about no model downloads/inference are superseded by this authorized milestone.

# Safety and truthful reporting

Horizon V1 runs a built-in deterministic mock. No language model, llama.cpp executable, GPU inference library, training script or SSD scheduler is launched by the application.

## Enforced in this implementation

- Real inference calls fail with `Unsupported`; the renderer cannot select an executable or supply shell commands.
- Only local GGUF header reads are implemented. Model files are opened read-only and are not copied, modified or loaded as tensors. Import rejects unsupported paths and detected links/reparse points; extension and magic alone do not certify a model.
- Prompt, response, session count, registry count and serialized state limits are validated by Rust, not solely by UI controls.
- One active request; cancellable mock wait; request IDs reject stale results. Destructive session actions require UI confirmation and cannot run during a response.
- Local persistence errors are returned; corrupt state is not overwritten. A Windows exclusive file handle blocks simultaneous writers.
- No raw HTML rendering of responses/model names. Code rendering uses React text nodes. Copy is a user action and never executes text.
- Packaged UI CSP allows local assets/IPC, blocks external connections and executable embeds, and does not permit eval. No updater, analytics or provider integration is included.

## Advisory or unimplemented

The approximately 4 GiB target includes the future app/worker/model/KV/cache/staging footprint. It is **not enforced or demonstrated**. The UI reports only controller working set/private bytes and system available memory; full process tree, OS file cache and physical model-page attribution remain unavailable. Working set and private commit are different measures.

The memory, CPU thread, context and output settings are bounded configuration values for a future backend. There is no current inference allocation policy, temperature threshold, inference resource governor or automatic model compatibility decision. Windows Job Object and job-wide termination are now implemented for approved fixtures only; see `SUPERVISOR.md`. UI rendering may use Windows GPU acceleration; no neural inference is implemented.

The file inspector is not a hostile-filesystem sandbox: a concurrent filesystem actor could replace paths between validation and opening. No untrusted GGUF metadata strings or tensor contents are parsed. Per-user JSON is not encrypted. Anyone with access to that Windows account can read conversation text. A hard kill can lose unsaved partial output, although the pending message recovers as interrupted.

No system, firmware, drivers, pagefile, priority classes or GPU configurations were changed for this task. No checkpoint was downloaded and no inference/thermal stress test was run. The user explicitly approved local npm dependencies; Cargo builds used existing cached sources offline. Package install scripts were disabled. Transitive dependency vulnerability review has not been performed; installation approval is not a security audit.

## Recovery

Stop/Escape cancels the mock and saves its partial text on normal operation. Close signals cancellation and joins the mock thread. For invalid local state, the window displays an error and controller operations remain disabled; the original file is preserved. Close all Horizon instances and inspect/back up `%APPDATA%\local.horizon.desktop\state.json` before any deliberate repair. Do not delete user state automatically. Logs/checkpoints/data are excluded by `.gitignore`.

Approval is still required before future installs/downloads, real model tests, training, long computations, destructive filesystem operations or system changes. Completing this foundation does not authorize Phase 2.
