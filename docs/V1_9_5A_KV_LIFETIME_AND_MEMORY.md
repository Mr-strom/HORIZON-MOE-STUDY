# V1.9.5A — native KV lifetime and bounded component evidence

8 November 2026. Synthetic CPU-only preflight passed. Real learned attention/full layer and4GiBcombined physical-memory compliance remain unverified. The proposed96MiBceiling was not expanded.

## Ownership actually exercised

Native model/empty-vocabulary lifetime → immutable native CPU weight buffer/context → CPU backend/scheduler → native one-layer KV buffers/cell metadata → request memory context and graph → native evaluation/completion fence → owned stage/residual capture → scheduler reset/context reconstruction. Final post-attention output is owned F32 data. KV persists across pos0→pos1 and is separately fresh for reference/candidate/prefill/recovery. Weight buffers live until all cases end. Destruction frees backend buffers before their tensor metadata; KV is destroyed while CPU backend is still alive.

Source-level native KV cell selection, apply, copy/store, mask, get_k/get_v and context methods are unchanged. The harness uses supported find_slot plus batch-context apply; it does not mistake init_full measurement metadata for a real token batch. Source hparams still16layers; only layer0storage is selected. F16K/V,256cells,seq0,one stream,non-flash transposed V. Captured native K view `[128,16,256,1]`; V view `[256,16,128,1]`. Public native memory_breakdown and tensor sizes confirm **1,048,576K +1,048,576V =2,097,152bytes**.

The staged candidate copies first-residual values into an owned vector before graph retirement. No scheduler-owned pointer crosses reset. Weak ownership/completed-state view tickets reject reads after teardown before touching native pointers. A premature-release guard rejects active reset. Native abort callbacks observe active ownership and return cancellation at supported operation boundaries; compute status and explicit scheduler synchronization precede destruction. Cancelled KV is discarded, not reused. A fresh KV/context request matches reference afterward. Native engine/session counters are both0at final report; all owned children reaped. No model/expert leases are newly used in this prefix; existing cache/lease regressions remain separate preservation evidence.

16-evaluationguard remains: no source modification to the existing cap/fallback/workspace features. The new wrapper rejects exhausted-budget entry before passing a graph to native code; no attempt17native call occurs. The normal prefix uses at most4evaluations per engine across the two sequential tokens. It reconstructs graph contexts and preserves KV, not indefinite graph replay.

## Calculated before fixture execution

| Named category | MiB |
|---|---:|
|Weights plus metadata allowance|16|
|Native graph/scheduler metadata|8|
|Intermediate backing allowance|8|
|Opaque CPU workspace allowance|8|
|F16KV|2|
|Captures/output|4|
|Model/provider metadata|2|
|Safety/transients|32|
|**Component plan /ceiling**|**80 /96**|

Plan **83,886,080bytes**, ceiling **100,663,296bytes**. Native --plan and parent arithmetic checks preceded execution. Source quantization uses one2048-F32row at a time, not a second complete F32matrix. No additional model download, unbounded tensor size or actual-dimension expert set is allocated.

## Observed final run

| Category | Actual API observation /interpretation |
|---|---|
|Packed Q/K/V/output +four norm backing|**10,551,296bytes** CPU backend allocation; no router tensor in this prefix. Shared immutable reference/candidate weight backing, no duplicate full bank.|
|Weight metadata|Initial8tensor descriptors **2,944bytes** in a1MiBmetadata context; the later single-row view adds one368-byte descriptor (computed3312total). Weight+metadata stays within16MiBallowance.|
|KV backend allocation|**2,097,152bytes** exactly; allocator/cell metadata additional, covered separately.|
|Scheduler intermediate backend buffer peak|**280,640bytes**, explicitly checked≤8MiBbefore compute.|
|Graph context used peak|**20,032bytes**; max35compute nodes under128capacity. Metadata arena/scheduler bookkeeping are additional bounded allocations.|
|Opaque CPU workspace|Not individually queried; **8MiBallowance**, native backend plans/reuses it. No guessed ggml_cplan struct or direct ABI call was introduced.|
|Captures/copying|Owned F32stage captures; per-tensor32768-value guard. Candidate residual capture plus re-upload is bounded8192bytes each per single token; packed weights are generated once and shared. Row get-rows aliases1152synthetic bytes under the weight owner, not a zero-copy model-provider claim.|
|Owned process private sample|**14,819,328bytes**, taken after computational cases while immutable weights remain alive.|
|Windows PeakPagefileUsage|**20,201,472bytes** lifetime peak process commit counter, not physical memory or measured pagefile I/O.|
|Working-set sample /lifetime peak|**18,886,656 /21,594,112bytes**. Includes mapped/shared pages; not unique combined Horizon memory.|
|System available before /after|**6,388,731,904 /6,377,566,208bytes**; system-wide background effects cannot be attributed exclusively to the fixture.|

No per-allocation heap interceptor or hard OS process-memory cap was added. Measured weight/KV/backend/context sizes plus fixed-shape allowances fit the plan; process counters provide separate corroboration, not proof of a universal physical cap. Scheduler metadata scales with capacity;128is deliberately distinct from the much larger old arena-node count. Opaque work/allocator overhead is not falsely reported as precisely measured. The parent Python baseline, DLL/shared pages and OS memory remain outside complete physical attribution.

## Correctness and failure limits

Both pos0andpos1KVreads match native F16rounding of captured post-RoPE K and projected V. Earlier cell0data remains intact after cell1write. Native masks enforce valid sequence/position and exclude future/padding. Position1receives positive probability from both keys, proving it uses earlier KV rather than only current V. Two-token prefill equivalence is separately reported in the attention report; future raw unmasked logits are not assumed equal to empty sequential padding.

Invalid positions/capacities are rejected before native calls. No malformed unchecked native buffer, intentional use-after-free, unsafe forced deallocation or Windows crash test was performed. Three accidental owned-child allocator faults occurred during development and were fixed before successful evidence; they are documented rather than counted as passing cleanup tests. Child-process exit/reap isolates those failures. CPU abort tests pass after correction; no immediate interruption of an arbitrary kernel or blocking OS read is promised.

There is no production model worker or arbitrary executable interface here. CPU1, normal priority, preallocation available-RAM≥3GiB, fixed child30-second timeout and explicit synchronization remain. No thermal sensor/control, SSD traffic measurement or4GiBphysical-memory enforcement is claimed. Existing Qwen process supervisor/IPC/cache limits are unchanged.

Rollback: exclude the new native-attention source/scripts and its isolated target; preserve source receipts/failed and successful reports. Do not restore/delete chats, runtime DLLs, models, old parity outputs or prior binaries. No production rollback is necessary.
