# V1.8.3 — model integration gate

5 November2026. **CONDITIONAL GO for a separately reviewed tiny real-projection experiment; NO-GO for whole-model integration/inference today.** Real metadata interpretation succeeded. No inference, weight integrity or physical-memory/performance claim follows.

## Metadata-derived sizing

All numbers below derive from actual descriptors unless labeled planning/hypothetical. Actual projection types supersede the old uniform-Q4 sizing assumption.

| Quantity | Result |
|---|---:|
|All routed expert payload|3900702720 bytes =3720MiB|
|Planned resident non-expert tensor payload|311027712 bytes =296.619140625MiB|
|One all-Q4 expert /one mixed Q4/Q6 expert|3538944 /4079616 bytes =3.375 /3.890625MiB|
|Per-layer expert stacks|216 or249MiB|
|Eight selected experts in one layer|27 or31.125MiB|
|Zero-hit logical expert demand/token|487587840 bytes =**465MiB**|
|Hypothetical50% /90% /99% byte hit rate|232.5 /46.5 /4.65MiB per token|

Hit rates are assumptions, not measured locality. The465MiB total equals the sum of each layer's exact selected8 expert payloads. Three projection spans per selected expert imply384 logical region opportunities/token, not384 physical disk operations. Filesystem caching, coalescing, prompt microbatches and reuse may change traffic. No SSD bandwidth, NAND traffic or tokens/sec was measured or inferred.

A hypothetical1GiB cache holds263..303 whole experts depending on type mix, out of1024; at512MiB,131..151; at256MiB,65..75. Capacity is not a hit-rate prediction. Original LRU/frequency synthetic results do not establish real model locality.

The non-expert payload includes embeddings55.265625MiB, output80.595703125MiB, attention matrices152.25MiB, routers8MiB and norms0.5078125MiB. This is storage payload for a design keeping non-expert tensors resident, not a measured mandatory physical working set. Native repacks/padding and process overhead add memory.

At a planned2048 context, F16 KV is256MiB using16 layers,16 KV heads and128 head width (2048/16); at the declared4096 context it is512MiB. Actual KV representation/allocation remains untested. Retaining prior **unmeasured** planning allowances (desktop512, worker128, activation/scratch256, extra I/O16, metadata64, reserve384MiB) yields1912.619MiB before expert cache. With1GiB cache and a separate31.125MiB gathered selected-weight buffer, envelope becomes2967.744MiB. Gathered weights are excluded from the256MiB scratch allowance in this calculation; pending cache payload is already charged inside its1GiB, not added again. The384MiB reserve is not an allocation.

That paper envelope does not prove4GiB compliance. Desktop/shared pages, native arenas/repacking, allocator/thread overhead, mapped model pages and system filesystem cache are unmeasured. Job commit and unique physical residency are different. Stock eager model loading is not this partitioned design. Qwen's existing worker limits/settings remain unchanged.

## Ten compatibility decisions

1. **Layout:** supported contiguous3D expert stacks are present. Original synthetic parser rejects the real header; the new experimental descriptor adapter handles the verified snapshot.
2. **Original IDs:** exact0..63 expert IDs map to axis2 without sorting/replacing routing decisions. Actual evaluated router-to-provider handoff remains absent.
3. **Regions:** three per complete expert (gate/up/down), each individually contiguous in this checkpoint.
4. **Types:**97 Q4_K,17 Q6_K,81 F32; no F16/other tensors. Eight down stacks and eight attention-V matrices plus output use Q6_K.
5. **Block alignment:** actual expert slices preserve complete256-value blocks and tensor bounds, including210-byte Q6_K blocks.
6. **Cache identity:** layer/expert fit existing integers; model/projection/fragment/epoch metadata and multi-projection reservations still need a reviewed wrapper. Current size caps reject real live sets.
7. **Copying:** one selected layer duplicates27..31.125MiB if gathered into native tensors; total live selected weights can therefore occupy54..62.25MiB across cache and gather, before scratch/other cache entries.
8. **llama.cpp boundary:** defer expert payload loading in loader/buffer planning; evaluate exact router IDs/final gates; bind leased slots before indexed kernels; fence all CPU/repack tasks before releasing leases. HTTP token streaming is not this interface.
9. **Numerical risks:** real widths/full SiLU gate-up-down composition, Q6_K down arithmetic, CPU activation quantization/repacking, reduction order, routing ties/normalization, attention/KV and accumulated errors remain untested. Synthetic Q4_K parity cannot resolve them.
10. **Target suitability:** useful first compatibility target, not proven coding-quality upgrade or feasible SSD-native runtime. Missing artifact/range integrity, larger payload accounting and provider/kernel integration block inference.

## Single next experiment and approval required

Propose **one quarantined real Q4_K gate-projection extraction and CPU projection-parity test**, not a whole expert/model. For example layer0/expert3 gate: absolute268433952, length1179648bytes. Before any request, provide a new exact byte/read/write budget and explicit approval gate. No download/read/execution of that region has been authorized here.

Preconditions: preserve this descriptor identity; define a trusted artifact/range integrity policy (publisher whole-file SHA alone cannot authenticate an unread range); do not label a freshly computed transport hash as independent artifact authentication. If no trustworthy expected range digest can be established, report that blocker or obtain explicit approval for a separate quarantined transport-provenance study—do not feed it into the existing trusted synthetic source by relabeling it. Review bounded fragmentation/gather ownership within current limits before executing actual weights. Conventional and cached paths must use identical packed bytes and original IDs, with fixed synthetic activations, no router/model/tokenizer execution. This requires a separately scoped projection adapter at actual2048×1024 dimensions; it has not been implemented.

Only after source trust, budgets and this narrow parity test pass should Q6_K/down/full-FFN parity be proposed. No larger-model run, prefetch algorithm or performance sweep is justified now. The shortest route is real projection evidence with a defensible trust boundary, not more hit-rate microbenchmarks.
