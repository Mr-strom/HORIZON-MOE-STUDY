# V1.9.4 — approved memory plan, actual measurements and integrity

8 November 2026. Gate A completed under its16MiBcomponent ceiling. Gate B's**256,507,904-byte named plan /268,435,456-byte (256MiB) ceiling** was separately approved, preflighted and executed successfully. Existing4GiBphysical-memory research target remains unproven.

Checkpoint identity: TensorBlock third-party GGUF at pinned e26cdcd7368f20a8d5eb5926e07242ac69844819, file4213512736bytes, previously published whole-file LFS SHA256 `52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`. No full-file verification or authenticated per-range digest exists locally. Metadata snapshot/hash and independent parser agreement establish range provenance; HTTPS/partial-content/length establish transport consistency. A post-fetch slice SHA256 plus before/after native equality **cannot independently authenticate unread checkpoint contents**.

Gate A uses an immutable completed RAM payload, localSHA, strict206/range/length, bounded redirects and durable reservation journal; no disk checkpoint cache. CDN/Windows/network buffering is not physical SSD activity and may be cached remotely. No cache eviction or cache-flushing settings are changed. Raw learned bytes are never written into Qwen/model/chat files.

Gate A named accounting:2MiBtransport/child/FFI copies,4MiBconservative sequential native contexts,512KiBoutputs/report,1MiBmetadata/input/C++objects,64KiBwork allowance,4MiBtransients. Native tensor backing is inside contexts; avoid double counting. CPU/work/runtime allocator and Python process baseline are not exhaustively measured or limited by this component ceiling.

The Gate B planning requirement was to account for 32,636,928 source bytes, cache-resident fragments/reservations, lease ownership, native selected banks, reference/staging/duplicates, graphs, activations, captures and reserve. The approved plan and measurements are below. Full 64-expert actual-dimension weights alone would require 261,095,424 bytes; these were not allocated. The selected-resident reference preserves original identities but is not a full checkpoint execution.

The V1.9.3R production/research source and binaries remain unchanged. New router target is separate, CPU-only, exact source hashes/imports checked. Router child finishes CPU evaluation/synchronization before context destruction. Timeout affects only the fixed owned fixture; no unrelated processes. Cancellation between transfer reads suppresses publication; kernel read interruption is not promised. Gate B lease/cancellation/stale-generation tests must use synthetic adversarial payloads rather than repeated real downloads.

The isolated Gate B source/provider is implemented using four existing Cache instances; global8MiB/256descriptor/default limits are unchanged. No production cache setting, Job Object configuration, Qwen path, replay limit, saved state, OS setting or dependency changed. Existing rollback artifacts and prior fixture source/DLL/output hashes remain protected.

## Approved Gate B memory and software preflight plan

| Component | Bytes |
|---|---:|
|Four conservative copies of33,161,216-byte source/handoff/input/immutable-bank envelope|132644864|
|Aggregate expert cache incl pending/leased payload|32636928|
|One native context allowance (reference/candidate strictly sequential)|67108864|
|Primary outputs/captures|4194304|
|Descriptors/provider/native metadata|2097152|
|CPU work allowance|1048576|
|Safety/transient/serialization/thread margin|16777216|
|**Named plan**|**256507904**|
|**Ceiling /margin**|**268435456 /11927552**|

The existing cache must not have its8MiB/256-descriptor global limits raised. Proposed isolated provider uses **four unmodified Cache instances**, each representing two selected experts:8,159,232bytes and256fragment descriptors per shard. Each expert has32gatefragments×36,864bytes,32up×36,864 and64down×26,880:128leases/expert,1024total. Each shard uses1worker (four bounded workers total); materialization is sequential across shards with global maximum2outstanding loads. Expert identity remains qualified by model/source epoch, actual original layer/expert/projection/fragment and shard mapping; a fragment key is never a router ID.

Resident reference contains all **eight approved selected experts** in native-owned banks, loaded before routing; no full64expert array allocation or invented unread weights. Native routing must select exactly those original IDs or abort. Candidate gathers the same native banks after readback through cache leases. Both use the same pinned native FFN/reduction source and explicit original-ID→local-slot mapping. This is a valid selected-expert resident comparison for this fixed input, not an unmodified full-model reference or independent model-correctness proof.

Gate B software/memory preflights passed **before any new request**, including actual-dimension synthetic native parity and seven injected safety failures. New source/bin and separate DLL leave V1.9.3R unchanged. RAM checks≥2GiBbefore allocation/requests/native execution passed. One native CPU thread,16-evalguard, fixed owned child≤30seconds, completion before1024lease releases. No full-model operation.

Source/data movement and reference/candidate contexts are phased to avoid simultaneous arenas. Candidate gathered 32,636,928 bytes and reference resident copies are inside the native context allowance, not additional duplicate categories. The allocation plan is not a measured heap peak, Job Object cap or total process physical limit. Actual context allocations, sampled private/working-set/system RAM and safety outcomes follow. Native work demand and total allocator overhead were not exhaustively traced.

## Actual measurements and safety

- Native arena capacity **53,510,320bytes**, reference/candidate sequential. Used context **38,746,832bytes** in each. These include router, selected quantized copies, activations, graph metadata/views; do not add32,636,928again as another simultaneous native allocation.
- Source→cache32,636,928bytes; native reference copy32,636,928 and candidate copy32,636,928:65,273,856native copy-volume bytes across sequential paths. Additional router copies/ID-weight leaves and pipe/transient copies are bounded by the plan, not presented as measured physical traffic.
- Cache peak32,636,928; pending73,728included; maximum2outstanding;1024leases retained. Four bounded source workers (one/shard), loads across shards sequential; no parallel model instances.
- Read-only process samples reference/candidate: private89,280,512/122,441,728; working set94,547,968/127,692,800bytes. Samples are not continuous process peaks, unique physical residency, whole desktop/controller accounting or hard enforcement.
- System available RAM:8,408,829,952before,8,357,220,352after reference,8,322,416,640after candidate. Background applications/cache influence these measurements; no attribution from their difference.
- Native work-buffer capacity is a1MiBfixed-shape allowance, not a measured private allocator trace.16MiBreserve includes serialization capacity, allocator/stack/transient margin. Parent Python/OS/DLL shared/file-cache memory remains outside complete physical attribution.
- Seven synthetic injected failures (before expert compute, in-CPU abort, stale generation, wrong projection, provider failure, provider shutdown, post-evaluation error) all rejected with native counters0; in-CPU abort retained1024leases; subsequent fresh request recovered. Seven new small shard tests cover identity, source corruption/nonfinite quantization, cancellation/drain, insufficient budget, source epoch and live leases after provider destruction. No destructive learned-weight test or repeat download.
- Gate B native report status has0live contexts/0outstanding work; all owned children reaped, no raw checkpoint saved. Parent cancellation suppresses results; active HTTP reads may finish and are charged; timeout kills/reaps only fixed child. No claim of a production Job Object commit cap for these research processes.

Independent source authenticity remains **UNPROVEN** despite exact local hashes/before-after parity. All finite quantized metadata was validated before native execution. Pinned HTTPS and unchanged data prove consistency for the approved experiment, not whole-checkpoint cryptographic authenticity or training lineage.
