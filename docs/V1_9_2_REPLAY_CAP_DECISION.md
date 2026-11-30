# V1.9.2 — BLOCKED; preserve the reconstruction fallback

7 November 2026. The installed DLL exports planning and compute interfaces, but their matching CPU header/implementation and cplan ABI are absent locally. Network is prohibited in this milestone. **Safe reusable work storage cannot be established within the current evidence.** Do not label the runtime itself unsupported; do not claim a reusable candidate passed.

The unchanged16-evaluation cap remains checked before the native call. Graph rebind/clear/re-expansion does not reset it. Exhaustion fails safely; destroy the completed context, then construct a new one. Never call ggml_reset on a live graph, mutate native tensor data pointers or release leases while CPU work is active. Provider shutdown still requires explicit caller cancellation to suppress a result, separate from owned-byte lifetime.

No source/test implementation was changed. Only these two documents, TEST_RESULTS and bounded diagnostic/baseline/test artifacts are new. Existing Qwen, cache algorithms, graph-boundary code, dependencies, chats, model files and runtime DLLs remain untouched. Before rebuilding, prior source/check script and debug binaries were preserved in artifacts/v1_9_2-before. Protected hashes are recorded for final comparison. No downloads or new code-execution feature.

## Final decisions

1. **Installed support:** relevant exports exist; safe cplan/workspace use is **unverified**, not proved absent.
2. **Eliminated growth:**0; baseline remains3,616 context bytes/evaluation in the fixed tested graph. Binary inspection implicates the wrapper's context-owned new-buffer call; exact payload/overhead split is unknown.
3. **Parity:** unchanged baseline90 comparisons/157,440 values bit-exact, error0; no candidate comparison.
4. **Changed routes/replay:** passed existing native reference/provider tests under the cap. No reusable-plan graph compatibility claim.
5. **Cancellation/leases:** existing tested behavior preserved; no new plan abort/threadpool or failure behavior verified.
6. **Memory:** unchanged41,684,992-byte component plan below48MiB; additional candidate workspace0. Actual whole-process memory remains unknown.
7. **Retain:** keep the known-good reconstruction fallback. There is no implemented optimization to retain or roll back.
8. **Smallest V1.9.3 modification:** after obtaining exact pinned CPU declarations/implementation locally or by a separately authorized source review, add only the reviewed reusable-plan/work-buffer binding and a fixed synthetic parity/lifetime/flat-context-growth test. Preserve the cap regardless. Then prioritize connecting the real CPU provider at the native model-graph seam rather than extending synthetic microbenchmarks.

The new evidence is a concrete ABI blocker plus installed-binary allocation-path inspection, not a claimed performance improvement. No V1.9.3 source work, network request, model run or full-model integration has begun. If that prerequisite cannot be supplied, continue using reconstruction without silently changing the safety policy.

Rollback: no runtime/source rollback needed. Before/source.zip and before/bin preserve pre-check sources/binaries; save newer work before deliberately restoring a particular binary. Do not restore chats/models/runtime or delete historical evidence. New documentation can remain as a record of the gate. No automatic recovery reads or exhausted approvals reused.
