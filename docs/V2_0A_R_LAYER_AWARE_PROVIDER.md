# V2.0A-R — Layer-aware provider seam

## Continuation source audit (2026-11-09)

The full pinned commit is `a34de8618b25dfc32ee43749db47d767a9f0a25d`.
Hash-checking known local artifact roots against the 380-file manifest found
114 exact files and 266 missing files; no present file failed its Git blob
check. The local source does include the previously overlooked model-loader,
model, context, and OLMoE graph sources. Those sources and the layer-aware
provider object are genuine pinned components, but they do not form a complete
GGML/CMake/runtime closure for model construction and CPU execution.

Audit command: `python -B scripts/audit_v2_0a_r_source_closure.py`.
No network or model-weight request was made. See
`V2_0A_R_SOURCE_CLOSURE_RECOVERY.md` and
`artifacts/v2_0a_r/source-closure-local-audit.json`.

## Result

The isolated provider interface now carries the native layer index at both MoE staging and expert-bank lookup. The pinned graph source passes `il` from each `build_moe_ffn` call to the provider and passes the same layer index to every indexed gate, up, and down projection binding. Graph reuse is disabled while this stateful provider is attached.

This is a compiled interface seam, **not a completed cache provider**. The experiment does not yet enforce the full key `(model revision, layer, original expert, projection, tensor descriptor, slot generation)` at a native lease boundary. The Rust cache already has a layer component in `ExpertId`, and existing cache tests cover layer identity, but the new C++ seam has not been connected to those leases.

## Pinned implementation and changes

- Source pin: llama.cpp commit `a34de8618b25dfc32ee43749db47d767a9f0a25d`.
- Local source evidence: `artifacts/v1_9_5a/native/build-inputs.json` records the same pin and hashes for the original graph, model, and OLMoE source files.
- Isolated generated source: `artifacts/v2_0a_r/native/source/`.
- Preparation script: `scripts/prepare_v2_0a_r.py`.
- The patch changes only the copied experimental source. It does not replace or modify the pinned source tree, installed DLLs, or Qwen.

The interface uses an explicit `layer_id` argument on `stage(...)` and `experts(...)`. The OLMoE graph supplies the loop variable `il`; no layer-zero default is used by those calls. The provider must still reject IDs outside 0–15, preserve original routed expert IDs 0–63, associate projection identity with the tensor descriptor, and check slot generations before publication. Those enforcement behaviors are not implemented in this milestone.

## Build evidence

Using the installed Visual Studio 2026 x64 compiler and local pinned headers:

- Patched `llama-graph.cpp` compiled to `artifacts/v2_0a_r/native/obj/llama-graph.obj` (1,915,990 bytes).
- Pinned `models/olmoe.cpp` compiled to `artifacts/v2_0a_r/native/obj/olmoe.obj` (61,402 bytes).
- The graph compile emitted one existing conversion warning in `llm_graph_input_out_ids`; no compile errors remained.
- `scripts/test_v2_0a_r_native_seam.py`: 4 source-wiring checks passed.

These object files are not linked into a library or executable. The source checks prove the `il` plumbing is present; they do not prove cross-layer provider execution or lease ownership.

## Limitation

The locally verified source bundle contains the graph and OLMoE implementation plus a limited set of runtime translation units. It does not contain a complete pinned llama.cpp build tree or a built llama runtime library. The available native libraries are ggml CPU/base libraries, not llama model/context/loader/sampler libraries. The pre-existing V1.9.5F DLL is a MoE fixture built from extracted graph methods and does not execute `llama_model_olmoe::graph` across layers. Reusing it would not satisfy V2.0A-R.

Therefore no native provider instance, two-layer graph, per-layer KV, or complete layer transition was executed. The layer-aware native cache provider remains a boundary proposal with compilable call sites.

## Rollback

The production source and binaries were not changed. The experimental additions are `scripts/prepare_v2_0a_r.py`, `scripts/test_v2_0a_r_native_seam.py`, and `artifacts/v2_0a_r/native/`. Retain them as evidence or remove only this V2.0A-R experiment directory and scripts; do not alter earlier artifacts.

## Executed provider-hook slice

The approved source recovery enabled a linked test-only C++ provider hook.
The hook receives the original layer ID for `stage` and each expert projection
binding, validates layer/projection identity, gathers the exact native top-8
expert IDs into temporary CPU slots, and retains a bounded mock lease count
through backend synchronization. Across 16 synthetic MoE FFN stages, route
IDs, gate-weight bits and outputs matched the resident native reference
exactly. This provider remains a C++ fixture; it is not wired to the Rust
Horizon cache, source verifier or production worker. See
`V2_0A_R_RUNTIME_RECOVERY_RESULT.md`.
