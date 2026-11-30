# V1.9 — isolated CPU slot provider V1

7 November 2026. Implemented only behind optional `exact-routing` in the standalone cache crate; no desktop dependency or command. Fixed layer 0, immutable synthetic source bank, 64 original IDs, eight selected IDs, Q4_K/Q4_K/Q6_K projections. [Native parity evidence](V1_9_EXACT_ROUTING_PARITY.md).

## Identity and lifecycle

`Route` contains request epoch, original ordered I32 IDs[8], unchanged F32 weights[8] and activations[256]. It rejects zero epoch, invalid/duplicate IDs, nonfinite activations/weights and negative weights. No repeated ID within one top-k row is supported because native top-k supplies unique indices; experts can recur across token epochs. Layer is fixed 0, not silently generalized to arbitrary layers.

`Bank` validates 192 distinct original-expert/projection descriptors, fixed type/shape/block geometry, sizes and immutable source hashes before cache/native use. Internal cache keys encode original expert*3+role, preserving layer 0. These keys are storage identities, never router IDs or native slot IDs. Role order is explicitly gate/up/down. Every load verifies the expected bytes and block structure before cache publication. A new source bank is an independent Arc identity; no replacement-in-place API.

`Provider::bind` increments a checked monotonically increasing binding generation; sorts selected originals for gathered slot placement; computes a checked original-route→slot map; **pins every resident selected projection before admitting misses**. Source jobs run in waves of at most two, and every completed selected projection is leased before the next admission. The complete eight-expert live set must fit; it never shrinks top-k or substitutes experts. Budget is exactly 1,019,904 bytes, unchanged production cache limits. Old unselected entries may be evicted only if unleased.

`Binding` owns all 24 projection leases and source ownership. Before and after CPU execution it checks source Arc identity, generation, request epoch, original IDs, all gate/activation bits, slot permutation, lease keys, projection lengths and hashes. Native CPU input ID/weight accessors confirm copied slots and gate bits. Quantized gathered bytes are compared with original source before and after computation. A stale generation/source/slot is an error. Even a failed new binding advances the generation, so an earlier binding cannot be reused without a fresh check.

Candidate copies projection leases directly into ggml-owned aligned stacked tensors. No borrowed/scattered buffer claim. All 24 leases remain alive through synchronous graph completion, output capture, packed-byte checks and native context destruction. The caller then releases the binding. Cache teardown joins workers; an intentionally retained binding safely outlives a destroyed provider through owned immutable bytes.

Cancellation before bind/evaluation returns an error. Cancellation during queued work signals jobs and drains their completion, retaining reservations until completion/discard. Late valid results are deliberately tested and rejected. A same-key retry while cancellation is pending returns Busy; no overlapping generations of that source key can publish. An active native CPU call is not forcibly interrupted: cancellation is checked at the boundary and after return, suppressing output. No instant OS-I/O or mid-kernel interruption claim.

The fixture runs sequential request epochs. Holding an old binding while attempting a different complete live set fails with leased-budget protection. This is not a concurrent production request scheduler or a persistent native graph bank; every candidate graph is constructed after binding, so stale tensor views cannot survive into the next graph. Production persistent-graph/view alias safety remains a future test obligation.

## Fixed allocation plan, checked before weights

| Named component | Bytes | Scope |
|---|---:|---|
|Full immutable synthetic bank|8,159,232|All 64 experts, not out-of-core|
|Maximum native expert arena|16,777,216|One at a time; reference/candidate sequential|
|Selected cache incl pending reservations|1,019,904|Eight complete experts|
|Router/quantizer/diagnostic arena allowance|1,048,576|Sequential; conservatively also budgeted|
|Capture/metadata/JSON allowance|8,388,608|Seven fixed cases; output text ≤4 MiB|
|Transient/safety reserve|4,194,304|Ownership copies, bounded metadata overhead|
|**Checked named plan**|**39,587,840**|37.75 MiB, below 40 MiB ceiling|

Reference native weight payload 8,159,232 bytes, candidate gathered 1,019,904, both **inside** the arena, not additional arena-sized buffers. Actual reference arena used 8,303,040; candidate 1,087,984 after evaluation. The arena remains allocated at its full 16 MiB capacity regardless of used count. Router matrix 65,536 bytes, activations 1,024, IDs 32, gate values 32, logits/probabilities 256 each; native intermediates/reduction/scratch inside the corresponding arenas. Projection quantization uses only one F32 row and aligned packed row staging; no full F32 bank.

Peak cache 1,019,904; peak pending reservation **73,728**, already inside cache; maximum outstanding 2; 24 leases per computation. Largest named source+cache+arena combination is 25,956,352 bytes, before captured reports/metadata/reserve. The conservative plan is **not a sampled total heap/private-commit/unique-physical peak or global allocator interceptor**. DLL globals, native runtime work, thread stacks, allocator overhead and shared/mapped residency remain outside precise measurement. No 4 GiB compliance claim.

Copy counts per primary case: reference 8,159,232 quantized bytes in 192 projection copies; candidate 1,019,904 in 24. Across seven cases: 64,253,952 native weight-copy bytes. Cache cold/mixed population adds 5,227,008 source→cache bytes (123 missed projections /41 complete experts); 45 hit projections, 99 evictions. Payloads are immutable and shared by leases; do not count a lease as another payload copy. Transport/input/output/serialization copies are separate. No physical file source or SSD traffic.

## Executed adversarial coverage

Eight new tests (seven provider/native suite tests plus one native barrier test):

- Complete native reference/staged mixture parity, all-hit/all-miss/mixed cases, reordered routes, near ties/exact ties, changed epochs, original route assertions.
- Incorrect expert identity, missing projection, wrong type, dimensions/block incompatibility and wrong hash rejected before native construction.
- Invalid or duplicate route IDs, NaN gate, wrong source layer, altered source bytes and insufficient complete-live-set budget.
- Lease-protected eviction refusal, generation invalidation, eviction/reload after release, source-epoch mismatch, provider destruction with an owned binding, final source release.
- Cancellation before binding and test-injected cancellation after submission; pending work drains and a later bind succeeds.
- One gated active read plus one queued request: late valid completion discarded, reservations held, Busy retry, then clean reload. This is synthetic in-memory work, not an OS read.
- Wrong slot, changed weight bits, swapped projection leases and corrupted lease payload rejected.
- Cancellation injected at native evaluation barrier: no CPU call, zero remaining contexts and unloaded owned DLLs.

Existing F32/Q4_K/mixed-FFN/manifest/cache cancellation tests also passed. No mid-kernel kill, real memory-pressure exhaustion, live desktop responsiveness or production routing integration was tested.

## Changes and rollback

Added `src/exact_routing.rs`, `src/exact_routing/tests.rs`, `src/ggml_parity/ffi/routing.rs`, fixed `src/bin/exact_routing.rs`, optional feature and gated lib/FFI declarations. Added `scripts/check-exact-routing.cmd` and the approved two-source fetch script. Old cache/numerical implementations and root lockfiles/dependencies unchanged. New docs and bounded JSON/log artifacts only.

Before editing, archived the cache crate and prior check script to `artifacts/v1_9-before/source.zip`, copied existing debug executables to `before/bin`, and recorded protected file hashes. For rollback, save newer work then restore only the matching cache crate feature/declaration files from that archive; leave new unreferenced research files. Restore a particular old executable only deliberately with Horizon closed. Do not restore chats, models or runtime DLLs; do not delete evidence or replay exhausted network approvals. No automatic rollback or next milestone.
