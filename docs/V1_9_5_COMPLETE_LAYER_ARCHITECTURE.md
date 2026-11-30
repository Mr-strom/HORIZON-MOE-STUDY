# V1.9.5 — complete OLMoE layer architecture audit

8 November 2026, Asia/Calcutta. **CONDITIONAL.** Architecture and descriptor evidence support a small layer-0 experiment. The attention/KV/scheduler extension has not been compiled or executed, so this is not yet READY FOR GATE A. No network request, checkpoint payload read, native evaluation or dependency change occurred in V1.9.5. Earlier weight-read approvals are exhausted.

## Exact implementation authority

Native pin: `ggml-org/llama.cpp` **a34de8618b25dfc32ee43749db47d767a9f0a25d**, matching the installed ggml 0.28.0/b12015 provenance. The offline audit checked cached files against the previously verified pinned Git tree's blob IDs and lengths, then recorded local SHA256. **21 of 22 targeted files matched.** This is a documentary dependency audit, not a compiler/linker closure or reproducible-build proof.

The cached `artifacts/v1_8_5-source-review/olmoe.cpp` matches `src/models/olmoe.cpp`, Git blob `f447838216d000e0e597170dd522a06137204547`, SHA256 `738ff3789f79f20c1ec8a1610f01d1677b7014581230e454d002eab1cc1637dd`. The original cached `llama-graph.cpp` matches blob `43eb46efb2db53f47f352181046d7965fb2ee2df`. The provider-edited V1.9.3R graph copy is intentionally different and was **not** used as an unmodified upstream authority. Verified paths/hashes: `artifacts/v1_9_5/source-audit.json`.

Primary source links identify the fixed code; no fresh web retrieval was made:

- [OLMoE layer constructor](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/models/olmoe.cpp).
- [Native graph helpers](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/llama-graph.cpp).
- [KV implementation](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/llama-kv-cache.cpp).
- [Model defaults and RoPE architecture mapping](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/llama-model.cpp).
- [Scheduler implementation](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/ggml/src/ggml-backend.cpp) and [public ownership rules](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/ggml/include/ggml-backend.h).

## Verified layer order

The checkpoint declares D=2048, FFN width=1024, 16 layers, 16 query heads, 16 KV heads, 64 experts/top-8 and training context 4096. There is no grouped-query head reduction: head width is 128. Metadata RMS epsilon is the stored F32 value `9.999999747378752e-06`. Source defaults supply absent optional fields; these must be copied deliberately into the future harness rather than left as zero-initialized C++ parameters.

| Order | Actual pinned operation | Relevant precision/layout |
|---|---|---|
|1|Save layer input `x` as attention residual; RMS-normalize, then multiply `attn_norm.weight`.|F32 activation, epsilon above, normalization over D=2048. No norm bias.|
|2|Separate native Q, K, V matrix projections, `build_qkv(..., reshape=false)`.|Q/K Q4_K, V Q6_K in this layer; F32 projection outputs `[2048,1]`. Native kernels may quantize activation operands internally; do not replace their accumulation rules.|
|3|RMS-normalize Q and K, each with its own learned `[2048]` scale.|**Across the flattened 2048-dimensional projection before head reshape**, not an invented independent 128-value normalization per head.|
|4|Reshape Q/K/V to `[128,16,1]`; apply native `ggml_rope_ext` to Q and K.|OLMoE maps to **NEOX** RoPE pairing; n_rot=128, base=10000, scale=1, scaling type NONE, resolved extension factor0, attention factor1, beta_fast32/beta_slow1. Native position tensor, original context=4096. V is not rotated.|
|5|Native cached attention: expand Q,V,K dependencies, store post-RoPE K and projected V into KV, then obtain native K/V views.|Proposed F16 K/V storage explicitly rounds F32 projected values. Non-flash V uses the native transposed storage/indexing branch.|
|6|Native QK matmul, F32 accumulation, causal masked softmax with scale `1/sqrtf(128)`, native V×probabilities, recombine heads.|Flash attention disabled. No ALiBi, sinks, attention soft-cap, sliding window or attention bias for this supported profile. Do not bypass this graph because only one key is visible.|
|7|Native `attn_output.weight` projection.|Q4_K weights, F32 result `[2048,1]`.|
|8|`r = attention_output + x`.|First native residual addition.|
|9|RMS-normalize `r`, multiply `ffn_norm.weight` to obtain `z`.|F32. **This z, not V1.9.4's synthetic MoE input, drives routing.**|
|10|Real router F32 matmul; full 64-way softmax; native top-8 ordering; gather original probabilities.|No selected-weight renormalization; no pre-FFN weighting. The source's default expert scale 0 means “no extra scale operation” (the builder skips both scale 0 and 1), not zero output. No tie rule is invented.|
|11|Selected native gate/up Q4_K → fused SwiGLU → down Q6_K → original gate-weight multiplication → ordered expert-view/add reduction.|Same mixed formats for any original expert in layer 0. Provider may change storage slots only.|
|12|`y = mixture + r`; native control-vector application with a valid empty/no-op adapter.|F32 final layer output. A null control-vector pointer must not replace the native object.|

The architecture's final output normalization and vocabulary projection follow the **whole 16-layer stack** and are outside this single-layer experiment. Do not add `output_norm.weight` at layer 0 or request the vocabulary output matrix. The last-layer output-row selection branch must not be enabled by pretending the checkpoint has one layer; retain the original 16-layer hparams and stop explicitly after layer 0.

## Inputs and KV plan

**Case A, plan only:** the deterministic 2048-F32 hidden state used previously, but now at the layer input before attention normalization. Its newly computed route is unknown. This does not reproduce actual token activations.

**Case B, preferred first future request:** explicit token ID **50279**, recorded as both BOS/EOS in the existing metadata. `add_bos_token=false` remains respected: this is an explicitly selected lookup, not an automatically prepended token or a claim about its redacted token string. Retrieve only its 1152-byte Q4_K row, decode through native `ggml_get_rows` in a checked single-row bank (original ID 50279 → local row 0), then supply the resulting F32 embedding as layer input. Source row identity remains recorded separately. No tokenization, chat template, prompt encoding or full vocabulary table is required. This checks one real embedding-derived input, not the stock full-table tokenizer path. Both reference and candidate receive identical decoded F32 bits. The native graph supports an embedding-input path, but its full branch-selection construction must not accidentally evaluate the missing full embedding table.

Proposed first case: one token, sequence 0, position 0, one stream, initially empty KV. Use native `llama_kv_cache` with the original 16-layer hparams and a layer filter selecting only layer 0; F16 K and V, `v_trans=true`, offload=false, unified=true, capacity **256 cells**. The native cache's initial visible extent is padded to 256, not one. Its payload is **2,097,152 bytes**. After native slot assignment/apply, slot 0 belongs to seq0/pos0; the F32 mask contains 0 for that position and negative infinity for the other empty cells. Fill it through native input/cache methods; do not fabricate a hand-written alternative mask as the authoritative path. Zero-initialize padding with the native buffer lifecycle.

Use real `init_batch`/ubatch slot assignment and `apply` semantics, not the graph-measurement dummy `init_full` context as if it contained a decoded token. `apply()` updates cell bookkeeping before setting inputs; actual graph `cpy_k`/`cpy_v` performs the numeric stores. On cancellation discard this isolated request's KV; no partial state is committed for replay. Reference and candidate each start from separate freshly empty KV and are run sequentially.

Position 0 makes RoPE a degenerate identity; a single valid key makes attention softmax degenerate. Stage capture is still required, but this case does **not** establish nonzero-position rotation, multi-token masking, prior KV reads, shifting, context limits or sequence isolation. Longer-context tests require later scope, not automatic expansion.

## Native boundary and specific gaps

The previous compiled seam contains MoE helpers, not complete native attention/KV execution. A future test-only target must compile the pinned layer body through the second residual, native norm/QKV/attention helpers, actual KV storage/inputs and CPU scheduler. Keep the production DLL and prior fixture unchanged; no generic standalone ggml simulation may be called a complete native layer.

One concrete source gap: **`src/models/models.h`**, expected 126,257 bytes, Git blob `9a8602b9c4d66af6b1fe4e2c7878c8929c83b7ce`, is unavailable in the known verified caches. It is directly included by `olmoe.cpp`; the ordinary architecture translation unit cannot compile from the audited set. A future reduced native-method extraction could avoid that header, but must preserve the exact layer body with an independent source comparison and demonstrate the final link closure. Neither strategy was implemented here. No fresh source request is authorized.

Additional blockers: no compiled CPU scheduler+KV ownership test for the extended graph; no tested bounded reservation/work-buffer plan for attention; no validated cross-barrier residual/KV snapshots. `sched` and `mctx` were safely absent from the earlier FFN-only harness but cannot remain null in this cached-attention path.

The smallest next work is a **native attention/KV/source-closure preflight**, not another cache-policy or matrix microbenchmark. See [reference/approval gates](V1_9_5_REFERENCE_AND_APPROVAL_GATES.md) for the exact execution conditions. No full-layer execution or weight retrieval follows from this document.
