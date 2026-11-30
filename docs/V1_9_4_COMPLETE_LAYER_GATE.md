# V1.9.4 — completion and transformer-layer gate

8 November 2026. **Final verdict: PASS for claim A only.** Gate A and Gate B separately approved/completed. Real learned F32 router selected[16,41,9,20,61,38,5,35]; eight learned Q4_K/Q6_K FFNs and native weighted reduction matched the selected-resident reference bit-exact. Input activations were synthetic. No complete layer/model/token executed.

| Claim | Status |
|---|---|
|A.Real learned router +eight selected learned FFNs +reduction|**PASS for supplied pinned weights and deterministic synthetic activation.**|
|B.Complete transformer layer|Not executed or authorized.|
|C.Full model|Not executed or authorized.|
|D.First token|Not generated or authorized.|

Final evidence:6learned-stage comparisons/59,392values exact, original router/logit/gate bits preserved;1024leases through completion,0live native/outstanding work. These actual results, not prior synthetic counts, support the narrow PASS. Reference/candidate share native source/kernels, so independent model correctness/authenticity is not claimed.

A future complete-layer milestone separately requires real attention Q/K/V/output weights, native normalization parameters and epsilon, original residual/norm ordering, rotary/position semantics, KV allocation/state/positions, inputs from actual prior model execution, native llama_context/scheduler integration, reference validation and a complete memory/transfer/storage plan. Synthetic MoE input is not a real hidden state. This milestone adds none of those features and must not start them automatically.

Preparation files are separate `native-router/real_router.cpp`, fixed CPU router build/record scripts, metadata-only plan/range calculator, durable one-range transport/approval runner, fixed child and offline tests. Existing V1.9.3R fixture source/header/DLL/output hashes are protected in `artifacts/v1_9_4-before/additional-protected.json`; existing52-file manifest retained. To roll back, leave historical data intact and exclude the new unreferenced scripts/target; no production source rollback is necessary. Never rerun an approval driver against existing output evidence or assume an old allowance remains available.

Both approvals are exhausted after successful reads. **Next recommendation: prepare a single complete-layer reference/ownership/memory and exact-transfer plan, without executing it.** Attention/norm/residual/RoPE/KV/scheduler and real hidden-state sources remain missing. Any new source/weight request, expanded memory workload or layer/model experiment needs its own scope and applicable approval. Stop after V1.9.4; no complete-layer inference follows automatically.

Rollback: production needs no rollback. Save newer work and remove only the optional `real-moe-study` feature/bin declaration to exclude the new worker; leave existing flags intact. New `src/research/real_moe.rs`, `src/bin/real_moe.rs`, `native-router/real_router.cpp`/`real_moe.cpp` and scripts are isolated. Keep all original/new receipts, metadata, learned output reports, binaries and prior rollback directories. Do not delete or restore chats, Qwen/runtime/model files or rewrite original experiment evidence. Historic proposal approval fields are superseded by the recorded explicit user approvals, never reusable authorization.
