# V1.9.1 — tensor views, owned buffers and completion

7 November 2026. Safe bounded copying into ggml-owned tensors was verified. **No external cache-buffer binding or zero-copy claim.** [Numerical/replay evidence](V1_9_1_GRAPH_BOUNDARY_VALIDATION.md).

## Authority and source gaps

Local authority: cached b12015 `ggml.h` /CPU `ops.cpp` (V1.9), OLMoE/graph builder (V1.8.5), and the prior matching-release MoE cache audit. Runtime hash/version/commit/tensor-overhead gates remain unchanged. Requested ggml.c/CPU convenience-compute implementation/ggml-cpu.h source review was declined; **zero new network requests**. These missing files limit source-level conclusions about arena allocation internals, CPU threadpool/abort plans and backend synchronization. Current upstream master is not substituted. No new native dependency/source build.

Cached header facts:

- `ggml_init` accepts a context arena and no_alloc flag; this fixture uses internal allocation, no_alloc=false.
- Tensor descriptors contain backend buffer, shape/strides, source nodes, view parent/offset and data pointer. We inspect only the existing validated ABI prefix and exported accessors, and never mutate tensor pointer/ownership fields.
- `ggml_view_2d` builds a view of an existing native tensor. Parent and view must remain alive; the fixture checks each view's actual data address against the parent plus its checked offset.
- `ggml_graph_clear` exists; tested clear/re-expansion reuses tensor allocations. `ggml_graph_reset` is documented for gradients/momenta. Neither is used to reclaim or invalidate a live context safely.
- `ggml_reset(ctx)` is available but not invoked while graphs/views are live. Whole-context reconstruction is the supported retirement operation here.

Pinned sources: [ggml.h](https://github.com/ggml-org/llama.cpp/blob/b12015/ggml/include/ggml.h), [CPU custom node dispatch](https://github.com/ggml-org/llama.cpp/blob/b12015/ggml/src/ggml-cpu/ops.cpp), [model graph seam](https://github.com/ggml-org/llama.cpp/blob/b12015/src/llama-graph.cpp). The CPU fixture executes these available APIs; it does not prove the production scheduler has the same graph-splitting/lifetime rules.

## Tested ownership chain

Immutable synthetic bank → verified cache reservations/jobs → 24 projection leases → checked byte copies into three ggml-owned quantized stacks → native FFN → weighted tensor → eight native views → ordered native additions.

Gate/up stacks `[256,256,8,1]`, Q4_K strides `[144,144,36864,294912]`; down Q6_K strides `[210,210,53760,430080]`. Block size256 values; packed block144/210bytes. Native data alignment≥16 checked; source/cache Vec bytes are not cast to native quantized pointers. A full projection has 256 complete blocks, no detached scales. Per-candidate byte copies total1,019,904.

Weighted F32 parent `[256,8,1,1]`. Views have shape `[256,1,1,1]`, input width stride4 and row stride8192; offsets0,1024,…,7168. Parent payload8192bytes; every view uses exactly1024 within it. Actual parent data pointer and each offset are checked at construction and during replay. Exported accessors capture view values after each evaluation and match the original weighted slot. No unchecked raw pointer/slice is returned to callers.

Graph object privately owns the context, source identity and binding. Exclusive mutable evaluation access prevents simultaneous input updates, retire or context destruction. There is no Send/Sync promise for the native graph/Api. Only the provider/cache can be destroyed on a helper thread; the graph's binding still owns all byte leases. Graph Drop and explicit destroy free the native context **before** releasing binding leases; early-return paths use the same RAII order. No view/tensor pointer outlives that context through the public test interface.

Safe view tickets are `(unique graph epoch, binding generation, request epoch)`. Read requires completed state and the current ticket; retire/rebind/context reconstruction invalidates old tickets. No new unbound graph or retained old native payload can silently execute. Source bank Arc identity prevents cross-source reuse. Native buffers retain their addresses; replacing bytes is an intentional checked copy, not changing a view's parent pointer. Already-computed output tickets are scoped to their binding/request, not a global UI request lifecycle.

After completion a binding can be retired; the old packed values remain physically in the arena until overwritten/destruction. Replay without a binding is rejected. Rebinding updates all three stacks plus slots/gates/activations; pre/post checks verify every packed byte and exact input bits. Pointer stability alone would be insufficient, so identity/content/generation checks are mandatory. A cancelled/failed graph cannot publish or replay until retired/rebound; exhausted replay count requires a new context even after rebind.

## Why cache views are not enabled

Horizon leases expose separately allocated projection Vec payloads, without a native aligned contiguous eight-expert stack. Ordinary views alias an existing native tensor parent; they do not supply a verified scattered cache-provider contract. The public C tensor struct having a writable data field is not a safe lifetime API. The context mem_buffer option refers to a whole arena, not an individual arbitrary expert's cache Vec. Backend allocation/binding APIs and packed representations would require matching source/ABI review, explicit aligned ownership, all dependent view lifetimes and a real completion fence. Those were not proven or bypassed.

Minimal tested adapter: retain source leases, gather by bounded copies into ggml-owned fixed-stride stacks, execute only after route/provider publication and finish before release. Native CPU kernels need no change for these tensors. Copying and arena duplication are real costs; this is not zero-copy, no complete real model loaded.

## New component plan

Calculated before quantizing or allocating native tensors; **41,684,992 bytes**, below a new **48MiB /50,331,648-byte ceiling**. This deliberately does not inherit V1.9's40MiB limit.

| Component | Bytes | Accounting |
|---|---:|---|
|Full synthetic bank|8,159,232|All64 experts, not out-of-core|
|Cache incl pending/leases|1,019,904|Eight complete experts; leases share bytes|
|Reference context|16,777,216|One reference at a time; weight storage inside arena|
|Persistent candidate context|2,097,152|Weights, input/output/view/graph/work objects inside|
|Router/quantizer context allowance|1,048,576|Sequential, conservatively reserved|
|Captures/metadata/JSON|8,388,608|Seven fixed rows, text≤4MiB|
|Temporary ownership/safety reserve|4,194,304|Not another payload budget|

Fresh candidate context is created only after old context destruction. Actual primary candidate used memory grows from1,091,232 after two evaluations to1,134,624 after14;16-call safety test remains below its256KiB reserve. Native arena capacity stays2MiB even when used is smaller. Pending peak73,728 is included in cache1,019,904; maximum outstanding2. Reference used memory is retained in per-case metrics; total16MiB capacity already counted. Views alias parent tensors, so do not count view regions as duplicate payloads. Scratch/work-object usage is inside native arenas; external worker/runtime allocations remain unmeasured.

Native candidate weight-copy volume:7,139,328 over seven primary bindings plus1,019,904 for fresh-context comparison =8,159,232bytes. Replays reuse those owned bytes without copying weights again. Reference seven complete-stack copies57,114,624bytes. Source→cache population5,227,008bytes remains separate; fresh rebind is all-hit. Activation/slot/gate/output copies, allocator/Arc headers and serialization are separate from quantized weight volume. There is no additional contiguous Rust gather buffer.

No total-process allocator/private commit/working-set/physical-page sampler was run. Component plan/observed arena use are not proof of whole-process or combined4GiB compliance. Cached runtime DLL/source/compiler/report I/O occurred; no model, retained1MiB fixture or physical SSD experiment was read.
