# Future CPU-only sparse MoE architecture — design, not implementation

2 November 2026. This proposal is an extensible worker design, not an SSD engine delivered in V1.5. No new checkpoint is selected/downloaded, no model larger than 1.5B is loaded, and no SSD stress test is authorized by this document. Dense Qwen2.5-Coder does not have routed experts to offload selectively.

## Keep the proven safety boundary

```mermaid
flowchart LR
  UI[Horizon chat and diagnostics] --> C[Trusted Rust controller]
  C --> J[Existing Windows Job Object]
  J --> W[Approved CPU worker adapter]
  W --> A[Model architecture and exact router]
  A --> E[Leased bounded expert cache]
  E --> S[Read-only expert store]
  S --> IO[Bounded Windows I/O pool]
  P[Optional prefetch policy] --> E
  A --> K[Budgeted KV and scratch]
  W --> T[Bounded output and telemetry]
  T --> C
```

The existing worker lifecycle remains authoritative. Future adapter capabilities must be explicit and allowlisted; no arbitrary executable/path/shell endpoint is added to React. All nested workers inherit the Job Object before execution; cancellation retains forced owned-job cleanup, a single terminal, request-ID gating and no late UI updates. Authenticated loopback can remain an adapter detail; expert access is never an HTTP endpoint offered to the frontend.

## Proposed interfaces and invariants

| Module | Contract / ownership | Bound and verification requirement |
|---|---|---|
| ModelAdapter | Parses a specific approved architecture; owns tokenizer/template, attention, router, expert/shared kernels | Teacher-forcing/logit and held-out coding checks versus a full-resident reference; no generic “MoE support” based on filename |
| ModelManifest | File identity, model hash, quantization, expert layer/id, gate/up/down offsets, dimensions/scales, alignment and checksums | 64-bit checked arithmetic; cap metadata size/count; reject overlaps/out-of-file spans and unsupported types before allocating |
| ResidentTrunk | Small shared experts, attention, routers, embeddings/output weights as required by architecture | Price real tensor bytes plus CPU kernel repacking. A large supposedly shared trunk can exceed the entire budget before any expert cache fits |
| ExpertStore | Immutable quantized expert views; demand lookup/release, optional prefetch, bounded statistics | Exact bytes and quantization; leases prevent reuse/eviction while a kernel reads them. Missing/corrupt data fails or reloads exact bytes, never silently zero-fills |
| CachePolicy | Baseline LRU; optional model-bound usage pinning; all decisions use byte occupancy | One total cache budget across layers or explicit partition sum; include pinned entries, staging, alignment and in-flight leases. Pressure shrink evicts unleased entries only |
| ReadScheduler | Fixed number of outstanding reads, priorities demand > prefetch, per-request cancellation epoch | Fixed buffers and queue slots, 64-bit offsets, exact short-read handling; collect logical bytes, useful prefetched bytes, wasted bytes and I/O latency |
| PrefetchPredictor | Advisory next-layer/token expert hints with confidence and byte quota | Initially disabled. A prediction never replaces the exact router. Misprediction loads the actual expert and records a stall; correctness first |
| KVManager | Explicit context/token budget and dtype; optional exact-prefix reuse | Model/template/RoPE/token-ID provenance; reset on divergence/cancellation uncertainty; no cross-chat state leakage |
| ResourceBudget | Desktop allowance + trunk + cache + KV + scratch + I/O + metadata + safety reserve | Admission requires measured headroom and all components known. Job commit remains a backstop, not global physical enforcement |
| Reporter | Request monotonic timing, route/cache/I/O counters and actual outputs | Bounded histories/queues; distinguish cache hit rate, physical disk traffic, compute time and useful-answer quality |

These are prior-art interfaces inspired by [Colibri's expert leases](https://github.com/JustVugg/colibri/blob/main/c/expert_store.h) and [Edge0's mapped storage](https://github.com/Edge0-AI/Edge0/blob/main/python/src/edge0/streaming/mmap.py), not a claim to invent sparse offload. An implementation should first examine maintained runtime extension points instead of writing another matmul/quantizer.

## Storage layout and Windows I/O

Prefer immutable indexed expert bundles preserving quantization/scales, with nearby gate/up/down ranges so one expert does not require many tiny random reads. Existing GGUF or safetensors can supply source bytes if their layout is efficient; any offline repack needs separately approved disk space, provenance/checksums, licensing and a bit-equivalence test. Do not convert dense Qwen into artificial “experts”; it would still need all its dense computation.

Start with read-only buffered files plus a fixed background pool; measure cache state honestly. A future overlapped/IOCP implementation must open handles accordingly and keep buffers/OVERLAPPED storage alive until completion. [Microsoft's async-I/O contract](https://learn.microsoft.com/en-us/windows/win32/fileio/synchronous-and-asynchronous-i-o) does not promise every operation returns immediately. [CancelIoEx](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelioex) requests cancellation and does not wait: an operation may already have succeeded. Do not free/reuse buffers until its completion is reaped; drop results from an obsolete request epoch. Timeout escalates through the owned supervisor, never TerminateThread or unrelated PIDs.

Unbuffered I/O is only a later explicit experiment, not a default optimization. [Windows buffering documentation](https://learn.microsoft.com/en-us/windows/win32/fileio/file-buffering) requires correct access-size/offset/buffer alignment and notes hardware caches remain outside this control. It does not eliminate all RAM use or establish a true cold drive. No cache flush, pagefile change, VirtualLock policy, privileged disk access or OS tuning is part of the proposal's first stage.

## Estimated bytes per generated token

For a homogeneous three-matrix gated expert, approximate quantized bytes per expert:

`S = 3 × hidden_width × expert_ffn_width × effective_bits_per_weight / 8`.

Effective bits include scales/metadata, not just the advertised four data bits. With `L` routed layers, `K` exact selected experts per layer and measured cache hit fraction `h`, a first-order demand-byte model is:

`B_demand/token = L × K × S × (1 − h)`.

Physical bytes can differ because of Windows file cache, alignment amplification, device cache, background activity and read-ahead. Add **wasted prefetch bytes**, shared-tensor faults, and any KV/state writes. Prefill processes many positions and unions experts, so this decode formula cannot predict prefill cost. Track requested bytes, source logical bytes and physical media observations separately.

**Illustrative geometry only, not a selected model:** L=24, K=2, hidden=1,536, expert FFN=4,096, effective 4.5 bits gives S=10.125 MiB. Zero cache hits require **486 MiB/token**; 80% hits require **97.2 MiB/token**, before wasted reads. At a hypothetical sustained *useful workload* bandwidth of 1 GiB/s, storage alone limits these cases to about **2.1 / 10.5 tok/s**. Compute, routing and random-read latency make actual speed lower. Neither 1 GiB/s nor 80% hit rate was measured for Horizon's future access pattern. Peak advertised NVMe sequential bandwidth is unsuitable for this estimate.

For comparison, streaming a **dense** 10B–30B model at effective 4.5 bits requires roughly **5.625–16.875 GB of weight data per token** if weights are not resident/reused in cache. At the same hypothetical bandwidth, this is multiple seconds per token before compute. Sparse active parameters help only if resident shared components and miss traffic also fit; a total parameter count alone predicts neither quality nor speed.

## Memory feasibility

The budget equation is `desktop + shared trunk + expert cache + KV + scratch + I/O staging + metadata + reserve <= chosen controlled budget`. Every in-flight expert and duplicate/repacked tensor must be priced, not hidden in another allocator.

A **planning example**, not measured allocations: within 4 GiB reserve 0.5 for desktop, 0.75 trunk, 0.25 KV, 0.25 scratch, 0.125 staging, 0.125 metadata, 0.5 safety; only **1.5 GiB** remains for expert cache. Real WebView2/trunk/scratch costs could invalidate the plan. With 10.125 MiB experts that holds about 151 experts across every layer; a 24×64 geometry has 1,536 experts. Roughly 10% resident capacity does not imply 80% hit rate. It must be measured on held-out coding workloads, with changed prompts and cold usage history.

For the current dense Qwen geometry, an analytical unquantized f16 KV payload at 2,048 positions is `2 × 28 × 2048 × 2 × 128 × 2 = 58,720,256 bytes` (56 MiB), excluding allocation/layout/scratch overhead. This calculation is not a new measured KV allocation, and hybrid/MLA/sparse models need their own formulas. KV quantization saves bytes but requires correctness/kernel compatibility and is not implemented here.

Process working-set totals can double-count shared mapped pages; Windows may retain cache outside managed commitment. Physical headroom policy and process-tree measurements must improve before claiming the combined target. A 2.5 GiB Job Object commit cap does not solve that attribution/enforcement problem. No planned component numbers above establish actual 4 GiB operation.

## Prediction, quality and SSD endurance

Begin with exact routing and demand-read fallback. Evaluate per-layer LRU against model-bound hot pins without changing selected experts or quantization. Then consider advisory learned prediction only with existing compatible artifacts, stable model IDs and explicit approval. Edge0's production prediction-as-routing is a different quality trade-off; matching it would require separately selected trained heads/adapters and independent evaluation. Recover-LoRA/training is out of scope.

Prefetch consumes cache slots, CPU and SSD bandwidth; cap its outstanding bytes and disable it when wasted-byte ratio or pressure grows. Measure useful answers per second and worst pause, not only cache hit rate. Persistent KV adds disk writes and privacy/storage-retention concerns. Weight reads do not incur NAND program wear like writes, but temperature, controller duty and paging-induced writes remain concerns; temperature/health may stay unavailable. No intensive endurance or thermal test is proposed.

## Staged feasibility gates

1. Finish small-model instruction-quality and paired-history correctness assessment; preserve exact outputs and truthful completion handling.
2. Measure the complete desktop tree and mapped/cache gaps; test short, opt-in resident-server lifecycle separately before any MoE.
3. Review one licensed sparse model's actual geometry, resident trunk, CPU kernels and expert indexing **without loading it**; obtain explicit download/load approval separately.
4. Only after approval, test store/cache/IO contracts using tiny synthetic non-model bundles; cancellation, short reads, hash mismatch, buffer lifetime and exact-result equivalence first.
5. Compare a small compatible MoE with a resident reference; held-out quality and bytes-per-token gates precede larger checkpoints, prefetch or learned policies.

The integration hypothesis is that exact-route, byte-budgeted, cancellation-aware Windows staging may reduce useful-answer cost on this laptop. The cache/async/prediction techniques themselves are established prior art. V1.5 implements none of this engine. High-quality 10B–30B-class CPU inference within combined 4 GiB remains a research question with substantial architecture, bandwidth, memory and quality gaps.
