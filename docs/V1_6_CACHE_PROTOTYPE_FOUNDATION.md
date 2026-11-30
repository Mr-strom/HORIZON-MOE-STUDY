# V1.6 synthetic expert-cache foundation

2 November 2026, Asia/Calcutta. **Implemented experimental Rust data/cache/scheduling algorithms; no expert files, inference kernels, llama.cpp integration, model load or physical SSD experiment.** Dense Qwen1.5B inference and Horizon UI/controllers are unchanged. This is prior-art-informed engineering, not a novel inference engine.

## Standalone boundary and interface

New dependency-free workspace crate `crates/horizon-cache-prototype`; no dependency from horizon-core or desktop. Only workspace membership/lockfile metadata changes. `SyntheticStore` holds at most256 expert-size descriptors and generates deterministic bytes on demand; no backing payload/file is preloaded. `ExpertId{layer,index}` prevents cross-layer collisions. Experts are1..65536bytes; cache budget1..8MiB; scheduler allows1..8 outstanding jobs and1..2 fixed background threads. Invalid geometry fails before payload allocation. Metadata is bounded by the manifest and queue limits.

`CachePolicy::victim(&[Candidate])` selects among eligible unleased residents; byte accounting/eviction ownership stays in Cache. Implemented LRU and cumulative demand-frequency (usage-informed/LFU-style, LRU tie-break). No-cache mode discards unleased entries before the next request. `hot_experts` reports the highest bounded demand counts. This is soft usage preference, not hard hot pinning, decay, model-trained policy or learned prefetch.

`request(id,Demand|Prefetch)` is nonblocking admission: resident, queued or coalesced; full queues/budgets yield explicit backpressure. Duplicate pending requests share one load. Input and completion channels are bounded to max_loads. Pending state includes queued, active and completed-but-not-consumed work, so the bound covers all three. Fixed threads generate at most one payload per admitted job. FIFO scheduling is simple; the blocking research-only `exact` helper cancels unrelated pending prefetch under pressure, waits for reservations, and loads the actual route. This is not general priority scheduling or a UI command.

`lease` returns read-only owned access. Arc references prevent eviction while in use; policies cannot choose leased data. The Vec buffer moves into Arc without copying its payload. Completed load ownership moves through the bounded reply channel into the cache, not a second payload copy. `cancel(id)` is idempotent: marks a token; the worker checks before allocation and every256 synthetic bytes. **Reservations are not freed until completion is consumed/discarded**, even if the worker already finished. A late cancelled result cannot repopulate the cache. Same-ID restart waits for retirement, avoiding stale-generation insertion.

`exact(required,predicted)` treats prediction as advisory. Wrong/unknown/full-queue prefetch cannot replace the required expert. Wrong pending predictions are cancelled; unrelated pending prefetch can be cancelled under pressure. A missing/oversized expert or fully leased budget returns an error, never an approximate substitute. Exact byte/ID checks test fallback even with a full prefetch queue. No learned predictor exists: tests supply explicit synthetic guesses.

Drop cancels pending jobs, closes admission and joins the fixed finite synthetic workers. Completion-channel capacity covers all admitted jobs, avoiding shutdown send deadlock. A live lease may outlive Cache and remains readable; callers must release leases before whole-worker reclamation. Cancellation cannot revoke a kernel's active immutable lease. No arbitrary disk/plugin loader is accepted by this prototype. Replacing the bounded synthetic loop with potentially blocking disk I/O requires new I/O cancellation/timeout/crash tests; current join guarantees do not automatically transfer.

## Budget meaning

Invariant while Cache is alive:

`sum(resident payload lengths) + sum(all pending reserved lengths) <= payload_budget`.

This includes leased residents and queued/completed payloads awaiting actor consumption. Allocations happen only after reservation. Evict only residents whose payload Arc has no lease references; when all eligible space is pinned or reserved, reject/wait, never exceed the bound. Allocation/control-channel overhead, Vec/Arc headers, BTreeMap nodes, thread stacks, allocator rounding, code and OS cache are **not** included in this payload metric. Source descriptors contain no weight payload. Recreating Cache while retaining old leases would require a shared lifetime-wide budget in production; this crate is not global memory enforcement. No process commit, physical-RAM or combined4GiB guarantee follows.

Stats include accepted demand hits/misses, logical requested bytes, synthetic bytes generated/transferred, resident removals, coalescing, cancellation, wrong predictions, peak reservation/residency bytes and peak outstanding count. Failed admission is not counted as an accepted demand. Usage counts reflect accepted routing demand, not completed kernel execution; they saturate and do not decay. Cancelled synthetic transfer counts only generated bytes, not allocator zero-fill operations. No physical disk bytes are fabricated.

## Reproducible comparison

`cmd.exe /c scripts\check-cache-prototype.cmd` runs tests. `cmd.exe /c scripts\compare-cache-prototype.cmd` prints the fixed comparison CSV. Neither loads a model, launches arbitrary executables nor reads expert files. Three deterministic traces, three policies, three repeats each (27 tiny runs). Each simulated token requests one4KiB expert. Eight synthetic IDs; cache12,288bytes (three experts); two workers and max outstanding2. Every returned byte is checked against the independent deterministic pattern. Demand traces are serial, so comparison peak outstanding is1; concurrency/backpressure tests exercise2. No quality/logit measurement exists.

- hot_scan:12 repetitions of `[0,0,0,1+n%6,1+(n+1)%6,1+(n+2)%6]` for n0..11.
- phase_shift:20 references to0, then `[1,2,3]` repeated20 times.
- cyclic:0..7 repeated10 times (working set exceeds budget).

Raw final CSV: artifacts/v1_6-cache-comparison.csv. Initial run retained separately as v1_6-cache-comparison-initial.csv; final code additionally supports full-prefetch-queue fallback and excludes failed admission from demand counters. Core comparison hit/byte outcomes were unchanged. All repeats produced identical hit/miss/eviction/transfer/stall results; timings vary. No statistical/generalized performance claim from these hand-designed traces.

| Trace / tokens | Policy | Hits | Hit ratio | Transferred bytes/token | Removals | Simulated stall us |
|---|---|---:|---:|---:|---:|---:|
| hot_scan /72 | no-cache | 0 | 0% | 4096 | 71 | 11808 |
| hot_scan /72 | LRU | 46 | 63.889% | 1479.111 | 23 | 4264 |
| hot_scan /72 | usage | 45 | 62.500% | 1536 | 24 | 4428 |
| phase_shift /80 | no-cache | 0 | 0% | 4096 | 79 | 13120 |
| phase_shift /80 | LRU | 76 | 95.000% | 204.8 | 1 | 656 |
| phase_shift /80 | usage | 19 | 23.750% | 3123.2 | 58 | 10004 |
| cyclic /80 | no-cache | 0 | 0% | 4096 | 79 | 13120 |
| cyclic /80 | LRU | 0 | 0% | 4096 | 77 | 13120 |
| cyclic /80 | usage | 0 | 0% | 4096 | 77 | 13120 |

Logical demand bytes requested/token is4096 for every row; source-transfer bytes/token falls only with reuse. No-cache removals are discards, not a policy's eviction mistakes; the final resident isn't counted as removed until teardown. These metrics concern payloads, not real model tensors or physical media.

Simulated stall is an explicit arithmetic cost: every nonresident exact demand adds `100 + ceil(expert_bytes/64)` microseconds,164us here. It is **not** a measured SSD latency, real wait duration, prefetch-overlap model or hardware forecast. It assumes no useful compute overlap and ignores partial pending progress. Actual pure in-memory load latency differs.

Usage-informed caching lost on both hot_scan (one additional miss) and phase_shift (57 additional misses). Cumulative old-hot counts retain stale0 through the phase change, starving a new three-expert working set. LRU adapts; the overlapping scan also favors recency over cumulative frequency. Cyclic access thrashes both. No cherry-picked usage win or unmeasured benefit is claimed. Default recommendation is LRU; bounded decay/windowed counts are a separately testable next policy hypothesis, not implemented.

## Measured overhead and limitations

Final27 runs totaled288.192ms of trace elapsed time, excluding compilation. Per-run measured request/completion active wall time was62,200..863,000ns. Windows QueryThreadCycleTime measured20,154,780..25,651,977 cycles for the controller/trace-driver thread per run, including byte validation, scheduling and worker creation/join. Worker CPU is excluded. GetThreadTimes values were coarse0 or156,250 ticks of100ns (0 or15.625ms); zero is timer granularity, not zero cost. Cycle counts cannot be converted to portable CPU time without frequency assumptions. Active wall timing excludes blocking receive but includes preemption; neither number isolates CachePolicy alone. Exact CSV retains all repeats and elapsed times.

No background telemetry/model was enabled. This tiny debug-profile experiment is not a CPU throughput benchmark, wall-time comparison of real storage or proof of future cache economics. Allocator/thread/channel overhead can dominate these small payloads. There is no cancellation latency SLO for future files, broad concurrency stress, production panic containment or process crash recovery. Existing Horizon process supervision remains separate and unchanged.

Fifteen tests executed: leased/reserved byte bound; unequal sizes/multiple eviction; LRU recency; layer identity/hot counts; bounded admission/coalescing; idempotent cancellation/reservation retention/restart; cancelled late completion; wrong prefetch exact bytes; full queue fallback; no-cache transfers; invalid configurations/unknown/oversized experts; shutdown with pending work/retained lease; phase-shift regression;200-step mixed cancellation/lease/route trace; deterministic cancellation after worker completion but before actor commit. The ownership logic is real Rust with actual fixed background threads, not a mocked test pass. Storage data and stall durations are synthetic. No physical expert reads/writes occurred; ordinary compiler/report filesystem activity still occurred.

## Future real sparse-MoE integration contract — design only

1. **Model identity and route:** obtain exact architecture router outputs and layer/top-k expert IDs from an approved CPU runtime extension. Keys must include model/revision/quantization plus layer/expert/tensor role; do not identify across models by numeric ID alone. Dense Qwen1.5B has no selectively routed MoE experts and remains unrelated.
2. **Manifest/store:** checked64-bit offsets, immutable file identity/digests, tensor dimensions, gate/up/down spans, alignment and supported quantization/scales; reject overlap, short reads, corruption and incompatible layout. Read-only handles; no new model/repack/download without approval.
3. **Kernel ownership:** existing maintained CPU kernel consumes exact quantized layout while holding leases through all tasks; include alignment/repacking/scratch in budgets. Do not feed arbitrary synthetic bytes to a kernel or write new matmul code here. Exact-route fallback must wait for every required expert; never swap a guessed expert for a missing one.
4. **Real I/O:** replace synthetic generation with bounded read-only scheduler behind a new tested storage interface. Cancellation keeps reservations/OVERLAPPED/buffers alive until acknowledged completion, then discards stale results. Demand precedence, prefetch quota, short/error reads, per-request epochs and watchdogs require separate tests. Worker crash destroys private cache and restarts from verified manifests under existing Job Objects; no persisted KV/cache correctness assumed.
5. **Whole-system budget:** resident trunk/shared experts, leased cache, staging, quantization/repacking, KV context/dtype, activation scratch, route metadata, desktop/WebView and reserve. This prototype only bounds expert payload; commit, shared/file-backed WS and OS file cache remain distinct.
6. **Quality:** compare identical routes, bytes, logits within justified tolerances and held-out coding results against a full-resident reference. No router/model/quantization change just to improve cache metrics. Test cancellation/error/unload and no orphan workers/listeners before integration.

Prior art: [Colibri's expert-store lookup/release interface](https://github.com/JustVugg/colibri/blob/main/c/expert_store.h) supports leased expert access; [Edge0's read-only safetensors mmap layer](https://github.com/Edge0-AI/Edge0/blob/main/python/src/edge0/streaming/mmap.py) illustrates indexed expert slices. Edge0's trained prerouting and recovery adaptation are different quality/architecture interventions, not implemented here; its platform paths are not automatically compatible with Windows CPU-only execution. LRU, frequency caches, bounded queues, leases and exact-demand fallback are established techniques. No third-party source copied; no novelty or extrapolated published speedup claimed. See existing HORIZON_V1_5_RESEARCH.md and HORIZON_SSD_ARCHITECTURE.md for broader prior art and illustrative traffic geometry.

## Windows cache and smallest future physical experiment

Buffered reads may hit Windows file cache/standby pages, so requested expert bytes != process logical bytes != physical SSD bytes. Mappings, read-ahead, alignment, page faults and background apps further confound traffic. Process WS can include shared/file-backed pages; summing WS double-counts. Job commit does not encompass all cached model pages. Do not flush standby cache, use special drivers or label a cache-likely run cold. System-wide disk counters cannot attribute traffic uniquely to Horizon.

**Proposal only, requires separate approval:** create one immutable synthetic1MiB file (16experts×64KiB) under a specifically approved workspace experiment path; verify hash/offset reads and a192KiB payload+in-flight budget, two outstanding reads, one short deterministic trace, at most8MiB logical reads total. Record cancellation/short-read/error cleanup, process logical counters and available machine-wide disk counters with attribution limits. Retain the tiny artifact for review; no automatic deletion. File creation itself warms cache, so this first experiment validates the storage contract and bounds, not cold-device throughput or SSD-native model feasibility. No such file/read experiment was performed here.

Before real SSD-backed inference: select/license/approve a sparse model; establish router/kernel hooks, quantization layout and non-expert/KV budgets; validate byte/logit/quality parity; implement reliable real-read cancellation and process recovery; measure actual locality/traffic/system pressure on held-out coding traces. Only then assess memory feasibility or throughput. No bigger-than-RAM readiness claim.
