# V1.9.5E — actual Gate Amemory and future Gate Bplan

9 November 2026, Asia/Calcutta. **PASS — GATE A ONLY.** User explicitly approved question `call_734f849e1c444fbca798288170994fde`, answer **Approve Gate A only**. Scope SHA256 `372399de6b558d517b8d49bf75c59ee408c8f552051c7ef67bbac0c57e74d10d`. Checkpoint `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`, file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`; native source `a34de8618b25dfc32ee43749db47d767a9f0a25d`. Approval is **exhausted**. No Gate B, expert weight read, complete learned two-token layer, full-model inference or generated token.

## Actual prefix-only allocation accounting

| Gate Acomponent | Bytes |
|---|---:|
| parent_quarantine | 11,077,888 |
| parent_framed_wire | 11,078,344 |
| child_quarantine | 11,077,888 |
| native_weight_and_embedding_backings | 11,087,232 |
| router_arena | 1,048,576 |
| weight_and_row_metadata | 1,114,112 |
| two_native_F16_KV_owners | 4,194,304 |
| graph_scheduler_allowance | 8,388,608 |
| opaque_CPU_workspace_allowance | 8,388,608 |
| captures_and_serialization | 12,582,912 |
| transport_chunk | 262,144 |
| safety_reserve | 33,554,432 |


Named plan **113,855,048 /134,217,728-byte128MiBceiling**, margin20,362,680. It separately counts parentsource/frame/childsource/native backing, extra router/embedding rows, **two native F16KVowners4MiBpeak**, graph/workspace/captures/metadata/transport and32MiBreserve. Reference/candidate share immutable native weight backing. The old320MiBsynthetic full-layer plan was not reused. Expert allocations/pending loads/leases were0inE.

Actual child: packed backing11,076,736bytes plus2,304rowbacking, routerarena1MiB, schedulerpeak280,640, graphused20,032. KVperowner2,097,152. Peak child working set **36,171,776bytes**; private sample **27,623,424bytes**. Parent live private/WSpeak was not separately captured; synthetic parent samples do not stand in for it. Opaque CPUworkspace exact size unavailable,8MiBallowance retained. Named allocations are not a total-process/physical cap. Do not sum per-process lifetime peaks as unique simultaneous residency; **4GiBcombinedphysicalcompliance remains unproven**. No Windows/pagefile/cache/SSDsettings changed.

Transport actual11,077,888bytes, no rawmodel file/cache. Allhashesagree before/after native execution. Erawweights were valid only within the approved experiment and were released after child completion; logs/digests/activation arrays cannot reconstruct the source bank. No secure-erasure claim. Gate Btherefore needs explicit **fresh prefix retrieval**, not reuse of Eapproval or historical buffers.

## Future first complete real two-token layer — proposal only

10experts/30projectionranges**40,796,160bytes** +11freshprefixranges**11,077,888bytes** = **51,874,048new response-body bytes /41logical ranges**. Same pinned source/revision; exact elevenprefix ranges are in the Gate Areport and exact30expert ranges in the unionreport/JSON. Future redirect cap would be≤164HTTPrequests with≤3approved redirects each; no retry/extra/full-checkpoint allowance is implied. A new complete exact scope/approval is mandatory.

| Proposed Gate Bcomponent | Bytes |
|---|---:|
| four_source_handoff_envelopes | 207,496,192 |
| one_active_eight_expert_cache | 32,636,928 |
| one_sequential_suffix_arena | 67,108,864 |
| prefix_graph_metadata | 8,388,608 |
| two_KV_owners | 4,194,304 |
| opaque_workspace | 8,388,608 |
| captures | 12,582,912 |
| provider_metadata | 4,194,304 |
| safety_reserve | 33,554,432 |


Computed proposal **378,545,152bytes**, proposed ceiling **402,653,184 /384MiB**, margin24,108,032. This is a **new unapproved proposal**, not reuse of C's384MiBauthorization and not an observed allocation. It assumes sequential reference/candidate/suffix contexts, one8-expert cache32,636,928 at a time, shared/deduplicated source union, and streaming/capped captures rather than retaining unlimited full graphs/reports. Source/handoff copies include the freshprefix bank; expert tensors inside the native arena are not added again. Exact executable allocator demands and opaque scratch must pass a software preflight before any future read; otherwise stop/propose a revised explicit ceiling.

Required Gate Bsoftware: learned dynamic expert mode with checked source union→originalID→local slot mapping; current synthetic worker remains synthetic-only. Complete token0prefix→FFNs/reduction/finalresidual must finish before token1prefix proceeds using retained KV. Fresh prefix sourcehashes and **both** learned route/input/stage/gatebits must reproduce Ebefore experts are used; no old route is forced and no alternative unapproved expert is fetched. Allselected leases remain through CPUcompletion/fences/context teardown. Safely release previous leases before eviction/reuse and reject stale generations/missing/corrupt projections. Predicted cache hits must not replace native choices.

Future parity must include real FFNgate/up/nativeSwiGLU/Q6_Kdown/weights/reduction/finalresiduals and complete outputs for both tokens. Today's real result proves **attention/KV/routing only**, not that full two-token learned layer or16-layerforward/token generation. No Gate Brequest/implementation/test started automatically. After the complete two-token gate, the next major goal remains native16-layer state/KV/provider propagation plus finalnorm/outputhead/tokenizer/sampling/reference and an explicit totalmemory/transfer plan—not unrelated cache microbenchmarks.

Rollback: retain receipts/binaries, stop using Ecommands, use unchanged prior application. No Qwen/chat/runtimeDLL/OSchange to restore.636protected hashes and141frozen software hashes match after execution; no owned worker remains. See TEST_RESULTS for actual successful, failed-guard and skipped checks.
