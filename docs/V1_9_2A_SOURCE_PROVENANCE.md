# V1.9.2A — exact CPU source and runtime relationship

7 November 2026, Asia/Calcutta. Outcome **PASS for the public opaque CPU-backend workspace path**, not a claim of complete reproducible-build provenance or direct Rust cplan ABI verification. No production DLL/dependency/model/chat changes. [Validation](V1_9_2A_ABI_AND_WORKSPACE_VALIDATION.md), [decision](V1_9_2A_INTEGRATION_DECISION.md).

## Local artifact audit

Read AGENTS, V1.9.2 findings/decision, V1.9.1 graph/view reports, TEST_RESULTS, current cache/native bindings, root dependency/build profiles, historical download script, runtime file manifest and cached tag receipts. Scoped source/header inventory covered the project (excluding models/target/node_modules/retained SSD fixture) and the known Cargo source directory's ggml/llama/candle/llm package names; no corresponding local header/source package found. No broad filesystem scan or external installation modification.

Actual loaded paths (canonical project-local paths):

| File | Bytes | SHA-256 |
|---|---:|---|
|C:\Users\pkuma\projects\HORIZON\runtimes\llama-b12015\ggml-base.dll|827904|61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e|
|C:\Users\pkuma\projects\HORIZON\runtimes\llama-b12015\ggml-cpu-x64.dll|935936|ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228|

Windows file/product version/company fields are empty; they were not fabricated. Existing native API checks version **0.28.0**, commit **a34de8618**, tensor overhead368 before using the existing tensor prefix. PE evidence from installed dumpbin: machine8664/x64, PE32+,64-bit pointers, image version0.28, linker14.00. Imports include ggml-base.dll, libomp.dll and Windows C/C++ runtime libraries. This supports an MSVC-compatible x64/OpenMP build family, **not an exact cl.exe version, compiler flags or packing certificate**. The dumpbin tool's own version is not the runtime compiler version. No PDB, CMakeCache, compile_commands or complete runtime build recipe was found locally.

Archive `runtimes/llama-b12015-bin-win-cpu-x64.zip` SHA-256 rechecked as `f3a0097934526c7c937fbe33b8352ee305aa6605cceef1744427a84686edbc48`, matching the historical approved official b12015 asset record in scripts/download-approved-baseline.ps1. Read-only ZIP inspection confirms both installed DLLs exactly match their archive members; no extraction/replacement. The download script was **read, not executed** (it also references a model). Evidence: artifacts/v1_9_2a-local-dlls.json and archive-match.json. Historical cached GitHub tag API ties b12015 to `a34de8618b25dfc32ee43749db47d767a9f0a25d`. That relationship, recorded archive integrity, embedded commit and exact DLL hashes underpin source selection; not an independently reproduced/signed build.

## Separately approved source retrievals

No source existed locally for the required CPU implementation. Two explicit user-approved batches were executed by fixed bounded downloaders; no retries/redirects, weights, build-script execution or repository clone.

| Batch | Approved GETs | Shared cap | Actual body bytes |
|---|---|---:|---:|
|1|Official ggml commits/v0.28.0 API, v0.28.0 include/ggml.h, include/ggml-cpu.h, src/ggml-cpu/ggml-cpu.cpp|2097152|203421|
|2|Official v0.28.0 src/ggml-cpu/ggml-cpu.c; installed llama.cpp full commit ggml/include/ggml-cpu.h, include/ggml-backend.h, src/ggml-cpu/ggml-cpu.c, src/ggml-cpu/ggml-cpu.cpp|2097152|327595|
|**Total**|**9 source/API responses**||**531016**|

Batch1 resolves the user-specified standalone release to **facdc44a67da17df4433adcc468b424f48e9ded2**, committed28October2026. Batch2 pins the already-proven installed artifact's actual llama.cpp commit, not an unrelated snapshot. Artifacts/receipts: v1_9_2a-source-review and v1_9_2a-pinned-comparison. Receipts bind URLs/status/body counts/source hashes; downloaded text was not executed.

Primary URLs: [official release commit](https://github.com/ggml-org/ggml/commit/facdc44a67da17df4433adcc468b424f48e9ded2), [official CPU header](https://github.com/ggml-org/ggml/blob/v0.28.0/include/ggml-cpu.h), [installed-revision CPU header](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/ggml/include/ggml-cpu.h), [CPU C implementation](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/ggml/src/ggml-cpu/ggml-cpu.c), [CPU backend C++](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/ggml/src/ggml-cpu/ggml-cpu.cpp), [backend public API](https://github.com/ggml-org/llama.cpp/blob/a34de8618b25dfc32ee43749db47d767a9f0a25d/ggml/include/ggml-backend.h).

## Exact comparisons and ABI confidence

- Standalone and installed-revision CPU headers are byte-identical: SHA `316279e004cdeb8e6ef78599acb602bf79a8abdf897fed9fd1914808c1518c6e`.
- CPU backend C++ files byte-identical: `ccf382d3fbf126b5ddb5850a0a970656fb24e00587da4003419439277c91cd01`.
- CPU C implementations differ: standalone `97a3d16efc5bbb0417b78b9a689b32162b4e16392b044888645ecdcfec23cca1`, installed revision `e857ca9f6bf99d194a24c9d29dd58ae7fabd7b83f57fcadb792c9dd7de0f3db8`. General headers also differ. Therefore **version/tag equality alone is not used** to assert runtime/source identity.
- Source cplan definition and C function declarations recovered at the actual installed commit. Its layout is not duplicated or marshalled into Rust. Exact compiled sizeof/offset/packing was not independently probed; compiler flags remain unknown. That unresolved internal-struct claim is intentionally avoided.
- Chosen interface uses only extern-C opaque backend handles, pointers, int status/thread count, and a bool-returning pointer callback, on the already hash/version-pinned Windows x64 modules. Exact declarations, exports and matching CPU implementation were reviewed before new calls. Standard Win64 C ABI and simple argument types avoid cplan hidden-struct-return/packing ambiguity.
- No source upgrade/replacement, arbitrary DLL path or backend discovery. Existing API retains read-only deny-write/delete handles during load and validates module/context teardown. Full binary reproducibility, all optional macros and allocator behavior outside the fixed path remain unproven.

This is sufficient evidence for the narrow public backend call boundary, **not** a claim that every internal ABI assumption has been verified. The original direct-cplan/Rust approach remains unimplemented. A C shim was unnecessary; no native dependency or production DLL was rebuilt.
