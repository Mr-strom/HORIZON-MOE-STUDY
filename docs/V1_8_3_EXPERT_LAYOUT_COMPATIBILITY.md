# V1.8.3 — actual expert layout compatibility

5 November2026. Descriptor-only results for the exact revision/file in [the provenance report](V1_8_3_REAL_OLMOE_METADATA.md). No weight payload, numerical model computation or production integration.

## Actual inventory

| Type | Tensor count | Payload bytes |
|---|---:|---:|
|F32|81|8921088|
|Q4_K|97|3209969664|
|Q6_K|17|992839680|
|F16/other|0|0|

All16 routers `blk.L.ffn_gate_inp.weight` are F32 `[2048,64]`. The65 normalization tensors are F32 `[2048]`. Embeddings are Q4_K `[2048,50304]`; output projection is Q6_K with the same shape. Attention Q/K/output matrices are Q4_K `[2048,2048]`; V is Q6_K in layers0,1,4,7,10,13,14,15 and Q4_K otherwise. Complete names/offsets are retained in descriptors.json, not inferred from the file recipe.

There are48 separate expert stacks:16 gate,16 up,16 down. No fused/shared-expert tensor appears in the complete195-name inventory. Gate/up are Q4_K throughout; down is Q6_K in layers0,1,4,7,10,13,14,15 and Q4_K in layers2,3,5,6,8,9,11,12. The shape ordering matches the architecture contract reviewed in [V1.7](V1_7_TENSOR_ROUTING_ANALYSIS.md): gate/up `[D,F,E]`, down `[F,D,E]`, where metadata D2048/F1024/E64 unambiguously identifies axis2 as experts. Native indexed synthetic execution already established axis2 addressing. Real routing and trained weight semantics were not executed/verified here.

| Projection | Dimensions | Type | Byte strides nb[0..3] | One expert |
|---|---|---|---|---:|
|gate/up|[2048,1024,64]|Q4_K|[144,1152,1179648,75497472]|1179648|
|down, Q4 layers|[1024,2048,64]|Q4_K|[144,576,1179648,75497472]|1179648|
|down, Q6 layers|[1024,2048,64]|Q6_K|[210,840,1720320,110100480]|1720320|

Q4_K and Q6_K both have256 values/block, respectively144/210 bytes including quantization metadata. Native installed size/block queries confirmed these properties. An expert requires **three separate contiguous projection regions**, not one contiguous whole-expert read. Router/norm tensors can sit between the projection stacks.

For expert e, start=`data_base + tensor_relative_offset + e*nb[2]`; length=`nb[2]`. Every multiplication/addition, file end and block-row boundary is checked. Tensor and all actual expert slice starts are32-byte aligned; lengths are complete blocks. This does not mean every Q6_K block or row is32-byte aligned (210/840-byte strides), nor guarantee alignment of a future Rust allocation.

Example layer0/expert3, half-open byte ranges:

| Role | Absolute start | Length | Type |
|---|---:|---:|---|
|gate|268433952|1179648|Q4_K|
|up|344463904|1179648|Q4_K|
|down|159955488|1720320|Q6_K|

No bytes from these ranges were read. Expected payload hashes are **unavailable**, not fabricated from metadata.

## Minimal implementation and trust separation

The original V1.8.2 binary parser remains intentionally synthetic-only. It cannot parse this39-KV/195-tensor/tokenizer-rich file. Rather than weaken its authenticated immutable-payload contract, a new optional `olmoe-metadata` feature adds a **descriptor-only adapter** for the approved redacted real snapshot. The shared `gguf_manifest/layout.rs` now provides checked block geometry and source bounds for both profiles. Synthetic restrictions, mandatory source verification, leases and cancellation remain unchanged.

The adapter verifies its compiled snapshot SHA-256, exact revision/file/header identity, architecture metadata, unique195-name inventory, required projection/router/non-expert shapes, storage types, derived sizes/strides, alignment, ordered non-overlapping padded ranges and published file extent. It validates all16×64×3 expert spans, returning original `ExpertId{layer,index}` plus projection/type/shape/range metadata. It accepts no model path, performs no network/model read and constructs **no verified cache lease**. Metadata spans and authenticated payload leases are different types; unread weights cannot cross that trust boundary.

Cache layer/expert integer identity fits16/64, but a production key still needs model epoch, projection/fragment identity and representation revision. Current64KiB payload/8MiB cache limits remain; real1.125/1.640625MiB projections and27/31.125MiB selected live sets cannot use the current whole-expert acquisition path. No limit was silently raised.

Six new Rust tests cover exact inventory/derived totals, all3072 spans/IDs, out-of-range IDs, snapshot/provenance checks, duplicates/missing tensors, wrong shapes/strides/types, offsets/overlap/alignment/file bounds, required metadata and arithmetic overflow. Eleven trusted Python tests cover transport/parser bounds, response rejection before body reads, failed-byte charging, safe redirects, recovery ledger, short sources and metadata-only native parsing. Neither test family executes generated Python or weights. Existing numerical parity is unchanged, not reinterpreted as real Q6_K parity.

## Memory and rollback

Redacted snapshot72181bytes (compiled static input). Adapter tensor vector/name/dimension capacities35688bytes, requested lookup-key storage4488bytes; BTree nodes, serde_json values, allocator/code pages and reports are additional/unmeasured. Network prefix1782293bytes stayed in RAM, with bounded transfer/native copies; native metadata allocation and whole-process physical usage were not profiled. Cache payload/leases in this descriptor adapter are0. These are capacity observations, not4GiB compliance.

Before source/build changes, `artifacts/v1_8_3-before/source.zip` and six executables were preserved. After saving newer work, restore only matching prototype Cargo.toml/lib.rs/GGUF parse/module files from that archive to remove the optional adapter/shared geometry change. New unreferenced files can remain. Restore intended binaries only with Horizon closed. Do not restore chats/models, delete evidence or re-run network scripts. Existing-directory guards prevent silent re-acquisition. No automatic rollback or cleanup occurs.
