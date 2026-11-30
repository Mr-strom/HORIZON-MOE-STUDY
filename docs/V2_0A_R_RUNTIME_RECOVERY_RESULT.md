# V2.0A-R — Pinned Runtime Recovery and Native Execution Result

Date: 2026-11-09

## Verdict: PARTIAL — verified native vertical slice

The approved pinned source batch was retrieved and verified. A CPU-only static
llama.cpp runtime was built from the exact pinned source, linked into isolated
test executables, and executed. The experimental layer-aware provider hook ran
16 distinct native MoE FFN stages over synthetic weights, with resident versus
provider output parity, native route IDs and gate-weight bits preserved, and a
synthetic 32-logit argmax result.

This is **not** a complete 16-layer OLMoE transformer runner. It omits each
layer's attention, normalization, RoPE, KV state and full-model output tensor
geometry. The synthetic provider copies weights into local selected slots and
tracks lease lifetime with a test counter; it does not call Horizon's Rust
cache. No real weights, checkpoint data, or model inference were used.

## Approved source-transfer receipt

| Item | Verified result |
|---|---|
| Repository / pin | `ggml-org/llama.cpp`, `a34de8618b25dfc32ee43749db47d767a9f0a25d` |
| Frozen approval manifest SHA-256 | `708e3f1b077cd44329427f1947347027b0a45808dcf3d1e5e792a5543cfc65db` |
| Durable journal SHA-256 | `542de70667302d0eadc3470219530afaea76eab36f56c5135e11e6ac62bf3e52` |
| Requests | 266 GETs; 266 HTTP 200; zero redirects; zero retries |
| Response bodies | 6,816,604 bytes, under the 7,340,032-byte cap |
| Verified closure | 380 exact Git blobs, 10,616,166 source bytes |
| Model-weight requests | 0 |

The offline recheck is `python -B scripts/verify_v2_0a_r_source_receipt.py`.
Its receipt is `artifacts/v2_0a_r/source-transfer-verification.json`. The
assembled exact-pin source is under `artifacts/v2_0a_r/native/source-pinned/`;
the retrieval journal and frozen manifest remain under
`artifacts/v2_0a_r/source-recovery/`. Every retrieved file was length-checked
and Git-blob-checked before assembly, and all 380 assembled files were checked
again. The approved host was used only for the listed source paths.

## Native build and executable evidence

The isolated CMake harness is
`artifacts/v2_0a_r/native/runtime-harness/CMakeLists.txt`. It includes the
pinned `ggml/` and `src/` subprojects, with CPU enabled and GPU, RPC, tools,
examples, server, app, UI, network integrations and optional vendor code
disabled. The upstream root build unconditionally adds an unapproved `vendor/`
directory, which is absent from the approved 380-file source manifest. The
wrapper avoids that unrelated root target while building the pinned `llama`
and GGML libraries. It did not replace an installed DLL.

The provider overlay is isolated at
`artifacts/v2_0a_r/native/source-provider-fixed2/`, based on the 380-file
verified source tree. It adds a test-only provider interface to the native
graph and moves its optional pointer to the end of `llm_graph_params` to
preserve existing positional aggregate initialization. An earlier field
placement caused MSVC `C2440` errors in `llama-context.cpp`; the corrected
overlay compiled. The provider overlay is not part of the pinned upstream
commit and remains test-only.

Build and run commands:

```powershell
cmake -S artifacts/v2_0a_r/native/runtime-harness `
  -B artifacts/v2_0a_r/native/build-provider-fixed2 `
  -DHORIZON_LLAMA_SOURCE="$PWD/artifacts/v2_0a_r/native/source-provider-fixed2" `
  -G "Visual Studio 18 2026" -A x64

cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 `
  --config Release --target llama horizon_provider_hook_smoke horizon_runtime_smoke --parallel 2

artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_provider_hook_smoke.exe
artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_runtime_smoke.exe
```

Executable paths:

- `artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_provider_hook_smoke.exe`
- `artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_runtime_smoke.exe`
- Static runtime: `artifacts/v2_0a_r/native/build-provider-fixed2/src/Release/llama.lib`

The generic smoke called `llama_backend_init`, created a native ggml CPU
matrix graph, evaluated it through the CPU backend, synchronized, and checked
the output `17,39,23,53`. The provider smoke directly called the pinned
`llm_graph_context::build_moe_ffn` graph builder and evaluated it through the
pinned CPU backend. Both executables link the built pinned `llama` library.
No OLMoE `llama_model` was instantiated through the model loader.

## Synthetic provider experiment

The fixture uses 16 sequential `build_moe_ffn` calls, dimensions `D=16`,
`F=16`, 64 expert identities and top-8 routing. It creates different F32
router and gate/up/down weights for each layer on demand. Each stage adds a
native ggml residual operation, and passes its computed output to the next
stage. Even layers select original IDs 0–7; odd layers select 63–56 in native
top-k order. The provider validates the requested layer, projection tensor
identity and expert ID range, gathers the selected original experts into local
slots, and retains its mock lease count until synchronous CPU backend
completion. The test compares original IDs, gate-weight bit patterns and all
16 stage output values between resident and provider paths using exact F32
equality.

The final synthetic-only stage performs RMS normalization, a F32 `16 x 32`
output projection, computes 32 logits with native ggml CPU operations, and
uses deterministic first-index-on-tie argmax. It returned synthetic fixture
index `6`. This is not the checkpoint's vocabulary projection, Q6_K output
matrix, tokenizer token, or a model-generated token.

The final provider run is recorded in
`artifacts/v2_0a_r/native/final-provider-run.log`; the generic runtime run is
`artifacts/v2_0a_r/native/final-runtime-run.log`.

## Memory and timing

Observed for the final 16-stage process:

- Peak working set: 10,649,600 bytes.
- Current private bytes at the sample: 2,138,112 bytes; peak private bytes
  were not captured.
- `llm_graph_result` metadata buffer: 3,344,848 bytes per active graph.
- ggml allocator workspace samples: 2,080 bytes for a resident stage; 544
  bytes for the provider's router phase and 1,536 bytes for its candidate
  phase; 192 bytes per synthetic output graph.
- Full synthetic resident gate/up/down bank: 196,608 bytes.
- Gathered top-8 gate/up/down payload: 24,576 bytes per provider evaluation.
- Synthetic output matrix: 2,048 bytes; logits: 128 bytes.

These are tiny fixture component/process measurements, not evidence for the
384 MiB full-model plan, whole-system physical RAM, or the 4 GiB research
target. The native process did not load GGUF weights.

Measured wall times for the final commands:

| Activity | Elapsed |
|---|---:|
| Approved source GET batch | 195.65 s (266 responses; from durable batch receipt) |
| Final incremental native build | 6.70 s |
| 16-stage provider fixture | 0.15 s |
| Generic pinned CPU runtime smoke | 0.02 s |
| Offline source receipt verification | 0.72 s |
| V2.0A manifest + source seam checks | 3.04 s |
| V1.9.5D/E/F Python regressions | 2.15 s total test-body time; 6.01 s command wall time |
| Cache prototype + integration Rust tests | 33.06 s command wall time |
| Core/reliability Rust tests | 20.13 s command wall time |
| Frontend tests | 2.08 s |
| Frontend production build | 4.23 s |
| Static evaluator tests | 0.36 s |
| Rust formatting check | 1.33 s |
| Protected-file verification | 6.00 s |

The initial full pinned runtime compilation duration was not captured as a
separate durable stopwatch measurement; only the final incremental build time
above is exact. Remote transfer duration is network time, not local SSD I/O.

## Regression and preservation checks

- `python -B scripts/test_v2_0a_manifest.py`: 4 passed.
- `python -B scripts/test_v2_0a_r_native_seam.py`: 4 passed (source wiring
  only).
- `python -B scripts/test_v1_9_5d.py`, `test_v1_9_5e.py`,
  `test_v1_9_5f.py`: 14 + 20 + 26 passed.
- `cargo test --offline -p horizon-cache-prototype --features native-seam`:
  120 unit + 14 cache integration tests passed.
- `cargo test --offline -p horizon-core`: all runnable unit, integration,
  reliability and telemetry tests passed; approval-gated model/evaluation
  tests remained ignored.
- `npm test -- --run`: 6 passed.
- `npm run build`: passed.
- `python -B scripts/test_code_verification_static.py`: 6 passed; generated
  code was not executed.
- `cargo fmt --all -- --check`: passed.
- Protected SHA-256 baseline: 703 checked, 0 missing, 0 mismatches, recorded
  in `artifacts/v2_0a_r/protected-check.json`.

## Remaining boundary

This result does not provide the complete native OLMoE model-construction and
execution test. The new provider hook is a C++ test seam with a mock gather
provider, not a binding to Horizon's Rust cache or verified source loader. The
16-stage fixture is 16 native MoE FFN subgraphs; it does not execute the
attention/normalization/KV graph of any of the 16 transformer layers. Its
synthetic output projection is deliberately tiny F32 rather than the pinned
model's full vocabulary/Q6_K output matrix.

Therefore V2.0A-R is **PARTIAL — verified native vertical slice**, not
`RUNTIME READY` for end-to-end inference. The next blocker is an executable
model-construction boundary that can supply authentic per-layer model tensor
descriptors and attach the actual Horizon provider while preserving the pinned
loader, scheduler, KV and completion ownership. No model-weight retrieval or
real token experiment is authorized by this result.
