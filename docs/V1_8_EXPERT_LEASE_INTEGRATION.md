# V1.8 — expert leases through synchronous CPU computation

4 November 2026. The implemented boundary is **verified synthetic bytes → bounded gather → actual ggml CPU FFN → numerical comparison**. It is separate from desktop chat, IPC and Qwen loading. [Fixture specification, raw results, layout and memory tables](V1_8_GGML_PARITY.md) contain the executed evidence; [V1.7 integration plan](V1_7_INTEGRATION_PLAN.md) remains the model-level proposal.

## Actual implementation and ownership

New opt-in `ggml-parity` feature in the existing standalone cache crate; it reuses already-cached optional sha2/serde_json. No new package, lockfile change or ggml build. The original cache algorithms, file providers and opt-in synthetic validation study remain unchanged.

| New source | Responsibility |
|---|---|
|`src/ggml_parity/source.rs`|Closed deterministic F32 source/manifest, mandatory source SHA/identity checks, private verified lease construction, selected-set admission and checked original-ID mapping; adversarial tests|
|`src/ggml_parity/ffi.rs`|Exact hashed installed DLL binding, validated tensor prefix, scoped native context/graphs, native arithmetic/output capture and synchronous completion; no model interface|
|`src/ggml_parity/mod.rs`|Six fixed fixtures at1/4 threads, numerical comparisons, fixed bounded result schema and cancellation tests|
|`src/bin/ggml_parity.rs`|No-argument fixed runner;256KiB serialized-report guard; unsupported platforms/arguments fail|
|`scripts/check-ggml-parity*.cmd`|Offline feature and combined regression/build checks in existing MSVC environment|
|`scripts/run-ggml-parity.ps1`|Starts only the fixed owned childless fixture, hidden;10-second watchdog, child-only kill if needed, no report overwrite|

Paths under the source column are relative to `crates/horizon-cache-prototype` unless prefixed scripts. The lib.rs change is only a Windows+feature-gated module declaration; Cargo.toml adds the feature/gated executable. No desktop/core/frontend inference or persistence code changed.

### Request and verification lifecycle

1. Validate the fixed route, lengths, finite values and supported distinct IDs. Reject a selected set exceeding1536bytes **before** loading; two experts must fit together. No partial live-set deadlock or fallback substitution.
2. Reserve through the existing Cache before allocating. Submit at most two demands to two bounded background workers. The actor owns all state; this is not a new concurrent cache API.
3. Source fills only its reserved768-byte output using deterministic F32 values. Check immutable manifest identity, virtual offset, length, revision, shape, digest and finite elements before returning success. The actor publishes only successful complete uncancelled results.
4. Acquire read-only eviction-pinning leases. Private construction ties each verified lease to this closed source; an arbitrary provider or unverified generic lease cannot enter the public fixture interface. Wrong metadata is rejected independently of the hash. This is not a general file/model verifier.
5. Snapshot the selected original IDs in first-occurrence order and build the inverse slot mapping. Reuse across token positions coalesces load ownership without dropping a token/weight occurrence. Each remapped slot must map back to its original ID.
6. Allocate a native ggml context and three gathered tensors; copy the three projection slices into their matching native expert slots. The native allocator supplies alignment. Gate weights remain exact F32 bit patterns, checked via native accessors; no normalization or route recomputation.
7. Call `ggml_graph_compute_with_ctx`. It returns the CPU completion status synchronously. The `Batch` owner is borrowed for the entire method; both leases stay active until after the return, outputs/layout checks and native context destruction. Captured outputs contain owned values, no escaping tensor pointers.
8. Drop the batch after comparison, returning active leases to0. Cache shutdown cancels/drains/joins its workers. Native contexts close before DLLs; explicit final close checks no live context or owned loaded module remains, then read handles/lock close.

The candidate does not borrow cache memory directly during arithmetic: it computes from the gathered copy. Nevertheless the original leases are deliberately retained until completion, and tests assert the lease count plus eviction refusal. This conservative contract is the one a future borrowed-buffer implementation would need. It is **not zero-copy**.

### Cancellation and failure evidence

| Case | Executed outcome |
|---|---|
|Cancel before acquisition|No load/reservation or CPU execution|
|Active plus queued cancellation|One-worker gate proves queued work; repeated cancel leaves1536bytes reserved until drain, then0; no lease; same exact request restarts|
|Two concurrent active loads|Two-worker gates prove both entered; a third request is refused; bounds hold and both exact payloads verify|
|Verified late completion|Cancel after successful source verification but before actor acceptance; result discarded and later exact reload reverified|
|Cancel after leases/gather, immediately before execution|Test-only deterministic boundary signal suppresses the CPU call; context freed, leases stay active until caller release; CPU call count0|
|Corruption or incorrect identity/offset/size/hash/revision/shape|Eight injected source faults rejected before publication; no verified lease or retained pending payload|
|NaN/short payload|Rejected even with an independently matching expected digest for the NaN test; hash is not the sole shape/value check|
|Wrong slot mapping/lease identity|Fails before entering ggml; no silent substitution|
|Leased eviction /insufficient budget|Eviction refused while leased; undersized selected-set budget fails before any source load|
|Teardown|Weak source references expire after cache joins workers; an intentionally retained immutable lease remains readable until released; native contexts/DLLs close|

No test claims that cancellation interrupts an already-running CPU kernel. The fixture checks before construction, before the native call and after synchronous completion; an observed post-compute cancellation suppresses publication. The late-during-compute branch was not deterministically injected. Cached untrusted-file I/O, in-kernel read interruption and a hung native library were not tested. The standalone watchdog did not fire and is not a Job Object or untrusted-code isolation boundary. The production supervised worker path was neither replaced nor bypassed; existing supervisor/IPC regression tests passed.

The acquisition helper is synchronous research code: its external cancellation flag is checked before and after draining. The pending-load cancellation tests explicitly interleave actor cancellation with gated workers; they do not prove a production event-loop cancellation adapter. No Tauri handler calls this helper. Future integration must service cancellation/deadlines while waiting for real I/O rather than copying this helper into chat.

## What this establishes, and what remains missing

**Established for the pinned DLLs and fixed F32 geometry:** selected ggml tensor stacks assembled from verified cached bytes can reproduce complete-stack indexed execution bit-exactly. Source verification remains mandatory. The temporary ID space changes buffer addressing only, with explicit original-ID preservation.

**Copying:** the existing cache uses independently allocated Arc<Vec<u8>> buffers without a backend alignment contract. Stock indexed matmul addresses experts with a base pointer plus expert-axis stride. A contiguous gathered tensor is therefore the implemented safe representation. This does not prove that every future cache must copy: an aligned cache slot bank could avoid a second bank, but requires its own reservation, slot-map and lifetime design.

**Borrowed external buffers:** not implemented/tested. A CPU buffer-from-pointer API does not transfer Rust ownership or make several unrelated expert buffers one tensor stack. Safe borrowing would require guaranteed alignment/padding, immutable source provenance, no backend repack mutation, and leases held through all dependent tasks/fences. Directly replacing tensor data pointers while a graph runs is forbidden.

**Quantization:** unsupported by this wrapper. It assumes F32/I32, four-byte elements, fixed square8-wide rows and separate projections. Q4_K needs256-value blocks, preserved scale/min metadata, type-specific row bytes/strides and CPU activation-conversion scratch. A Q4_K_M filename is not a per-tensor type contract. Never reinterpret these F32 payloads as quantized data or use F32-versus-quantized model differences as a loading-parity test.

**Actual routing:** IDs/weights here are supplied by the trusted fixture, not read from a router. Existing llama.cpp graph nodes can expose evaluated selections, but production still lacks a CPU expert-provider barrier between native routing and expert matmul, plus a loader that defers full expert-stack allocation. That requires model-loader, graph/CPU buffer binding and enabled stock/tiled/repack-path review. The public llama-server token interface cannot provide it. No upstream source was modified and no production adapter was added.

## Model-scale implications — analytical only

The [V1.7 uniform-Q4_K OLMoE model](V1_7_CPU_KERNEL_AND_MEMORY_FEASIBILITY.md) estimates432MiB useful expert bytes/token with zero hits, across16 layers×8 selected experts. At hypothetical50%/90% byte-weighted reuse this becomes216 /43.2MiB. These hit rates are not measured. At an imagined1GiB/s effective source rate, bandwidth-only times are~0.422 /0.211 /0.042seconds respectively, before CPU, attention, validation and exposed layer waits. They are not tokens/sec forecasts or this laptop's SSD results.

At10 tokens/sec, the zero-hit useful-byte demand would be4320MiB/s before amplification; no evidence supports sustaining that here. Even90% reuse would still demand432MiB/s plus overhead at that hypothetical rate. Poor locality could make on-demand loading impractical. Actual route traces, CPU compute and cache capacity must be measured only after compatibility/approval gates, not inferred from tiny F32 times.

In that same analytical format, one OLMoE expert is3.375MiB and a top-8 layer set27MiB. A separate gather bank would add27MiB beyond cached+pending payload if both copies coexist; another prefetched set adds more. There is no free2GiB unloading buffer, and read-only eviction requires no weight writeback. Admission must reserve all simultaneous leases, staging, alignment and repacks; whole batches may span many more unique experts. KV, trunk, app/runtime and Windows mapped/cache pages remain separate. Current64KiB-per-payload/8MiB-cache limits are unchanged and cannot host a real OLMoE expert as one current payload.

No overlap was tested: this fixture waits for demand loads before synchronous compute. A future predictor can prepare advisory loads, but the native exact route must always fetch missing selected experts. No missing expert may be dropped or replaced for throughput. CPU memory bandwidth and scratch/repacking could dominate even when storage hits are high.

## One next experiment

Propose **one tiny in-memory Q4_K indexed projection parity test**, with256 input columns and8 output rows, four synthetic experts and two selected IDs. One packed projection would be1152bytes/expert; two selected projections2304bytes before scratch/metadata. Compare conventional Q4_K stacks against identical verified quantized bytes gathered through the cache, with no learned/model weights, files, new model or FFN integration. Preserve block metadata and test rectangular shapes, alignment, corruption and source provenance. Reinspect the pinned quantizer/kernel APIs and obtain approval for any new dependency requirement before proceeding.

This targets the most important uncovered tensor-format boundary; it is not implemented or executed now. Do not jump to an OLMoE download, real routing, SSD streaming or a new cache policy from the F32 result.

## Preservation and rollback

Before edits, `artifacts/v1_8-before/source.zip` preserved the standalone crate plus root Cargo files; three known-good app/helper binaries were copied into before/bin. Scoped132-file hashes include sources/configuration, approved runtime DLLs and the existing saved-state file. The first audit after native build differed only in the crate feature/module declarations and desktop executable. After reliability testing and the final normal native build, all three executable hashes differ; all original versions remain in before/bin. Final audit differences are exactly prototype Cargo.toml/lib.rs, TEST_RESULTS and those three rebuilt executables. Production source, approved runtime DLLs, lockfiles and saved state remain identical. This does not claim a fresh native UI test.

The initial report/executable hashes and first parity executable are retained; final raw evidence is not edited after capture. Existing V1.6.4 data/reports/approval markers and V1.7 documents remain untouched.

Rollback: first preserve newer work, then restore matching prototype Cargo.toml/lib.rs from the before archive to remove the optional feature/module references. New unreferenced experimental files may remain; no deletion required. Production code needs no rollback. If necessary with Horizon closed, restore only the backed-up desktop executable; never replace AppData, models, runtime DLLs or retained experiment data. Do not automatically execute any older file experiment or reuse its approval. Full commands/results are in TEST_RESULTS.
