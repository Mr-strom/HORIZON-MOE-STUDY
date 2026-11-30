# V1.9.3 — pinned native seam audit

7 November 2026. **Source audit completed; actual llama.cpp seam execution not demonstrated.** The isolated source build is incomplete. No model, checkpoint, SSD fixture or production inference execution occurred.

## Authority and acquisition

Installed release b12015 identifies llama.cpp commit `a34de8618b25dfc32ee43749db47d767a9f0a25d`, ggml 0.28.0. The V1.9.2A DLL/archive/header provenance evidence remains authoritative; no new DLL replaces it. All source links below are pinned to that full commit, not current master.

User-approved source/documentation batches:

| Batch | Body bytes actually accounted | Outcome |
|---|---:|---|
|Six seam source GETs, 3 MiB ceiling|589,513|Five files complete; 60-second deadline ended the batch before backend source body retrieval.|
|Backend source plus recursive repository tree, 1 MiB ceiling|1,048,576|Backend complete (112,363); tree response hit shared cap after 936,213 bytes and was discarded. This was a byte-cap failure.|
|Root plus four scoped directory trees, 2 MiB ceiling|463,578|Five responses complete; used only as file-name/size/Git-blob metadata.|
|Approved 380-file native source plan, 12 MiB ceiling|**Exact final count unavailable**|97 files saved and independently Git-hash/size verified; 283 missing. Saved newly fetched bytes establish only a **1,834,149-byte lower bound**.|

The last downloader progressed too slowly for its 30-minute deadline. The user approved conditional recovery only if clean accounting survived stopping it. Tool Ctrl+C terminated the owned Python process without executing its final receipt write; the interrupted terminal response-body count was lost. **Recovery was not executed, no further request was made, and the original cap was not reset.** The in-process cap was 12,582,912 bytes; do not substitute saved-file sizes for exact transfer accounting. Prior complete batch receipts total 2,101,667 bytes. No model endpoints were accessed.

Evidence: `artifacts/v1_9_3-seam-sources/receipts.json`, `v1_9_3-build-preflight/receipts.json`, `v1_9_3-scoped-tree/receipts.json`, `v1_9_3-source-plan.json`, and `v1_9_3-native/subset-audit.json`. The source plan contains 380 files/10,616,166 bytes; 18 were verified local copies, leaving 362 intended GETs/8,835,659 expected body bytes. A partial source tree is not buildable-source provenance for a new DLL. No complete-source receipt, patch receipt, native-build record or research DLL was produced.

## Concrete native call relationships

| Pinned source / symbol | Finding and required boundary |
|---|---|
|[src/models/olmoe.cpp](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/models/olmoe.cpp), `llm_build_olmoe`|Post-attention FFN RMS norm feeds `build_moe_ffn`, SILU, softmax gating, `norm_w=false`, native expert scale. Single-expert or generic normalized top-k math is not an equivalent replacement.|
|[src/llama-graph.cpp](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/llama-graph.cpp), `build_moe_ffn`|Router matmul → softmax over all experts → native `ggml_argsort_top_k` → gather original probabilities. Native selected order/ties remain authoritative. Optional architecture normalization/scaling follows. OLMoE does not renormalize selected probabilities here.|
|Same, `build_moe_cache_slots` / `build_lora_mm_id`|Final weights graph is expanded before slot lookup. Existing slots select `moe_cache->get_experts(w)` and indexed native matmul; this is the smallest candidate provider seam. Existing `llama_moe_cache` remains GPU/IGPU-oriented and is not enabled. LoRA/scales still require **original IDs**, separate from local slots.|
|Same native FFN/reduction|Native gate/up → fused SwiGLU → down → native gate weights → ordered expert views/additions. Preserve callbacks `ffn_moe_gate`, `ffn_moe_up`, `ffn_moe_swiglu`, `ffn_moe_down`, `ffn_moe_weighted`, `ffn_moe_out`.|
|[src/llama-graph.h](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/llama-graph.h), `llm_graph_params`, `llm_graph_context`, `llm_graph_result`|Private C++ ownership includes hparams, copied ubatch, scheduler/backend, adapters, callback/result. Result creates graph metadata with no_alloc=true. Do not fabricate these C++ structures through Rust FFI.|
|[src/llama-context.cpp](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/llama-context.cpp), `process_ubatch`|Reuse validates graph topology; rebuild resets result/scheduler, registers eval callback, builds and allocates graph, sets inputs, executes. Provider generation/source identity would need additional invalidation.|
|Same, `graph_compute`, `synchronize`, public `llama_synchronize`|Context uses scheduler async compute. Completion must be confirmed before changing bindings/freeing weights; success from an async submission alone is insufficient.|
|[ggml/src/ggml-backend.cpp](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/ggml/src/ggml-backend.cpp), scheduler evaluation|`callback_eval(t,true)` asks which tensors to observe. Scheduler evaluates a graph view and synchronizes its backend before `callback_eval(t,false)`. This is a real evaluated readback boundary, **not a general deferred-weight binding API**.|
|Same, callback error semantics|A false evaluated callback breaks the inner range loop; the function can still return `GGML_STATUS_SUCCESS`. Provider cancellation/error/complete-output state must be explicit and must suppress publication.|
|Same, `ggml_backend_sched_reset`|Clears mappings/allocation state; **reset itself is not a completion fence**. Synchronize separately before retiring contexts, weights or views.|
|[src/llama-model-loader.cpp](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/llama-model-loader.cpp), `init_mappings`, `load_all_data`; [src/llama-model.cpp](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/llama-model.cpp)|Normal loading assumes mapped/resident tensor backing. A graph-slot hook alone does not defer expert loading, remove host weight residency or establish the memory target.|

`dumpbin /exports runtimes/llama-b12015/llama.dll` evidence is retained in `artifacts/v1_9_3-llama-exports.txt`. No reviewed exported provider setter or usable exported `llm_graph_context::build_moe_ffn` seam exists. Exported private-looking graph-reserve functionality still requires a valid native context/model; it does not authorize guessed object layouts.

## Decision

The source supports a defensible **two-stage CPU graph extension**, not a ready-made public deferred expert provider. Add a default-null isolated C++ provider at the native slot-binding point, evaluate router prefix and synchronize, gather exact selected weights, then construct/evaluate the native FFN suffix. Force reconstruction while provider replay semantics are unproven. Keep original IDs for every identity-dependent branch.

This is a source-supported design hypothesis, **not demonstrated integration**. Complete, verified source and a compiled/tested seam are missing. No scheduler/loader/production code was patched. Cached source and existing ggml tests are sufficient to preserve the baseline, not to award native-seam PASS.
