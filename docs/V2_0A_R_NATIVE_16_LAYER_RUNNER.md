# V2.0A-R — Native 16-layer runner

## Verdict: BLOCKED — no runner executable

No executable was built that evaluates the pinned 16-layer OLMoE graph. The requested runner is not complete, and this report does not count the V1.9.5F layer-zero fixture or a loop around it as a 16-layer runner.

## What was verified

The exact locally pinned `llama_model_olmoe::graph` implementation was inspected and its copied, layer-aware version compiled as a C++ object. The implementation contains the authentic 0..15 loop, applies each layer's own attention/norm/router/FFN tensors and passes the updated `inpL` into the next iteration. It also builds final normalization and the distinct `model.output` projection. Compiling this graph translation unit validates its declarations and function bodies against the pinned headers; it does not execute them.

The provider hook change compiles at the actual `llm_graph_context::build_moe_cache_slots` and `build_lora_mm_id` sites. Four structural checks verify the layer index reaches staging and all four expert projection branches (fused gate-up, separate up, gate, and down). The OLMoE model graph translation unit also compiles.

## Why execution stopped

The local verified source closure is not a complete llama.cpp runtime build. It contains 13 C++ translation units under the cached `src` tree, including `llama-graph.cpp`, `llama-model.cpp`, and `models/olmoe.cpp`, but lacks the complete build root/configuration and runtime closure. In particular, the cached set has no model-loader implementation translation unit, no complete model/context orchestration library, and no linked llama runtime artifact. Available compiled libraries are ggml base and CPU backend libraries. The earlier synthetic attention executable explicitly forbids its model loader and whole-model path, while the V1.9.5F DLL links extracted MoE methods only.

Without a matching pinned runtime and executable test harness, directly constructing the full model graph would require inventing or bypassing model initialization, scheduler, memory-context, and output-head ownership. That would not be a defensible native integration test. No ABI was guessed and no alternate graph math was introduced.

## Counts and outputs

- Full native model layers executed: **0**.
- Distinct layer transitions executed: **0**.
- Final normalization/output projection/logits executed: **0**.
- Synthetic output token selected: **none**.
- Compiled native objects: patched graph object and pinned OLMoE graph object, listed in `V2_0A_R_LAYER_AWARE_PROVIDER.md`.
- Native model runner executable: **not produced**.

## Native compile commands

These commands compiled the two native translation units; neither command linked an executable:

```powershell
cmd.exe /d /s /c 'call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul && cl /nologo /std:c++17 /EHsc /MD /c artifacts\v2_0a_r\native\source\llama-graph.cpp /Foartifacts\v2_0a_r\native\obj\llama-graph.obj /Iartifacts\v2_0a_r\native\source\src /Iartifacts\v2_0a_r\native\source /Iartifacts\v1_9_5a\native\source\include /Iartifacts\v1_9_5a\native\source\ggml\include /Iartifacts\v1_9_5a\native\source\ggml\src /Iartifacts\v1_9_5a\native\source\ggml\src\ggml-cpu'
```

```powershell
cmd.exe /d /s /c 'call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul && cl /nologo /std:c++17 /EHsc /MD /c artifacts\v2_0a_r\native\source\models\olmoe.cpp /Foartifacts\v2_0a_r\native\obj\olmoe.obj /Iartifacts\v2_0a_r\native\source\src /Iartifacts\v2_0a_r\native\source\models /Iartifacts\v2_0a_r\native\source /Iartifacts\v1_9_5a\native\source\include /Iartifacts\v1_9_5a\native\source\ggml\include /Iartifacts\v1_9_5a\native\source\ggml\src /Iartifacts\v1_9_5a\native\source\ggml\src\ggml-cpu'
```

## Smallest next engineering step

Recover or assemble an already-authorized, exact-revision llama.cpp CPU build closure locally, including its actual model loader/context/runtime implementation and build configuration, then build a test-only target that instantiates `llama_model_olmoe::graph` with bounded synthetic tensors. This must precede the two-layer test. No source download is authorized by V2.0A-R, so if the local closure cannot be completed offline, a separate source-retrieval approval would be needed.

## Continuation audit (2026-11-09)

The earlier inventory was incomplete: local staged pinned sources do include
`src/llama-model-loader.cpp`, `src/llama-context.cpp`, and
`src/llama-model.cpp`. These files, plus the OLMoE graph/model implementation,
match the exact pinned Git blob manifest. The runtime blocker remains: the
local hash audit found 114/380 manifest files (3,799,562 bytes), with 266
(6,816,604 bytes) absent and no mismatches among present files. Missing
critical files include `ggml/CMakeLists.txt` and `ggml/src/ggml.c`; substantial
GGML CPU, CMake and model closure is also absent. There is no complete
linkable llama model runtime locally.

Audit: `python -B scripts/audit_v2_0a_r_source_closure.py`. Exact results and
missing paths: `artifacts/v2_0a_r/source-closure-local-audit.json`. No network
access was made. The consolidated source-only request is in
`V2_0A_R_SOURCE_CLOSURE_RECOVERY.md`.

## Continuation execution update

The exact approved 266-file source closure is now present and reverified.
The pinned `llama` static runtime was built in an isolated CPU-only harness.
The `horizon_provider_hook_smoke.exe` executed 16 native MoE FFN subgraphs in
sequence and passed resident-versus-provider parity. It did **not** execute
16 full OLMoE transformer layers: attention, KV, normalization and the
checkpoint-shaped output projection remain absent. Full results and exact
commands are in `V2_0A_R_RUNTIME_RECOVERY_RESULT.md`.
