# V1.9.3R — memory, completion and lease evidence

8 November 2026. Fixed synthetic native MoE seam only; no total-process or4GiB enforcement claim. `native-parity.json` and summary retain actual per-call measurements. Checks run before bank construction and again before each native evaluation.

## Component plan and actual categories

| Category | Planned bound | Observed/computed information |
|---|---:|---|
|Immutable synthetic source bank|8,159,232|All64experts, shared Arc references; source is in RAM.|
|Cache including pending/leased payload|1,019,904|Observed peak1,019,904; pending73,728 **included**, max2loads; leases share payload, not another copy.|
|Native contexts|20,971,520|Reference formula13,377,696, candidate3,344,848; sequential, both conservatively included. Their tensors/copies/graph arrays are inside these capacities.|
|Captures/JSON|8,388,608|Fixed seven cases; serialized output≤4MiB.|
|Native/provider metadata|2,097,152|Native sizeof(params+context+result)=90,432; not a measurement of all STL allocator headers.|
|CPU workspace allowance|65,536|Native opaque backend owns/replans work storage; fixed-shape allowance, not a private allocator instrumentation measurement.|
|Safety/transient reserve|4,194,304|Includes the sequential1MiBsynthetic quantizer context/1KiBF32row before graph construction, and serialization-capacity transients later. These phases do not coexist. No implication of an OS limit.|
|**Total component plan**|**44,896,256**|Below48MiB/50,331,648 by5,435,392.|

Preflight verifies block types256values/144Q4_Kbytes/210Q6_Kbytes, actual native arena formulas, metadata sizeof, and room for known packed weights plus262,144activation/control reserve and512tensor descriptors before constructing the native result. Actual reference used-context peak9,605,568; candidate1,479,664. Full-reference/source weights are deliberately duplicated in this tiny fixture; it is not an out-of-core memory design.

The8MiBcapture allowance and4MiBtransient reserve together cover owned float captures, serde values and the final bounded string; string capacity and allocator overhead can exceed serialized length. No per-allocation heap interceptor was used. The fixed bank quantizer context is destroyed before provider/native contexts are constructed. These are computed component allowances with measured cache/arena use, not a universal hard allocator ceiling.

Selected gate/up/down native buffers:294,912/294,912/430,080bytes, total1,019,904 per binding. No separate contiguous Rust gather buffer. Original router ID/weight leaves add64bytes/candidate (32I32+32F32). Across seven pairs: reference quantized copies57,114,624bytes; candidate7,139,328; frozen route448bytes; source→cache5,227,008. These are **copy volume**, not simultaneous allocations or SSD traffic. Reference weight copies and candidate gathered tensor memory are already in their context capacities; do not count them again.

Read-only Windows GetProcessMemoryInfo samples taken inside owned native calls observed private bytes up to **29,736,960** and working set up to **35,168,256**. These are sampled observations of the **test process**, not continuous peaks, desktop/WebView accounting, unique physical memory or a global budget. Serialization/other transients can peak elsewhere. No system available-memory/physical-disk/thermal measurement was newly added. Existing general4GiB limitations remain in MEMORY_ACCOUNTING.

## Lifetime and cancellation

The complete lifetime chain is source bank → cache reservations/jobs → immutable24projection leases → verified copies into native-owned tensors → native CPU evaluation/fence → captures/byte checks → backend/context destruction → C return → Rust lease release. Native CPU abort callback token remains alive throughout. Backend unregisters abort and is freed **before** result/context destruction. No view escapes the context; public captures are independent vectors.

Live native context/backend atomic counters return0on every successful/failed return in tests. A nonzero return-state invariant would terminate the isolated research process rather than unwind/free potentially live callback/lease state; that fatal path was **not triggered/tested by inducing unsafe in-flight execution**. No such code is in Chat/production workers.

Tests establish:

-24leases retained during an actual nonzero abort callback inside CPU evaluation; abort only observed at native supported operation boundaries, not arbitrary interruption of a matrix kernel.
- Cancellation before construction/binding, while source work queued, and after binding/before expert compute returns errors; queued source jobs drain before reuse. No late output Snapshot is returned.
- Wrong projection leases and stale generations fail prior to native expert use; no malformed quantization buffer is deliberately sent to native kernels.
- Requesting another expert while all selected entries are leased is rejected; selected bytes and results remain intact.
- Provider shutdown can discard cache ownership while independent leases retain data; subsequent post-compute generation check fails, suppresses output, teardown completes, and a fresh request succeeds.
- Reconstructed contexts return owned output snapshots; previous captures stay valid without preserving native tensor/view pointers. Existing stale-view ticket tests cover the older persistent graph wrapper separately.
- Insufficient eight-expert capacity is rejected, never reducing top-k. Source corruption and late/stale completion remain rejected by existing cache tests. No production cache-budget change.

Native backend guard stays16evaluations/context. This harness reconstructs each request: reference1call, staged2calls (prefix and FFN suffix) per context. Identical routing reuses cache entries, not a live stale graph. Existing convenience reconstruction fallback, opt-in CPU workspace path and16/attempt17guard tests remain. Persistent native graph replay, scheduler callbacks, multi-token/multi-layer lifetimes and arbitrary subprocess crash recovery are unverified here.

## Timing observations, not performance claims

One retained final seven-case observation: native router24.2–31.7µs; synchronized ID/weight readback0.4–0.8µs; provider materialization/copy/verification interval1,764.8–4,923.6µs; expert CPU+native reduction494.9–529.4µs; inclusive candidate C call3,839.0–7,080.7µs. Provider wait0.4–2,846.8µs is a **subset** of provider time. Native construction includes router execution and provider hook; do not add those inclusive durations. Separate final reduction/internal synchronization/backend scratch allocation times unavailable. No latency speedup, tokens/sec, physical SSD throughput or real-model extrapolation.
