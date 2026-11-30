# CODEX — FIRST BUILD PROMPT FOR PROJECT HORIZON

> **Paste the entire prompt below into Codex after placing `PROJECT_HORIZON_MASTER_HANDOFF.md` and `AGENTS.md` in your new Horizon project folder.** Recommended: GPT-6.1 Sol, Medium reasoning. It is fine for Codex to read these markdown files as the authoritative context.

---

You are the lead desktop engineer implementing **Project Horizon** on my Windows laptop. **Read `PROJECT_HORIZON_MASTER_HANDOFF.md` and `AGENTS.md` fully before changing files.** If they are not in the working directory, first locate them within the workspace; if missing, tell me and continue only from this prompt with explicit assumptions. This is a NEW project; avoid modifying existing AI assistant, Ollama, OpenCode or other repositories.

## Mission for this single task

Build a polished, locally runnable **Horizon V1 platform foundation**: offline-first desktop UI, modular controller, model registry, chat session persistence, stable inference backend contract, safe process management skeleton, real diagnostics where possible, and **clearly labeled mock chat streaming**. Make actual code, not just a design or a plan. **Do not** train models, build a novel SSD streaming engine, or download/load any multi-GB models in this first run.

The long-term system will use **CPU-only** neural inference with interchangeable GGUF models and later research into SSD-backed sparse MoE caching. This first task must provide a credible foundation rather than pretend to deliver 30B at 15 tok/s.

## Hardware / safety constraints

- Reference: Windows 10/11, AMD Ryzen 7 6800HS, 16 GB installed RAM, NVMe SSD, AMD graphics available for screen rendering; **never use GPUs for neural inference**.
- Target **~4 GiB total Horizon application + inference working-memory footprint**. It is *not* a proven global Windows physical-memory limit; explicitly distinguish process private commit, working set, mapped-file residency and system pressure.
- Absolutely no BIOS/firmware/driver/SSD controller/pagefile changes, priority boosts, overclocking, registry modifications, elevated privileges or unnecessary firewall rules.
- No automatic model downloads, package/toolchain installation, cloud requests, telemetry upload, model conversion, training, long stress tests, or heavy inference without asking for approval through Codex's normal approval mechanism.
- Read-only model files. Use least privilege. No arbitrary shell/code execution from model outputs or chat messages.
- Preserve laptop usability, leave CPU headroom, support cancel/stop and safe recovery.

## Preferred stack, subject to environment inspection

- **Tauri v2 + React + TypeScript** desktop application, with clean accessible UI (dark/light system theme, polished typography, code highlighting, helpful empty states).
- **Rust** controller for model registry, session lifecycle, settings, worker supervision and resource policy. Use SQLite for local chat/session persistence if feasible with the available toolchain; otherwise isolate a repository interface and document the limitation, do not fake persistence.
- Backend adapter interface with `MockBackend` (works now, clearly labeled) and `LlamaCppCpuBackend` (safe CPU-only adapter scaffold, optionally functional if a compatible binary is already locally installed). Use a safe local IPC/process model; no network listener by default. Do not compile an inference engine from scratch in this run.
- Keep UI independent of model backend; typed request/response/events; controller owns all permission checks.

If the preferred stack cannot build because prerequisites are missing, do not secretly install anything. Produce best-effort valid source, identify exact prerequisites, keep implementation testable to the greatest extent possible and report what you could/could not verify.

## Functional platform scope (implement, not merely describe)

1. **App shell:** responsive left sidebar for conversations, chat area, selectable model/backend, top toolbar with mode (Quick / Deep), a right-side optional diagnostics panel, prominent Start/Stop and status. Code blocks with copy, multiline input with keyboard send, polished loading and error states. No misleading simulated “thinking” panels.
2. **Model registry/import:** UI to select an existing local `.gguf` path or a test entry; inspect basic file metadata without allocating or copying multi-GB content; validate path, extension, accessibility and file size; show `Supported`, `Unknown`, `Incompatible` with honest explanations. Do not assume all GGUF architectures are supported. Never auto-load large weights.
3. **Chat sessions:** session listing, create/rename/delete with confirmation, local persistence (or clearly documented stub if impossible), messages with timestamps; saved text is backend-agnostic. No claim that KV state can survive model switching.
4. **Mock streaming:** deterministic short demonstration outputs, chunked to exercise UI token streaming and cancellation. UI must visibly state **DEMO / MOCK BACKEND — no language model is running**. This is for platform tests only; it does not produce meaningful model intelligence or performance benchmarks.
5. **Backend API:** define stable typed `inspect`, `load`, `stream_generate`, `cancel`, `unload`, `metrics`, `shutdown` behaviors; error enums and cancellation handling. Isolate a future SSD streaming adapter without implementing it.
6. **Safety controller:** bounded configuration defaults, no GPU inference, stop/kill supervisor design; enforce what is safely enforceable and mark observational/advisory limits as such. If a llama.cpp worker path is supported, validate CPU backend settings and use `--device none` where appropriate in current installed version; do not assume `-ngl 0` suffices. Do not launch arbitrary executables based on model text.
7. **Diagnostics:** actual app/worker status, memory budget and best-effort process memory; use real CPU/SSD/thermal sensors only where APIs support them. Unknown telemetry must say `Unavailable`, not made-up 0 °C or fabricated tok/s. Mock backend must not output fake production benchmarks.
8. **Quality:** modular components, reasonable tests, clear startup instructions, keyboard/accessibility checks, graceful error handling, no credentials, no external services.

## Project organization

Inspect the current working directory. If it's not a clean Horizon workspace, create a dedicated `horizon` child directory without overwriting existing content. Keep sources and docs organized, add `.gitignore` for models, secrets, DB, binary outputs, local traces. Suggested docs: `README.md`, `docs/ARCHITECTURE.md`, `docs/SAFETY.md`, `docs/TEST_RESULTS.md`.

Do not overengineer monorepo complexity for its own sake. Use small, explicit modules and keep the `Backend` boundary easy to replace.

## Concrete implementation and verification requirements

- First **inspect** installed tooling (Rust/Cargo, Node/NPM, Tauri prerequisites, platform) and the current workspace, safely and without side effects; never edit any unrelated project.
- Build the application source. Validate tests/lint/typecheck/build only with installed tools; request approval before any install or network fetch.
- If build/testing isn't possible, report precisely what is missing, and finish working source and docs to the degree possible. Do not claim test success or “CPU-only verified” without a real check.
- Avoid large real-model loading in the first run. At most enumerate an existing user-selected model path and show an import metadata preview.
- Implement a `stop` action that cancels mock streaming immediately and provides a stable foundation for future real worker termination.
- Explain test coverage for model-state transitions, cancellation, invalid file path, session persistence and mock/nonmock labeling.
- Document all exact local commands used, test results, errors, changed files, open issues and next safe work in `docs/TEST_RESULTS.md`.

## Completion criteria for this task

The user can open an attractive Horizon desktop foundation (if required toolchains are present), create and revisit chats, see a clearly labeled mock answer stream, cancel it, inspect safe model import metadata without loading a model, and view honest resource/status information. The app has a modular CPU-only backend contract ready for a later llama.cpp reference adapter and controlled small-model smoke test.

**Strict exclusions for this task:** custom SSD I/O/caching implementation; ML model training/fine-tuning; automatic downloading of any model; unsupported 4 GiB memory guarantees; live 8B/16B/30B stress tests; OS/driver/firmware tuning; unapproved installs; unrestricted code execution; hidden network telemetry.

## Final response format from Codex

Provide (1) what was actually implemented, (2) exact files changed, (3) build/run commands, (4) tests run with actual outcomes, (5) any missing dependencies or approvals, (6) hardware safety and CPU-only limitations, and (7) the **single recommended next scoped task**. Be explicit about mock-only versus real inference. Do not begin the next task automatically.

---

## Optional model selection for Codex

- Initial architecture + cross-file build: **GPT-6.1 Sol (Medium)**, model ID `gpt-6.1-sol` when available.
- Narrow, repetitive follow-up edits: **GPT-6 Luna**, model ID `gpt-6-luna` when available.
- Defined UI refinements: **GPT-6.1 Terra**, model ID `gpt-6.1-terra` when available.
- High-effort review if necessary: GPT-6 Astra or Sol High; not necessary for every styling change.
- “GPT-6.1 Swirl” is **not** a verified official model name. Likely means **GPT-6.1 Sol**. Availability depends on account/client/rollout.

Reference: https://learn.chatgpt.com/docs/models
