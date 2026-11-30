# V1.9.1 — staged CPU provider and native graph replay

7 November 2026, Asia/Calcutta. **Synthetic installed-ggml graph lifecycle test passed.** This is not a patched llama.cpp model graph, full-model inference, external-buffer binding, SSD experiment or physical-memory proof. No network or learned-weight reads occurred. Requested additional pinned source review was declined; cached source/API evidence and gaps are identified below.

## Actual boundary and reference

Reuses V1.9's native router, immutable 64-expert source, exact top-eight IDs/probability bits, mixed Q4_K gate/up and Q6_K down, and the unchanged Horizon cache provider. D=F256, one token/CPU thread. The conventional reference still executes one complete native router→expert→weighted-sum graph with all 64 experts. Candidate executes the native router synchronously, materializes the exact eight experts, copies into fixed-address ggml-owned weight tensors, then executes a persistent native expert graph.

The installed exact-hash ggml0.28.0/a34de8618 CPU DLLs are loaded without backend discovery. No alternative numerical engine, model loader, GPU backend or F32 weight substitution. Gate/up/fused SwiGLU/down/weighted outputs `[256,8,1,1]`; left-associated sum `[256,1,1,1]`. Original selected IDs and weights remain distinct from sorted storage slots. Normalization/scaling/other model boundaries remain those explicitly scoped in V1.9.

## Replay sequence and counters

Seven token/request epochs `[0,0,1,2,3,4,5]` include all-miss, all-hit, mixed, changed, near-tie and exact-tie routes. Each primary epoch executes twice on the **same cgraph and tensor allocations**, without rebuilding between those two calls. Before a new epoch: retire the completed binding, invalidate old view tickets, bind all new weights/slots/gates/activations, and check original identities/generation/hash before evaluation.

At epoch4 an actual `ggml_graph_clear` removes graph edges. Evaluation is rejected by the wrapper until explicit `ggml_build_forward_expand` reconstruction. Tensor/context allocations persist. This edge reconstruction does not reset replay allocation limits. After all seven epochs, destroy the context while provider state remains alive, construct a fresh candidate context, acquire the same final route again, and compare the rebuilt graph too. No two candidate contexts coexist.

| Counter | Primary persistent graph | Including fresh-context comparison |
|---|---:|---:|
|Candidate contexts constructed|1|2, sequential|
|Edge builds, including initial|2|3|
|Candidate CPU evaluations|14|15|
|Evaluations after first in same cgraph allocation|13|13; fresh graph's first call is not replay|
|Tensor binding operations|7|8|
|Explicit stale-view/cleared-evaluation rejections|7|7 in primary run; additional negative tests separate|
|Native graphs evaluated, incl7 references+7 routers|28|29|

All weight tensor/data addresses and view-parent offsets remained stable. New routes overwrite only owned buffers **before** native execution. No cache pointer is swapped into a graph. Unbound, mismatched, cancelled, failed or replay-exhausted graphs cannot execute/publish. Raw view pointers never escape; read tickets bind graph identity, request epoch and binding generation.

## Numerical evidence

Primary: **84 stage comparisons /146,944 values bit-exact**, six stages for first execution and identical-route replay in each of seven epochs. Fresh-context comparison adds six stages/10,496 values: **90 comparisons /157,440 values total**. Maximum absolute error, relative error (reference denominator floor1e-12) and RMSE all0; equality gate unchanged. Router logit/probability bits, original56 selected IDs/order and56 gate-weight bits also match the conventional graph across the seven routes.

Raw `artifacts/v1_9_1-graph-bounded.json`: **3,217,237 bytes**, SHA-256 `f7d3ce8b7eeca9b8c5fb82bdea97f629b6615ca4c0ea70de9848db996a354376`; empty stderr, exit0. Reference and first-candidate stage arrays, router bits and all error metrics are retained. Replayed/fresh-context arrays are transient; their actual comparisons are retained, not falsely claimed saved. Derived summary: v1_9_1-summary.json. Earlier observations/logs remain separate.

## Observed convenience-API growth and mandatory bound

The persistent context's used memory increased **3,616 bytes per successful convenience compute call** on this fixed build/graph. Used bytes after two calls1,091,232; after14 calls1,134,624. These are work-object/context allocation observations, not independently isolated native scratch measurements. **`ggml_graph_clear` did not reclaim context allocations.** The cached header says `ggml_graph_reset` resets gradients/momenta, not owned weight banks or context storage; it is not used as a memory-reclamation trick. `ggml_reset(ctx)` is not called on a live graph.

A new strict **16-native-evaluations-per-context cap** is checked before entering native code. A test runs16 safe fixed evaluations, verifies used memory remains below the2MiB arena's256KiB reserve, and confirms attempt17 does not call native code or publish. A new binding or edge clear/rebuild cannot reset that count. The graph must be destroyed/reconstructed after exhaustion. This is bounded replay, **not a reusable-workspace/indefinite production replay solution**. A lower-level reusable plan/work buffer needs matching CPU declarations/source review before use; none was guessed.

## Ownership/failure tests actually executed

Eight new graph-boundary tests, in addition to all V1.9 cases:

1. Full primary replay/reference/weighted-view parity, changed routes, edge clear/rebuild and fresh context.
2. Stale request, activation, gate, slot and packed native-weight rejection; stale ticket rejection after retire and rebind.
3. Graph destruction while provider/cache remains alive; old graph ticket rejected by newly constructed context.
4. Cancellation **inside** an actual CPU evaluation using a test-only native custom identity node. It copies valid F32 bytes unchanged and sets the shared cancellation flag. All leases remain alive until synchronous return; publication fails and the graph is not replayable until retired/rebound.
5. Native callback blocks briefly while a helper thread attempts cache eviction (LeasedBudget), destroys the provider/cache, then releases the callback. Native evaluation completes safely using the graph's binding and owned buffers. No graph/context destruction while native code is using it.
6. Cancellation before evaluation (zero new CPU calls) and controlled post-completion result-failure injection. The latter is **not a native nonzero-status failure**.
7. Source worker returns Error::Worker; queued work drains, no expert graph runs.
8. Replay allocation cap before native arena exhaustion.

Callbacks use the cached exact-signature `ggml_map_custom1` and cached CPU implementation dispatch. They exist only in test builds, contain no router/FFN arithmetic, catch Rust panics at the C boundary, have fixed byte extents and a stable Box lifetime. Callback gates time out after2seconds. Ordinary CLI parity has no custom node. Existing provider tests separately cover cancellation before binding, queued/active materialization, stale completions and recovery. No malformed native descriptors or dangling pointers are executed to manufacture an error.

**Not verified:** real native CPU-worker crash, nonzero backend status, asynchronous backend scheduler, interrupted mid-kernel execution, external cache pointers, persistent full-model graph/LoRA/bias/scales, desktop responsiveness or process physical memory. An injected wrapper failure is not evidence of native backend error recovery. Provider destruction does not itself signal the graph's cancellation token; explicit caller cancellation remains required to suppress an in-flight result. All successful runs close owned contexts/DLLs and join cache workers, not a proof against every leak.

## Timing observations

Monotonic clocks, fixed small unoptimized fixture, one retained final observation; no throughput or speedup claims. Graph construction112.9µs initially; fresh context76.1µs. Provider binding includes cache materialization/wait/verification. Native graph intervals include expert arithmetic and reduction. An extra fence call is not made: return from the synchronous API is the boundary; internal worker-completion wait is **unavailable separately**, recorded null.

| Epoch | Router µs | Provider inclusive µs | Receive/drain wait µs | Copy/input binding µs | First CPU µs | Same-binding replay µs | Lease cleanup µs |
|---|---:|---:|---:|---:|---:|---:|---:|
|1|24.5|3016.9|1910.1|256.7|504.9|487.2|2.1|
|2|23.6|956.1|0.7|75.8|496.4|489.6|5.0|
|3|27.4|2974.0|1536.5|87.0|503.2|485.2|4.7|
|4|23.8|2901.4|1540.6|86.3|498.8|487.1|4.8|
|5|26.1|2600.6|1304.8|97.8|503.3|491.4|4.3|
|6|27.7|2657.3|1353.6|84.8|513.7|484.9|5.3|
|7|27.1|2866.6|1518.1|89.1|495.2|486.4|4.0|

Request wall21.77–24.99ms includes reference execution, repeated integrity checks, captures, comparisons, first execution and replay; it is not user-facing inference latency. Primary context destruction75.9µs, final lease cleanup2.5µs. Fresh-context provider950.0µs, input binding223.2µs, CPU507.4µs, destruction64.6µs, cleanup2.7µs; total inclusive14.79ms also includes validation/comparison. These samples do not establish a statistically significant replay speedup; order/cache effects differ. Wait is a subset of provider binding; do not add overlapping intervals. Detailed inherited tracing remains off; seven fixed records only.

Memory/view/source evidence: [tensor-view safety](V1_9_1_TENSOR_VIEW_SAFETY.md). Required integration changes, tests/rollback: [decision](V1_9_1_INTEGRATION_DECISION.md), [TEST_RESULTS](TEST_RESULTS.md).
