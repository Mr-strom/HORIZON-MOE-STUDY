# V1.9.2A — PASS for bounded public CPU workspace reuse

7 November2026. **One decision: PASS.** Matching relevant CPU source and a narrow public opaque C ABI were established with the provenance qualifications in the audit. Reusable backend storage prevented per-evaluation graph-context growth in the tested synthetic path, preserved exact parity and lifetime safety. This is not approval to lift the cap or enable production/full-model inference.

## Required final answers

1. **Source recovery:** relevant CPU header/backend/C implementation recovered at installed llama.cpp commit a34de8618b25dfc32ee43749db47d767a9f0a25d, compared with official ggml v0.28.0/facdc44a67da17df4433adcc468b424f48e9ded2. Full build tree/configuration was not recovered.
2. **Relationship:** embedded version/commit, cached official artifact/tag records, reverified archive digest and byte-identical installed/archive DLL members, exact DLL hashes, pinned public declarations/exports. Not an independently reproduced/signed build.
3. **cplan ABI:** exact source definition recovered; compiled member layout/packing not independently probed. No Rust cplan is passed across FFI. The **chosen opaque backend ABI** is sufficiently supported by the pinned declarations/implementation and x64 binary evidence; unknown compiler flags do not require guessing internal struct layout.
4. **Execution:** public CPU backend workspace test ran safely, using native router/quantized expert graphs and retained leases. No production DLL replacement/shim/new dependency.
5. **Growth:** baseline50624bytes over14 evaluations; candidate0 graph-context bytes. Retained backend scratch still exists; this is not zero total allocation.
6. **Parity:**90 comparisons/157440 values exact per path; cross-mode primary arrays also equal.
7. **Cancellation/leases:** native abort, callback lifetime, provider shutdown and24leases through completion preserved/tested; no arbitrary native worker crash tested.
8. **Retain:** keep this opt-in fixture path. The benefit is stable graph-context usage and less forced reconstruction pressure; no proven latency gain or whole-process reduction. Keep the16-evaluation cap for both paths and retain convenience fallback.
9. **Integration readiness:** safe to proceed with a separately scoped **synthetic CPU provider-seam integration** using bounded copies, explicit route barrier, generations and either capped fallback or reviewed public backend. Not ready for automatic real sparse-model execution, source-authentication claims or4GiB compliance.
10. **V1.9.3:** implement/test the experimental CPU provider handoff at the pinned native llama.cpp graph seam with synthetic tensors, original route bits and explicit completion ownership. Prioritize that integration over further workspace tuning. Any source build/dependency/retrieval needs its own applicable approval. Do not download weights or replace production DLLs.

The existing GPU/IGPU-dependent llama_moe_cache remains unsuitable unchanged. Deferred expert loading, model/graph replay semantics, actual-dimension parity, resident non-expert/KV/physical-memory accounting and authenticated real tensor sources remain separate gates. Native graph_plan objects shallow-copy graphs in reviewed source; public graph_compute avoids retaining that unsafe ownership relationship by replanning per call.

## Changes and rollback

New optional `workspace-reuse` feature/bin and fixed runner, small public backend wrapper in boundary/workspace.rs, optional backend execution branch/teardown in the existing graph fixture, fixed context-delta samples (capacity16) and four tests. Backend mode private/explicit; default and old modes preserved. Two approved source fetchers and check-workspace-reuse.cmd added. New docs/artifacts and TEST_RESULTS updated; root dependencies unchanged.

Before/source.zip and before/bin under artifacts/v1_9_2a-before preserve prior research source/binaries.52protected hashes unchanged, including prior evidence/runtime/state/production/root manifests. Save newer work, then restore only matching optional research crate feature/runner/boundary changes if rolling back. Leave new unreferenced files and historical reports; do not restore chats/models/runtime or reuse exhausted network approvals. No V1.9.3 work begun.
