# Audit report — Project Horizon preprint

Scope: repository and supplied reports read-only. No builds, tests, inference, checkpoint payload reads, or network access. Revised draft is a separate copy; inputs and repository were not modified.

## Verdict counts

| Verdict | Rows |
|---|---:|
| VERIFIED | 21 |
| CORRECTED | 5 |
| ADDED-DETAIL | 4 |
| UNVERIFIED | 6 |
| CONFLICT | 1 |
| CITATION-PENDING | 15 |
| ABSTRACT-CONFLICT | 0 |
| OVER-RESOLVED | 1 |

Counts represent grouped audit items; repeated occurrences are cross-referenced by section/table. OVER-RESOLVED is an extra label for the required R1–R5 check.

## Claim inventory

| # | Draft claim(s), abbreviated | Type | Receipt checked | Verdict | Action |
|---:|---|---|---|---|---|
| 1 | Ryzen 7 6800HS; 8/16 cores/threads; 16 GiB RAM; Windows 11; 1 TB NVMe | context/numeric | `docs/INFERENCE_BASELINE.md`; `docs/TEST_RESULTS.md` | UNVERIFIED | CPU and RAM are documented; exact disk capacity is not consistently in repository evidence. Qualify any unsupported hardware detail. |
| 2 | Radeon RX 6700S 8 GB; deliberately unused | context/numeric | `docs/` search | UNVERIFIED | Not found. Marked unverified and original wording retained in HTML comment. R5. |
| 3 | Product/research tracks are separate; mock text is fixture output; research executable is not desktop-integrated | design/limitation | `docs/RESEARCH_BOUNDARY.md`; `docs/TEST_RESULTS.md`; `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md` | VERIFIED | Kept; terminology normalized. |
| 4 | Product architecture: Tauri/React/Rust, JSON save, IPC, Job Object, authenticated loopback | design | `docs/TEST_RESULTS.md`; `docs/INFERENCE_BASELINE.md` | UNVERIFIED | Kept as documented implementation; no broader guarantee added. |
| 5 | 16 MiB state; 100 chats; 200 messages; 16,384 prompt bytes; 32,768 message bytes | numeric/design | `docs/TEST_RESULTS.md` | VERIFIED | Exact bounds retained. |
| 6 | Job cap 2,560 MiB; startup 3 GiB; cleanup 768 MiB; ~1 Hz | numeric/design | `docs/TEST_RESULTS.md`; `docs/INFERENCE_BASELINE.md` | VERIFIED | Retained with explicit statement that this is not a whole-system 4 GiB guarantee. |
| 7 | Qwen configuration and results: 4 threads, context 2,048, 128 default; 29.49 tok/s, 108 tokens, 1.85 s, 429 ms; prompt scores | numeric/result | `docs/INFERENCE_BASELINE.md`; `docs/TEST_RESULTS.md` | CONFLICT | Historical runs/configurations vary. Keep only with matching run context; do not blend metrics across records. |
| 8 | OLMoE 16 layers, 64 experts, top-8, vocabulary 50,304; F32/Q4_K/Q6_K | design/numeric | `docs/V1_8_3_REAL_OLMOE_METADATA.md`; `docs/V1_9_5_NON_EXPERT_TENSOR_MANIFEST.md` | VERIFIED | Retained with source markers. |
| 9 | Layer-aware cache identity, owned persistent session and per-layer KV | design/lifetime | `docs/V2_0A_R_LAYER_AWARE_PROVIDER.md`; `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md` | VERIFIED | Retained as documented implementation. |
| 10 | Shared native kernels; parity is integration evidence, not independent kernel validation | limitation | `artifacts/v2_0a_r/real-token/comparison-eight.json`; `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md` | VERIFIED | Retained/strengthened. |
| 11 | Nine-gate ladder; synthetic vs real boundaries; invalid uniform-Q6 fixture | method/result | `docs/V1_8_5_FULL_FFN_PARITY.md`; `docs/V2_0A_R_SYNTHETIC_LOGITS_PARITY.md`; `docs/TEST_RESULTS.md` | ADDED-DETAIL | Ladder is editorial synthesis. Format failure and corrected mixed types are documented. |
| 12 | GGUF acquisition: 4,213,512,736 B, chunk simulation, partial, 246 ranges/494 requests, SHA and metadata | numeric/provenance | `docs/V2_0A_R_REAL_TOKEN_APPROVAL_READINESS.md`; `artifacts/olmoe-acquisition/` | VERIFIED | Retained as historical acquisition evidence; not rechecked by reading the checkpoint. |
| 13 | 195 tensors/39 fields/3,072 ranges/3,564,465 metadata bytes; 465 MiB estimate | numeric/derived | `docs/V1_8_3_REAL_OLMOE_METADATA.md`; `docs/V1_8_3_MEMORY_PLAN.md` | ADDED-DETAIL | Metadata counts supported; 465 MiB is an estimate, not measured I/O. |
| 14 | Real projection and FFN sizes/results | numeric/result | `docs/V1_8_4_REAL_PROJECTION_PARITY.md`; `docs/V1_8_5_FULL_FFN_PARITY.md`; `docs/V1_8_6_REAL_FFN_PARITY.md` | VERIFIED | V1.8.5 synthetic 24 cases/120 stages; V1.8.6 real 4,079,616 B/6,144 values/128 leases. Split resolved. R3. |
| 15 | V1.9 routing: top-8, 42 comparisons, 73,472 values, cache plan | numeric/result | `docs/V1_9_EXACT_ROUTING_PARITY.md`; `docs/TEST_RESULTS.md` | VERIFIED | Retained as synthetic. |
| 16 | V1.9.1: 90 comparisons, 157,440 values, 41,684,992 B, 3,616 B/eval, cap 16 | numeric/result | `docs/V1_9_1_GRAPH_BOUNDARY_VALIDATION.md`; `docs/V1_9_1_INTEGRATION_DECISION.md` | VERIFIED | Direct citations added. 3,616×16=57,856 is marked derived, not measured. R4. |
| 17 | 142 tests combined from 84 and 86 | numeric/result | `docs/TEST_RESULTS.md` | CORRECTED | 142 is the graph configuration; 84 and 86 are overlapping core/reliability suites, not additive unique tests. R2. |
| 18 | 51 protected hashes/files unchanged | numeric/result | `docs/TEST_RESULTS.md`; `artifacts/v1_9_1-before/` | VERIFIED | Supported as baseline scope, not a test count. R4. |
| 19 | V1.8.5/V1.8.6 disputed labeling | factual | `docs/V1_8_5_FULL_FFN_PARITY.md`; `docs/V1_8_6_REAL_FFN_PARITY.md` | CORRECTED | Repository resolves: V1.8.5 synthetic; V1.8.6 real. Conflict removed. R3. |
| 20 | Eight-token sequence, 402,432 logits, 667,648 other values, exact error | numeric/result | `artifacts/v2_0a_r/real-token/comparison-eight.json`; `eight-token-measurements.json` | VERIFIED | Kept, explicitly documented rather than independently rerun. |
| 21 | Eight per-token times; 58.450818 s wall; 6.9928482 s median p1–p7 | numeric/result | `artifacts/v2_0a_r/real-token/eight-token-measurements.json`; `comparison-eight.json` | VERIFIED | Kept. The wall-time remainder is not explained by the receipts and remains open. |
| 22 | 1,230,036,640 B and 2,289,732,384 B attributed to p0/p1 of eight-token run | numeric/result | `artifacts/v2_0a_r/real-token/eight-token-measurements.json`; `comparison-eight.json` | OVER-RESOLVED | Those are separate one- and two-token runs, not eight-run p0/p1 cumulative values. Eight-run total alone is 8,647,906,848 B; p0–p6 cumulative series remain ambiguous. Corrected. R1. |
| 23 | Per-step payload bytes | numeric/detail | `artifacts/v2_0a_r/real-token/eight-token-measurements.json` | ADDED-DETAIL | Receipt has per-step payload: p0 1,228,254,336 B; p1–p7 each 1,059,695,744 B. These are per-step, not cumulative reads; not inserted as cumulative values. |
| 24 | Expert bytes/token; twice-read; non-expert; metadata; total; 12 GiB/headroom; reuse opportunity | numeric/formula | `artifacts/v2_0a_r/real-token/eight-token-measurements.json`; `eight-plan-output.json` | VERIFIED | Arithmetic consistent; all labeled logical/application reads, never physical I/O. |
| 25 | Cache hits/misses/evictions and 1,024 leases | result/numeric | `artifacts/v2_0a_r/real-token/eight-token-measurements.json`; `comparison-eight.json` | VERIFIED | Retained as recorded per-token counters; causation stays qualified. |
| 26 | Expert preparation/resolver, integrity, graph remainder timing | result/timing | `artifacts/v2_0a_r/real-token/eight-token-measurements.json` | VERIFIED | Kept as nested/overlapping intervals, not additive. |
| 27 | Read API interval 4.444247 s | result/timing | `artifacts/v2_0a_r/real-token/eight-token-measurements.json` (`logical_file_read_ns`) | CORRECTED | Run-level logical read interval; not physical disk time. |
| 28 | Plan 1,042,900,864 B under cap 1,610,612,736 B; commit/working-set/private samples | result/resource | `artifacts/v2_0a_r/real-token/eight-plan-output.json`; `eight-token-measurements.json`; `eight-closeout.json` | VERIFIED | Separate plan, Job commit, observed working-set and private counters. No whole-system RAM inference. |
| 29 | 487,587,840 B expert payload; 975,175,680 B logical per token; total 8,647,906,848 B | numeric/formula | `artifacts/v2_0a_r/real-token/eight-token-measurements.json` | VERIFIED | Formulas retained with logical-byte terminology. |
| 30 | Cache table hits/rates (76/19/80 etc.) | numeric/result | `docs/V1_6_*` reports; `docs/TEST_RESULTS.md` | CORRECTED | Draft table arithmetic is inconsistent; do not preserve unsupported sums/rates as verified. Leave unresolved cells marked. |
| 31 | Parity ladder counts incl. 416 groups/1,542,288 and head 418/1,594,640 | numeric/result | `docs/V2_0A_R_SYNTHETIC_LOGITS_PARITY.md`; `docs/TEST_RESULTS.md` | ADDED-DETAIL | Supported synthetic values retained; missing gate data stays marked. |
| 32 | Physical SSD speedup, cold cache, 4 GiB whole system, production desktop MoE, 20–30B, installer, zero-copy, broad quality and novelty limitations | limitation | `docs/RESEARCH_BOUNDARY.md`; `docs/INFERENCE_BASELINE.md`; V2.0A reports | VERIFIED | Preserved or strengthened; no capability inferred. |
| 33 | Cancellations only synthetic/not during learned sequence; saved prime-chat issue | limitation | `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`; `docs/INFERENCE_BASELINE.md` | VERIFIED | Retained without opening saved-state content. |
| 34 | Revisions, checkpoint hash, source layout/scripts, no `.git` | provenance | `artifacts/olmoe-acquisition/`; `docs/V2_0A_WEIGHT_MANIFEST_AND_MEMORY.md`; repository inventory | UNVERIFIED | Exact pinned IDs/hash kept where recorded; chronology remains explicitly based on reports, not Git. |
| 35 | Related-work mechanisms, citations, authorship, DOI, licenses, acknowledgments | citation/editorial | No supporting repo receipt | CITATION-PENDING | Original markers left untouched; no invented references. |
| 36 | Abstract/body consistency | abstract/result | Eight-token comparison receipt and body sections | VERIFIED | Fixed abstract preserved verbatim; no numeric contradiction found. |
| 37 | Claim that 0 hits resulted from cache lifetime | causal explanation | `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`; eight-token receipts | UNVERIFIED | Keep attribution explicitly as report interpretation; exact causal mechanism remains unverified. |
| 38 | Working set = RAM used / logical bytes = SSD traffic / plan = memory usage | terminology | Eight-token receipts and memory reports | CORRECTED | Standardized as observed working set, logical bytes, component allocation plan; physical and whole-system memory remain unknown. |

## Required over-resolution checks

| Risk | Verdict | Evidence and action |
|---|---|---|
| R1 | OVER-RESOLVED | `artifacts/v2_0a_r/real-token/eight-token-measurements.json`; `comparison-eight.json`. Retained total 8,647,906,848 B; per-position cumulative p0–p6 ambiguous; earlier one-/two-token totals explicitly excluded. |
| R2 | CORRECTED | `docs/TEST_RESULTS.md`. Explained 142 graph tests vs overlapping 84/86 suites. |
| R3 | VERIFIED | `docs/V1_8_5_FULL_FFN_PARITY.md`; `docs/V1_8_6_REAL_FFN_PARITY.md`. Correct synthetic/real split retained. |
| R4 | VERIFIED | `docs/V1_9_1_GRAPH_BOUNDARY_VALIDATION.md`; `docs/TEST_RESULTS.md`; `artifacts/v1_9_1-before/`. Values verified and directly cited; test counts clarified. |
| R5 | UNVERIFIED | GPU model and intentional non-use not found in inspected repo documents; original wording retained in HTML comment. |

## Method and limitations

The two input reports were treated as lower-priority context. Repository reports and receipts were inspected read-only, including targeted JSON fields. No checkpoint tensor payload was read. Ranges, totals and timing scopes were not inferred beyond explicit receipt fields and simple stated arithmetic. The audit inventory groups repeated occurrences and records no independent rerun.


