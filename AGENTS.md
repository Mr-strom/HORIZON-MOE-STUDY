# Project Horizon — AGENTS.md

You are entering a **new, unbuilt** CPU-only / SSD-backed local LLM platform research project. Read `PROJECT_HORIZON_MASTER_HANDOFF.md` fully, and treat it as the source of truth for product intent and constraints; read `CODEX_FIRST_BUILD_PROMPT.md` for current authorized scope.

## Current task
Create only the **Horizon V1 desktop platform foundation**. The codebase is not yet created; do not claim any model runtime, SSD scheduler, trained model, benchmark or safety feature exists until actually implemented and tested.

## Hard constraints
- Windows-first; reference laptop Ryzen 7 6800HS, 16 GB RAM, NVMe SSD; **CPU-only model inference**; screen-rendering GPUs do not violate this condition.
- Approximate **4 GiB working-memory research target** includes the application and inference processes. Never equate process commit cap to a guaranteed total physical RAM bound.
- Offline-first. No automatic model downloads, cloud access, package installation, OS changes, admin access, elevated priority, BIOS/firmware tuning or long inference runs without explicit approval.
- Read-only model files; no model-generated shell or filesystem writes; separate test/mock responses clearly from real inference.
- Model-independent interface and backend adapter; protect UI responsiveness and provide cancellation.

## Development behavior
- Inspect existing workspace before editing; never overwrite an unrelated repository.
- Make the smallest coherent implementation that can be tested; do not make deceptive demonstrations.
- Build a polished accessible interface but prioritize correct process and error state management.
- For telemetry and model support, report **unknown/unsupported** rather than fabricate.
- Use controlled Windows processes and documented resource limits, not custom kernel/SSD drivers.
- No automatic step into Phase 2 (multi-GB model evaluation), training or SSD scheduler research.

## Required handoff after each coding task
Update `docs/TEST_RESULTS.md` (or explain why it could not be created) with actual commands, test results, files, limitations and next task. State which features are real and which are stubs.
