# V1.9.5D — memory and separate approval plan

9 November 2026, Asia/Calcutta. **READY FOR APPROVAL — synthetic complete-layer continuity passed; no real two-token execution or new network request.** Source pin `a34de8618b25dfc32ee43749db47d767a9f0a25d`, existing b12015 CPU-only DLLs and dependencies unchanged. Previous learned-weight approvals are exhausted. The original Qwen backend, chats, protected runtimes, 16-evaluation guard, optional workspace and reconstruction fallback are preserved.

## Executed synthetic allocation plan

Calculated before execution: **335,544,320 bytes /320MiB**, below the unchanged384MiB maximum envelope. This is a new explicit smaller synthetic plan, not silent authorization for a larger learned union.

| Synthetic component | MiB |
|---|---:|
| prefix_native_with_two_KV_owners | 80 |
| suffix_source | 32 |
| suffix_cache_including_pending | 32 |
| sequential_suffix_arena | 64 |
| opaque_suffix_workspace | 8 |
| parent_wire_and_outputs | 16 |
| retained_two_token_captures | 16 |
| graph_metadata | 8 |
| provider_lease_metadata | 4 |
| safety_reserve | 60 |


Prefix allowance80MiB includes immutable source/backing, native router/embedding rows, two live2MiB KV owners, graph/scheduler/captures and memory-wire validation. Suffix source33,161,216 bytes fits32MiB; cache32,636,928 includes pending and resident/leased payload, max2loads,1,024leases. Native arena53,510,320 bytes /used38,763,952 in each **sequential** suffix path. Its quantized tensors are inside the arena, not an extra weight allocation. Prefix packed backing11,076,736; synthetic row backing2,304 extra, metadata capacity1MiB+64KiB, router arena1MiB. Scheduler peak280,640; graph used peak20,032. Opaque workspace remains an8MiB allowance, not a measured exact size.

Native expert-copy volume32,636,928 bytes per resident/candidate/warm execution, source→cache32,636,928 per token provider. Eight selected expert payloads are temporary; the15-expert union is not simultaneously cached. Leases reference immutable cache bytes without copying by themselves. Copies across repeated evaluations are traffic counts, not peak allocation. No zero-copy claim.

Final prefix lifetime peak WS **50,417,664**, private sample **27,574,272** bytes. Suffix process samples/CPU are in the timing report; native post-evaluation private samples were122,589,184 bytes (about116.9MiB), not a global peak bound. Parent diagnostics and per-process maxima are separate; summing maxima cannot establish unique simultaneous physical residency. The **combined4GiB target remains unproven**, as do Windows file-cache attribution, whole desktop and opaque allocator peaks.

## Proposed Gate A — prefix discovery only, NOT authorized

No learned raw source bank remains available from C. The retained directories contain reports/receipts/output arrays, not weight payloads. No checkpoint file or retained SSD fixture was opened to search for or reconstruct weights.

Checkpoint revision **e26cdcd7368f20a8d5eb5926e07242ac69844819**, TensorBlock OLMoE-1B-7B-0924-Instruct Q4_K_M, file4,213,512,736 bytes. Local metadata SHA256 `e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8`. Exact source for all proposed GETs:

`https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`

| # | Tensor /token | Type | Inclusive range | Bytes |
|---|---|---|---|---:|
| 1 | blk.0.attn_norm.weight | F32 | 146618912–146627103 | 8,192 |
| 2 | blk.0.attn_q.weight | Q4_K | 148986400–151345695 | 2,359,296 |
| 3 | blk.0.attn_k.weight | Q4_K | 144251424–146610719 | 2,359,296 |
| 4 | blk.0.attn_v.weight | Q6_K | 151353888–154794527 | 3,440,640 |
| 5 | blk.0.attn_q_norm.weight | F32 | 151345696–151353887 | 8,192 |
| 6 | blk.0.attn_k_norm.weight | F32 | 146610720–146618911 | 8,192 |
| 7 | blk.0.attn_output.weight | Q4_K | 146627104–148986399 | 2,359,296 |
| 8 | blk.0.ffn_norm.weight | F32 | 340916768–340924959 | 8,192 |
| 9 | blk.0.ffn_gate_inp.weight | F32 | 340392480–340916767 | 524,288 |
| 10 | token_embd.weight /50279 | Q4_K | 144222624–144223775 | 1,152 |
| 11 | token_embd.weight /50280 | Q4_K | 144223776–144224927 | 1,152 |


**11 logical GETs /11,077,888 cumulative response-body bytes /44 maximum HTTP requests including up to3redirects each.** Proposed120-second transfer/10-second socket limits, no retry/HEAD/API/source request/extra range/full-file fallback. HTTPS hosts restricted to huggingface.co, cas-bridge.xethub.hf.co, cdn-lfs.huggingface.co, cdn-lfs-us-1.huggingface.co, cdn-lfs.hf.co and us.aws.cdn.hf.co. Require exact206, Content-Range including full-file size, identity encoding and Content-Length before consuming data; enforce exact streaming cumulative bytes and close unexpected/full responses without draining them.

Source geometry comes from the verified real manifest. All nine shared non-expert regions are unchanged from C. Planned numeric IDs50279 and50280 are within metadata vocabulary50304. Each2048-wide Q4_Krow is8×144-byte blocks,1,152bytes,32-byte aligned. The literal token strings were not retained by prior metadata inspection and remain **unknown**; adjacent numeric ID does not imply adjacent text/meaning.

Proposed Gate A named plan **108,541,440 bytes**, ceiling **134,217,728 /128MiB**, separately reviewable. Components in `real-weight-proposal.json` count parent quarantine, framing, child source, native backing, two KV owners,8MiB graph metadata/workspace/captures each, transport chunk, metadata and32MiBreserve. It does not include experts or authorize their retrieval. Native prefix admission checks and two-row descriptors are compiled/synthetic-tested. Before any read, a new approval-bound sender must freeze this exact scope, exercise mocked transport/cancellation tests, verify the native binary/receipts and record durable journal reservations. No live D sender or approval exists yet.

Journal proposed at `artifacts/v1_9_5d/gate-a-live/journal.jsonl`, not created. Persist/fsync exact per-request reservation before starting; fsync bounded progress/final receipts. Charge uncertain interrupted reads at the full reservation. No automatic recovery or budget reset. Require≥3GiB available before launch/read, stop below1.5GiB; owned CPU1 prefix≤30s excluding approved parent protocol waits. Cancel suppresses late results and closes/reaps children; socket cancellation may wait for the10s bounded read and does not promise immediate kernel-I/O interruption. No raw model cache; only bounded traces/hashes/receipts persist. Pinned HTTPS/local SHA establishes identity consistency, **not independent source-weight authenticity**.

Gate A discovers two real routes using the same retained KV, but does **not** execute experts or establish complete learned layer outputs. Prefix discovery may ACK between prefix tokens without FFN because layer0KV depends on input/attention, not its later FFN; that discovery must be labeled accordingly. The later complete experiment must use fresh actual full prefix and per-token final FFNs, not merely a historical saved activation.

## Gate B — exact routes and ceiling unknown

Do not use synthetic routes or assume token0 repeats C. Native learned routes must be captured and validated first. Their distinct union is between8and16experts; metadata sizes gate1,179,648 +up1,179,648 +down1,720,320 =4,079,616bytes per expert. Thus **32,636,928–65,273,856bytes /24–48 projection ranges** is only a bound, not a proposed exact transfer approval. If Gate A weights are discarded, Gate B must explicitly include another11,077,888 prefix bytes:43,714,816–76,351,744 total. No prior transfer allowance is reusable.

Exact original IDs, projection ranges, request count, source hashes and checked component ceiling cannot be finalized before real discovery. Current synthetic per-token cache remains32.6MB, but union source/reference/transport duplication may exceed the old384MiB envelope. **Gate B component ceiling is unknown and unapproved.** Stop if planning requires more; do not silently increase allocations. A separately reviewed learned-data mode for the dynamic FFN worker and frozen transport/native safety tests are required before expert reads. No learned mode was smuggled into the synthetic worker.

Next major goal after these gates is a separately budgeted16-layer native forward and token generation, not another cache algorithm. Minimum engineering: propagate authentic hidden states through all16native layer graphs, per-layer position-aware KV and routing/provider fences; account layer-specific tensor types/ranges and memory; preserve exact reduction/order; then native final norm/output head, tokenizer and sampling with a conventional trusted reference. Dynamic later routes and checkpoint/output-head reads require their own explicit authorization. No download, real attention call, expert request,16-layer execution or generation is authorized by this document.
