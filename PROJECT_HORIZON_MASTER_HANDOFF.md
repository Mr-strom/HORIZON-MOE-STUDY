# PROJECT HORIZON — CANONICAL MASTER HANDOFF

**Version:** 1.0  
**Date:** 30 October 2026  
**Project state:** Concept and research reviewed; **Horizon application has NOT yet been implemented**.  
**Intended audience:** The user, Codex, other coding/research agents, technical collaborators.  
**Authority:** This document records the goals, decisions, constraints, uncertainties and next build scope. It is not evidence that proposed architecture or performance has been achieved.

> **North star:** Develop a safe, offline-first, CPU-only local coding assistant and research platform that can eventually execute highly capable 20B–30B+ models with a small *measured* active memory footprint by combining SSD-backed sparse inference, intelligent scheduling, and potentially model training that makes computation more memory-efficient. **Preserve coding intelligence, sustained responsiveness, and hardware safety.**

---

## 0. Read this first — non-negotiable distinctions

1. **We are building the platform first.** No Horizon software, custom SSD inference engine, or Horizon-trained model exists yet. Earlier local Ollama/OpenCode and offline-assistant experiments are *different projects*, not Horizon deliverables.
2. **No GPU for local neural inference.** The laptop has graphics hardware, and Windows may use a GPU to draw the desktop; Horizon's ML execution must use CPU only. Remote/cloud GPUs are allowed later **only for authorized model training**.
3. **4 GiB is a target for Horizon's total active application/inference footprint, NOT 4 GiB on top of existing resident weights and NOT the entire Windows OS RAM.** It includes UI, worker, model allocations, KV, context, staging, etc. Windows page cache / file-backed RSS requires additional system-level accounting; no strict enforcement is assumed until verified.
4. **SSD stores model data; CPU executes arithmetic.** Data must enter host memory/cache to be operated on. “Run directly on SSD” means selectively read required weights/records, not an ordinary NVMe SSD computing matrix products.
5. **30B total parameters ≠ 30B active parameters/token ≠ 30B intelligence.** Dense, MoE, and learned-memory designs need different resource and quality analyses.
6. **No claimed 10–15 or 35 tokens/sec breakthrough.** All target speeds are research aspirations; no real measurement on the stated laptop with the 4 GiB constraint has been produced.
7. **Safety is architectural, not a slogan.** Avoid OS/firmware changes, runaway paging, temperature issues, uncontrolled SSD writes, privilege escalation, and model-initiated commands.
8. **Do not claim novelty for general SSD offloading, expert caches, prefetch, low-bit quantization, trained prerouters, or distillation.** Relevant published implementations exist. Novelty must be demonstrated against them.
9. **The primary user domain is CODING.** The initial platform is broadly model-agnostic, but model quality, evaluation and later specialization focus on programming and repository tasks.
10. **A polished and responsive user experience is mandatory, but UI responsiveness does not imply fast model decoding.** Never disguise loading stalls as “thinking” or invent throughput metrics.

---

## 1. Origin, evolution, and what has happened so far

### Original question
Could an ordinary laptop run a very capable ~30B or larger local model by keeping most of its learned weights on the laptop's SSD instead of buying massive GPU memory or RAM? The user considered ~4 GiB as an intelligent loading/unloading workspace, perhaps 2 GiB for loading and 2 GiB for unloading, with predictive access and extreme reuse.

### What we learned
- Naive *dense* 30B 4-bit per-token SSD weight streaming would read ~15 GB/token (before packing overhead). At an illustrative **2 GB/s effective SSD read rate**, that alone requires >=7.5 s/token. A better page cache cannot eliminate a compulsory dense full-weight sweep.
- A *sparse* MoE can store tens of billions of total parameters while activating ~2–4B or fewer per token, substantially reducing arithmetic and active traffic. Merely having 3B active, however, does not guarantee small SSD I/O or fast CPU execution.
- CPU RAM bandwidth, SSD bandwidth/latency/IOPS, OS page faults, kernel/user buffers, quantization kernels, memory pressure, KV cache growth, and heat affect realistic throughput. SSD access must be reduced, not just hidden.
- The 4 GiB proposal evolved from a **staging buffer** to an explicit **complete Horizon working-set budget**. This later, stricter meaning is authoritative for the research target. The machine still has 16 GB physical RAM, which Windows and other apps may use.
- A read-only weight cache normally needs no equivalent “unload/writeback” buffer: cold weights can simply be evicted from RAM. Small double-buffered reads plus a useful resident cache are more promising than an arbitrary 2+2 GiB partition.
- CPU L3 is ~16 MB on the Ryzen 7 6800HS. The speculative HRIME report's claim that a ~1.45 GB active set could be reused *from L3* is physically invalid. Training cannot enlarge the physical L3 cache.
- SSD-only architecture research must optimize three objectives together: **quality, active computation, and physical data movement**.

### Historical research inputs
**Astra research (preliminary):** hardware feasibility, hypotheses H1–H24 exploring small backbone + learned memory, sparse/multi-token computation, shared operators, and an *unexecuted* Python reference for cost-aware cache admission with bypass (CAB). CAB was only a candidate component, with no proven novel performance and prior art including TinyLFU and expert caching. It must not define the entire Horizon research program.

**Four Gemini Deep Research reports supplied 29–30 Oct 2026:**
- R1, *Flash-Resident 30B LLM Inference Research*: SSD/DRAM/PCIe, cache hierarchy, page faults, memory allocation, async I/O, roofline, SSD behavior.
- R2, *Algorithmic and Systems Co-Design for Out-of-Core 30B+ Language Model Inference*: real offloading methods, MoE, predictive routing, compression, and speculative decoding.
- R3, *Architectural Paradigms for Out-of-Core Language Models*: conditional learned memory, MoE, Engram, hypothetical **HMCDN-36B**.
- R4, *Sublinear and Non-Von Neumann Algorithmic Paradigms*: structured algebra, recurrent/shared operators, retrieval, hypothetical **HRIME-32B**.

**Two critical external-agent reviews:** Challenged originality, SSD limits, Windows memory accounting, Edge0 prior art, and *Cacheable by Design?* quality-locality negative result; both endorsed continued investigation with rigorous baselines, not premature claims.

### Proposed architectures — NOT implemented
- **HMCDN-36B:** proposed resident core, SSD conditional memory and routed experts, multi-zone staging. Its projected 8.5–14.2 tok/s used assumptions not validated on the Ryzen laptop; its 16 GB RAM allocations leave inadequate OS safety margin for the strict interpretation.
- **HRIME:** proposed shared/recurrent structured operators and learned lookup banks. High-speed estimates depend on questionable reuse/compute assumptions, including the impossible 1.45 GB-in-16 MB-L3 idea.
- **PAGE-LOOM:** exploratory small backbone + indexed learned computational records + page-cost-aware training. It is an unproven research hypothesis, not a validated invention or committed implementation target.
- **CAB:** cost-aware MoE cache admission/bypass. Source was written in an earlier context but not executed or measured; it is a future experimental policy only.

### Converged decision
**Platform → safe small-model baseline → honest SSD/CPU measurements → sparse model benchmark → experiment with inference scheduling → separately train/quantize/distill model → scale toward 20B/30B.** The platform must be stable and model-independent even if new training hypotheses fail.

---

## 2. Hardware and operating constraints

**Reference laptop:** ASUS ROG Zephyrus G14 (2022), GA402RJ class; AMD Ryzen 7 6800HS (8C/16T, AVX2/FMA), 16 GB RAM, 1 TB NVMe SSD, Radeon RX 6700S 8 GB and integrated graphics. Actual SSD model, CPU temperatures, RAM subtype, and OS version must be measured locally rather than assumed. Windows 10/11 is the first target; initial work is Windows-native.

**Local inference:** CPU-only. For llama.cpp, prefer a CPU-only build and additionally verify the actual active backends; current llama.cpp docs warn that `-ngl 0` alone does not necessarily disable every GPU accelerator. `--device none` is the stronger available runtime option on appropriate builds. Verify using supported version help/logs, not a guessed flag.

**4 GiB footprint:** initial research cap ~4,096 MiB *combined* Horizon UI + worker + managed model memory + KV + scratch + cache + I/O. This is not a guaranteed hard OS-resident memory ceiling. System-wide file cache, OS paging, and committed memory must be measured separately, and no system modifications should be made to artificially satisfy the metric.

**Illustrative and ADJUSTABLE 4 GiB partition (not a model-fit guarantee):**

| Component | Budget |
|---|---:|
| UI, controller, telemetry | 256 MiB |
| Resident backbone/weights/hot tensor space | 1,280 MiB |
| Cache of useful experts / model pages | 1,024 MiB |
| KV/context and sequence state | 512 MiB |
| Activation and runtime scratch | 512 MiB |
| Bounded double-buffered SSD staging | 256 MiB |
| Margin for fluctuation | 256 MiB |
| **Total** | **4,096 MiB** |

Allocations can change per model. In V1 no explicit fine-grained caching engine is promised. The OS cache can cause total RAM effects outside application-managed categories. For measurement, distinguish (a) private bytes/commit, (b) per-process working set, (c) worker process tree, (d) file-backed pages/page cache where observable, and (e) system available RAM and faults. **Do not present one number as a guaranteed complete physical footprint.**

---

## 3. Physics, performance, and honest feasibility

For quantized weights with parameter count P and b effective bits per weight, raw model size ≈ P × b / 8, before scales, group metadata, embeddings and runtime overhead. Examples at ideal 4-bit: 8B ~4 GB; 20B ~10 GB; 30B ~15 GB; 36B ~18 GB. A published Qwen3-Coder-30B-A3B GGUF Q4_K_M build is roughly 18 GB because practical packing and higher-precision non-expert tensors add overhead.

A loose *optimistic* decode lower bound is `token_time >= max(CPU_ops/effective_CPU_rate, DRAM_bytes/effective_DRAM_BW, SSD_bytes/effective_SSD_BW)`. Actual time is longer due to non-overlappable dependencies, random access, routing/metadata overhead, attention, operating system scheduling and thermal behavior.

At an illustrative effective SSD rate of 2 GB/s (NOT a benchmark of this laptop), maximum cold read budget per generated token:

| Desired decode | Max fresh SSD traffic/token (bandwidth-only) |
|---|---:|
| 5 tok/s | 400 MB |
| 10 tok/s | 200 MB |
| 15 tok/s | ~133 MB |
| 35 tok/s | ~57 MB |

These are **ceilings**, not performance predictions. Even if storage allows 133 MB/token at 15 tok/s, CPU operations and exposed SSD read latency may prevent that speed. Good average speed without short p95/maximum pauses is not a smooth demo.

Targets:
- **Engineering baseline:** safe, reliable CPU inference with a small model and responsive UI.
- **Research target 1:** ≥5 tok/s with genuinely larger sparse models while satisfying measured memory/quality constraints, if feasible.
- **Research target 2:** 10–15 tok/s with strong coding quality and small physical RAM footprint. Unverified on reference laptop.
- **Research stretch:** 30–35 tok/s. Highly speculative; no promise or percentage guarantee.
- **Quality target:** coding correctness and real repo tasks, not merely synthetic tok/s or parameter count.

---

## 4. Product requirements — what Horizon should be

### UI and UX
Polished Windows desktop interface, optimized for clarity and demo reliability:
- ChatGPT-style conversation layout with streaming output, syntax-highlighted code, copy actions, message statuses, search/history, responsive keyboard interactions, error recovery.
- **Coding-first** mode plus **Quick** and **Deep** generation profiles (these are runtime/configuration presets, **not claims that the model has magical extra reasoning**).
- Model browser/importer with known file paths, format, architecture, tokenizer/chat template and compatibility checks. Never auto-download models without explicit action.
- Sidebar with chats and selected model; resource panel with *actual* load time, first-token delay, decode tokens/sec, RAM, CPU and available temperature/storage telemetry; diagnostics accessible but not overwhelming.
- Explicit loading/prefill/generating/error/offline/safe-stop states. UI thread must not block while inference runs. A demo/mock backend must be visibly labeled; it must never masquerade as a real model response.
- Local-only initial mode. No background analytics, outbound telemetry, provider SDKs, credential collection or voice/network service as platform prerequisites.

### Model management
- Read-only GGUF first; backend-compatibility inspection; checksums when supplied; model can be unloaded safely, switched explicitly and rejected before allocation if known incompatible.
- Model switching persists conversation **text and metadata**, NOT internal KV caches. Re-tokenization/re-prefill may be required. Never promise instantaneous 30B switching.
- A separate model registry record contains source/license, architecture, total and activated params if known, quantization, model file bytes, max recommended context, owner, backend requirements and hash. Do not infer active parameters from total.
- Multi-backend adapter boundary: working CPU llama.cpp reference first; experimental SSD-specific backend later; optional offline test/mock backend for UI development.

### Context and memory
- Separate conversation history (SQLite or similarly local), current model context window, optional future summarized history and retrieval-augmented long-term memory.
- Initial context target 2K–4K tokens where supported; no assumption of unlimited context within 4 GiB. KV allocation must be explicit and bounded.
- Filesystem and repository browsing require user-selected workspace roots and read-only default; no autonomous code execution for V1.

### Observability and experiments
- Track time to first token (TTFT), prefill tok/s, warm/cold load, decode tok/s, inter-token latency p50/p95/max, 10th/50th/95th percentiles where valid, CPU utilization and throttling, memory commit/working set, SSD **physical** bytes read/written where available, queue delay and thermal indicators where accessible.
- Record per-model and per-config benchmarks with timestamp/config/provenance; distinguish measured vs estimated vs unknown.
- Snapshot machine state before and after representative runs; no benchmark scripts in first unattended pass.

---

## 5. Proposed platform architecture and stack

**Current design candidate, not irreversible decision:** Tauri v2 + React + TypeScript frontend; Rust application controller; model inference through an isolated **CPU-only llama.cpp process adapter** (or securely bound local server if necessary); SQLite for local sessions. This aims for responsive Windows UI and a reliable process boundary. Verify installed toolchain and filesystem state before choosing exact scaffolding.

```
HORIZON WINDOWS DESKTOP
   ├─ React/TypeScript UI (chat, code, models, diagnostics)
   │      ↕ typed commands/events (never arbitrary shell)
   ├─ Rust desktop/controller (Tauri)
   │      ├─ session + local DB
   │      ├─ model registry + compatibility verifier
   │      ├─ generation/session state machine
   │      ├─ resource and thermal telemetry (capability-reported)
   │      ├─ process supervisor, stop/cancel/timeout
   │      └─ backend interface / adapter registry
   │             ├─ Test/mock adapter (clearly labeled)
   │             ├─ llama.cpp CPU worker adapter (V1 reference)
   │             └─ Future SSD-aware scheduler (NOT V1)
   └─ SSD local files
          ├─ read-only model weights GGUF
          ├─ SQLite sessions + settings
          └─ bounded diagnostics

SEPARATE: GPU/cloud training workstation → verified packaged model/adapters
```

**Backend interface candidates:** `inspect_model(path) -> capability report`, `load(model_id, memory_profile)`, `generate(session_id, messages, generation_profile) -> token/status event stream`, `cancel(request_id)`, `unload()`, `get_metrics()`, `shutdown()`. Exact signatures may change but semantics must remain stable; there must be no backend-specific UI logic.

**Security model:** no arbitrary network listener by default; if a loopback HTTP backend is used, bind 127.0.0.1 only and use randomly assigned local port and per-session authentication where feasible; restrict origin and process lifetime. Prefer controlled stdio/local IPC when practical. Bind or restrict repository file roots. Sandbox untrusted model metadata strings; no executable code from model files. Avoid automatic execution of AI-generated commands. The inference worker should remain unprivileged and separately stoppable.

**Portability:** Windows first; later Linux/Apple/ARM only via documented adapters, not by assuming Windows I/O maps directly to Linux. The reference machine's installed GPU is not used for ML but need not be disabled for UI rendering.

---

## 6. Safe Windows/SSD engineering rules

### Absolutely avoid by default
No BIOS/firmware/SSD controller modifications; no overclocking, no manual voltage/frequency control; no pagefile disable/tuning; no administrator requirement; no priority-class real-time boosts; no unbounded RAM allocation; no unrestricted shell commands from the model; no hidden high-traffic web endpoints; no model conversion/training on the user's laptop without explicit authorization; no automatic multi-gigabyte downloads.

### Working set and workload safety
- Controller supervises worker in Windows Job Object where supported. **Commit limits do not perfectly bound all physical pages or OS caches**; supplement with observed system pressure and conservative margins.
- Close/cancel worker via graceful shutdown then controlled termination. Unwind model buffers and requests on failure; never require system reboot.
- Read model weights only, no permanent writeback on cache eviction. Persistence limited to small database/log settings and explicit model import operations.
- CPU concurrency configurable, start conservatively to preserve UI responsiveness and thermal margins. Do not assume an exact safe temperature; sensor availability and manufacturer's limits differ. If telemetry is unavailable, report it truthfully and use conservative performance profiles.
- Expose actual SSD host writes where attainable; guard against pagefile storms and excessive temporary writes. SSD TBW is governed primarily by write cycles, not normal reads; thermal throttling and long-term read-disturb remain relevant.
- User-controlled permissions for local workspace; no unrestricted actions.

### Initial safety gate
Discovery/architecture work is read-only until user approval for package installation, build, model download, or extended inference. A smoke-test model later may run under restricted memory and a short generation bound with explicit user approval.

---

## 7. Separate research branches — do not conflate with the platform

### Track A: accelerate existing models without changing intelligence
1. Measure CPU-only baseline with model weights resident vs out-of-core; distinguish true misses, OS cache, and prefill/decode.
2. Compare standard file mapping, explicit buffered reads, Windows `FILE_FLAG_OVERLAPPED` async `ReadFile`, potential `FILE_FLAG_NO_BUFFERING` when aligned, and memory-usage consequences. Don't assume bypass is always faster or always safer.
3. For MoE: model-aware expert layout; RAM hot pinning; cache admission (LRU/LFU/TinyLFU/CAB) under byte budgets; separate trained/untrained prefetch predictors; safe/no-output-change route in exact mode.
4. Compare to independent published baselines; do not claim novelty based on ordinary prefetch/caching.

### Track B: train a coding-capable model to use its memory hierarchy better
- Starting point: licensed existing open-weight coding model, initially fine-tuned via LoRA/QLoRA or similar on separate GPU infrastructure.
- Multiple *permitted* teacher models/quality-verified coding data may be used to improve a student. Commercial service outputs (e.g. Gemini/Claude) should NOT be assumed usable to train competing models; review exact licenses/terms and obtain permission first. Teacher responses are not model weights.
- First training hypothesis: **freeze native router and train a separate next-layer expert prefetch predictor**. Its false positives waste SSD I/O; misses cause stalls, but executed expert set and core quality remain unchanged if the runtime waits for required experts. This idea itself exists in prior art.
- Next: quality-constrained, cache-aware native routing; may degrade accuracy, so compare to frozen-router and recovery-LoRA strategies and known negative study.
- Use a loss / constrained optimization involving correctness/teacher behavior, expected SSD miss *bytes*, exposed stall time, and real CPU cost. Do NOT train to maximize hit rate while ignoring quality.
- Explore structured matrices, recurrent/shared operators, learned external memory and other architecture-first ideas separately; they are not solved by fine-tuning a dense model.

### Why code specialization?
Coding prompts show certain repeated structures (syntax, libraries, task context), potentially enabling expert reuse; this must be **measured**, not assumed. Coding success measured by executable tests on unseen tasks, repo-level benchmarks, difficult bugfixes, security and multi-file work. HumanEval/MBPP alone are vulnerable to contamination; add fresh held-out tasks, HumanEval+/MBPP+, and repo benchmark tasks with clean split and provenance.

### Failure risks
Prediction error; cache-thrashing on abrupt domain shifts; quality-locality tax; teacher conflicts; model capacity/coding quality loss; SSD random-read IOPS and transfer amplification; context growth; OS page-file writes; GPU-versus-CPU feature confusion; thermals; benchmark confounding; uncontrolled training expense. Fail honestly and retain baseline.

---

## 8. Research novelty, prior art, and what NOT to claim

1. **FlexGen (2023):** heterogeneous GPU/CPU/disk model offload for throughput-oriented batching; not this exact Windows CPU-only 4 GiB workload.
2. **Fiddler:** CPU/GPU MoE execution decisions; not the same as strict CPU-only Windows streaming.
3. **PowerInfer/PowerInfer-2, LLM in a Flash:** activation-sparse and mobile/flash-aware approaches.
4. **llama.cpp:** major CPU/GGUF reference engine. Flags for CPU expert placement are not, by themselves, proof of strict SSD memory management.
5. **Edge0 (Sep 2026):** open trained prerouter and recovery LoRA with SSD MoE. Its published ~2.9 GiB number is an *MLX allocator peak* on a 24 GB Mac, **not complete physical process+file cache**; Windows release uses **Vulkan GPU** for its neural execution; results not directly comparable to Windows Ryzen CPU-only.
6. **HotPin and other expert-pinning systems:** prefetch/pinning improvements; published speedups on very different RAM setups not direct 4 GiB proof.
7. **SpecPrefetch and other separate predictor systems:** predictions for asynchronous reads while keeping native model router intact; idea already exists.
8. **Cacheable by Design? (Suram, 2026):** locality training reduced misses substantially in 137M/340M tested MoEs but failed strict <=1% perplexity regression gate; hybrid strategies improved miss rates with a larger quality cost. Does not mathematically prove all future 20B/30B models must fail. Reproducing miss reduction alone is not a new invention.
9. **Engram and PEER:** existing learned memory/large expert pool mechanisms. External memory capacity does not automatically grant 30B-class reasoning quality.
10. **HMCDN/HRIME/PAGE-LOOM:** our speculative research variants; **not verified new systems**. Any claim of novelty requires strong paper/code audit and baseline studies.

This project may yield value in platform integration, Windows CPU safety and memory accounting, empirical Pareto-frontier characterization, or novel model/training algorithms. **Publication-quality novelty remains to be demonstrated.**

---

## 9. The actual model ladder (research proposal, not all installed)

| Purpose | Model class | Key point |
|---|---|---|
| P0 platform smoke test | Small 0.5B–3B quantized model, obtained only with permission | Verifies real CPU path and safe stop |
| P1 larger baseline | 8B-class dense Q4 / Q3 if suitable | Often too large to *fit completely* in 4 GiB; out-of-core may become slow |
| P2 true sparsity study | DeepSeek-Coder-V2-Lite 16B MoE (~2.4B active) or newer compatible model | Test expert traffic and kernel compatibility, not just total params |
| P3 intermediate | 20B-class coding-capable model chosen for active compute and license | Do not choose just for round number |
| P4 long-term target | Qwen3-Coder-30B-A3B-Instruct / similar ~30B MoE (~3B active), GGUF Q4 ~18 GB | Requires real out-of-core strategy under 4 GiB |

Note that compatibility with a backend, true expert access tracing, and availability of an appropriate quantized package must be checked rather than assumed. Quantization should be evaluated for accuracy and CPU kernel throughput; Q2/ternary is not automatically better. No cloud GPU is required for the platform phase. Cloud GPUs are for later separate training experiments.

---

## 10. Benchmarks, acceptance, and scientific safeguards

**Platform correctness:** successful cold launch; model import validation; safely mocked chat before live backend; clearly labeled mock; robust model worker lifecycle; cancellable streaming; persisted sessions; no hidden cloud activity; unprivileged process; avoid unbounded file access; high UI responsiveness under work.

**Performance:** CPU-only proof; TTFT (cold/warm), prefill speed, sustained decode speed, p50/p95 inter-token gaps, maximum pause, physical SSD read/write bytes, memory and thermal signals, per-model quantization settings. Cold and warm tests separate. Show “unavailable” when sensor cannot be accessed, not 0 or made-up values.

**Quality:** fixed prompt suite and held-out coding tests; compare equivalent model variants under same task, context, temperature and execution methodology; automated compile/test success where safe; report pass@1 and interval across tasks; also test reasoning and long context to catch capability loss.

**4 GiB reporting:** explicit definition for the metric being enforced; treat Windows commit limit, process-tree working set, file-backed resident model pages, and total system RAM pressure as separate instruments. Research claim “strict physical 4 GiB” requires supporting measurement and scope.

**Validation hierarchy:** 1) UI safe shell, 2) CPU reference backend, 3) model constraints and observability, 4) real SSD bottleneck study, 5) experimental caching/prefetch, 6) trained predictor, 7) joint model adaptation, 8) 20B/30B. An experiment may fail without invalidating the platform.

---

## 11. Immediately authorized work versus deferred work

### NOW — create the Horizon platform foundation
- Work inside a dedicated project directory; inspect existing files before changing them. Do not overwrite previous projects.
- Choose an architecture that allows Rust/Tauri/React frontend and CPU inference adapter to evolve independently.
- Build a polished, local UI with model registry, settings, session persistence, diagnostics, and clearly labeled test backend.
- Implement safe, honest mock streaming to test interaction. Where possible implement a CPU-only llama.cpp adapter that is disabled until the user explicitly selects a locally present compatible model and approves a small test.
- Expose safe stop and memory budget configuration; give realistic warnings/unsupported statuses. Define model and backend APIs and unit tests.
- Provide a `README.md`, setup instructions, architecture diagram, `SAFETY.md`, `TEST_RESULTS.md`, and future research boundary. Do not claim benchmark or backend works if not actually tested.

### LATER — do not auto-start
- Multi-gigabyte model downloads, heavy inference benchmarking, GPU training, fine-tuning/teacher datasets, structural model surgery, custom SSD scheduler, random kernel-level tweaks, OS settings changes, external API access, unapproved filesystem operations, publication claims.

**User approval required** for installs, network fetches, long compute/temperature tests, training runs, and destructive filesystem actions; follow Codex sandbox/approval workflow rather than self-authorizing.

---

## 12. Codex working rules and handoff expectations

Every new coding agent should:
1. Read **this** file and the companion `CODEX_FIRST_BUILD_PROMPT.md` and `AGENTS.md`.
2. Establish current repo and machine state through non-destructive commands only.
3. Clearly state what is implemented vs still stubbed; no fabricated tests, numbers or safety assurances.
4. Keep code and UI coherent; make small, testable commits/patches.
5. Avoid feature creep. Platform foundation is the next deliverable; *no* custom SSD model runtime yet.
6. Preserve privacy, consent and filesystem isolation.
7. Report changed files, commands executed, tests with actual outputs, limitations and next actions in `TEST_RESULTS.md`.
8. Prefer an honest working partial platform to broken “all-in-one” scaffolding.

### Suggested project layout (implementation may adapt if justified)

```
horizon/
  AGENTS.md
  README.md
  docs/
    PROJECT_HORIZON_MASTER_HANDOFF.md
    ARCHITECTURE.md
    SAFETY.md
    RESEARCH_NOTES.md
    TEST_RESULTS.md
  apps/desktop/          # Tauri/React application
  crates/core/           # policy, registries, adapters, domain data (if useful)
  crates/worker/         # isolated CPU inference worker control (later)
  tests/                 # unit/integration and adapter contract tests
  data/                  # per-user writable state at runtime, gitignored
```

Avoid committing checkpoints, logs with personal data, secret keys, binaries, generated model files, or local telemetry unless explicitly needed.

---

## 13. References and verification links

**Primary/maintained sources to audit (not all tested on the target laptop):**

- OpenAI Codex model overview — https://learn.chatgpt.com/docs/models  (GPT-6.1 Sol recommended for complex coding; Luna for focused tasks; verify current availability)
- llama.cpp repository — https://github.com/ggml-org/llama.cpp
- llama.cpp build/backend guidance — https://github.com/ggml-org/llama.cpp/blob/master/docs/build.md
- Windows Job Objects — https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects
- Windows job memory limits — https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information
- Edge0 project and caveats — https://github.com/Edge0-AI/Edge0
- *Cacheable by Design?* (Aug 2026) — https://arxiv.org/abs/2608.18261
- FlexGen code — https://github.com/FMInference/FlexGen
- Qwen3-Coder original — https://github.com/QwenLM/Qwen3-Coder
- Reference Qwen3-Coder 30B GGUF — https://huggingface.co/ggml-org/Qwen3-Coder-30B-A3B-Instruct-GGUF
- Tauri documentation — https://v2.tauri.app/
- React documentation — https://react.dev/

**User-provided context reports:** Four Gemini Deep Research text exports from 29–30 Oct 2026, two subsequent external-agent critiques, and earlier Astra project hypotheses/CAB. These informed candidate directions; their paper citations, benchmark numbers, assumed model configurations and unexecuted designs are **not automatically independently verified**.

---

## 14. One-paragraph transfer summary

Project Horizon is an unbuilt, Windows-first, offline local AI platform and associated research program. The owner wants a beautiful coding-first chat interface and interchangeable 8B→16B→20B→30B+ models, with **CPU-only local inference** and SSD-based model storage under an aspirational **~4 GiB Horizon active-memory budget** within a laptop having 16 GB physical RAM. The immediate mission is a **safe, observable, model-independent platform shell** using a proven inference backend adapter (llama.cpp) and a clearly labeled mock before any substantial model runs. Future research studies sparse MoE expert access, explicit cache admission/prefetch, Windows memory accounting and teacher–student quality-preserving hardware-aware training. Existing work such as FlexGen, Edge0, HotPin, SpecPrefetch and Cacheable by Design is prior art; neither 10–15 tok/s performance nor unchanged 30B-level coding quality has been established. Do not modify OS/firmware settings, use GPU for inference, download large models without permission, run unbounded benchmarks, or claim an algorithmic breakthrough. **Start by implementing only the platform foundation per `CODEX_FIRST_BUILD_PROMPT.md`.**
