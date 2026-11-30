# V1.9.3R — offline source closure and retrieval gate

8 November 2026, Asia/Calcutta. **Recovery and native build completed.** The following initial preflight is preserved with its provisional counts; final compiler evidence and actual retrieval follow. No historical transfer allowance was reused or estimated.

## Pinned identity and smallest proposed target

Full commit `a34de8618b25dfc32ee43749db47d767a9f0a25d` comes from verified local V1.9.2A tag/API/archive/DLL provenance, not reconstructed hash characters. Official repository: `ggml-org/llama.cpp`. Existing base/CPU DLL hashes and embedded ggml0.28.0/a34de8618 remain the link authority; no production replacement or dependency upgrade.

The old380-file plan rebuilt all model implementations. The smaller proposal compiles the **actual pinned llama-graph.cpp**, plus its native support units `llama-hparams.cpp`, `llama-adapter.cpp`, `llama-impl.cpp`, `llama-batch.cpp`, `llama-moe-cache.cpp`, with function-level sections and linker dead stripping. Link public ggml operations to the existing verified CPU/base DLLs using locally generated import libraries. This does not reimplement native routing/FFN math or stub unresolved native symbols. Original GPU cache is never instantiated; unused native code may be removed by the linker. A link failure expands the *offline investigation*, not retrieval permission.

`artifacts/v1_9_3r/source-closure.json` records direct/transitive include edges, source sizes/Git blob IDs/local locations, original-missing identities and unused plan entries. Current proposal: **41 source/header files,36verified locally,5missing/58,649bytes;339old-plan entries unrelated**. Of the originally283missing, **10 appear in this provisional closure;5already recovered by exact Git-blob match from existing caches,5still missing**. This is a source-level proposal, not a claim of a final compiler/linker-minimal closure. Missing headers' own dependencies remain to be inspected.

Offline search was restricted to existing project source-review/native staging directories, known runtime bundle inventory and known Cargo registry package names. No matching ggml/llama Cargo source package or native source archive/import libraries were found. Existing runtime ZIP contains runtime binaries, not the missing source. Names alone are never accepted: each recovered file must match cached authoritative pinned-tree Git blob SHA1 **and byte length**. Old source and reports remain unchanged.

## Fresh five-header batch — explicitly approved and completed

Every URL is `https://raw.githubusercontent.com/ggml-org/llama.cpp/a34de8618b25dfc32ee43749db47d767a9f0a25d/` followed by:

| Exact suffix | Expected body bytes | Why required |
|---|---:|---|
|`ggml/include/ggml-alloc.h`|3,689|Public backend header dependency.|
|`ggml/include/ggml-cpp.h`|1,652|Native adapter/model ownership declarations.|
|`ggml/include/ggml-opt.h`|14,040|Public llama/context declarations.|
|`ggml/include/gguf.h`|11,355|Public llama/implementation declarations; no GGUF data read.|
|`ggml/src/ggml-impl.h`|27,913|Exact native graph layout/view definition.|
|**Total**|**58,649**|Headers only; no GPU implementation, model, repository clone or archive.|

- Five HTTPS GETs maximum; **65,536-byte fresh cumulative response-body cap**, no redirects/retries. Each request reserves its exact expected file length before connection/request. Total file response-body overhead expected0 beyond58,649. HTTP/TLS header/transport overhead is not this body counter and is not known exactly (roughly several KiB/request); no separate metadata/API request.
-180-second batch deadline,10-second socket timeout, one request at a time/shared TLS context, body read chunks≤8KiB. Status200, identity encoding and exact Content-Length required. Oversize/status/redirect mismatch rejected before body reads. No automatic successor batch on failure.
- Target `artifacts/v1_9_3r/source-headers/`; newly created only. Raw headers≤58,649bytes, one file buffer≤27,913bytes, journal≤512KiB, summary/metadata plus files≤1MiB total batch storage. No checkpoint cache; source retained as rollback/provenance evidence. Separate isolated native build artifacts will be scoped under project artifacts, no install or production DLL overwrite.
- Compare byte lengths and exact expected Git blob identifiers from the previously approved pinned tree. Save SHA256 as an additional local integrity receipt; TLS+Git tree provenance is not independently reproducible-build proof.
- Fixed downloader `scripts/fetch-v1_9_3r-headers.py`; does not run until explicit user approval. It refuses an existing output directory. No old incomplete source receipts are reset, estimated or used as new allowance.

## Durable accounting

`scripts/horizon_source_journal.py` appends a request reservation and fsyncs **before issuing network I/O**. Events record URL/revision/request ID/time, reserved maximum, response status/length/redirect location, progress, hash verification and completion. Every event is bounded and flushed. A missing final summary is harmless: replay charges every non-complete request its **full reservation**, even after a truncated terminal event. Incomplete actual consumption remains unknown, never reported as zero. Completed body bytes and conservative charges are separate. No retry/resume is automatic; journal creation is exclusive.

This protects against process interruption. It is not a proof against every storage-device/power-loss failure; if the durable reservation itself cannot be trusted, stop and require fresh approval. The earlier missing-receipt batch remains historically uncertain.

Offline mock tests **9passed** (reservation-before-network, uncertain/partial-tail charging, caps, redirects, oversized response, corruption, cancellation, no journal reset). The user explicitly approved this five-header batch. It completed five200responses, **58,649 actual body bytes**, all size/Git-blob checks passed; journal charge58,649, incomplete requests0. `source-headers/journal.jsonl` and `summary.json` preserve every reservation/progress/final event. No redirects/retries/extra requests. Old transfer uncertainty remains unchanged.

## Final compiler closure and build strategy

MSVC `/Zs /showIncludes` plus successful linking established **36 used upstream files**, including five origin C++ sources (graph, hparams, adapter, impl, model) and their required headers. **9 of the originally283missing files were needed:4recovered locally by pinned Git blob/length,5fetched in the approved batch.274were unnecessary for this target.** The cached `ggml-common.h` envelope entry and other provisional items were not needed by the final compiler closure. `compiler-closure.json` lists exact paths, lengths, Git IDs and system include directories; rootMIT LICENSE is retained separately for attribution.

The initial whole-translation-unit attempt compiled but failed to link73symbols from unrelated attention/loader/GPU branches plus unexported `ggml_graph_view`. Instead of downloading hundreds of files or inventing native symbol stubs, the final target compiles **15 actual pinned native graph methods**, native logger/LoRA lookup/precision-policy methods and complete hparams.cpp. A lexical extractor preserves original method bytes; an offline comparison verifies that only explicitly declared storage-hook edits differ. `native/method-receipts.json` and `method-verification.json` bind original lines/hashes to compiled methods. No independent router, softmax, matrix kernel, activation or reduction was implemented.

The expert-slot helper rejects the GPU cache in this CPU-only target. After the native router prefix finishes, it freezes exact evaluated original IDs and weights into new owned leaf tensors, clears graph edges (not tensors), then lets the **same native build_moe_ffn** construct its FFN suffix. This avoids the absent graph-view export and does not mutate live backing pointers. The production source/DLL is unchanged. Full `llm_build_olmoe` attention/KV/model-loader/llama_context scheduling is **not** linked or executed by this test.

Native imports are generated from the exact installed base/CPU DLL C exports, with original SHA256 checks; C++ private objects never cross the Rust boundary. No ggml-cplan Rust layout, new native kernel or dependency upgrade. Compiler includes: MSVC14.51.36231 and WindowsSDK10.0.26100.0 (actual cl tool path/version recorded; not a claim about the original runtime's compiler). The compiler and original ABI evidence remain separate.

Actual commands: `python -B scripts/prepare-v1_9_3r-closure.py`; separately approved `python -B scripts/fetch-v1_9_3r-headers.py`; rerun offline closure; `python -B scripts/prepare-v1_9_3r-native.py`; `python -B scripts/slice-v1_9_3r-native.py`; `scripts/build-v1_9_3r-native.cmd`; `python -B scripts/record-v1_9_3r-build.py`; `scripts/audit-v1_9_3r-includes.cmd`; `python -B scripts/verify-v1_9_3r-methods.py`. The native build uses `/std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7` and `/DLL /OPT:REF,NOICF`, actual fixed source/include/import paths in the checked-in CMD; no CMake/dependency scripts ran. DLL and source hashes are in `native/native-build.json`; known stale source/object/DLL timestamps are rejected when recording a build.

## Preservation

Before edits: `artifacts/v1_9_3r-before/research-source.zip` and copied52-file protected manifest. Prior binaries/evidence/rollback artifacts retained. Qwen, saved state, retained1MiBfile and model files untouched. Build plans remain CPU-only, synthetic and capped16evaluations/48MiB. Exact native compiler include/link closure and allocation behavior must be validated after source recovery; no model execution is needed.
