# Project Horizon: A Parity-First, Bounded CPU/ggml Study of Staged Sparse-MoE Execution

**Date:** 28 November 2026 (record of build thread 30 October–12 November 2026)  
**Repository:** `C:\Users\pkuma\projects\HORIZON` (no `.git` metadata; chronology derived from dated conversation records and milestone reports)  
**Target Hardware:** Windows 11, AMD Ryzen 7 6800HS (8 cores / 16 threads), 16 GiB RAM, 1 TB NVMe SSD (AMD Radeon RX 6700S 8 GB intentionally unused for model inference)  
**Author(s):** `[TODO-AUTHOR]`

---

## 1. Abstract

We present Project Horizon, an engineering study of bounded CPU execution for sparse Mixture-of-Experts models. Horizon separates a tested local desktop assistant from a research harness that validates exact routing, mixed Q4_K/Q6_K FFN computation, GGUF range validation, byte-bounded caching, persistent KV/session ownership, and an eight-token OLMoE sequence whose 402,432 logits are bit-exact against a pinned llama.cpp reference. We report component memory accounting and bottleneck decomposition. We do not demonstrate physical SSD speedup, cold-cache behaviour, whole-system 4 GiB residency, production desktop integration, broad model quality, or algorithmic novelty. We contribute a parity-first evaluation protocol, reproducible artifacts, and negative findings for future SSD-backed MoE work.

---

## 2. Introduction

Executing local coding and chat language models on a single consumer laptop is constrained by finite host memory, thermal limits, and the need to preserve ordinary interactive responsiveness. Project Horizon was initiated on a Windows 11 laptop equipped with an AMD Ryzen 7 6800HS processor (8 cores / 16 threads), 16 GiB of system RAM, a 1 TB NVMe SSD, and an AMD Radeon RX 6700S with 8 GB of graphics memory. Under the project's hardware constraints, the discrete Radeon GPU is deliberately excluded from model inference. All inference work targets the host CPU within bounded memory and process-supervision controls. Dense models that exceed comfortable CPU memory budgets either degrade host responsiveness or cannot remain permanently resident alongside everyday workloads.

Sparse Mixture-of-Experts (MoE) architectures offer a structural opportunity for bounded CPU execution. In a sparse MoE model such as OLMoE-1B-7B-0924-Instruct, each of the 16 transformer layers contains 64 feed-forward experts, of which a learned router selects top 8 per token, leaving 56 experts inactive for that token. Combined with quantized weight formats—specifically Q4_K, Q6_K, and F32 tensors—selective activation separates total parameter storage on disk from the subset of expert weights required during a single forward step. In principle, a staged provider can resolve only the router-selected expert byte ranges from a GGUF checkpoint, execute their quantized feed-forward networks on CPU, combine outputs using the original routing weights, and manage resident tensors under an explicit byte budget.

Turning that structural opportunity into a reliable systems design requires solving two distinct engineering problems that are frequently conflated: building a safe, inspectable local desktop assistant, and validating an exact, lifetime-safe native sparse-execution path. Early local experiments showed that generation speed alone does not imply coding correctness, and that isolated synthetic benchmarks do not establish end-to-end inference behaviour. Project Horizon therefore enforced a strict separation between two tracks throughout its development:

1. **Product Desktop Track:** A Tauri, React, TypeScript, and Rust desktop application providing JSON chat persistence, model registry inspection, explicitly labeled deterministic **mock** streaming (fixture text, never model output), Windows Job Object worker containment, bounded IPC, telemetry, and supervised CPU execution of a small dense model (Qwen2.5-Coder-1.5B-Instruct Q4_K_M) via an authenticated loopback `llama-server`.
2. **Research Executable Track:** A standalone Rust and C/C++ research crate (`horizon-cache-prototype`) and isolated native worker harness that incrementally tests synthetic cache policies, GGUF v3 manifest range validation, quantized F32/Q4_K/Q6_K tensor execution, exact top-8-of-64 routing, installed ggml CPU graph boundaries, persistent KV/session ownership, and authentic OLMoE-1B-7B-0924-Instruct execution compared against a separate pinned `llama_decode` reference. The research executable is not integrated into the desktop application.

Throughout this report, "documented" means recorded as passed in milestone receipts and reports rather than independently re-executed for this document; "parity" denotes bit-exact numerical agreement against the pinned llama.cpp/ggml reference. Because the candidate and reference paths share pinned llama.cpp/ggml math kernels, parity validates integration, routing preservation, tensor-view alignment, and session lifetime management rather than independently validating every underlying math kernel. Within this scope, we make four concrete contributions:

* **We document** a nine-gate, parity-first systems engineering progression from a supervised Windows desktop shell and small dense CPU baseline (`Qwen2.5-Coder-1.5B-Instruct`) through synthetic cache/FFN/routing fixtures to an eight-token authentic OLMoE sequence in a single persistent session with 402,432 bit-exact logits against a pinned reference.
* **We release** a structured artifact record comprising pinned model/runtime revisions, GGUF manifest inspection scripts, bounded range-acquisition receipts (494 range requests, zero retries), per-token JSON comparison logs, and versioned milestone documentation under explicit protected-file verification.
* **We characterise** exact component allocation plans, Job Object commit readings, observed working sets, logical read-byte accounting across 8,647,906,848 logical bytes, and per-token bottleneck decompositions showing where time is spent between expert preparation, nested integrity verification, read API calls, and graph execution.
* **We report negative findings** that constrain future work: why per-token cache lifetime yielded 0 hits and 16,384 misses despite 40–75 of 128 adjacent-token route reuse, why logical read API bytes cannot be conflated with physical I/O under Windows caching, why duplicate validation dominated synthetic and real timings, why a source novelty audit found no distinct algorithm and triggered a research freeze, and which product and research capabilities remain undemonstrated.

---

## 3. Related Work

Horizon's research harness sits alongside an active literature on memory-constrained sparse MoE execution. Prior systems fall into three primary families. Following the project's research freeze and prior-art review mandate, each system below is catalogued with its mechanism marker and an explicit statement of what Horizon does not claim to improve.

### 3.1 Expert Offloading and Caching Systems

Systems in this family keep inactive MoE experts in slower memory or storage and cache active subsets in fast memory. **HOBBIT** investigates mixed-precision or selective expert offloading and caching for memory-constrained sparse MoE inference `[AMBIGUOUS: mechanism details not in sources]` `[CITATION: author to supply]`; Horizon does not claim to improve HOBBIT's caching efficiency, precision trade-offs, or storage throughput. **MoE-Infinity** coordinates activation-aware expert offloading and caching across memory tiers `[AMBIGUOUS: mechanism details not in sources]` `[CITATION: author to supply]`; Horizon does not claim lower latency, higher cache hit rates, or broader hardware support than MoE-Infinity. **Edge0** targets memory-bounded sparse MoE deployment on edge hardware `[AMBIGUOUS: mechanism details not in sources]` `[CITATION: author to supply]`; Horizon does not claim superior edge throughput or smaller physical memory residency than Edge0. **FlashMoE** optimizes expert transfer and execution scheduling for sparse MoE models `[AMBIGUOUS: mechanism details not in sources]` `[CITATION: author to supply]`; Horizon does not claim improved I/O overlap, kernel fusion, or end-to-end speed relative to FlashMoE.

### 3.2 Routing-Aware and Prefetch Systems

A second family exploits routing structure across tokens or layers to predict, reshape, or compress expert access. **Oracle-MoE** leverages routing lookahead or prediction to guide expert placement and prefetching `[AMBIGUOUS: mechanism details not in sources]` `[CITATION: author to supply]`; Horizon implements no prefetch predictor and does not claim to improve routing prediction or miss hiding over Oracle-MoE. **ReMoE** restructures or reformulates sparse MoE routing and activation behaviour `[AMBIGUOUS: mechanism details not in sources]` `[CITATION: author to supply]`; Horizon performs zero training or model modification and preserves exact pretrained router outputs, so it does not claim improvements over ReMoE. **MoBE** addresses compact or structured expert representation for sparse MoE models `[AMBIGUOUS: mechanism details not in sources]` `[CITATION: author to supply]`; Horizon operates strictly on unmodified GGUF Q4_K, Q6_K, and F32 tensors and does not claim any representation compression advantage over MoBE.

### 3.3 llama.cpp SSD Streaming and Upstream PR #25294

Within the ggml/llama.cpp ecosystem itself, two upstream efforts directly overlap Horizon's execution substrate. **llama.cpp SSD streaming** explores reading model tensors from storage on demand within the llama.cpp runtime `[AMBIGUOUS: mechanism details not in sources]` `[CITATION: author to supply]`; Horizon does not claim faster storage streaming, lower physical I/O, or production runtime integration relative to llama.cpp SSD streaming. Upstream **llama.cpp PR #25294** addresses MoE expert management and offloading within llama.cpp `[AMBIGUOUS: mechanism details not in sources]` `[CITATION: author to supply]`, and an investigated upstream `llama_moe_cache` implementation depended on GPU/IGPU behaviour and already-resident host weights rather than a CPU-only, SSD-backed loader. Comparison between Horizon's harness and PR #25294 remains incomplete, and Horizon does not claim architectural superiority or performance improvements over PR #25294.

A source novelty audit found SHA, generations, leases and completion fences are established techniques; a distinct algorithm is not shown. We therefore position Horizon as an engineering and evaluation contribution, not a new algorithm.

---

## 4. System Design

Project Horizon enforces an architectural boundary between its **product desktop track** and its **research executable track**. No production UI command invokes the sparse MoE harness, and no experimental research binary modifies protected desktop state or Qwen inference paths.

### 4.1 Product Desktop Track

The desktop application is implemented with Tauri 2, React 19, TypeScript 5.9, Vite 7, and a Rust Cargo workspace (`horizon-core` and `src-tauri`). Requests flow sequentially through isolated layers:

$$\text{React/TypeScript UI} \rightarrow \text{Tauri Commands/Events} \rightarrow \text{Trusted Rust Core} \rightarrow \text{JSON Repository + Windows Job Object}$$

$$\rightarrow \text{Bounded Worker IPC} \rightarrow \text{CPU Inference Adapter} \rightarrow \text{Authenticated Loopback } \texttt{llama-server} \rightarrow \text{ggml CPU + Qwen GGUF}$$

Key architectural controls in the product track include:

* **Strict Trust Boundaries:** The React frontend has no arbitrary shell execution, no arbitrary process launch, no model-generated file write capability, no automatic network downloads, and no cloud API integration. A separate harmless fixture worker (`src/bin/fixture.rs`) supports IPC diagnostics independently of the real inference worker (`src/bin/inference_worker.rs`).
* **Deterministic Mock Mode:** When no real model is selected, the UI can stream deterministic **mock** text. Mock output is explicitly labeled in the interface as fixture output and is never presented as model output.
* **Bounded Local Persistence:** Application state is stored as JSON under Windows `AppData` behind a repository abstraction (SQLite was deferred). Writes use atomic pending-file save-and-replace protection with explicit save-status and retry diagnostics. Hard state bounds enforced in `domain.rs` are:
  * Serialized state maximum: **16 MiB**
  * Maximum chats: **100**
  * Maximum messages per chat: **200**
  * Maximum model registry entries: **100**
  * Maximum prompt length: **16,384 UTF-8 bytes**
  * Maximum stored message length: **32,768 bytes**
  (Exact tuning rationale for these numeric bounds is `[AMBIGUOUS: not in sources]`.)
* **Windows Process Supervision and IPC:** Child workers are launched suspended and immediately assigned to a Windows Job Object via `windows-sys` before execution resumes. The supervisor enforces commit bounds (Job commit cap **2,560 MiB**), restricted owned handles, cooperative cancellation over versioned JSON `stdin`/`stdout` IPC with separate `stderr`, bounded frames/queues/deadlines, acknowledged UI output delivery (`delivery.rs`), and Job Object process-tree termination fallback. Runtime health thresholds require startup available RAM $\ge 3\text{ GiB}$ and trigger cleanup below **768 MiB**, with optional telemetry sampling at approximately **1 Hz**. Crucially, the Job commit cap of 2,560 MiB constrains job commit accounting only; it does not enforce a whole-system physical RAM bound.
* **Small Dense CPU Model Path:** Real desktop inference runs pinned `Qwen2.5-Coder-1.5B-Instruct` Q4_K_M (`f86cb2c1fa58255f8052cc32aeede1b7482d4361`) through official Windows CPU `llama.cpp` `b12015` (reported `0.8.0-dev`, commit `a34de8618b25dfc32ee43749db47d767a9f0a25d`) over authenticated loopback with artifact hash verification. Configuration is fixed at **4 CPU threads**, **1 request/slot**, context **2,048**, default output cap **128 tokens** (user-selectable **128 / 256 / 384** with explicit finish, truncation, cancellation, or unknown labels and no auto-continuation), zero GPU layers, no speculative decoder, and request-context unloading after completion or cancellation.

### 4.2 Research Executable Track

The research track lives in a standalone Cargo crate (`crates/horizon-cache-prototype`) and an isolated real-token worker (`artifacts/v2_0a_r/real-token/worker/src/main.rs` paired with `artifacts/v2_0a_r/native/runtime-harness/learned_layer_exec.cpp`). It has no runtime dependency on the desktop UI or Qwen worker. Its execution pipeline operates as follows:

$$\text{Pinned GGUF v3 Manifest/Ranges} \rightarrow \text{Exact (Layer, Expert, Projection) Identity} \rightarrow \text{Rust Bounded Cache (LRU, Validation, Generations, Leases)}$$

$$\leftrightarrow \text{Pinned C ABI} \rightarrow \text{Native llama.cpp/ggml CPU Graph} \rightarrow \text{Comparison vs. Separate Standard } \texttt{llama\_decode}\text{ Reference}$$

Three structural mechanisms define the research harness:

1. **Manifest-Driven Range Addressing:** A bounded GGUF v3 parser extracts exact byte offsets and sizes for every `(layer, expert, projection)` tuple and validates Q4_K/Q6_K block alignment before any tensor data is supplied. Unsupported tensor layouts or metadata mismatches are rejected prior to execution.
2. **Byte-Bounded Rust Cache and C ABI Seam:** The Rust provider manages payload occupancy (resident, leased, and pending payload bytes—not whole-process physical RAM) under an LRU policy that evicts the least-recently-used unleased eligible entry. Each resident entry carries a generation token and an active lease counter across the C ABI so stale views, stale generations, stale identities, and stale slot mappings are rejected. An early C ABI bug omitted the layer ID, causing cross-layer cache identity collisions; V1.9.4 corrected this by passing explicit layer IDs through the C ABI and testing per-layer leases.
3. **Opaque Owned Persistent Session:** Early native calls destroyed local model and KV structures upon return while KV pointers still referenced model parameters, creating dangling-lifetime defects. The V2.0A persistent-session repair introduced an opaque owned session structure retaining model parameters and all **16 F16 KV owners** across autoregressive steps, paired with synchronized teardown after evaluation completion.

### Figure 1 (F1) — Architecture Figure Caption and Drawing Brief

> **Figure 1 (F1): Layered Architecture of Project Horizon.** *Caption:* Separation between the Project Horizon desktop product track (left, running Qwen2.5-Coder-1.5B-Instruct Q4_K_M or labeled deterministic mock output under Windows Job Object supervision) and the standalone sparse-MoE research executable track (right, validating OLMoE-1B-7B-0924-Instruct against a separate pinned `llama_decode` reference). No production execution path connects the desktop interface to the sparse-MoE research harness.

**Drawing Specification (for author diagramming):**
* Draw two side-by-side vertically stacked architectural columns enclosed in separate dashed containers labeled **"Track 1: Product Desktop Application (Tested)"** (left) and **"Track 2: Standalone Research Executable (Not Integrated into Desktop)"** (right).
* Place a bold vertical divider labeled **"Hard Isolation Boundary — No Production MoE Path"** between the two columns. Do **not** draw any arrow connecting the desktop UI or Rust core to the MoE cache or OLMoE worker.
* **Left Column (top to bottom):** `React 19 / TypeScript UI (Mock Label + Diagnostics)` $\rightarrow$ `Tauri 2 Commands & Events` $\rightarrow$ `Trusted Rust Core (horizon-core)` branching right to `JSON Store (AppData, 16 MiB cap, atomic replace)` and `Windows Job Object (2,560 MiB commit cap)` $\rightarrow$ `Bounded JSON stdin/stdout IPC + stderr` $\rightarrow$ `Supervised inference_worker.rs (separate from fixture.rs)` $\rightarrow$ `Authenticated Loopback llama-server` $\rightarrow$ `ggml CPU + Qwen2.5-Coder-1.5B Q4_K_M`.
* **Right Column (top to bottom):** `Pinned GGUF v3 Manifest (OLMoE rev e26cdcd)` $\rightarrow$ `Exact (Layer, Expert, Projection) Range Resolver` $\rightarrow$ `Rust Bounded Cache (LRU, Generations, Leases, Integrity Callbacks)` $\leftrightarrow$ `Pinned C ABI Seam` $\rightarrow$ `Opaque Owned Persistent Session (Model Params + 16 F16 KV Owners)` $\rightarrow$ `Native llama.cpp/ggml CPU Graph (Attention, Exact Top-8/64 Router, Mixed Q4_K/Q6_K FFN, Norm, Logits)` $\rightarrow$ dotted comparison arrow to a separate right-hand box labeled `Reference Process: Standard llama_decode (Shared Kernels, Peak Commit ~4.31 GB)`.

---

## 5. Methodology

Horizon followed an incremental, parity-first validation methodology designed to isolate numerical, layout, lifetime, and accounting errors before executing real sparse weights.

### 5.1 Nine-Gate Parity-First Ladder

Each research capability passed through an explicit gate before advancing to the next stage:

1. **Gate 1 — Synthetic F32 Parity (V1.8):** Validate baseline CPU ggml `0.28.0` graph execution on synthetic F32 tensors.
2. **Gate 2 — Synthetic Q4_K Projection Parity (V1.8.1):** Validate native Q4_K block layout (256 values / 144 bytes per block) on synthetic projections.
3. **Gate 3 — Mixed Q4_K/Q6_K FFN Parity (V1.8.4–V1.8.6):** Inspect pinned GGUF v3 metadata (V1.8.2–V1.8.3), validate one approved real Q4_K gate projection (V1.8.4), validate synthetic full SwiGLU FFN with Q4_K gate/up and Q6_K down (V1.8.5), and validate a real single-expert mixed-quant FFN with slot leases (V1.8.6).
4. **Gate 4 — Exact Native Routing (V1.9):** Validate top-8-of-64 routing semantics (preserving expert IDs, ordering, and gate bit values) over synthetic mixed Q4_K/Q6_K FFNs and wire layer-aware C ABI identity (V1.9.4).
5. **Gate 5 — Full Layer and Graph Boundary (V1.9.1–V1.9.5):** Validate tensor-view lifetimes, lease retention, cancellation, and context allocation growth at the installed ggml CPU graph boundary (V1.9.1), then integrate native attention, F16 KV retention, residual connections, and two-token synthetic continuity (V1.9.5A–F).
6. **Gate 6 — 16-Layer Synthetic Runner and Output Head (V1.9.5–V2.0A):** Validate conservative memory plans across 16 synthetic layers, catch format mismatches (invalidating an exploratory pass when a Q6_K fixture collided with Q4_K metadata), and validate full synthetic final normalization plus Q6_K `[2048, 50304]` output head with deterministic lowest-vocabulary-index argmax tie-breaking.
7. **Gate 7 — Persistent Opaque Owned Session (V2.0A):** Replace single-call local teardown with an opaque owned session retaining model parameters and KV owners across multi-token evaluations with synchronized teardown.
8. **Gate 8 — Bounded Real Checkpoint Acquisition and Verification (V2.0A):** Acquire the pinned OLMoE-1B-7B-0924-Instruct GGUF checkpoint under explicit byte-budget authorization and verify whole-file SHA-256 and all 195 tensor descriptors.
9. **Gate 9 — Authentic Eight-Token OLMoE Parity (V2.0A):** Execute 1-token, 2-token, and 8-token persistent-session autoregressive sequences using real checkpoint weights and compare every output logit and intermediate F32/route value against a separate standard `llama_decode` process.

### Figure 2 (F2) — Parity Gate Ladder Caption and Drawing Brief

> **Figure 2 (F2): Nine-Gate Parity-First Validation Ladder.** *Caption:* Progression from synthetic F32 and quantized Q4_K/Q6_K fixtures (Gates 1–7) to bounded real-checkpoint acquisition (Gate 8) and authentic eight-token OLMoE parity against a separate pinned `llama_decode` reference (Gate 9).

**Drawing Specification (for author diagramming):**
* Draw a horizontal left-to-right pipeline of nine connected rectangular gate boxes with directional arrows.
* Color-code each box with an explicit top badge: **Synthetic** (light blue) for Gates 1, 2, 4, 5, 6, 7; **Mixed (Synthetic + Real Single-Expert)** (striped blue/green) for Gate 3; and **Real Checkpoint** (light green) for Gates 8 and 9.
* Label the nine boxes verbatim from left to right: (1) `F32 Parity [Synthetic]`, (2) `Q4_K Projection [Synthetic]`, (3) `Mixed Q4_K/Q6_K FFN [Synthetic -> Real 1-Expert]`, (4) `Exact Top-8/64 Routing [Synthetic]`, (5) `Graph Boundary & Full Layer [Synthetic]`, (6) `16-Layer + Q6_K Head [Synthetic]`, (7) `Persistent Opaque Session [Synthetic]`, (8) `Bounded GGUF Acquisition [Real]`, (9) `8-Token OLMoE Parity [Real]`.
* Beneath Gate 6, include a small red callout arrow: `Defect Caught: Q6_K/Q4_K mismatch & 595,089,280 B > 416 MiB cap -> stopped & fixed`.

### 5.2 Numerical Parity Criteria

For every compared tensor vector $x$ (candidate) and $y$ (reference) of length $n$, Horizon evaluates maximum absolute error and root-mean-square error:

$$\text{MaxAbs} = \max_i |x_i - y_i|$$

$$\text{RMSE} = \sqrt{\frac{1}{n} \sum_{i=1}^{n} (x_i - y_i)^2}$$

Bit-exact parity requires $\text{MaxAbs} = 0$, $\text{RMSE} = 0$, and zero reported relative error across every compared element, alongside exact preservation of selected expert IDs, ordering, and routing gate bit patterns. Because both the candidate research executable and the reference `llama_decode` process invoke the same pinned `llama.cpp`/`ggml` CPU kernels (`a34de8618b25dfc32ee43749db47d767a9f0a25d`), bit-exact parity validates Horizon's integration—manifest slicing, cache leases, C ABI identity, graph wiring, and KV ownership—rather than independently validating every underlying math kernel.

### 5.3 Bounded Checkpoint Acquisition

Horizon prohibited arbitrary filesystem searches and unbounded downloads. When the initial authentic-token gate found no approved local OLMoE file, execution stopped cleanly pending separate authorization. During acquisition of the 4,213,512,736-byte checkpoint, an initial downloader encountered a 32-bit length overflow; this defect was repaired offline and verified over **4,019 simulated chunks** with zero retries before re-authorization. A subsequent transfer was truncated by the remote server at **101,425,393 / 4,213,512,736 bytes**; the partial file was preserved and hashed without automatic retry. Under separate resume authorization (`resume-approved-olmoe.ps1`), the downloader fetched **246 missing ranges plus overlap** across **494 range requests** with **zero retries**. The assembled 4,213,512,736-byte file matched the published whole-file SHA-256 digest (`52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`), and all 195 tensor descriptors and tokenizer metadata matched the pinned manifest. Transport prefetch and drain behaviour during network transfer remain unknown.

### 5.4 Memory Accounting, Logical vs. Physical I/O, and Verification Discipline

Every experimental stage enforced three measurement rules:

1. **Explicit Cap Checks:** Every named-buffer **component allocation plan** was verified against a pre-authorized ceiling prior to execution:
   $$\text{plan} \le \text{cap}$$
   When the V1.9.5 conservative 16-layer plan rose to **595,089,280 B** (**567.52 MiB**) after accounting for 14 previously omitted weight and metadata backings—exceeding the **416 MiB** cap by **158,881,664 B**—execution stopped cleanly rather than running over cap. Component allocation plans are strictly distinct from Job Object peak commit, observed working set (which can double-count shared pages and omit WebView or OS file caches), and unmeasured whole-system physical RAM.
2. **Logical Bytes vs. Physical I/O:** File reads metered at the Win32/Rust read API are reported strictly as **logical bytes**. Because Windows caches file pages transparently in host memory and no OS cache flush was performed, logical API read bytes may hit the Windows page cache; actual physical SSD transfer volume, device wait latency, and cold-cache behaviour are unknown. Machine-wide Windows PDH counters cannot attribute physical disk I/O specifically to the model process.
3. **Approval-Gated Receipts and Protected Files:** Real-weight reads, downloads, and real-model benchmarks required explicit approval gates, preserved JSON/log receipts under `artifacts/`, and verified unchanged hashes across protected production files (**51 protected-file hashes** confirmed unchanged in V1.9.1).

---

## 6. Experiments

All experiments were conducted on the single Windows 11 reference machine (AMD Ryzen 7 6800HS, 16 GiB RAM, 1 TB NVMe SSD, CPU-only inference). Product-track experiments (§6.1) are kept strictly separate from standalone research-track experiments (§6.2–§6.6).

### 6.1 Qwen2.5-Coder-1.5B CPU Baseline (Product Track)

To establish a supervised real-model baseline inside the desktop product track (V1.3–V1.5), Horizon executed `Qwen2.5-Coder-1.5B-Instruct` Q4_K_M through the authenticated loopback `llama-server` on **4 CPU threads**, **1 request/slot**, context **2,048**, and default output cap **128 tokens**. Token generation rate is defined from decoder counters as:

$$R = \frac{N_{\text{generated}}}{t_{\text{decode}}}$$

In the V1.3 smoke test, Qwen generated **108 tokens** at **29.49 tok/s**, with a **1.85 s** model load time, **429 ms** time to first content, and **3.82 s** for integrity and runtime probes. Prompt processing achieved:

$$R_{\text{prompt}} = \frac{48}{0.425714\text{ s}} = 112.75\text{ tok/s}$$

Decoder counter rates differ from wall-clock elapsed time; first-content latency does not equal first tokenizer token latency, and streaming chunk gaps do not equal token intervals. Cancellation left zero orphaned worker processes. Verification passed **49 routine** plus **3 explicit runtime/inference** Rust tests in V1.3, expanding in V1.3.1 (native streaming, Stop/frozen partial preservation, restart/history/backend restoration, and delayed pipe cleanup) to **53 Rust tests** in both modes and **4 frontend checks**. An additional forced-crash test in V1.3 was blocked by an automatic approval / account usage limit and was not run at that time.

In V1.4, optional ~1 Hz process/job/system telemetry and a user-started fixed benchmark (5 prompts or 5+2 repeats, fresh context, 4 threads, context 2,048, at most 128 output tokens, storing at most 12 runs / 4 MiB history without cache flushing) were added; because the user requested profiling-only, no real-model benchmark run occurred in V1.4. In V1.5, adding **128 / 256 / 384** token output limits with explicit completion labels across nine approved requests revealed persistent coding-quality defects: longer output caps did not correct duplicate-check logic (negative numbers were omitted). Manual correctness on **Prompt C** was **2/8**; **Prompt D** scored **8/8** on logic but violated the code-only output format constraint. Static checks in V1.5.3 confirmed duplicate and format errors. Because Windows Sandbox is unavailable on Windows Home, the Docker engine was unavailable, and no isolated VM was verified, generated candidate programs were never executed. Separately, a historical prime-number chat was missing after restart; its transcript was preserved at `artifacts/v1_5-original-prime-native.json` while four other records remained intact, and save diagnostics/pending-file protection were added, though the root cause remains unresolved.

### 6.2 Synthetic Cache and File-I/O Microbenchmarks (Research Track)

In V1.6–V1.6.4, Horizon evaluated a standalone synthetic cache crate (`horizon-cache-prototype`) completely unlinked from the desktop application and Qwen worker. Cache occupancy tracked resident, leased, and pending payload bytes under a **12,288-byte** payload bound (not process RAM) and a maximum of **2 outstanding loads**. Cache hit ratio is computed as:

$$H = \frac{\text{hits}}{\text{hits} + \text{misses}}$$

Comparing byte-bounded LRU against a cumulative-usage policy (tie-breaking and exact cumulative-usage score formula are `[AMBIGUOUS: not in sources]`):
* **Phase shift:** LRU achieved **76/80** (**95%**) hits vs. usage **19/80** (**23.75%**).
* **Hot scan:** LRU achieved **46/72** (**63.89%**) hits vs. usage **45/72** (**62.5%**).
* **Cyclic patterns:** Both policies thrashed.

In V1.6.1, an approved **1 MiB** synthetic-file study under an **8 MiB** logical-read cap read **6,885,376 logical bytes** with a **192 KiB** payload peak and at most **2 outstanding loads**. LRU achieved **12/16** (**75%**) hits vs. usage **3/16** (**18.75%**), while both recorded **0** cyclic hits. Integrity, cancellation, and stale-result checks passed, while physical SSD behaviour and kernel-read interruption remained undemonstrated.

V1.6.2 instrumented in-memory timings (with overlapping scopes): source verification **$\sim 76\ \mu\text{s}$**, separate caller re-verification **$\sim 79\ \mu\text{s}$**, miss **$\sim 147\ \mu\text{s}$**, queue **$\sim 11\ \mu\text{s}$**, verified source work **$\sim 120\ \mu\text{s}$**, policy **$\sim 0.17\ \mu\text{s}$**, and allocation **$\sim 0.47\ \mu\text{s}$**. Enabling tracing added **63–66%** overhead to the tiny hit path, so tracing remained opt-in. V1.6.3 removed the duplicate caller scan strictly inside a closed immutable synthetic-source API while retaining mandatory source verification. Relative latency reduction is defined as:

$$L = \frac{T_{\text{before}} - T_{\text{after}}}{T_{\text{before}}} \times 100\%$$

Hit-path latency dropped from **$93.637\ \mu\text{s}$** to **$0.796\ \mu\text{s}$** (**99.15%** reduction), and alternating-miss latency dropped from **$322.876\ \mu\text{s}$** to **$223.668\ \mu\text{s}$** (**30.73%** reduction). Because one cumulative-usage startup metric regressed by **6.54%** against a **5%** regression guard, the optimization stayed opt-in. These measurements reflect synthetic in-memory execution only and do not represent SSD or model acceleration.

Finally, V1.6.4 measured a bounded file-path study reading **7,344,128 logical bytes** with zero writes, a **192 KiB** payload peak, and at most **2 outstanding loads**. Per **64 KiB** read, overlapping scope timings were: source verify **$1{,}204\ \mu\text{s}$**, caller verify **$1{,}213\ \mu\text{s}$**, read API **$49\ \mu\text{s}$**, scheduling **$19\ \mu\text{s}$**, and allocation **$6.8\ \mu\text{s}$**. Verification dominated logical read API time by more than an order of magnitude, while physical SSD timing remained unknown.

### 6.3 GGUF Manifest Inspection and Real-Projection/FFN Parity (Research Track)

Following V1.7 selection of `OLMoE-1B-7B-0924-Instruct` as the primary sparse compatibility target (with `Qwen3-30B-A3B` deferred as a higher-resource fallback), V1.8–V1.8.6 validated quantized tensor execution step by step:

* **V1.8 (Synthetic F32):** Using installed CPU ggml `0.28.0`, **12 cases** and **72 stages** achieved bit-exact parity; **1,536 bytes** were copied (not zero-copy).
* **V1.8.1 (Synthetic Q4_K):** **108 exact comparisons** passed across **6 regions**, copying **13,824 bytes** using the native Q4_K block layout of **256 values / 144 bytes**.
* **V1.8.2–V1.8.3 (GGUF v3 Manifest & OLMoE Metadata):** Bounded GGUF v3 parsing verified pinned OLMoE metadata (`e26cdcd7368f20a8d5eb5926e07242ac69844819`): **195 tensors**, **39 metadata fields**, **3,072 projection ranges**, and mixed **F32 / Q4_K / Q6_K** tensor types within **3,564,465 metadata bytes** (under 4 MiB). No weight data was read in V1.8.3; a **465 MiB/token** figure recorded at this stage was a metadata-derived zero-hit estimate rather than measured I/O.
* **V1.8.4 (Real Single Q4_K Projection):** One approved real byte range—layer 0, expert 3, Q4_K gate projection, bytes **268,433,952–269,613,599 inclusive** (**1,179,648 bytes**)—executed within named buffers $\le 32\text{ MiB}$ and produced **1,024 bit-exact outputs**.
* **V1.8.5–V1.8.6 (Synthetic and Real Mixed-Quant FFN):** V1.8.5 validated a synthetic full SwiGLU FFN (Q4_K gate, Q4_K up, SwiGLU, Q6_K down) across **24 cases** and **120 stages** with bit-exact parity. V1.8.6 expanded to an approved real single-expert mixed-quant FFN reading **4,079,616 bytes** of real weights across **5 computation stages**, yielding **6,144 bit-exact values**, **128 leases held**, a cache peak of **4,079,616 bytes**, and a named-buffer component allocation plan within **48 MiB**.

### 6.4 Exact Native CPU Sparse Routing (Research Track)

In V1.9, Horizon tested exact native CPU sparse routing over synthetic mixed Q4_K/Q6_K FFNs: **64 experts**, exactly **8 selected** per token, across **7 routing cases** (**56 expert selections**). The harness preserved original router expert IDs, ordering, and gate bit patterns (router tie-breaking rule is `[AMBIGUOUS: not in sources]`), achieving **42 stage comparisons** and **73,472 values** with zero numerical error ($\text{MaxAbs} = 0$, $\text{RMSE} = 0$). **24 projection leases** remained valid through computation and context teardown, stale generations/identities/slot mappings were rejected, cache peak reached **1,019,904 bytes**, and the conservative component allocation plan was **39,587,840 bytes** (within a **40 MiB** ceiling), with **134 combined Rust tests** documented as passing. In V1.9.4, wiring the real router, expert ranges, FFN, and Rust cache uncovered and fixed an omitted layer ID across the C ABI so routes at different layers maintain distinct cache identities.

### 6.5 Graph-Boundary Validation and Replay Cap (Research Track)

In V1.9.1, Horizon validated the staged provider at the installed ggml CPU graph boundary. Across **90 stage comparisons** and **157,440 values**, execution achieved bit-exact parity with **24 leases held**, stale view/mapping rejection, cancellation inside native evaluation with post-cancel output suppression, and a component allocation plan of **41,684,992 bytes** (within a **48 MiB** ceiling). Verification documented **142 combined Rust tests** (**84 core**, **86 reliability** configurations) and **51 protected-file hashes** unchanged.

Crucially, V1.9.1 discovered that the convenience ggml compute API consumes approximately **3,616 context bytes per evaluation**, causing context allocation growth under repeated replay. To prevent unbounded growth, the fixture enforced and tested a bounded reconstruction cap of **16 evaluations per context**:

$$3{,}616 \times 16 = 57{,}856\text{ B}$$

Subsequent milestones (V1.9.2–V1.9.5F and V2.0A synthetic gates) rejected private/unpinned ABI seams, completed pinned source closure (initially only 97/380 before pinned recovery), integrated native attention and F16 KV retention, and enforced strict memory-plan and format checks:
* An initial 16-layer plan reached **410,002,432 B** (including **34 MiB** for **17 KV owners**), exceeding a **384 MiB** ceiling; a later corrected conservative plan reached **595,089,280 B** (**567.52 MiB**) after adding 14 previously omitted weight/metadata backings, exceeding a **416 MiB** cap by **158,881,664 B** and stopping safely without an over-cap run.
* After introducing the opaque owned persistent session, two connected synthetic layers achieved exact parity across **52 groups** and **192,786 values** (component allocation plan **395,917,440 B** under **436,207,616 B**).
* An initial later-layer run halted on a Q6_K fixture vs. Q4_K metadata mismatch; the exploratory result was invalidated and a format guard was added.
* Corrected format-valid 16-layer synthetic execution passed (**416 groups**, **1,542,288 values**), followed by full synthetic final normalization plus the Q6_K `[2048, 50304]` output head (**418 groups**, **1,594,640 values**, deterministic lowest-vocabulary-index argmax tie rule; synthetic fixture token `13397`).

### 6.6 Eight-Token OLMoE Run and Bottleneck Decomposition (Research Track)

Following bounded checkpoint acquisition (§5.3), the isolated research executable evaluated real `OLMoE-1B-7B-0924-Instruct` weights (16 layers, 64 experts/layer, top 8, vocab 50,304, mixed F32/Q4_K/Q6_K, rev `e26cdcd7368f20a8d5eb5926e07242ac69844819`) against a separate pinned `llama_decode` reference (`a34de8618b25dfc32ee43749db47d767a9f0a25d`) across three escalating runs:

1. **First Real Token:** Input `50279@0` predicted `47111`; all **50,304 logits** were bit-exact. Logical reads totaled **1,230,036,640 B**, component allocation plan **992,569,216 B**, peak Job commit **402,927,616 B**, and observed working set **385,900,544 B**.
2. **Two Tokens, One Session:** `50279@0` $\rightarrow$ `47111`, `47111@1` $\rightarrow$ `570` with **16 KV owners** retained and exact prefix attention. Logical reads totaled **2,289,732,384 B**, component allocation plan **1,009,346,432 B**, and peak Job commit **406,700,032 B**.
3. **Final Eight-Token Persistent-Session Run:** Token sequence `50279` $\rightarrow$ `47111` $\rightarrow$ `570` $\rightarrow$ `13` $\rightarrow$ `500` $\rightarrow$ `15` $\rightarrow$ `313` $\rightarrow$ `7798` $\rightarrow$ `481` within one persistent session retaining **16 KV owners**. All **402,432 logits** ($8 \times 50{,}304$) and broader **667,648 F32 values and routes** were bit-exact ($\text{MaxAbs} = 0$, $\text{RMSE} = 0$, reported relative error $= 0$). Total runtime was **58.450818 s**, with a median per-token latency across tokens `p1`–`p7` of **6.992848 s**.

Logical byte accounting for the eight-token run reflects two reads of each selected expert payload (snapshot read plus cache read):

$$B_{\text{expert/token}} = 2 \times 487{,}587{,}840 = 975{,}175{,}680\text{ B}$$

Summing eight tokens of expert reads (**7,801,405,440 B**), non-expert reads (**253,078,656 B** initial plus $7 \times 84{,}520{,}064\text{ B}$ subsequent $= 844{,}719{,}104\text{ B}$), and metadata (**1,782,304 B**) yields total logical reads under the 12 GiB (**12,884,901,888 B**) read budget:

$$B_{\text{total}} = 8 \times 975{,}175{,}680 + 844{,}719{,}104 + 1{,}782{,}304 = 8{,}647{,}906{,}848\text{ B}$$

$$B_{\text{headroom}} = 12{,}884{,}901{,}888 - 8{,}647{,}906{,}848 = 4{,}236{,}995{,}040\text{ B}$$

Memory observations for the candidate eight-token run were: named component allocation plan **1,042,900,864 B** (under cap **1,610,612,736 B**), peak Job commit **424,525,824 B**, observed working set **407,519,232 B**, and private memory sample **420,716,544 B**. By comparison, the separate full-model reference `llama_decode` process recorded a peak commit of **~4.31 GB** under a **7 GiB** ceiling.

Cache and timing telemetry exposed severe operational inefficiencies: every token recorded **0 hits / 16,384 misses / 0 evictions** because cache lifetime prevented cross-token residency. Across the sequence, adjacent tokens reused **40–75 of 128** layer/expert pairs, representing **2,369,372,160 B** of repeated expert selections before duplicate reads—an unrealized reuse opportunity that was **not saved**. Per-token bottleneck intervals showed expert preparation plus resolver taking **~2.89–3.51 s/token**, integrity callbacks taking **~1.59–1.72 s** (nested within preparation/resolver), read API intervals totaling **4.444247 s**, and graph remainder taking **~0.047–0.053 s** (which is not pure math). Hash, validation, and comparison sub-intervals were not separated.

### Figure 3 (F3) — Eight-Token Timeline Caption and Drawing Brief

> **Figure 3 (F3): Eight-Token Persistent-Session OLMoE Execution Timeline.** *Caption:* Per-token wall latency (bars, left y-axis, seconds; median `p1`–`p7` = 6.992848 s, total = 58.450818 s) and documented cumulative logical read checkpoints (step markers, right y-axis, bytes) across tokens `p0`–`p7` (`50279` $\rightarrow$ `481`) under the 12 GiB (12,884,901,888 B) logical-read budget.

**Drawing Specification (for author diagramming):**
* Create a dual-axis chart with horizontal x-axis labeled `p0 (50279->47111)`, `p1 (47111->570)`, `p2 (570->13)`, `p3 (13->500)`, `p4 (500->15)`, `p5 (15->313)`, `p6 (313->7798)`, `p7 (7798->481)`.
* **Left y-axis (bar chart, seconds, 0–10 s):** Plot exact bar heights: `p0` = 8.541254 s, `p1` = 6.942032 s, `p2` = 7.106783 s, `p3` = 7.025351 s, `p4` = 7.016142 s, `p5` = 6.944460 s, `p6` = 6.911133 s, `p7` = 6.992848 s. Draw a horizontal dashed reference line at `6.992848 s` labeled `Median p1–p7`.
* **Right y-axis (markers, bytes, 0–13 GiB):** Plot solid diamond markers ONLY at the three verbatim cumulative checkpoints documented in the reports (`p0` = 1,230,036,640 B; `p1` = 2,289,732,384 B; `p7` = 8,647,906,848 B), connected by a dotted line annotated `Uniform component model: +975,175,680 B expert + 84,520,064 B nonexpert per token (p2–p6 cumulative totals not printed verbatim)`. Draw a top red horizontal line at `12,884,901,888 B (12 GiB read cap)` showing `4,236,995,040 B headroom`.

---

## 7. Results

This section consolidates all documented experimental measurements across Tables 1 through 8 and defines the memory-layer taxonomy in Figure 4. As defined in the Terminology convention, **documented** indicates recorded as passed in milestone receipts without independent re-execution for this report; **not demonstrated** indicates an unachieved or untested capability.

### 7.1 Milestone Evidence Map

Table 1 maps each milestone from the desktop foundation (V1) through the authentic eight-token OLMoE run (V2.0A) and research freeze to its documented outcome, primary evidence location, and status.

**Table 1 (T1): Project Horizon Milestone Evidence Map.**

| Milestone | What Was Shown | Evidence File / Location | Status |
|---|---|---|---|
| V1 Foundation (30 Oct 2026) | Tauri/React/TS/Rust shell, JSON persistence, model header inspection, mock stream, 13 Rust tests + 3 frontend checks | `docs/ARCHITECTURE.md`, `docs/TEST_RESULTS.md` | Documented |
| V1.1–V1.2 Supervision & IPC | Suspended launch, Windows Job Object (48 MiB pass under 96 MiB, fail under 24 MiB), bounded JSON IPC; 28 then 44 Rust tests | `docs/SUPERVISOR.md`, `docs/WORKER_IPC.md` | Documented |
| V1.3–V1.3.1 Qwen CPU Baseline | Supervised Qwen2.5-Coder-1.5B Q4_K_M at 29.49 tok/s (108 tokens), streaming, Stop/partial freeze, restore; 53 Rust + 4 frontend tests | `docs/INFERENCE_BASELINE.md`, `docs/TEST_RESULTS.md` | Documented |
| V1.4–V1.5.4 Telemetry & Quality | ~1 Hz telemetry, fixed benchmark harness, 128/256/384 labels; Prompt C 2/8, Prompt D 8/8 (format fail); no safe Python sandbox | `docs/BENCHMARK_V1_4.md`, `docs/V1_5_1_RECOVERY_AND_QUALITY.md`–`V1_5_4_ISOLATION_FEASIBILITY.md`, `artifacts/v1_5-original-prime-native.json` | Documented (quality & sandbox gaps remain) |
| V1.6–V1.6.4 Synthetic Cache & File I/O | Standalone 12,288 B payload cache (LRU vs. usage); opt-in hit reduction $93.637 \rightarrow 0.796\ \mu\text{s}$; 64 KiB file verification dominated read API | `docs/V1_6_CACHE_PROTOTYPE_FOUNDATION.md`, `docs/V1_6_1_PHYSICAL_IO_VALIDATION.md`–`V1_6_4_FILE_LATENCY_ANALYSIS.md` | Documented (synthetic / logical only) |
| V1.8–V1.8.6 Quantized & Real FFN Parity | F32 (72 stages), Q4_K (108 comparisons), GGUF v3 manifest (195 tensors / 3,072 ranges), real Q4_K gate (1,024 outputs), real FFN (6,144 values) | `docs/V1_8_GGML_PARITY.md` through `docs/V1_8_6_REAL_FFN_PARITY.md` | Documented |
| V1.9–V1.9.4 Exact Routing & Graph Boundary | Synthetic top-8/64 routing (73,472 values), V1.9.1 graph boundary (157,440 values, 16-eval cap, 142 Rust tests, 51 hashes), layer-ID C ABI fix | `docs/V1_9_EXACT_ROUTING_PARITY.md`, `docs/V1_9_1_*`–`V1_9_4_*` | Documented |
| V1.9.5–V2.0A Synthetic Full Model & Session | Attention/KV integration, over-cap stop at 595,089,280 B, opaque owned session, 16-layer + Q6_K head synthetic parity (1,594,640 values) | `docs/V1_9_5*`, `docs/V2_0A_R_SYNTHETIC_LOGITS_PARITY.md`, `docs/V2_0A_R_MEMORY_AND_LIFETIME.md` | Documented |
| V2.0A Real OLMoE Acquisition & 8-Token Run (10–12 Nov 2026) | 494-request zero-retry resume (SHA-256 match); 8-token persistent session, 402,432 logits & 667,648 F32/route values bit-exact, 58.450818 s | `artifacts/olmoe-acquisition/`, `artifacts/v2_0a_r/real-token/comparison-eight.json`, `eight-token-measurements.json`, `eight-closeout.json` | Documented |
| Production SSD-Backed MoE / 4 GiB / Physical Speedup / Novel Algorithm | Whole-system 4 GiB residency, physical SSD speedup, cold-cache run, desktop MoE integration, 20–30B run, novel algorithm | `docs/RESEARCH_BOUNDARY.md` | Not demonstrated |

### 7.2 Product Baseline and Cache Microbenchmark Results

Table 2 summarizes the documented product-track Qwen2.5-Coder-1.5B-Instruct Q4_K_M baseline measurements, and Table 3 summarizes the standalone synthetic cache microbenchmark hit ratios across workloads.

**Table 2 (T2): Qwen2.5-Coder-1.5B-Instruct Q4_K_M CPU Baseline (Product Track).**

| Metric | Documented Value | Scope / Note |
|---|---|---|
| Generation rate (`tok/s`) | 29.49 tok/s | Decoder counters; 4 CPU threads, ctx 2,048, default cap 128 |
| Generated tokens (`tokens`) | 108 tokens | V1.3 smoke run (prompt rate: $48 / 0.425714\text{ s} = 112.75\text{ tok/s}$) |
| Model load time (`load s`) | 1.85 s | Authenticated loopback `llama-server`; 3.82 s integrity/runtime probes |
| First content latency (`first-content ms`) | 429 ms | First content event (not first tokenizer token) |
| Automated tests (`tests`) | 49 routine + 3 runtime/inference (V1.3); 53 Rust + 4 frontend (V1.3.1) | Forced-crash test blocked in V1.3; cancellation left zero workers |

**Table 3 (T3): Standalone Synthetic Cache Policy Results (12,288 B Payload Bound, Max 2 Outstanding Loads).**

| Workload | LRU Hits | Usage Hits | Total Requests | Note |
|---|---|---|---|---|
| Phase shift (V1.6, in-memory) | 76 (95%) | 19 (23.75%) | 80 | Synthetic in-memory; LRU retained recent working set |
| Hot scan (V1.6, in-memory) | 46 (63.89%) | 45 (62.5%) | 72 | Synthetic in-memory; marginal difference |
| Cyclic pattern (V1.6, in-memory) | Thrashed `[AMBIGUOUS: not in sources]` | Thrashed `[AMBIGUOUS: not in sources]` | `[AMBIGUOUS: not in sources]` | Both policies thrashed |
| Tiny-file 1 MiB study (V1.6.1, non-cyclic) | 12 (75%) | 3 (18.75%) | 16 | 6,885,376 logical B read under 8 MiB cap; 192 KiB payload peak |
| Tiny-file 1 MiB study (V1.6.1, cyclic) | 0 | 0 | `[AMBIGUOUS: not in sources]` | Both policies recorded zero hits; physical SSD unproven |

### 7.3 Parity Ladder Results

Table 4 consolidates numerical parity across the synthetic and real-weight gates from V1.8 through the authentic eight-token OLMoE sequence. All reported gates achieved zero numerical error against the pinned reference, subject to the shared-kernel caveat (§5.2, §8).

**Table 4 (T4): Parity-First Gate Ladder Summary (Research Track).**

| Gate | Weight Type | Cases / Groups | Comparisons | Values Compared | Result |
|---|---|---|---|---|---|
| V1.8 F32 Parity (ggml 0.28.0) | Synthetic | 12 cases | 72 stages | `[AMBIGUOUS: not in sources]` | Bit-exact (1,536 B copied; not zero-copy) |
| V1.8.1 Q4_K Projection | Synthetic | 6 regions | 108 comparisons | `[AMBIGUOUS: not in sources]` | Bit-exact (13,824 B copied; 256 values / 144 B block) |
| V1.8.4 Single Q4_K Gate (L0/E3) | Real (1,179,648 B) | 1 range | `[AMBIGUOUS: not in sources]` | 1,024 outputs | Bit-exact (named buffers $\le 32\text{ MiB}$) |
| V1.8.5 Full SwiGLU FFN | Synthetic | 24 cases | 120 stages | `[AMBIGUOUS: not in sources]` | Bit-exact (Q4_K gate/up + SwiGLU + Q6_K down) |
| V1.8.6 Single-Expert Mixed FFN | Real (4,079,616 B) | 1 expert | 5 stages | 6,144 values | Bit-exact (128 leases; plan $\le 48\text{ MiB}$) |
| V1.9 Exact Top-8/64 Routing | Synthetic | 7 cases (56 selections) | 42 stage comparisons | 73,472 values | Bit-exact (plan 39,587,840 B $< 40\text{ MiB}$; 24 leases) |
| V1.9.1 Installed CPU Graph Boundary | Synthetic | `[AMBIGUOUS: not in sources]` | 90 stage comparisons | 157,440 values | Bit-exact (plan 41,684,992 B $< 48\text{ MiB}$; 16-eval cap) |
| V2.0A Two Connected Layers | Synthetic | 52 groups | `[AMBIGUOUS: not in sources]` | 192,786 values | Bit-exact (plan 395,917,440 B $< 436{,}207{,}616\text{ B}$) |
| V2.0A 16-Layer + Q6_K Head | Synthetic | 416 / 418 groups | `[AMBIGUOUS: not in sources]` | 1,542,288 / 1,594,640 values | Bit-exact (lowest-vocab-index argmax tie; token 13397) |
| V2.0A Eight-Token OLMoE Run | Real (4,213,512,736 B GGUF) | 8 tokens (1 session, 16 KV) | All logits + routes | 402,432 logits / 667,648 F32+route | Bit-exact ($\text{MaxAbs}=0$, $\text{RMSE}=0$; shared kernels) |

### 7.4 Eight-Token OLMoE Timing, Byte Accounting, and Bottlenecks

Table 5 lists per-token timing, predicted token IDs, and documented cumulative logical reads across the persistent-session eight-token OLMoE run. Because intermediate cumulative totals for `p2`–`p6` are not printed verbatim in the source reports—only the 1-token (`p0`), 2-token (`p1`), and 8-token (`p7`) cumulative totals and the uniform per-token component breakdown are printed—cells `p2`–`p6` are explicitly flagged per the non-fabrication rule.

**Table 5 (T5): Authentic Eight-Token OLMoE Persistent-Session Run (`50279` $\rightarrow$ `481`).**

| Token Step | Wall Time (s) | Input $\rightarrow$ Predicted Token ID | Cumulative Logical Reads (B) |
|---|---:|---|---:|
| `p0` | 8.541254 | `50279` $\rightarrow$ `47111` | 1,230,036,640 |
| `p1` | 6.942032 | `47111` $\rightarrow$ `570` | 2,289,732,384 |
| `p2` | 7.106783 | `570` $\rightarrow$ `13` | `[AMBIGUOUS: not in sources]` |
| `p3` | 7.025351 | `13` $\rightarrow$ `500` | `[AMBIGUOUS: not in sources]` |
| `p4` | 7.016142 | `500` $\rightarrow$ `15` | `[AMBIGUOUS: not in sources]` |
| `p5` | 6.944460 | `15` $\rightarrow$ `313` | `[AMBIGUOUS: not in sources]` |
| `p6` | 6.911133 | `313` $\rightarrow$ `7798` | `[AMBIGUOUS: not in sources]` |
| `p7` | 6.992848 | `7798` $\rightarrow$ `481` | 8,647,906,848 |
| **Total / Median** | **58.450818 total / 6.992848 median (`p1`–`p7`)** | **8 predictions (402,432 logits exact)** | **8,647,906,848 (under 12 GiB cap)** |

Table 6 decomposes logical byte accounting across the eight-token sequence and distinguishes unrealized expert reuse from saved I/O. Table 7 reports the documented per-token and aggregate bottleneck intervals.

**Table 6 (T6): Eight-Token OLMoE Logical Byte Accounting (Not Physical SSD Traffic).**

| Category | Bytes | Formula / Basis | Status |
|---|---:|---|---|
| Selected expert payload / token (single read) | 487,587,840 B | 16 layers $\times$ top 8 experts per token | Logical payload |
| Logical expert bytes / token ($\times 2$ reads) | 975,175,680 B | $2 \times 487{,}587{,}840\text{ B}$ (snapshot + cache read) | Logical API reads |
| Logical expert bytes (8 tokens) | 7,801,405,440 B | $8 \times 975{,}175{,}680\text{ B}$ | Logical API reads |
| Non-expert bytes (8 tokens) | 844,719,104 B | $253{,}078{,}656 + 7 \times 84{,}520{,}064\text{ B}$ | Logical API reads |
| Metadata bytes | 1,782,304 B | Pinned manifest / metadata | Logical API reads |
| **Total logical reads (8 tokens)** | **8,647,906,848 B** | $7{,}801{,}405{,}440 + 844{,}719{,}104 + 1{,}782{,}304\text{ B}$ | Under 12 GiB (12,884,901,888 B) |
| **12 GiB logical-read headroom** | **4,236,995,040 B** | $12{,}884{,}901{,}888 - 8{,}647{,}906{,}848\text{ B}$ | Remaining budget |
| **Cross-token expert reuse opportunity** | **2,369,372,160 B** | Repeated selections before duplicate reads (40–75 / 128 adjacent pairs) | **NOT saved** (0 hits / 16,384 misses per token) |

**Table 7 (T7): Eight-Token OLMoE Bottleneck Decomposition.**

| Stage | Documented Time | Scope / Attribution Note |
|---|---|---|
| Expert preparation + resolver | ~2.89–3.51 s / token | Includes nested integrity verification |
| Integrity callbacks | ~1.59–1.72 s / token | **Nested** inside preparation/resolver; hash vs. validation vs. compare not separated |
| Read API intervals | 4.444247 s | Logical Win32/Rust read API time; may hit Windows OS page cache |
| Graph remainder | ~0.047–0.053 s / token | **Not pure math**; excludes pure-kernel isolation |

### 7.5 Memory Accounting Layers and Claims-to-Evidence Boundary

To prevent conflation across distinct Windows and software memory metrics, Figure 4 defines the four accounting layers tracked in Horizon, and Table 8 establishes which claims are permitted or prohibited by the documented evidence.

### Figure 4 (F4) — Memory Accounting Layers Caption and Drawing Brief

> **Figure 4 (F4): Hierarchy of Memory Accounting Layers in Project Horizon.** *Caption:* Comparison of the four memory metrics referenced across Horizon milestones during the eight-token OLMoE run and product supervision, illustrating why component allocation plans, Job Object commit limits, and observed working sets do not measure whole-system physical RAM residency.

**Drawing Specification (for author diagramming):**
* Draw four nested or stacked horizontal bands ordered from narrowest scope (top) to broadest scope (bottom), with numeric callouts on the right:
  1. **Band 1 — Named Component Allocation Plan (Software-Planned Buffers):** `1,042,900,864 B` (under `1,610,612,736 B` cap in 8-token OLMoE; `41,684,992 B` under `48 MiB` cap in V1.9.1). Label: `Planned named allocations only — NOT process RAM`.
  2. **Band 2 — Windows Job Object Peak Commit (OS Virtual Commit):** `424,525,824 B` (8-token OLMoE candidate) vs. `~4.31 GB` (separate reference `llama_decode` under `7 GiB` cap); Product desktop Job commit cap = `2,560 MiB`. Label: `Commit != physical residency; peak can exceed cap on rejected allocation`.
  3. **Band 3 — Observed Process Working Set (OS Resident Sample):** `407,519,232 B` (8-token OLMoE; private sample `420,716,544 B`). Label: `Can double-count shared pages; omits WebView & OS file cache`.
  4. **Band 4 — Whole-System Physical RAM (Including OS Page Cache & All Processes):** Fill with gray diagonal hatching and bold red stamp: **`NOT MEASURED`** (`4 GiB whole-system target NOT demonstrated`).

**Table 8 (T8): Claims vs. Evidence Governance Matrix.**

| Claim | Source Section | Allowed (Yes/No) | Permitted / Corrected Wording |
|---|---|---|---|
| Eight authentic OLMoE tokens matched a pinned `llama_decode` reference across 402,432 logits | (A) §1, §2.30, §4 | **Yes** | Documented bit-exact against the pinned llama.cpp reference (candidate and reference share kernels). |
| Product desktop app executes supervised Qwen2.5-Coder-1.5B CPU inference at 29.49 tok/s (108 tokens) | (A) §2.4, §4; (B) §6 Stage 5 | **Yes** | Documented small dense CPU baseline on 4 threads, ctx 2,048, separate from the MoE research executable. |
| Candidate eight-token OLMoE run stayed within a 1,042,900,864 B component allocation plan and 424,525,824 B peak Job commit | (A) §2.30, §4 | **Yes** | Report as component allocation plan and Job commit; explicitly distinguish from whole-system physical RAM. |
| Horizon demonstrates physical SSD speedup or cold-cache MoE inference | (A) §1, §2.30, §8; (B) §18 | **No** | Explicitly deny; logical API reads may hit the Windows page cache and physical I/O is unknown. |
| Horizon enforces a whole-system 4 GiB physical RAM bound | (A) §1, §4, §8; (B) §4, §18 | **No** | Explicitly deny; 4 GiB is an undemonstrated target, and Job commit cap 2,560 MiB does not bound whole-system RAM. |
| Desktop chat runs SSD-backed OLMoE or 20–30B sparse models | (A) §1, §3, §8 | **No** | Explicitly deny; OLMoE runs only in a separate research executable, Qwen3-30B-A3B was deferred, and mock mode is fixture output. |
| Horizon introduces a novel sparse-MoE inference algorithm | (A) §2.32, §8, §9 | **No** | Explicitly deny; source novelty audit found established techniques only and recommended a research freeze. |
| Horizon demonstrates zero-copy execution or broad coding correctness | (A) §2.7, §2.16, §8; (B) §6 Stage 14 | **No** | Explicitly deny; F32/Q4_K copied buffers, Qwen Prompt C scored 2/8 manually, and generated code was never executed. |

---

## 8. Discussion

The documented results of Project Horizon highlight a central lesson for systems-level ML engineering: **numerical correctness across an isolated native execution seam is necessary, but far from sufficient, to establish a storage-backed inference system.**

### 8.1 What Bit-Exact Parity Does and Does Not Establish

Achieving $\text{MaxAbs} = 0$ and $\text{RMSE} = 0$ across all 402,432 logits and 667,648 F32/route values in an eight-token persistent session demonstrates that Horizon's GGUF v3 range slicing, layer-aware C ABI identity, mixed Q4_K/Q6_K FFN staging, exact top-8-of-64 routing preservation, and opaque owned 16-KV session reproduce the exact numerical trajectory of `llama_decode`. That validation caught real defects along the way—including an omitted layer ID in the C ABI, a dangling KV/model lifetime, a Q6_K/Q4_K metadata mismatch, and a 158,881,664 B underestimation in a conservative memory plan. However, because both candidate and reference call the same pinned `llama.cpp`/`ggml` CPU kernels, parity validates Horizon's plumbing and integration rather than independently verifying kernel arithmetic. Furthermore, eight tokens validate continuity over a tiny prefix, not long-context stability, chat-template generality, or broad model quality.

### 8.2 Why 0 Hits and 16,384 Misses Occurred Per Token

A striking negative finding of the eight-token run is that the bounded cache recorded **0 hits, 16,384 misses, and 0 evictions per token**, even though adjacent tokens reused **40–75 of 128** layer/expert pairs—representing **2,369,372,160 B** of repeated expert selections across the sequence before duplicate reads. Two structural properties of the harness caused this collapse to zero reuse:

1. **Cache Lifetime Prevented Repeat Residency:** The research harness's cache lifetime did not retain resident expert tensors across autoregressive token boundaries, ensuring every token started cold from the cache's perspective and forfeited the entire 2,369,372,160 B reuse opportunity.
2. **Double Logical Reads and Nested Verification Overhead:** Each selected expert payload (487,587,840 B/token) was read twice logically (snapshot read plus cache read = 975,175,680 B/token), while integrity verification callbacks consumed ~1.59–1.72 s/token nested inside the ~2.89–3.51 s/token expert preparation and resolver interval—dwarfing the ~0.047–0.053 s/token graph remainder. This mirrors the earlier V1.6.4 file-path microbenchmark, where source verification ($1{,}204\ \mu\text{s}$) and caller verification ($1{,}213\ \mu\text{s}$) dwarfed the $49\ \mu\text{s}$ logical read API call per 64 KiB.

### 8.3 Why Logical Bytes Are Not Physical SSD Traffic

Although the candidate harness metered 8,647,906,848 logical bytes under a 12 GiB budget and kept its Job peak commit at 424,525,824 B (versus ~4.31 GB for the standard reference), these figures do **not** show that 8.65 GB moved across the NVMe bus or that the system operated within a 4 GiB physical RAM envelope. On a 16 GiB Windows host without OS cache flushing, repeated logical reads to a 4.21 GB GGUF file can be serviced directly from the Windows OS standby/page cache in host RAM. Because physical device bytes, NVMe queue wait time, and cold-cache residency were never isolated, the observed 6.992848 s median per-token latency cannot be attributed to SSD bandwidth, nor can the 407,519,232 B observed working set be equated with total physical memory consumed on behalf of the model.

### 8.4 Why the Novelty Audit Triggered a Research Freeze

A source novelty audit found SHA, generations, leases and completion fences are established techniques; a distinct algorithm is not shown. In addition, snapshot hashes were derived from the first read rather than independently signed tensor digests, and comparison against upstream `llama.cpp` PR #25294 remains incomplete. Continuing incremental cache tuning, UI polish, or micro-optimizations without a falsifiable algorithmic hypothesis risks mistaking engineering hygiene for research novelty. The latest handoff therefore freezes routine optimization work pending four prerequisites: (1) direct mechanism-level comparison against the nine prior-art systems (§3), (2) mathematical formulation of joint routing, expert representation, and residency under memory and quality constraints, (3) explicit falsification criteria and strongest baselines, and (4) a single bounded experiment plan with labeled estimates before writing new code.

---

## 9. Threats to Validity

Nine concrete threats bound the interpretation of every measurement reported in this study:

1. **Shared Math Kernels:** Candidate and reference processes execute the same pinned `llama.cpp`/`ggml` CPU kernels (`a34de8618b25dfc32ee43749db47d767a9f0a25d`); bit-exact parity validates integration and lifetime management rather than independent arithmetic verification.
2. **No Independent Replication:** All test and benchmark counts are documented from milestone artifacts and conversation logs prepared between 30 October and 12 November 2026, not independently re-run for this report.
3. **Self-Derived Per-Projection Snapshot Hashes:** Although the assembled 4,213,512,736 B GGUF file matched the published whole-file SHA-256 digest (`52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`), per-projection integrity hashes used at runtime were derived from the first local read rather than from an independently signed per-tensor digest manifest.
4. **Windows OS Page Cache:** Logical Win32/Rust read API counts (8,647,906,848 B in V2.0A; 7,344,128 B in V1.6.4) may be satisfied from Windows file-system RAM cache; physical NVMe traffic and device wait times are unknown.
5. **Single 16 GiB Windows Machine:** All experiments ran on one AMD Ryzen 7 6800HS laptop under Windows 11; results may not generalize to other CPUs, operating systems, storage devices, or 20–30B parameter scales.
6. **No Cold-Cache Measurement:** Neither the V1.4 benchmark harness nor the V1.6/V2.0A storage runs flushed OS caches prior to measurement; cache state is unknown and likely warm on repeated runs.
7. **Short Sequence Scope:** Eight authentic autoregressive tokens (`50279` $\rightarrow$ `481`) do not establish broad model quality, long-context KV scaling, chat-template/tokenizer generality, or multi-hour reliability.
8. **Absent Git Chronology:** The repository at `C:\Users\pkuma\projects\HORIZON` contains no `.git` metadata; source diff history is unavailable, and chronology relies on dated reports, receipts, and conversation threads.
9. **Synthetic-Only Cancellation Coverage:** Injected cancellation and post-cancel output suppression were verified in synthetic graph fixtures (V1.9.1) and the desktop Qwen path (V1.3–V1.3.1), but cancellation was not injected mid-way through the final authentic eight-token OLMoE sequence.

---

## 10. Reproducibility and Artifact

Project Horizon preserves its pinned dependencies, verification scripts, and execution receipts to enable auditability despite the absence of `.git` metadata.

### 10.1 Pinned Revisions and Cryptographic Digests

* **OLMoE Checkpoint:** `OLMoE-1B-7B-0924-Instruct` GGUF, pinned revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`, file size **4,213,512,736 bytes**, published whole-file SHA-256 `52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`.
* **Native Inference Runtime:** Official Windows CPU `llama.cpp` `b12015` (reported `0.8.0-dev`), pinned commit `a34de8618b25dfc32ee43749db47d767a9f0a25d`; early F32 parity used installed `ggml` `0.28.0`.
* **Product Baseline Model:** `Qwen2.5-Coder-1.5B-Instruct` Q4_K_M, pinned repository revision `f86cb2c1fa58255f8052cc32aeede1b7482d4361`.

### 10.2 Repository Layout and Key Scripts

Within `C:\Users\pkuma\projects\HORIZON` (excluding generated `node_modules/`, `target/`, `dist/`, downloaded checkpoints, and upstream CMake/MSVC build trees):

* **Product UI (`src/`):** `App.tsx`, `api.ts`, `components.tsx`, `InferencePanel.tsx`, `FixturePanel.tsx`, `sessionSelection.ts`, `backendSelection.ts`, `completionLabel.ts`, and Node tests under `src/tests/`.
* **Product Rust Core (`crates/horizon-core/` and `src-tauri/`):** `domain.rs`, `repository.rs`, `controller.rs`, `supervisor.rs`, `worker_ipc.rs`, `delivery.rs`, `telemetry.rs`, `benchmark.rs`, `src/bin/fixture.rs`, `src/bin/inference_worker.rs`, and Rust integration tests under `crates/horizon-core/tests/`.
* **Research Crate (`crates/horizon-cache-prototype/`):** `src/lib.rs`, `gguf_manifest/`, `ggml_parity/`, `q4k_parity/`, `ffn_study/`, `research/`, `native-attention/`, `native-router/`, `native-seam/`, `fixtures/olmoe-e26cdcd-metadata.json`, and binaries under `src/bin/`.
* **Final Real-Token Evidence (`artifacts/v2_0a_r/real-token/`):** Isolated worker (`worker/src/main.rs`), native layer harness (`../native/runtime-harness/learned_layer_exec.cpp`), per-token receipts, `comparison-eight.json`, `eight-token-measurements.json`, and `eight-closeout.json`; acquisition range journals and hashes reside under `artifacts/olmoe-acquisition/`.
* **Verification & Acquisition Scripts (`scripts/`):** `acquire-approved-olmoe.ps1`, `resume-approved-olmoe.ps1`, `compare-first-real-token.ps1`, `inspect-approved-gguf.py`, `olmoe_metadata_reader.py`, and `v2_0a_manifest.py`.
* **Documentation Ledger (`docs/`):** Product docs (`ARCHITECTURE.md`, `SAFETY.md`, `SUPERVISOR.md`, `WORKER_IPC.md`, `MEMORY_ACCOUNTING.md`, `INFERENCE_BASELINE.md`, `TEST_RESULTS.md`, `RESEARCH_BOUNDARY.md`) and milestone reports spanning `V1_5_*` through `V2_0A_*`.

### 10.3 Citation and Licensing

* **How to Cite:** `[TODO-AUTHOR: provide canonical BibTeX entry, repository URL, and Zenodo archive DOI upon release]`.
* **Licence Split:** Source code is designated for release under MIT or Apache-2.0 (`[TODO-AUTHOR: finalize code licence selection]`); this technical report is licensed under Creative Commons Attribution 4.0 International (**CC BY 4.0**).

---

## 11. Limitations and Negative Findings

To prevent over-interpretation of the parity receipts, we explicitly deny the following capabilities as demonstrated results and enumerate remaining product and research limitations:

* **No Physical SSD Speedup:** Horizon does not demonstrate physical SSD-backed inference speedup. Logical read API bytes (8,647,906,848 B in V2.0A; 7,344,128 B in V1.6.4) may hit the Windows page cache, and physical NVMe traffic and device wait times are unknown.
* **No Cold-Cache Behaviour:** Neither the V1.4 benchmark suite nor the V1.6/V2.0A storage runs flushed OS caches; cold-cache latency and throughput remain completely unmeasured.
* **No Whole-System 4 GiB Residency:** Horizon does not demonstrate whole-system 4 GiB physical RAM residency. The 4 GiB figure was an early research target only. Named component allocation plans (e.g., 41,684,992 B in V1.9.1; 1,042,900,864 B in V2.0A) are not whole-process physical RAM, and the desktop Job commit cap of 2,560 MiB does not enforce a whole-system 4 GiB bound.
* **No Production Desktop MoE Backend:** The OLMoE sparse-execution harness is a standalone research executable and is not integrated into desktop chat. Dense Qwen2.5-Coder-1.5B does not test expert streaming, and desktop mock mode outputs deterministic fixture text rather than model generations.
* **No Zero-Copy or External-Buffer Execution:** Zero-copy external-buffer execution is not demonstrated. Parity tests explicitly copied buffers (1,536 B in V1.8 F32; 13,824 B across six regions in V1.8.1 Q4_K), and V1.9.1 confirmed external-buffer/zero-copy behaviour remains unproven.
* **No Broad Coding Quality or Safe Code Execution:** Horizon does not demonstrate broad coding quality. In V1.5, increasing output token limits did not fix Qwen2.5-Coder-1.5B duplicate-check logic (omitting negative numbers); Prompt C achieved 2/8 manual correctness and Prompt D scored 8/8 while violating code-only format instructions. Furthermore, Windows Sandbox was unavailable on Windows Home, Docker was unavailable, and no isolated VM was verified, so generated code was never executed.
* **No 20–30B Runs or Model Training:** No 20–30B sparse-MoE experiment (`Qwen3-30B-A3B` remained a deferred fallback), no multi-hardware evaluation, no model training or compression, and no broad quality benchmark suite were executed.
* **No Novel Algorithm:** Horizon does not demonstrate a novel inference algorithm. A source novelty audit found SHA, generations, leases and completion fences are established techniques; a distinct algorithm is not shown. Comparison with upstream `llama.cpp` PR #25294 remains incomplete, and routine optimization work is frozen pending prior-art review and mathematical formulation.
* **No Installer or Portable Runtime Packaging:** No Windows installer or relocatable runtime packaging exists for distributing the desktop application.
* **Zero Cache Reuse and Verification Bottleneck:** In the eight-token OLMoE run, cache lifetime yielded 0 hits / 16,384 misses / 0 evictions per token despite 40–75 of 128 adjacent-token route reuse (2,369,372,160 B unrealized reuse opportunity), while double logical reads and nested integrity callbacks (~1.59–1.72 s/token) dominated runtime. In synthetic cache tests, both LRU and cumulative-usage policies thrashed on cyclic workloads, and an immutable-API hit optimization triggered a 6.54% startup regression against a 5% guard (kept opt-in).
* **Unresolved Product and Verification Gaps:** The root cause of a missing historical prime-number chat after restart remains unresolved (transcript preserved at `artifacts/v1_5-original-prime-native.json`); a forced-crash test in V1.3 was blocked by an approval/account limit; and injected cancellation was not tested mid-way through the authentic eight-token OLMoE sequence.

---

## 12. Conclusion

Project Horizon delivers a tested local Windows desktop foundation alongside a bounded CPU/ggml sparse-MoE research harness. Through a nine-gate parity-first methodology, Horizon documented one narrow authentic eight-token OLMoE persistent-session result whose 402,432 logits and 667,648 F32/route values are bit-exact against a separate pinned `llama_decode` reference within bounded component allocation and logical-read caps. Equally important are the study's negative findings: cache lifetime prevented cross-token residency (0 hits / 16,384 misses per token despite substantial route overlap), verification overhead dominated per-token latency, logical read counts remained confounded by Windows caching, and a source novelty audit confirmed that no distinct algorithm has been established. Horizon has not demonstrated a production SSD-backed MoE assistant, a whole-system 4 GiB physical RAM bound, physical storage speedup, broad model quality, or an original inference algorithm; future work remains frozen pending rigorous prior-art comparison, mathematical formulation, and falsifiable experimental design.

---

## 13. Statements

* **Artifact Availability:** `[TODO-AUTHOR: GitHub URL + Zenodo DOI]`
* **Author Contributions:** `[TODO-AUTHOR]`
* **Ethics and Dual-Use:** Project Horizon executes strictly locally on user-owned hardware with no cloud API, no automatic network downloads, and no model-generated file writes. Model-generated code is never executed automatically without explicit authorization and verified isolation; because Windows Sandbox is unavailable on Windows Home, the Docker engine was unavailable, and no existing isolated virtual machine was verified during evaluation, no model-generated code was executed at any point in this study.
* **Acknowledgements:** `[TODO-AUTHOR]`
* **Licence:** Paper licensed under Creative Commons Attribution 4.0 International (CC BY 4.0); code licensed under MIT or Apache-2.0 `[TODO-AUTHOR]`.

---

## 14. References

1. **HOBBIT** — `[CITATION: author to supply]`
2. **MoE-Infinity** — `[CITATION: author to supply]`
3. **Oracle-MoE** — `[CITATION: author to supply]`
4. **ReMoE** — `[CITATION: author to supply]`
5. **MoBE** — `[CITATION: author to supply]`
6. **Edge0** — `[CITATION: author to supply]`
7. **FlashMoE** — `[CITATION: author to supply]`
8. **llama.cpp SSD streaming** — `[CITATION: author to supply]`
9. **llama.cpp PR #25294** — `[CITATION: author to supply]`
10. **llama.cpp** — `[CITATION: author to supply]`
11. **ggml** — `[CITATION: author to supply]`
12. **OLMoE (OLMoE-1B-7B-0924-Instruct)** — `[CITATION: author to supply]`
13. **Qwen2.5-Coder (Qwen2.5-Coder-1.5B-Instruct)** — `[CITATION: author to supply]`
14. **Tauri** — `[CITATION: author to supply]`
15. **Windows Job Objects** — `[CITATION: author to supply]`

---

## Claims–Evidence Audit Table

| Claim in paper | Source report + section | Allowed? | Action |
|---|---|---|---|
| Desktop product track runs supervised Qwen2.5-Coder-1.5B Q4_K_M on 4 CPU threads at 29.49 tok/s (108 tokens), 1.85 s load, 429 ms first content | (A) §2.4, §3, §4; (B) §6 Stage 5 | Yes | Retained in §6.1, T1, T2 with explicit product-track scope. |
| Desktop mock streaming outputs deterministic fixture text, never model output | (A) §1, §5, §8 | Yes | Retained in §2, §4.1, §11; explicitly labeled fixture output. |
| Desktop state limits: 16 MiB state, 100 chats, 200 messages/chat, 100 registry entries, 16,384 prompt B, 32,768 message B; Job commit cap 2,560 MiB | (A) §3, §4 | Yes | Retained in §4.1; explicitly noted Job commit cap does not bound whole-system RAM. |
| Synthetic cache 12,288 B payload bound; LRU vs. usage: phase shift 76/80 vs. 19/80, hot scan 46/72 vs. 45/72, tiny-file 12/16 vs. 3/16; cyclic thrashed | (A) §2.10–11, §4 | Yes | Retained in §6.2, T3; missing numeric cyclic totals marked `[AMBIGUOUS: not in sources]`. |
| V1.6.3 immutable synthetic hit path dropped $93.637 \rightarrow 0.796\ \mu\text{s}$ (99.15%) and alternating miss $322.876 \rightarrow 223.668\ \mu\text{s}$ (30.73%); 6.54% usage startup regression kept opt-in | (A) §2.13, §4; (B) §6 Stage 9 | Yes | Retained in §6.2; explicitly denied as SSD or model speedup. |
| V1.6.4 file-path read 7,344,128 B; per 64 KiB: source $1{,}204\ \mu\text{s}$, caller $1{,}213\ \mu\text{s}$, read API $49\ \mu\text{s}$, scheduling $19\ \mu\text{s}$, allocation $6.8\ \mu\text{s}$ | (A) §2.14, §4 | Yes | Retained in §6.2; physical SSD explicitly marked unknown. |
| V1.8–V1.8.6 parity: F32 (12 cases/72 stages, 1,536 B copied), Q4_K (108 comparisons, 13,824 B copied), GGUF metadata (195 tensors, 39 fields, 3,072 ranges, 3,564,465 B), real Q4_K gate (1,179,648 B, 1,024 outputs), real FFN (4,079,616 B, 6,144 values, 128 leases) | (A) §2.16–20; (B) §6 Stage 12 | Yes | Retained in §6.3, T4; followed (A)'s milestone numbering over (B). |
| V1.9 exact routing (56 selections, 42 comparisons, 73,472 values, plan 39,587,840 B $< 40\text{ MiB}$) and V1.9.1 graph boundary (90 comparisons, 157,440 values, plan 41,684,992 B $< 48\text{ MiB}$, 3,616 B/eval, 16-eval cap = 57,856 B, 142 Rust tests, 51 hashes) | (A) §2.21–22; (B) §6 Stage 13–14, §13 | Yes | Retained in §6.4–6.5, T4; followed (A) that V2.0A supersedes V1.9.1 as latest milestone. |
| Bounded OLMoE checkpoint acquisition: 4,213,512,736 B, 494 range requests, zero retries, published SHA-256 match (`52cab60d...ebeb002`) | (A) §2.27, §8 | Yes | Retained in §5.3, §10.1; noted self-derived per-projection runtime hashes in §8, §9. |
| Eight-token OLMoE persistent session (`50279` $\rightarrow$ `481`): 402,432 logits & 667,648 F32/route values bit-exact ($\text{MaxAbs}=0$, $\text{RMSE}=0$), 58.450818 s total, 6.992848 s median, 8,647,906,848 B logical reads, plan 1,042,900,864 B, peak commit 424,525,824 B, observed WS 407,519,232 B | (A) §2.30, §4 | Yes | Retained in §6.6, T4–T6; shared-kernel caveat and Windows cache caveat explicitly attached. |
| Per-token cache recorded 0 hits / 16,384 misses / 0 evictions; 40–75 of 128 adjacent reuse (2,369,372,160 B) NOT saved; prep+resolver ~2.89–3.51 s, nested integrity ~1.59–1.72 s, read API 4.444247 s, graph remainder ~0.047–0.053 s | (A) §2.31, §4 | Yes | Retained in §6.6, T6, T7, §8.2. |
| Source novelty audit found SHA, generations, leases and completion fences are established techniques; distinct algorithm not shown; research freeze recommended | (A) §2.32, §9 | Yes | Retained verbatim in §3, §8.4, §11. |
| Intermediate cumulative reads for `p2`–`p6` in eight-token run | (A) §2.28–30, §4 | No (not printed verbatim) | Marked `[AMBIGUOUS: not in sources]` in T5; only verbatim `p0`, `p1`, `p7` totals printed. |
| Mechanisms of HOBBIT, MoE-Infinity, Edge0, FlashMoE, Oracle-MoE, ReMoE, MoBE, llama.cpp SSD streaming, PR #25294 | (A) §9.1 (names only); (B) §6 Stage 12 (`llama_moe_cache` only) | No (details absent) | Marked `[AMBIGUOUS: mechanism details not in sources]` and `[CITATION: author to supply]` in §3; zero fabricated metadata. |
| Physical SSD speedup, cold-cache behaviour, whole-system 4 GiB residency, production desktop MoE, zero-copy execution, broad coding quality, 20–30B runs, novel algorithm, installer/portable runtime | (A) §1, §8; (B) §18 | No (as achieved results) | Explicitly denied in §11 (Limitations and Negative Findings) and T8. |

---

## Master TODO List of All Markers in Draft

### `[TODO-AUTHOR]` Markers
1. **Header (`Author(s)`):** Supply author name(s) and affiliation(s).
2. **§10.3 (`How to Cite`):** Supply canonical BibTeX entry, repository URL, and Zenodo archive DOI upon release.
3. **§10.3 & §13 (`Licence`):** Finalize code licence selection (MIT or Apache-2.0).
4. **§13 (`Artifact Availability`):** Supply GitHub URL + Zenodo DOI.
5. **§13 (`Author Contributions`):** Supply author contribution statement.
6. **§13 (`Acknowledgements`):** Supply acknowledgements.

### `[CITATION: author to supply]` Markers
1. **§3.1 & §14.1:** HOBBIT
2. **§3.1 & §14.2:** MoE-Infinity
3. **§3.1 & §14.6:** Edge0
4. **§3.1 & §14.7:** FlashMoE
5. **§3.2 & §14.3:** Oracle-MoE
6. **§3.2 & §14.4:** ReMoE
7. **§3.2 & §14.5:** MoBE
8. **§3.3 & §14.8:** llama.cpp SSD streaming
9. **§3.3 & §14.9:** llama.cpp PR #25294
10. **§14.10:** llama.cpp
11. **§14.11:** ggml
12. **§14.12:** OLMoE (OLMoE-1B-7B-0924-Instruct)
13. **§14.13:** Qwen2.5-Coder (Qwen2.5-Coder-1.5B-Instruct)
14. **§14.14:** Tauri
15. **§14.15:** Windows Job Objects

### `[AMBIGUOUS: ...]` Markers
1. **§3.1–§3.3:** Exact mechanism details for HOBBIT, MoE-Infinity, Edge0, FlashMoE, Oracle-MoE, ReMoE, MoBE, llama.cpp SSD streaming, and llama.cpp PR #25294 are not present in (A) or (B).
2. **§4.1:** Exact tuning rationale for JSON state bounds (16 MiB, 100 chats, 200 messages/chat, 100 registry entries, 16,384 prompt B, 32,768 message B) is not in sources.
3. **§6.2:** Cache tie-breaking rule and exact cumulative-usage score formula are not in sources.
4. **§6.4:** Native router tie-breaking rule is not in sources.
5. **§7.2 (Table 3):** Numeric hit/total request counts for cyclic in-memory workload (V1.6) and total request count for cyclic tiny-file workload (V1.6.1) are not in sources.
6. **§7.3 (Table 4):** Individual value counts for V1.8 F32, V1.8.1 Q4_K, and V1.8.5 synthetic FFN; comparison counts for V1.8.4 and V2.0A synthetic multi-layer runs; and case count for V1.9.1 are not in sources.
7. **§7.4 (Table 5):** Intermediate cumulative logical read totals for tokens `p2`, `p3`, `p4`, `p5`, and `p6` are not printed verbatim in sources (only `p0`, `p1`, `p7` cumulative totals and the uniform per-token component breakdown are printed).

### `[CONFLICT]` Notes (Resolved via Source Hierarchy)
* **Latest Milestone Status:** Resolved by Source Hierarchy Rule 1–2 — (B) lists V1.9.1 as the latest milestone (dated 30 November 2026), whereas (A) (dated 28 November 2026) supersedes (B) and documents V1.9.2–V2.0A through the 10–12 November 2026 eight-token OLMoE run. Followed (A).
* **V1.8.1 / V1.8.2 Numbering:** Resolved by Source Hierarchy Rule 1 — (A) records F32 parity as V1.8, Q4_K parity as V1.8.1, and GGUF manifest parsing as V1.8.2; (B) shifts F32 to V1.8.1 and Q4_K to V1.8.2. Followed (A).

### `[UNVERIFIED]` Markers
* None retained as unsupported positive claims; all non-demonstrated capabilities were moved to §11 (Limitations and Negative Findings) and explicitly denied per Rule R4 and Rule R10.

---

# Project Horizon: A Parity-First, Bounded CPU/ggml Study of Staged Sparse-MoE Execution (short paper)

**Target Format:** 2-Page Workshop Short Paper  
**Author(s):** `[TODO-AUTHOR]`

---

## Abstract

We present Project Horizon, an engineering study of bounded CPU execution for sparse Mixture-of-Experts models. Horizon separates a tested local desktop assistant from a research harness that validates exact routing, mixed Q4_K/Q6_K FFN computation, GGUF range validation, byte-bounded caching, persistent KV/session ownership, and an eight-token OLMoE sequence whose 402,432 logits are bit-exact against a pinned llama.cpp reference. We report component memory accounting and bottleneck decomposition. We do not demonstrate physical SSD speedup, cold-cache behaviour, whole-system 4 GiB residency, production desktop integration, broad model quality, or algorithmic novelty. We contribute a parity-first evaluation protocol, reproducible artifacts, and negative findings for future SSD-backed MoE work.

## 1. Introduction

Running local coding and chat language models on a 16 GiB Windows 11 laptop (AMD Ryzen 7 6800HS, 8 cores / 16 threads, 1 TB NVMe SSD; discrete Radeon RX 6700S 8 GB intentionally unused for inference) constrains how much model weight data can remain resident in CPU memory. Sparse Mixture-of-Experts (MoE) architectures such as `OLMoE-1B-7B-0924-Instruct` activate only top 8 of 64 experts per layer per token using quantized Q4_K, Q6_K, and F32 tensors, separating total stored parameters from per-token compute weights.

Project Horizon strictly isolates two engineering tracks: (1) a tested Tauri/React/TypeScript/Rust desktop application featuring JSON persistence, explicitly labeled deterministic **mock** streaming (fixture text, never model output), Windows Job Object containment, and supervised CPU execution of `Qwen2.5-Coder-1.5B-Instruct` Q4_K_M (**29.49 tok/s** over **108 tokens**, **1.85 s** load, **429 ms** first content on 4 threads); and (2) a standalone Rust/native **research executable** validating staged sparse-MoE execution against a separate pinned `llama_decode` reference. The research executable is not integrated into desktop chat. We contribute: (i) a documented nine-gate parity-first validation ladder culminating in an eight-token authentic OLMoE sequence with 402,432 bit-exact logits; (ii) reproducible receipts and pinned scripts; (iii) exact component memory, logical-byte, and bottleneck decompositions; and (iv) negative findings exposing why cache lifetime yielded zero hits and why logical reads remain confounded by Windows caching.

## 2. Related Work

Prior sparse-MoE execution systems span three families: (a) **expert offloading and caching**—HOBBIT `[CITATION: author to supply]`, MoE-Infinity `[CITATION: author to supply]`, Edge0 `[CITATION: author to supply]`, and FlashMoE `[CITATION: author to supply]` `[AMBIGUOUS: mechanism details not in sources]`; (b) **routing-aware and prefetching methods**—Oracle-MoE `[CITATION: author to supply]`, ReMoE `[CITATION: author to supply]`, and MoBE `[CITATION: author to supply]` `[AMBIGUOUS: mechanism details not in sources]`; and (c) **upstream llama.cpp storage and MoE efforts**—llama.cpp SSD streaming `[CITATION: author to supply]` and PR #25294 `[CITATION: author to supply]` (plus an investigated GPU/IGPU-dependent `llama_moe_cache` assuming resident host weights). Horizon does not claim to improve throughput, caching, routing, or memory efficiency over any of these systems, and comparison with PR #25294 remains incomplete. A source novelty audit found SHA, generations, leases and completion fences are established techniques; a distinct algorithm is not shown. We therefore position Horizon as an engineering and evaluation contribution, not a new algorithm.

## 3. System and Method

The **product track** routes React/TypeScript UI requests through Tauri and a trusted Rust core into atomic JSON storage (16 MiB state cap, 100 chats, 200 messages/chat, 16,384 prompt B, 32,768 message B) and a Windows Job Object supervisor (2,560 MiB Job commit cap, bounded JSON `stdin`/`stdout` IPC, authenticated loopback `llama-server`). The separate **research executable** (`horizon-cache-prototype` and `artifacts/v2_0a_r/real-token/worker`) parses pinned GGUF v3 manifests (`e26cdcd7368f20a8d5eb5926e07242ac69844819`, 195 tensors, 3,072 ranges) into exact `(layer, expert, projection)` byte ranges, serves buffers via a byte-bounded LRU Rust cache (generations, active leases, layer-aware C ABI), executes a pinned native `llama.cpp`/`ggml` CPU graph (`a34de8618b25dfc32ee43749db47d767a9f0a25d`) inside an opaque owned persistent session retaining all 16 F16 KV owners, and checks parity against a separate standard `llama_decode` process using:

$$\text{MaxAbs} = \max_i |x_i - y_i|, \qquad \text{RMSE} = \sqrt{\frac{1}{n} \sum_{i=1}^{n} (x_i - y_i)^2}$$

Because candidate and reference share pinned `llama.cpp`/`ggml` kernels, bit-exact parity validates integration, routing preservation, and session ownership rather than independently validating kernel arithmetic. Real-checkpoint acquisition used bounded range requests (**494 requests**, **0 retries** after a truncated 101,425,393 B transfer), matching the published whole-file SHA-256 (`52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`, **4,213,512,736 B**). Every stage enforced $\text{plan} \le \text{cap}$ checks (halting safely when a corrected 16-layer synthetic plan reached 595,089,280 B over a 416 MiB cap) and separated logical read API bytes from unmeasured physical SSD I/O.

## 4. Results

Table 4 summarizes parity across Horizon's synthetic and real-weight gates, including the V1.9.1 discovery that the convenience ggml compute API consumes ~3,616 context bytes/evaluation (bounded at 16 evaluations/context, $3{,}616 \times 16 = 57{,}856\text{ B}$). Table 5 reports the authentic eight-token OLMoE persistent-session sequence (`50279` $\rightarrow$ `481`, total runtime **58.450818 s**, median `p1`–`p7` **6.992848 s**), where all **402,432 logits** and **667,648 F32/route values** were bit-exact ($\text{MaxAbs} = 0$, $\text{RMSE} = 0$). Candidate memory stayed at a **1,042,900,864 B** component allocation plan (under **1,610,612,736 B**), **424,525,824 B** peak Job commit (versus **~4.31 GB** for the separate reference under 7 GiB), and **407,519,232 B** observed working set.

**Table 4 (T4): Parity-First Gate Ladder Summary (Research Track).**

| Gate | Weight Type | Cases / Groups | Comparisons | Values Compared | Result |
|---|---|---|---|---|---|
| V1.8 F32 Parity (ggml 0.28.0) | Synthetic | 12 cases | 72 stages | `[AMBIGUOUS: not in sources]` | Bit-exact (1,536 B copied) |
| V1.8.1 Q4_K Projection | Synthetic | 6 regions | 108 comparisons | `[AMBIGUOUS: not in sources]` | Bit-exact (13,824 B copied) |
| V1.8.4 Single Q4_K Gate (L0/E3) | Real (1,179,648 B) | 1 range | `[AMBIGUOUS: not in sources]` | 1,024 outputs | Bit-exact (buffers $\le 32\text{ MiB}$) |
| V1.8.5 Full SwiGLU FFN | Synthetic | 24 cases | 120 stages | `[AMBIGUOUS: not in sources]` | Bit-exact (Q4_K + Q6_K) |
| V1.8.6 Single-Expert Mixed FFN | Real (4,079,616 B) | 1 expert | 5 stages | 6,144 values | Bit-exact (128 leases; $\le 48\text{ MiB}$) |
| V1.9 Exact Top-8/64 Routing | Synthetic | 7 cases (56 selections) | 42 stage comparisons | 73,472 values | Bit-exact (39,587,840 B $< 40\text{ MiB}$) |
| V1.9.1 Installed CPU Graph Boundary | Synthetic | `[AMBIGUOUS: not in sources]` | 90 stage comparisons | 157,440 values | Bit-exact (41,684,992 B $< 48\text{ MiB}$; 16-eval cap) |
| V2.0A Two Connected Layers | Synthetic | 52 groups | `[AMBIGUOUS: not in sources]` | 192,786 values | Bit-exact (395,917,440 B $< 436{,}207{,}616\text{ B}$) |
| V2.0A 16-Layer + Q6_K Head | Synthetic | 416 / 418 groups | `[AMBIGUOUS: not in sources]` | 1,542,288 / 1,594,640 values | Bit-exact (synthetic token 13397) |
| V2.0A Eight-Token OLMoE Run | Real (4,213,512,736 B GGUF) | 8 tokens (1 session, 16 KV) | All logits + routes | 402,432 logits / 667,648 F32+route | Bit-exact ($\text{MaxAbs}=0$, $\text{RMSE}=0$; shared kernels) |

**Table 5 (T5): Authentic Eight-Token OLMoE Persistent-Session Run (`50279` $\rightarrow$ `481`).**

| Token Step | Wall Time (s) | Input $\rightarrow$ Predicted Token ID | Cumulative Logical Reads (B) |
|---|---:|---|---:|
| `p0` | 8.541254 | `50279` $\rightarrow$ `47111` | 1,230,036,640 |
| `p1` | 6.942032 | `47111` $\rightarrow$ `570` | 2,289,732,384 |
| `p2` | 7.106783 | `570` $\rightarrow$ `13` | `[AMBIGUOUS: not in sources]` |
| `p3` | 7.025351 | `13` $\rightarrow$ `500` | `[AMBIGUOUS: not in sources]` |
| `p4` | 7.016142 | `500` $\rightarrow$ `15` | `[AMBIGUOUS: not in sources]` |
| `p5` | 6.944460 | `15` $\rightarrow$ `313` | `[AMBIGUOUS: not in sources]` |
| `p6` | 6.911133 | `313` $\rightarrow$ `7798` | `[AMBIGUOUS: not in sources]` |
| `p7` | 6.992848 | `7798` $\rightarrow$ `481` | 8,647,906,848 |
| **Total / Median** | **58.450818 / 6.992848 (`p1`–`p7`)** | **8 predictions (402,432 logits)** | **8,647,906,848 (under 12 GiB cap)** |

Table 6 details logical byte accounting across the eight-token run. Each selected expert payload (487,587,840 B/token) was read twice logically (snapshot + cache = **975,175,680 B/token**), totaling **8,647,906,848 B** under the 12 GiB (**12,884,901,888 B**) cap (**4,236,995,040 B** headroom). Because cache lifetime prevented cross-token residency, every token logged **0 hits / 16,384 misses / 0 evictions**, forfeiting **2,369,372,160 B** of cross-token expert reuse (40–75 of 128 adjacent layer/expert pairs). Bottleneck timings were dominated by expert preparation + resolver (**~2.89–3.51 s/token**), nested integrity callbacks (**~1.59–1.72 s/token**), and logical read API intervals (**4.444247 s**), versus a **~0.047–0.053 s/token** graph remainder (not pure math).

**Table 6 (T6): Eight-Token OLMoE Logical Byte Accounting (Not Physical SSD Traffic).**

| Category | Bytes | Formula / Basis | Status |
|---|---:|---|---|
| Selected expert payload / token | 487,587,840 B | 16 layers $\times$ top 8 experts | Logical payload |
| Logical expert bytes / token ($\times 2$) | 975,175,680 B | $2 \times 487{,}587{,}840\text{ B}$ (snapshot + cache) | Logical API reads |
| Non-expert bytes (8 tokens) | 844,719,104 B | $253{,}078{,}656 + 7 \times 84{,}520{,}064\text{ B}$ | Logical API reads |
| Metadata bytes | 1,782,304 B | Pinned manifest | Logical API reads |
| **Total logical reads (8 tokens)** | **8,647,906,848 B** | $8 \times 975{,}175{,}680 + 844{,}719{,}104 + 1{,}782{,}304\text{ B}$ | Under 12 GiB cap |
| **12 GiB headroom** | **4,236,995,040 B** | $12{,}884{,}901{,}888 - 8{,}647{,}906{,}848\text{ B}$ | Remaining budget |
| **Cross-token reuse opportunity** | **2,369,372,160 B** | Repeated selections (40–75 / 128 adjacent pairs) | **NOT saved** (0 hits/token) |

## 5. Limitations

Horizon explicitly does **not** demonstrate: physical SSD speedup, cold-cache behaviour, whole-system 4 GiB physical RAM residency (component allocation plans are not process RAM, and the 2,560 MiB Job commit cap does not enforce a 4 GiB whole-system bound), a production desktop MoE backend, zero-copy/external-buffer execution, broad coding quality (Qwen Prompt C scored 2/8 manually; generated code was never executed due to unavailable Windows Sandbox/Docker), 20–30B runs, a novel algorithm, or an installer/portable runtime. Logical read bytes may hit the Windows page cache, per-projection snapshot hashes derive from the first read rather than independent signed tensor manifests, candidate and reference share kernels, `.git` metadata is absent, and cancellation was not injected mid-sequence during the eight-token run.

## 6. Conclusion

Project Horizon documents a tested local desktop foundation and a bounded CPU/ggml sparse-MoE research harness culminating in one narrow, authentic eight-token OLMoE parity result (402,432 bit-exact logits against a pinned reference). It has not demonstrated a production SSD-backed MoE assistant, whole-system 4 GiB bound, physical storage speedup, broad model quality, or original algorithm; further work remains frozen pending prior-art comparison, mathematical formulation, and falsifiable experiment design.