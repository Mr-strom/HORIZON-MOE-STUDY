# V1.9.5 — layer-0 non-expert descriptor plan

8 November 2026. Descriptor-only calculations. **Zero new checkpoint bytes read.** Existing V1.8.3 redacted GGUF JSON is the source, not a current README or file-recipe guess. Parser and native metadata agreement are historical V1.8.3 evidence; no native parser was invoked on a new checkpoint now.

Checkpoint: `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision **e26cdcd7368f20a8d5eb5926e07242ac69844819**, `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`, 4,213,512,736 bytes. Metadata SHA256 **e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8**, GGUF v3, 195 tensors/39 fields, data base **1,782,304**, default alignment32. The offline planner checks all tensor spans for uniqueness, checked arithmetic, supported block geometry, non-overlap, strides, alignment and final file extent before deriving ranges.

The following **nine tensors are all required**, including Q/K norms. Every range is inclusive and on the same pinned URL in the [transfer plan](V1_9_5_LAYER_MEMORY_AND_TRANSFER_PLAN.md). No payload is available through a retained verified local source. Prior router data was intentionally not persisted; hashes/output traces cannot reconstruct its weights.

| Exact tensor name | Type | Dimensions | Relative offset | Absolute start–end | Bytes |
|---|---|---|---:|---|---:|
|`blk.0.attn_norm.weight`|F32|[2048]|144836608|146618912–146627103|8192|
|`blk.0.attn_q.weight`|Q4_K|[2048,2048]|147204096|148986400–151345695|2359296|
|`blk.0.attn_k.weight`|Q4_K|[2048,2048]|142469120|144251424–146610719|2359296|
|`blk.0.attn_v.weight`|Q6_K|[2048,2048]|149571584|151353888–154794527|3440640|
|`blk.0.attn_q_norm.weight`|F32|[2048]|149563392|151345696–151353887|8192|
|`blk.0.attn_k_norm.weight`|F32|[2048]|144828416|146610720–146618911|8192|
|`blk.0.attn_output.weight`|Q4_K|[2048,2048]|144844800|146627104–148986399|2359296|
|`blk.0.ffn_norm.weight`|F32|[2048]|339134464|340916768–340924959|8192|
|`blk.0.ffn_gate_inp.weight`|F32|[2048,64]|338610176|340392480–340916767|524288|
|**Total**|||||**11,075,584**|

Byte strides `nb[0..3]`:

| Shape/type | Strides | Block properties |
|---|---|---|
|F32 `[2048]`|[4,8192,8192,8192]|1 value /4bytes|
|F32 router `[2048,64]`|[4,8192,524288,524288]|1 /4|
|Q4_K `[2048,2048]`|[144,1152,2359296,2359296]|256 /144;8 blocks/row;16,384 blocks/tensor|
|Q6_K `[2048,2048]`|[210,1680,3440640,3440640]|256 /210;8 blocks/row;16,384 blocks/tensor|

Source tensor starts and ends-as-half-open boundaries satisfy the supported 32-byte layout. Q6_K's 210-byte individual blocks and 1680-byte rows are **not each 32-byte aligned**. Native destination alignment and `ggml_row_size`/`ggml_nbytes` must be checked independently before any future compute. Contiguity and expected byte counts do not validate finite quantization scales or authenticate unread weights.

## Case B: one actual embedding row

Full source `token_embd.weight`: Q4_K `[2048,50304]`, strides `[144,1152,57950208,57950208]`, relative84,518,912; absolute **86,301,216–144,251,423**, size57,950,208. This entire tensor is **not** proposed for retrieval.

Explicit token **50279** selects relative-to-tensor offset `50279×1152 = 57,921,408`. Absolute range **144,222,624–144,223,775**, exactly **1,152 bytes /8 complete Q4_K blocks**. GGUF-data-relative row offset142,440,320. Source range ends inside the embedding tensor; it neither reaches the attention K tensor nor overlaps another proposed read. No real token string is inferred from the redacted tokenizer array.

The local one-row bank is `[2048,1]`, native row index0; original token ID50279 remains explicit metadata. Planned native get-rows decoding creates a2048-element F32 input (8192bytes). It must preserve packed scales and quantization metadata and never reinterpret Q4_K bytes as F32. This does not verify the full-table embedding input branch or tokenizer. Case A instead supplies synthetic F32 input and requests no row. Cases must not be reported interchangeably.

Case B prefix transfer total **11,076,736 bytes /10 separate regions**. Case A would be11,075,584/9. The preferred first plan is **Case B only**, keeping the scope to one actual embedding-derived activation; Case A is documented as a distinct later comparison, not automatically an extra request/run.

## Excluded tensors and support boundaries

All three layer-0 expert stacks are excluded from Gate A. Gate B must use **new evaluated original IDs after attention and post-attention norm**, not V1.9.4's expert list. Each dynamically chosen expert requires three separate regions: gate/up Q4_K `[2048,1024]` (1,179,648bytes each), down Q6_K `[1024,2048]` (1,720,320bytes). Eight choices total32,636,928bytes regardless of their IDs; **their exact ranges are unknown until routing**.

No extra bias, fused QKV, shared expert, learned RoPE tensor, ALiBi tensor or attention sink is present/needed for this supported inventory. Native defaults and no-adapter configuration are still required. `output_norm.weight`, vocabulary `output.weight`, other15layer weights and full embedding table are not necessary for an isolated layer-0 output and must not be added to the retrieval plan.

Existing ggml CPU execution has verified Q4_K/Q6_K indexed FFN matmuls and F32 routing. Public native code provides ordinary matmul, RMS norm, get-rows, RoPE, KV set-rows, masked softmax and attention products. Their **complete pinned attention graph and F16 KV combination have not been linked/executed in Horizon's isolated target**. “Available API/source” is not a successful full-layer support test.

Machine-readable plan: `artifacts/v1_9_5/layer-plan.json`. `scripts/plan_v1_9_5_layer.py` is offline-only; it accepts no arbitrary model path, does not fetch URLs and does not create payload leases. Expected payload digests remain **unknown**, never synthesized from metadata. Twelve planning tests include absent Q norm, overlap, wrong source pin, type/stride/block mismatch and overflow. Existing independent metadata-reader tests remain separate evidence.
