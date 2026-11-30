# V1.9.5B — approved Gate A transfer and memory evidence

8 November 2026. **Gate A completed once with separate approval; approval exhausted.** Question `call_4224e42eb74a4269b2960e7c7053eb5f`, answer “Approve Gate A only”, scope digest **8d277fed694bf7c58692afac94b23a537bb30f32ead114b860815a4f58ec1263**. Approval record `artifacts/v1_9_5b/gate-a-approval.json`. Original immutable request envelope `gate-a-plan.json` retains its preapproval status for scope-digest consistency; this approval/result record is authoritative. Preapproval docs preserved. Gate B is not approved.

**Actual11076736application response-body bytes /10complete logical ranges /20HTTPrequests /0retries /0extra ranges.**10initial302redirects and10exact206responses; redirect bodies not consumed, HTTP/TLS wire overhead not measured. Journal replay charges11076736bytes with all10complete. Transfer window19.5914836seconds, below120. No network source/header/API/HEAD request was added. All data stayed in RAM; parsed live reports total479257bytes. Raw weights released with child/parent ownership; no secure-erasure claim.

## One pinned source and ten requests

Repository `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`; revision **e26cdcd7368f20a8d5eb5926e07242ac69844819**; file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`,4213512736bytes. Every Range GET starts at exactly:

`https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`

|Index /tensor|Type /source dimensions|Inclusive bytes|Length|
|---|---|---|---:|
|0 blk.0.attn_norm.weight|F32 [2048]|146618912–146627103|8192|
|1 blk.0.attn_q.weight|Q4_K [2048,2048]|148986400–151345695|2359296|
|2 blk.0.attn_k.weight|Q4_K [2048,2048]|144251424–146610719|2359296|
|3 blk.0.attn_v.weight|Q6_K [2048,2048]|151353888–154794527|3440640|
|4 blk.0.attn_q_norm.weight|F32 [2048]|151345696–151353887|8192|
|5 blk.0.attn_k_norm.weight|F32 [2048]|146610720–146618911|8192|
|6 blk.0.attn_output.weight|Q4_K [2048,2048]|146627104–148986399|2359296|
|7 blk.0.ffn_norm.weight|F32 [2048]|340916768–340924959|8192|
|8 blk.0.ffn_gate_inp.weight|F32 [2048,64]|340392480–340916767|524288|
|9 token_embd.weight, original token50279|Q4_K [2048,50304], selected [2048,1]|144222624–144223775|1152|
|**Total**|||**11076736**|

All source starts32-byte aligned. F32 norm strides[4,8192,8192,8192], router[4,8192,524288,524288]; Q4_K matrices[144,1152,2359296,2359296]; Q6_K[210,1680,3440640,3440640]. Selected row destination[144,1152,1152,1152]. Q4_K/Q6_K blocks256values,144/210bytes; Q6_K blocks/rows need not individually be32-byte aligned. Native allocation checks its own alignment/geometry. Each region is owned parent quarantine → fixed child quarantine → immutable-for-execution native CPU buffer; row is explicitly50279→local0, not an arbitrary tensor remap.

Metadata SHA256 **e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8**,GGUFv3,39fields/195tensors,data base1782304/alignment32. Planner rechecks complete descriptor geometry/non-overlap/file bounds and architecture. Token50279is within50304 and matches the recorded explicit BOS ID; add_bosfalse is respected. No claim about a redacted token spelling or actual tokenizer invocation.

## Controls approved once and enforced

- Hard cumulative **11,076,736response-body bytes**, exactly10logicalGETs, max40HTTPrequests including≤3redirects each. No retries, HEAD/API requests, metadata refresh, alternate ranges or full-file fallback.
- HTTPS destinations only: `huggingface.co`, `cas-bridge.xethub.hf.co`, `cdn-lfs.huggingface.co`, `cdn-lfs-us-1.huggingface.co`, `cdn-lfs.hf.co`, `us.aws.cdn.hf.co`. Port443/default only; no userinfo/fragment/credential forwarding. Signed redirect queries are hashed, never logged. Redirect bodies are not consumed.
- Require206, exact Content-Range including total4213512736, exact Content-Length, identity encoding before application body reads. Reject200/oversize/wrong range and close. Stream≤65536-byte chunks and enforce shared cap. TLS/HTTP overhead and OS socket buffering are not advertised as measured body bytes.
-120second cumulative transfer deadline,10second sockets, no restart. Cooperative cancellation/pressure checks between reads; an active read may finish. No claim to cancel an OS read instantly.
- Exclusive `artifacts/v1_9_5b/gate-a-live/journal.jsonl`, fsynced per-range reservation **before GET**, durable headers/progress/completion. Interrupted/uncertain request charges its entire reservation, never zero. Directory existence prevents automatic re-use/recovery. Failed attempts consume allowance; a new attempt needs new approval.
- Parent/child RAM quarantine only; native SHA256 and finite-scale/shape checks before computation, after-run packed-byte hashes. Historical same-router SHA must match `b7607b07b18122a7badf26a4f49cee24cf6df282dba95b5a2c3bfeef83c87cac`. Unknown other range hashes are not invented. No raw source/model/partial checkpoint cache is written; bounded trace/receipt reports≤8MiB persist.

Pinned revision/HTTPS/local SHA consistency are **not independent authentication of checkpoint weights**. Full-file LFS digest has not been verified; no authenticated per-range digest exists in current evidence. ETag/Content-Range identify transport/range, not conclusive authenticity.

## Allocation proposal

|Named category|Bytes|
|---|---:|
|Three conservative transport/framing/child-quarantine copies|33230208|
|Native packed weights including row/router|11076736|
|Graph/scheduler metadata/context allowance|8388608|
|F16 K+V capacity256|2097152|
|Attention/intermediate allowance|8388608|
|Opaque CPU workspace allowance|8388608|
|Owned captures/output|2097152|
|Host metadata|4194304|
|Safety, framing408bytes, padding, serialization/transients|16777216|
|**Calculated plan /96MiBceiling**|**94638592 /100663296**|

Margin6024704bytes. Native reference/candidate run sequentially with fresh KV and share one immutable weight bank; the plan conservatively allows the transport copies. No expert cache payload in Gate A. Source synthesis/wire tests are also bounded by this envelope. Backend weights actually11076736, metadata used3680in1MiBarena, KV2097152, scheduler backend peak141120, graph used peak22240/max41nodes under128. Opaque CPUworkspace8MiBis an allowance, not an isolated observation.

Final synthetic child private sample26304512, peak process commit counter35053568, WSsample30527488/peak39325696bytes. These are a synthetic standalone child, not future learned-run observations or unique combined physical memory. Parent Python/shared DLL/OS caches and unisolated allocator overhead remain separate. No hard process-wide allocation interceptor or physical4GiBcap is claimed.

Before approval-bound run: verify current build/software hashes and plan, require≥3GiBavailable RAM. Normal priority/CPU1/fixed owned child,30second compute deadline. Parent samples available RAM once/sec and stops only its child below1.5GiBor user cancellation, suppressing late publication; native cooperative abort is separately synthetic-tested. Native status plus explicit scheduler synchronization precede capture/reset/destruction. Interrupted/cancelled KV is discarded. No expert work, top-k reduction, productionQwen process or unrelated process is terminated.

## Prepared runner and stop

`scripts/run_approved_v1_9_5b_gate_a.py` verified the exact-scope approval, current software/build receipts and synthetic preflight, then created an exclusive live directory. It ran once successfully. The transport has no live default; only that approval-bound runner supplies HTTPS.20offline tests cover missing/mismatched approvals, frozen whitelist, response/range checks, cancellation, reservation accounting and safe redirect logging. Actual approved range responses now also passed. Existing live directory prevents replay/recovery with the exhausted approval.

The fixed run saved all64logits/probabilities, original8IDs/order/gate bits, reference prefix arrays and local hashes, then terminated the child/released raw RAM before Gate B review. No other read is authorized. Result/receipts: `gate-a-live/{journal.jsonl,result.json,native.stdout.json,native.stderr.log}`. Native child reports `network_requests:0` because the child has no networking; the **parent performed20HTTPrequests**, not zero for the whole experiment.

## Actual local SHA256 preservation

Each index refers to the exact approved table above. Quarantine, child/native before/after hashes agree. These hashes do not independently authenticate the remote checkpoint.

|Index|SHA256|
|---|---|
|0|b8acde8ba0ade5a39e038d555050ffebb7c3d839e620c71f4692581828ad657c|
|1|1d1bcdb1862a06e6aa122007bc029f71752548d2675dceb2f7c5cdca13056dc5|
|2|ac51758a9f2ad9ea9ccb117a94c20dd27f77caff9bb5c6ed1f71b5c2d4d3a2da|
|3|f10f70ffebaafe0b29dabd19a09f0aa0985b35fa68bcfdfc0ea5af7ab14d2aaf|
|4|f8870796ddb854c5d5c52ca621d158396c211df610381bb8ff5ad78844748c0c|
|5|9d781efbff8d009ce32e40892074693f6758f7b8b8c7f0d96fc7ce4011e26f9d|
|6|741d02d2f231c0ebbc8680e6d5f9155497fa90b3b0318a108c5d68442a0a37f0|
|7|3703531a032956e4a1bdd5e7344fcc94e8ce211def93386e4403081df0320706|
|8|b7607b07b18122a7badf26a4f49cee24cf6df282dba95b5a2c3bfeef83c87cac|
|9|a92baad35c92aee978ed5a4a404dfc5df26701584531fe07446f1a353979b3a5|

Actual real child memory: native weights11076736, metadata3680, KV2097152, scheduler peak141120, graph used22240bytes. Process private sample26279936; peak commit counter31035392; WSsample30248960/peak32673792. Available physical RAM immediately before the approved runner was6644101120bytes; no minimum time-series is persisted. Pressure guard did not trip. Named plan remains94638592/100663296; opaque workspace and complete parent/shared/system physical attribution are not precisely measured. No4GiBproof.

Rollback means not invoking this new runner/target. Prior binaries, chats, manifests, retained SSD file andQwen remain untouched. **Gate B is not included in this request.**
