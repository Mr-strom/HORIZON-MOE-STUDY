# Project Horizon: A Parity-First, Bounded CPU/ggml Study of Staged Sparse-MoE Execution

**Author:** Rishik P Kumar  
**Affiliation:** Independent Researcher  
**Date:** 30 November 2026  
**Version:** v1.0.0 (technical report; not peer reviewed)  
**Artifact:** https://github.com/Mr-strom/HORIZON-MOE-STUDY  
**DOI:** https://doi.org/10.5281/zenodo.24684608

## 1. Abstract

We present Project Horizon, an engineering study of bounded CPU execution for sparse Mixture-of-Experts models. Horizon separates a tested local desktop assistant from a research harness that validates exact routing, mixed Q4\_K/Q6\_K FFN computation, GGUF range validation, byte-bounded caching, persistent KV/session ownership, and an eight-token OLMoE sequence whose 402,432 logits are bit-exact against a pinned llama.cpp reference. We report component memory accounting and bottleneck decomposition. We do not demonstrate physical SSD speedup, cold-cache behaviour, whole-system 4 GiB residency, production desktop integration, broad model quality, or algorithmic novelty. We contribute a parity-first evaluation protocol, reproducible artifacts, and negative findings for future SSD-backed MoE work.

## 2. Introduction

**The constrained-machine problem.** Horizon targets a Windows 11 laptop with an AMD Ryzen 7 6800HS (8 cores/16 threads), 16 GiB of RAM and an NVMe SSD. Model inference is CPU-only by design: no GPU model inference is used. Local coding models must therefore fit a modest memory budget while sharing the machine with ordinary desktop use.

**The sparse-MoE question.** In a sparse Mixture-of-Experts (MoE) model, a router selects a few experts per token. The OLMoE model studied here has 16 layers and 64 experts per layer, with top-8 routing. This raises a research question: can MoE weights larger than fast memory be evaluated on CPU by delivering only the selected experts under bounded memory? This report does not answer that question. It records how far a parity-first engineering path got and where it stopped.

**Two tracks, kept separate.** Horizon developed as two distinct tracks.

- The *product track* is a Tauri/React/TypeScript/Rust desktop application with JSON persistence, a labelled deterministic mock, and a supervised CPU Qwen2.5-Coder-1.5B backend.
- The *research track* is a standalone Rust/native harness for sparse-MoE execution. The harness is a research executable. It is not integrated as a backend in desktop chat.
- Mock text is fixture output and is never model output.

**Contributions.**

1. We **document** a staged gate ladder, from synthetic F32 computation to an eight-token run on a real checkpoint, in which every gate is compared bit-for-bit against a pinned llama.cpp/ggml reference.
2. We **release** the artifacts that support those results: receipts, hashes, per-token comparison files, acquisition journals and scripts (location and licence in §10 and §13; https://github.com/Mr-strom/HORIZON-MOE-STUDY).
3. We **characterise** component memory accounting and a per-token bottleneck decomposition, keeping logical bytes and physical I/O strictly separate.
4. We **report negative findings** that bound what the evidence supports (§11).

## 3. Prior Work and Scope

Horizon's research boundary records prior-art comparison as unfinished work. This report therefore makes no mechanism-level comparison with existing expert-offloading, expert-caching, routing-aware, or SSD-streaming systems. Two categories are most directly related:

- Systems that keep inactive MoE experts in slower memory or storage and cache active subsets in fast memory (expert offloading and caching). Horizon does not claim to improve cache hit ratio, transfer scheduling, or end-to-end latency over any such system. Horizon's own cache comparison (§6.2) is an internal baseline (byte-bounded LRU vs a cumulative-usage policy) on synthetic traces, and its real eight-token run recorded 0 hits per token (§6.6).
- Systems that exploit routing structure across tokens or layers to predict or reshape expert access (routing-aware and prefetch systems). Horizon implements no prefetch predictor and no routing-aware residency policy, and claims no improvement in routing prediction or prefetch accuracy.

Within the ggml/llama.cpp ecosystem, an upstream `llama_moe_cache` implementation investigated during the project depended on GPU/IGPU behaviour and already-resident host weights, and was therefore not a drop-in for Horizon's CPU-only, SSD-backed loader. A comparison with upstream llama.cpp SSD-streaming work remains incomplete.

A source novelty audit found that SHA, generations, leases and completion fences are established techniques; a distinct algorithm is not shown. Horizon is therefore positioned as an engineering and evaluation contribution, not a new algorithm.

*Track note.* This section concerns the research track only. The product track uses dense Qwen2.5-Coder-1.5B and is unrelated to expert offloading.

## 4. System Design

### 4.1 Product track

The product flow is:

React/TypeScript → Tauri commands/events → trusted Rust core → JSON repository + Windows Job Object → bounded worker IPC → CPU inference adapter → authenticated loopback `llama-server` → ggml CPU + Qwen GGUF.

A separate fixture worker is used for diagnostics. There is no model-generated file write, automatic download or cloud API.

- **State.** State is stored as JSON under AppData using an atomic pending-file save/replace. SQLite is not used.
- **State limits.** Serialized state is capped at 16 MiB, with 100 chats, 200 messages per chat, 16,384 UTF-8 prompt bytes and 32,768 stored-message bytes. (The tuning rationale is not discussed.)
- **Supervisor.** The Windows supervisor launches a worker suspended, then assigns it to a Job Object. It enforces a commit cap, cancellation and process-tree cleanup. The Job commit cap is 2,560 MiB. Startup requires at least 3 GiB of available RAM, cleanup triggers below 768 MiB, and sampling runs at about 1 Hz. These controls do not enforce a whole-system 4 GiB bound.
- **Real backend.** The real backend runs 4 CPU threads, one request/slot and context 2,048, with a default output of 128 tokens (options 128/256/384).
- **Packaging.** There is no installer or relocatable runtime packaging.

### 4.2 Research track

The research flow is:

pinned GGUF manifest → exact layer/expert/projection identity and byte ranges → Rust bounded cache (LRU, validation, generations, leases) ↔ C ABI → pinned native llama.cpp/ggml CPU graph (attention, F16 KV, exact routing, selected FFN, residual, norm, logits) → comparison against a separate standard `llama_decode` reference.

OLMoE has 16 layers, 64 experts per layer, top-8 routing, vocabulary 50,304 and mixed F32/Q4\_K/Q6\_K tensors. The layer ID is passed through the C ABI so that routes in different layers have distinct cache identities.

An early repair addressed a lifetime defect: a native call destroyed the local model and KV, while the KV referenced model parameters. The fix is an opaque owned session with synchronized teardown. The session retains model, parameters and 16 KV owners across tokens.

Candidate and reference share llama.cpp/ggml kernels. Bit-exact parity therefore validates the integration, not every math kernel independently.

### 4.3 Boundary between tracks

The OLMoE harness is a research executable and is not a desktop feature. Mock text is fixture output and is never called model output.

**Figure 1.** The two tracks are kept architecturally separate and share no execution path. The product track runs React/TypeScript → Tauri → Rust core → JSON store + Windows Job Object → bounded IPC → llama-server → ggml CPU + Qwen2.5-Coder-1.5B Q4_K_M, with a separate mock worker producing fixture output. The research track runs pinned GGUF manifest/ranges → Rust cache (LRU/generations/leases) ↔ C ABI → native ggml graph (candidate) compared bit-exactly against a separate llama_decode reference (shared llama.cpp/ggml kernels). The research track is not integrated into desktop chat.

## 5. Methodology

### 5.1 Parity-first gate ladder

Each gate must pass before the next is attempted. Parity means bit-exact against the pinned llama.cpp/ggml reference.

1. Synthetic F32.
2. Q4\_K projection.
3. Mixed Q4\_K/Q6\_K FFN.
4. Exact routing.
5. Full layer.
6. 16-layer synthetic.
7. Persistent session.
8. Real checkpoint (real projection, real FFN, first real token, two tokens).
9. Eight-token parity.

Synthetic results are never described as real. One exploratory result was invalidated: a Q6\_K fixture mismatched Q4\_K metadata, so a guard was added and the corrected run was used.

### 5.2 Bounded acquisition

The 4,213,512,736 B checkpoint was acquired under separate approvals, with no arbitrary search. A 32-bit length-path defect was fixed offline and tested on 4,019 simulated chunks. The server later stopped at 101,425,393/4,213,512,736 B, and the partial file was preserved and hashed. An approved resume fetched 246 missing ranges plus overlap, for 494 range requests with zero retries. The final SHA-256 matched the published value, and all 195 descriptors and the tokenizer metadata matched. Transport prefetch and drain behaviour is unknown.

### 5.3 Memory accounting discipline

Four layers are kept distinct, and a number at one layer is never read as another.

1. *Component allocation plan.* A conservative sum of named buffers. It is not whole-process physical RAM.
2. *Job commit.* Commit is not physical residency.
3. *Observed working set.* Working-set sums can double-count shared pages and omit WebView and cache.
4. *Whole-system.* Not measured.

The Job commit cap of 2,560 MiB does not enforce a whole-system 4 GiB bound. Each experiment checks its plan against a declared cap:

```latex
\text{plan} \le \text{cap}
```

| Memory layer | Eight-token value | What it is not |
|---|---|---|
| Component allocation plan | 1,042,900,864 B | not process RAM |
| Job peak commit | 424,525,824 B | not physical residency |
| Observed working set | 407,519,232 B | not whole-system memory |
| Whole-system physical RAM | not measured | — |

### 5.4 Logical bytes versus physical I/O

Logical API read bytes may hit the Windows cache. Physical I/O, device wait and cold state are unknown. Machine-wide PDH counters do not attribute physical I/O to the model. No cache flush was performed in any benchmark.

### 5.5 Receipts, hashes and approvals

Every milestone is backed by receipts and hashes. “Documented” means recorded as passed and not independently repeated. Build, inference and download steps were approval-gated. The repository has no `.git` metadata, so the chronology comes from the build thread and dated reports.

### 5.6 Metrics

Token rate, with the prompt-rate example 48 / 0.425714 = 112.75 tok/s:

```latex
R = \frac{N_{\text{generated}}}{t_{\text{decode}}}
```

Latency reduction:

```latex
L = \frac{T_{\text{before}} - T_{\text{after}}}{T_{\text{before}}} \times 100\%
```

Parity error measures:

```latex
\text{MaxAbs} = \max_i |x_i - y_i|
```

```latex
\text{RMSE} = \sqrt{\frac{1}{n}\sum_i (x_i - y_i)^2}
```

Cache hit ratio:

```latex
H = \frac{\text{hits}}{\text{hits} + \text{misses}}
```

## 6. Experiments

### 6.1 Qwen baseline (product track)

Qwen2.5-Coder-1.5B-Instruct Q4\_K\_M was run through the supervised llama.cpp CPU backend with 4 threads, context 2,048 and a 128-token default output (Table 2). Cancellation left no workers behind. Counters differ from wall time, and first content is not the first tokenizer token. The benchmark did not flush caches, so state is unknown and likely warm. This dense model does not test expert streaming.

Output quality was mixed. Prompt C was 2/8 on manual correctness. Prompt D was 8/8 but violated the code-only format. Longer outputs did not fix the duplicate-check logic. Generated code was never executed.

### 6.2 Cache microbenchmarks (research track, synthetic)

The standalone synthetic cache crate is not linked to Qwen or the desktop app. Its payload bound is 12,288 B, which is not process RAM, and at most 2 loads may be outstanding.

- **Policy comparison (Table 3).** Byte-bounded LRU was compared with a cumulative-usage policy. Cyclic patterns made both policies thrash.
- **File-backed study.** A 1 MiB synthetic file was read under an 8 MiB logical-read cap. It read 6,885,376 B, with a payload peak of 192 KiB.
- **Timing, V1.6.2.** Tracing added 63–66% to the tiny hit path, so it stayed opt-in.
- **Timing, V1.6.3.** Removing a duplicate caller scan in a closed immutable synthetic-source API (mandatory verification retained) gave the latency reductions below. One usage startup metric regressed 6.54% against a 5% guard, so the change was kept opt-in. These figures are not SSD or model speedups.

| Path | Before (µs) | After (µs) | Reduction (L) |
| --- | --: | --: | --: |
| Hit path | 93.637 | 0.796 | 99.15% |
| Alternating miss | 322.876 | 223.668 | 30.73% |

- **File-path study, V1.6.4.** It read 7,344,128 B with zero writes. Per 64 KiB source, the scopes are listed below. They overlap and are not physical disk timings.

| Scope | Time per 64 KiB (µs) |
| --- | --: |
| Source verify | 1,204 |
| Caller verify | 1,213 |
| Read API | 49 |
| Scheduling | 19 |
| Allocation | 6.8 |

### 6.3 GGUF manifest and real-projection/FFN parity (research track)

The pinned OLMoE metadata has 195 tensors, 39 metadata fields and 3,072 projection ranges (mixed F32/Q4\_K/Q6\_K), and 3,564,465 metadata bytes, under 4 MiB. The 465 MiB/token figure derived at this stage is a metadata-based zero-hit estimate, not measured I/O.

One approved real range (layer 0, expert 3, Q4\_K gate, bytes 268,433,952–269,613,599 inclusive) is 1,179,648 B. It used named buffers of at most 32 MiB and produced 1,024 outputs, all exact. This is a projection only, not a full layer.

V1.8.5 was a synthetic native single-expert mixed-FFN study: 24 cases and 120 bit-exact stage comparisons. V1.8.6 was the approved real-weight single-expert FFN: 4,079,616 B, 6,144 compared values and 128 leases.

### 6.4 Exact routing (research track, synthetic)

The fixtures select the top 8 of 64 experts. Expert IDs, order and gate bits are preserved, and the mixed Q4\_K/Q6\_K FFN and reduction are exact. The results are 73,472 values over 42 comparisons. A separate routing study recorded 56 selections across seven routing cases, and a component allocation plan of 39,587,840 B, below 40 MiB. Stale generations, identities and slot mappings were rejected.

### 6.5 Graph boundary, replay cap and planning guards (research track)

The V1.9.1 figures below are reported in the graph-boundary report and contemporaneous test record.

- 90 stage comparisons and 157,440 values were bit-exact.
- The component allocation plan was 41,684,992 B, below 48 MiB.
- The convenience compute API consumed 3,616 B per evaluation, so each context is capped at 16 evaluations before reconstruction. The cap gives (derived from 3,616 × 16; not stated in the sources):

```latex
3{,}616 \times 16 = 57{,}856\ \text{B}
```

- The graph-boundary configuration reported 142 passing tests. The core and reliability configurations separately reported 84 and 86 passing tests (7 and 8 ignored); these configurations overlap and are not a unique combined total.
- 51 protected-file hashes were unchanged.

Planning guards stopped unsafe runs. An initial 16-layer plan of 410,002,432 B exceeded a 384 MiB cap. Under a later 416 MiB cap, a corrected conservative plan of 595,089,280 B (567.52 MiB) still exceeded the cap, by 158,881,664 B, because 14 weight/metadata backings had been omitted. No unsafe run was made. After the persistent-session repair, two connected synthetic layers were exact (52 groups, 192,786 values; plan 395,917,440 B under 436,207,616). The corrected 16-layer synthetic run passed (416 groups, 1,542,288 values). The synthetic norm plus Q6\_K \[2048,50304\] head also passed (418 groups, 1,594,640 values). The synthetic head's argmax ties go to the lowest vocabulary index, and its token 13397 is a synthetic fixture value.

### 6.6 Eight-token OLMoE run and bottleneck decomposition (research track, research executable)

One persistent session processed the sequence 50279→47111→570→13→500→15→313→7798→481 (Table 5). All 402,432 logits were bit-exact against a separate pinned `llama_decode` reference, and the broader 667,648 F32/route values were exact. MaxAbs and RMSE were both 0. Reference peak commit was about 4.31 GB, under 7 GiB.

Per token, the cache recorded 0 hits, 16,384 misses and 0 evictions. Selected expert bytes are 487,587,840 B per token, read twice (snapshot and cache). Reads totalled 8,647,906,848 B (Table 6). Table 7 gives the bottleneck decomposition. Hash, validation and compare time were not separated.

## 7. Results

### 7.1 Evidence map (Table 1)

“Documented” means recorded as passed and not independently repeated. No item is labelled “verified”, because nothing was independently repeated for this report.

| Milestone | What was shown | Evidence file | Status |
| --- | --- | --- | --- |
| V1 foundation/containment | Tauri/React/Rust shell, JSON persistence, Job Object supervisor, bounded IPC | docs/TEST\_RESULTS.md, README.md | documented |
| Qwen baseline (V1.3) | CPU inference with supervised backend | docs/INFERENCE\_BASELINE.md | documented |
| V1.6 cache studies | LRU vs usage; timing; file-path study (synthetic) | docs/V1\_6\_CACHE\_PROTOTYPE\_FOUNDATION.md, V1\_6\_1–V1\_6\_4 reports | documented |
| V1.8.3 metadata | 195 tensors, 39 fields, 3,072 ranges | docs/V1\_8\_3\_REAL\_OLMOE\_METADATA.md | documented |
| V1.8.4 real projection | 1,024 exact outputs | docs/V1\_8\_4\_REAL\_PROJECTION\_PARITY.md | documented |
| V1.8.5 synthetic FFN | 24 cases, 120 stages | docs/V1_8_5_FULL_FFN_PARITY.md | documented |
| V1.8.6 real FFN | 4,079,616 B, 6,144 values, 128 leases | docs/V1_8_6_REAL_FFN_PARITY.md | documented |
| V1.9 exact routing | Top 8 of 64, mixed FFN, 73,472 values (synthetic) | docs/V1\_9\_EXACT\_ROUTING\_PARITY.md | documented |
| V1.9.1 graph boundary | 90 comparisons, 157,440 values, 16-evaluation cap | docs/V1_9_1_GRAPH_BOUNDARY_VALIDATION.md | documented |
| Checkpoint acquisition | 4,213,512,736 B, SHA-256 matched | docs/V2\_0A\_WEIGHT\_MANIFEST\_AND\_MEMORY.md, artifacts/olmoe-acquisition/ | documented |
| First/second real token | 50,304 logits exact; 16 KV owners | artifacts/v2\_0a\_r/real-token/ | documented |
| Eight-token run | 402,432 logits bit-exact | docs/V2\_0A\_R\_TWO\_LAYER\_NATIVE\_ATTEMPT.md; comparison-eight.json, eight-token-measurements.json, eight-closeout.json | documented |
| Physical SSD speedup, cold-cache behaviour, whole-system 4 GiB residency | none recorded | none | not demonstrated |

### 7.2 Qwen baseline (Table 2)

| Metric | Value |
| --- | --- |
| Tokens/s | 29.49 |
| Generated tokens | 108 |
| Load (s) | 1.85 |
| First content (ms) | 429 |
| Tests | 49 routine + 3 explicit runtime/inference passed (V1.3.1: 53 Rust tests) |

### 7.3 Cache results (Table 3)

| Workload | LRU hits | Usage hits | Total | Note |
| --- | --: | --: | --: | --- |
| Phase shift | 76 | 19 | 80 | 95% vs 23.75% |
| Hot scan | 46 | 45 | 72 | 63.89% vs 62.5% |
| Tiny file (1 MiB synthetic) | 12 | 3 | 16 | 75% vs 18.75%; both zero cyclic hits |
| Cyclic | not reported | not reported | not reported | both thrashed |

The sources record that both policies thrashed on cyclic patterns; exact hit counts are not reported. These are synthetic in-memory and tiny-file results, not evidence of SSD or model speedup.

### 7.4 Parity ladder (Table 4)

| Gate | Type | Cases | Comparisons | Values | Result |
| --- | --- | --- | --- | --- | --- |
| 1 Synthetic F32 | synthetic | 12 | 72 stages | not reported | exact; 1,536 B copied |
| 2 Q4\_K projection | synthetic | 6 regions | 108 comparisons | not reported | exact; 13,824 B copied |
| 3 Mixed Q4\_K/Q6\_K FFN | synthetic | 24 cases | 120 stages | not reported | bit-exact |
| 4 Exact routing | synthetic | 7 | 42 | 73,472 | exact |
| 5 Full layer | not recorded | not recorded | not recorded | not recorded | recorded as added; counts not recorded |
| 6 16-layer synthetic | synthetic | n/a | 416 groups | 1,542,288 | exact (head: 418 groups, 1,594,640) |
| 7 Persistent session | synthetic | n/a | 52 groups | 192,786 | exact |
| 8 Real checkpoint | real | 1 projection, 1 FFN, 1 token, 2 tokens | n/a | 1,024 outputs; 6,144 values; 50,304 logits | exact |
| 9 Eight-token | real | 8 tokens | n/a | 402,432 logits; 667,648 F32/route values | MaxAbs 0; RMSE 0 |
| Supplementary: V1.9.1 graph boundary | synthetic | n/a | 90 | 157,440 | bit-exact |

Candidate and reference share kernels, so this table validates integration, not every math kernel independently.

### 7.5 Eight-token run (Table 5)

| Token (input→output) | Time (s) | Cumulative reads |
| --- | --: | --- |
| p0: 50279→47111 | 8.541254 | not recorded |
| p1: 47111→570 | 6.942032 | not recorded |
| p2: 570→13 | 7.106783 | not recorded |
| p3: 13→500 | 7.025351 | not recorded |
| p4: 500→15 | 7.016142 | not recorded |
| p5: 15→313 | 6.944460 | not recorded |
| p6: 313→7798 | 6.911133 | not recorded |
| p7: 7798→481 | 6.992848 | 8,647,906,848 (run total) |
| Whole run | 58.450818 |  |

The median of p1–p7 is 6.992848 s. The per-token times sum to 57.480003 s against a whole-run time of 58.450818 s; the sources do not decompose the remaining 0.970815 s. The 1,230,036,640 B and 2,289,732,384 B values belong to separate one-token and two-token runs; they are not p0/p1 cumulative reads from this eight-token run. The eight-token receipt records its own total, 8,647,906,848 B. Per-position cumulative reads p0–p6 are not recorded.

Memory results, as component or process counters and not whole-system memory: the component allocation plan was 1,042,900,864 B, below 1,610,612,736 B. Peak commit was 424,525,824 B and the observed working set was 407,519,232 B (private sample 420,716,544 B). Reads of 8,647,906,848 B were under 12 GiB. Logical API read bytes may hit the Windows cache, so physical I/O, device wait and cold state are unknown.

### 7.6 Byte accounting (Table 6)

| Quantity | Value | Note |
| --- | --: | --- |
| Expert payload per token | 487,587,840 |  |
| Logical, read twice per token | 975,175,680 | snapshot + cache |
| Eight tokens, expert | 7,801,405,440 |  |
| Non-expert | 844,719,104 | 253,078,656 initial + 84,520,064 × 7 |
| Metadata | 1,782,304 |  |
| Total logical reads | 8,647,906,848 |  |
| 12 GiB cap | 12,884,901,888 |  |
| Headroom under 12 GiB | 4,236,995,040 |  |
| Reuse opportunity | 2,369,372,160 | **NOT saved** |

```latex
2 \times 487{,}587{,}840 = 975{,}175{,}680
```

```latex
8 \times 975{,}175{,}680 + 844{,}719{,}104 + 1{,}782{,}304 = 8{,}647{,}906{,}848
```

```latex
12{,}884{,}901{,}888 - 8{,}647{,}906{,}848 = 4{,}236{,}995{,}040
```

### 7.7 Bottleneck decomposition (Table 7)

| Stage | Time range | Note |
| --- | --- | --- |
| Expert preparation + resolver | \~2.89–3.51 s per token |  |
| Integrity callbacks | \~1.59–1.72 s per token | nested; overlaps other stages |
| Graph remainder | \~0.047–0.053 s per token | not pure math |
| Read-API interval | 4.444247 s | run-level logical file-read interval; not physical I/O |

Hash, validation and compare time are not separated. The stage scopes overlap and are not additive.

## 8. Discussion

**What parity does and does not establish.** The run shows that the staged execution path (manifest, ranges, cache, C ABI and native graph) reproduces the pinned reference for eight autoregressive predictions and 402,432 logits. Candidate and reference share llama.cpp/ggml kernels, so this validates the integration and not independently every math kernel. Eight tokens do not establish quality, long-context behaviour or tokenizer generality.

**Why 0 of 16,384 per-token lookups hit.** The build report attributes the 0-hit result to cache lifetime, which prevented repeat residency. The exact lifetime mechanism is not recorded in the receipts.

**Why logical bytes are not SSD traffic.** The totals are logical API read bytes. Selected expert bytes are counted twice per token (snapshot read plus cache read), so the logical figure is not a count of device traffic. Reads may be served from the Windows cache. Physical I/O, device wait and cold state are unknown.

**Why 40–75/128 route reuse did not become saved I/O.** Adjacent tokens reused 40–75 of 128 layer/expert pairs. Because each token began with an empty-hit cache, none of that reuse was exploited. The resulting 2,369,372,160 B reuse opportunity is marked NOT saved.

**Why the novelty audit recommends a research freeze.** A source novelty audit found SHA, generations, leases and completion fences are established techniques; a distinct algorithm is not shown. A comparison with PR #25294 is incomplete. The latest handoff therefore freezes routine work pending prior-art review, formulation of the math and falsification.

*Track note.* The eight-token run is a research-track result. The product track's mock is fixture output, and its real backend is dense Qwen.

## 9. Threats to Validity

1. **Shared kernels.** Candidate and reference use the same llama.cpp/ggml kernels, so parity does not validate every math kernel independently.
2. **No independent replication.** All results are documented, not independently repeated for this report.
3. **Self-derived snapshot hash.** The whole-file published hash matched, but per-projection verification hashes derive from the first read. They are not independently signed per-tensor digests.
4. **Windows cache.** Logical API reads may hit the cache. Physical I/O, device wait and cold state are unknown.
5. **One 16 GiB machine.** No other hardware was tested.
6. **No cold-cache runs.**
7. **Eight tokens** do not establish quality, long context or tokenizer generality.
8. **No Git chronology.** The repository has no `.git` metadata, so source-diff chronology is unavailable.
9. **Cancellation.** It was tested synthetically but not mid-way through the learned sequence.
10. **Memory scope.** Component allocation plans are not whole-process physical RAM, and the Job commit cap of 2,560 MiB does not enforce a whole-system 4 GiB bound.
11. **Synthetic cache traces** are limited, and the policies may generalise differently.

## 10. Reproducibility and Artifact

- **Pinned revisions:** OLMoE revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`; llama.cpp commit `a34de8618b25dfc32ee43749db47d767a9f0a25d` (official Windows CPU build b12015, reported 0.8.0-dev); Qwen repository revision `f86cb2c1fa58255f8052cc32aeede1b7482d4361`.
- **Checkpoint:** 4,213,512,736 B; SHA-256 `52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`.
- **Layout:** `crates/horizon-core` and `crates/horizon-cache-prototype` hold the Rust code. `native-attention`, `native-router` and `native-seam` hold the native code. `docs/` holds the milestone reports. `artifacts/v2_0a_r/real-token/` holds the comparison and measurement JSON and the per-token receipts. The final evidence files are `comparison-eight.json`, `eight-token-measurements.json` and `eight-closeout.json`. `artifacts/olmoe-acquisition/` holds the range journals, hashes and audits.
- **Scripts:** `acquire-approved-olmoe.ps1`, `resume-approved-olmoe.ps1`, `compare-first-real-token.ps1`, `inspect-approved-gguf.py`, `olmoe_metadata_reader.py` and `v2_0a_manifest.py`.
- **No history:** the repository has no `.git` metadata, so any release is a file snapshot and not a commit history.
- **How to cite:** See `CITATION.cff`. DOI: 10.5281/zenodo.24684608.
- **Licence:** Paper CC BY 4.0; code licensed under Apache-2.0.

*Track note.* The artifact contains both tracks. The research executable and the desktop app are separate and are not integrated.

## 11. Limitations and Negative Findings

- **Physical SSD speedup is not demonstrated.** No physical I/O benchmark exists, and logical API bytes are not device traffic.
- **Cold-cache behaviour is not demonstrated.** Cache state was not controlled and is likely warm.
- **Whole-system 4 GiB residency is not demonstrated.** 4 GiB is a research target. The component plan, Job commit and observed working set are not whole-system memory.
- **No production desktop MoE backend.** OLMoE ran in a research executable, not in desktop chat.
- **Zero-copy/external-buffer execution is not established.** The early parity gates copied bytes (1,536 B and 13,824 B). External-buffer behaviour, native-worker crash behaviour and production llama.cpp scheduler integration are also not completed.
- **No broad coding-quality evidence.** Qwen results were mixed (Prompt C 2/8; Prompt D 8/8 but format-violating). Generated code was not executed, because Windows Sandbox was unavailable on Home, the Docker engine was unavailable, and no isolated VM was verified.
- **No 20–30B runs.** Qwen3-30B-A3B remained a deferred fallback.
- **No novel algorithm.** A source novelty audit found SHA, generations, leases and completion fences are established techniques; a distinct algorithm is not shown.
- **No installer or portable runtime.**
- **Mock text is fixture output**, not model output. Dense Qwen does not test expert streaming.
- **Unresolved defect:** a historical prime chat was missing after restart. The root cause is unresolved, and the transcript was preserved as an artifact.
- **Cache result:** the real run recorded 0 hits, 16,384 misses and 0 evictions per token. The 2,369,372,160 B reuse opportunity was not saved.
- **Goals not achieved:** ≥50% physical expert-traffic reduction, about 4 GiB runtime-owned active memory at 20–30B+, competitive quality and lower latency were aspirations, not results.
- **Scope of evidence:** eight tokens, one machine, no sustained-reliability testing, no independent replication, and cancellation not tested mid-way through the learned sequence.

## 12. Conclusion

Horizon has a tested local desktop and a substantial bounded CPU/ggml MoE research harness. One narrow authentic eight-token OLMoE parity result is exact. Horizon has not demonstrated a production SSD-backed MoE assistant, a whole-system 4 GiB bound, physical storage speedup, broad model quality or an original inference algorithm. The latest handoff freezes routine work pending prior-art and hypothesis review.

## 13. Statements

- **Artifact Availability:** [https://github.com/Mr-strom/HORIZON-MOE-STUDY](https://github.com/Mr-strom/HORIZON-MOE-STUDY); DOI: 10.5281/zenodo.24684608
- **Author Contributions:** Sole author. Conception, implementation, experiments, analysis and writing.
- **Ethics and Dual-Use:** All inference is local, with no cloud API. Model-generated code was never executed. An isolated execution environment was sought but not obtained: Windows Sandbox was unavailable on Windows Home, the Docker engine was unavailable, and no existing isolated VM was verified.
- **Acknowledgements:** None.
- **Licence:** Paper CC BY 4.0; code licensed under Apache-2.0.

## 14. References

1. **llama.cpp** — Gerganov, G. et al. GitHub repository. Pinned commit `a34de8618b25dfc32ee43749db47d767a9f0a25d` (official Windows CPU build b12015). https://github.com/ggerganov/llama.cpp
2. **ggml** — Tensor library used by llama.cpp. https://github.com/ggerganov/ggml
3. **OLMoE** — Muennighoff, N. et al. "OLMoE: Open Mixture-of-Experts Language Models." arXiv:2409.02060, 2024. Pinned revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`.
4. **Qwen2.5-Coder** — Hui, B. et al. "Qwen2.5-Coder Technical Report." arXiv:2409.12186, 2024. Pinned revision `f86cb2c1fa58255f8052cc32aeede1b7482d4361`.
5. **Tauri 2** — Tauri contributors. Tauri 2 documentation. https://tauri.app
6. **Windows Job Objects** — Microsoft. *Job Objects* (Windows documentation). https://learn.microsoft.com/windows/win32/procthread/job-objects
