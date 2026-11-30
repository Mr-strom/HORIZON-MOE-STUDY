# V1.9.5C — approved Gate B completed; approval exhausted

9 November 2026, Asia/Calcutta. **PASS for staged native layer0.** The user approved question **call_33cbdea668164b1daea6918cec6f453e**, answer **“Approve contingent Gate B only”**, scope SHA256 **fe6844022eaae613c1fc42305f8713dde1269f0bea9598b626f7b6ee47180902**. Native builds, both worker test profiles, full synthetic parity/ownership and mocked transfer checks passed before any request. Preapproval8November documents are preserved in artifacts/v1_9_5c/preapproval-docs.

**Actual43713664application response-body bytes /34complete ranges /68HTTPrequests /zero retries or extra ranges.**34initial302redirects+34exact206responses; redirect bodies not consumed, network/TLS overhead unmeasured. Durable journal charges exactly43713664; transfer window79.7865392seconds under300. No source/HEAD/API request or full checkpoint. Native complete-layer comparison **26captures/96393finite values bit-exact**, error0;255mask infinities separate. Raw weights released, no checkpoint cache, fixed children returned0/reaped. Live reports3661663bytes under8MiB.

Gate B approval is **exhausted**. Do not rerun. The immutable approval-plan JSON deliberately retains preapproval status/compiled=false to preserve its approved scope digest; `gate-b-approval.json`, `complete-software-ready.json` and `gate-b-live/result.json` establish subsequent authorization, passed software gate and executed result. No next layer/full model is authorized.

## Source identity

One source URL, all34logical Range GETs:

`https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`

Repository tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF; pinned revision **e26cdcd7368f20a8d5eb5926e07242ac69844819**; file4213512736bytes. Metadata SHA256 **e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8**. Native source **a34de8618b25dfc32ee43749db47d767a9f0a25d**, current CPU/base DLLs only, no upgrades/downloaded source. Token50279, position0, seq0, F16KV256.

Gate A raw weights are **not available**: prior RAM-only process exited, receipt says no raw persistence, known output directory contains only five bounded receipt/activation/metadata files. No checkpoint/retainedSSDfile was opened or broadly searched. Prior source/activation hashes cannot reconstruct weights. **All ten prefix ranges must be explicitly approved again.**

Machine-readable plan: `artifacts/v1_9_5c/gate-b-plan.json`. The24expert ranges are derived afresh from actual tensor descriptors with checked row/block/axis arithmetic, then cross-checked against B's published proposal. This is an arithmetic cross-check, not a second independent GGUF parser. Shapes/strides and original identities remain in JSON. Gate/upQ4_K and downQ6_K require separate regions; source alignment32, Q4_Kblocks256/144, Q6_K256/210. Q6_Kblocks/rows are not each32-byte aligned.

## Exact proposed approval table

|#|Tensor /original expert|Type /selected shape|Inclusive range|Bytes|
|---:|---|---|---|---:|
|1|blk.0.attn_norm.weight|F32 [2048]|146618912–146627103|8192|
|2|blk.0.attn_q.weight|Q4_K [2048, 2048]|148986400–151345695|2359296|
|3|blk.0.attn_k.weight|Q4_K [2048, 2048]|144251424–146610719|2359296|
|4|blk.0.attn_v.weight|Q6_K [2048, 2048]|151353888–154794527|3440640|
|5|blk.0.attn_q_norm.weight|F32 [2048]|151345696–151353887|8192|
|6|blk.0.attn_k_norm.weight|F32 [2048]|146610720–146618911|8192|
|7|blk.0.attn_output.weight|Q4_K [2048, 2048]|146627104–148986399|2359296|
|8|blk.0.ffn_norm.weight|F32 [2048]|340916768–340924959|8192|
|9|blk.0.ffn_gate_inp.weight|F32 [2048, 64]|340392480–340916767|524288|
|10|token_embd.weight /token50279|Q4_K [2048, 1]|144222624–144223775|1152|
|11|blk.0.ffn_gate_exps.weight /expert41|Q4_K [2048, 1024]|313260576–314440223|1179648|
|12|blk.0.ffn_up_exps.weight /expert41|Q4_K [2048, 1024]|389290528–390470175|1179648|
|13|blk.0.ffn_down_exps.weight /expert41|Q6_K [1024, 2048]|225327648–227047967|1720320|
|14|blk.0.ffn_gate_exps.weight /expert13|Q4_K [2048, 1024]|280230432–281410079|1179648|
|15|blk.0.ffn_up_exps.weight /expert13|Q4_K [2048, 1024]|356260384–357440031|1179648|
|16|blk.0.ffn_down_exps.weight /expert13|Q6_K [1024, 2048]|177158688–178879007|1720320|
|17|blk.0.ffn_gate_exps.weight /expert6|Q4_K [2048, 1024]|271972896–273152543|1179648|
|18|blk.0.ffn_up_exps.weight /expert6|Q4_K [2048, 1024]|348002848–349182495|1179648|
|19|blk.0.ffn_down_exps.weight /expert6|Q6_K [1024, 2048]|165116448–166836767|1720320|
|20|blk.0.ffn_gate_exps.weight /expert53|Q4_K [2048, 1024]|327416352–328595999|1179648|
|21|blk.0.ffn_up_exps.weight /expert53|Q4_K [2048, 1024]|403446304–404625951|1179648|
|22|blk.0.ffn_down_exps.weight /expert53|Q6_K [1024, 2048]|245971488–247691807|1720320|
|23|blk.0.ffn_gate_exps.weight /expert31|Q4_K [2048, 1024]|301464096–302643743|1179648|
|24|blk.0.ffn_up_exps.weight /expert31|Q4_K [2048, 1024]|377494048–378673695|1179648|
|25|blk.0.ffn_down_exps.weight /expert31|Q6_K [1024, 2048]|208124448–209844767|1720320|
|26|blk.0.ffn_gate_exps.weight /expert18|Q4_K [2048, 1024]|286128672–287308319|1179648|
|27|blk.0.ffn_up_exps.weight /expert18|Q4_K [2048, 1024]|362158624–363338271|1179648|
|28|blk.0.ffn_down_exps.weight /expert18|Q6_K [1024, 2048]|185760288–187480607|1720320|
|29|blk.0.ffn_gate_exps.weight /expert39|Q4_K [2048, 1024]|310901280–312080927|1179648|
|30|blk.0.ffn_up_exps.weight /expert39|Q4_K [2048, 1024]|386931232–388110879|1179648|
|31|blk.0.ffn_down_exps.weight /expert39|Q6_K [1024, 2048]|221887008–223607327|1720320|
|32|blk.0.ffn_gate_exps.weight /expert47|Q4_K [2048, 1024]|320338464–321518111|1179648|
|33|blk.0.ffn_up_exps.weight /expert47|Q4_K [2048, 1024]|396368416–397548063|1179648|
|34|blk.0.ffn_down_exps.weight /expert47|Q6_K [1024, 2048]|235649568–237369887|1720320|


Fresh prefix **11076736bytes/10ranges**. Selected experts **32636928bytes/24ranges**. **New cumulative body ceiling43713664bytes**,34logicalGETs/max136HTTPrequests (up to3approved redirects each), no retries/HEAD/API/header refresh/extra range/full download. These bytes are a new allowance requiring new approval; prior approvals are closed.

## Preconditions and one-run behavior

1. First implement a separate activation/residual-aware native provider target, preserving previous binaries. Use only verified local pinned source and existing dependencies. If a source/ABI/ownership gap appears, stop; no extra source retrieval is implied.
2. Compile and pass actual-dimension **synthetic complete-layer** resident-versus-cache parity, native final residual, exact routing/weights,1024lease/fence/cancel/generation/teardown tests; validate named allocations≤384MiB. Existing prefix-only and MoE-only tests are prerequisites, not substitutes. No learned read if this fails.
3. Validate current source/build/software hashes, exact approval scope and available physical RAM≥3GiB before allocations/requests. Normal priority, CPU1. Stop below1.5GiBavailable, on cancellation, unexpected native status or any bound violation.
4. Retrieve fresh prefix ranges1–10 into exclusive RAM quarantine. Every range must match its previously recorded local SHA; execute native prefix and compare **every recorded stage/input bit, all64logits/probabilities, original8IDs/order and gate bits** with Gate A. Stop before range11 on any difference; never force the old IDs or request replacements.
5. Retrieve exactly ranges11–34. Then run fresh resident/staged prefixes again with all weights now available in RAM, fresh KV and identical input. This adds computation only, **no extra reads**. Use those current-run activations/residuals for the complete native FFN+weighted sum+final residual. A historical hidden-state-only continuation is not a complete layer.
6. Require complete stage-level parity; do not relax equality. Save bounded traces/receipts, close CPU contexts/backends and leases after completion, reap owned child, release raw buffers. Stop; no next-layer/model work.

## HTTP and durable accounting

HTTPS443 only; initial pinnedURL above. Redirect hosts only huggingface.co,cas-bridge.xethub.hf.co,cdn-lfs.huggingface.co,cdn-lfs-us-1.huggingface.co,cdn-lfs.hf.co,us.aws.cdn.hf.co; no credentials/userinfo/fragment or signed query logging. Max3redirects/range included in136HTTPlimit; redirect bodies not consumed.

Require206, exact inclusive Content-Range/full total4213512736, exact Content-Length, identity encoding **before body reads**. Reject200/wrong/oversize; no full-download fallback. Streaming reads≤65536bytes; cumulative cap shared across all34ranges/failures.300second transfer deadline/10second sockets, no retry. Body accounting measures application consumption, not HTTP/TLS/socket-buffer overhead or physical storage traffic.

Proposed exclusive output `artifacts/v1_9_5c/gate-b-live`; durable `journal.jsonl` reservations fsynced **before** each request, status/range/progress/local SHA/final receipts. Uncertain/interrupted transfers charge full reserved length; never infer zero or old remaining allowance. Existing directory prevents re-entry. Cancellation between reads is cooperative; an active read may finish and is charged. No raw weights/checkpoint cache written; reports≤8MiB, retained. No secure-RAM-erasure claim. Failure stops without automatic recovery/new requests.

PinnedHTTPS/range/length/local SHA establish transport and local consistency, **not independently authenticated weights**. No trusted per-range provider digest or completed full-file digest verification exists. New expert hashes remain unknown until the separately approved read. Content-Range/ETag are not authenticity proofs.

## Memory and authorization scope

Named plan **373166592bytes**, ceiling **402653184bytes/384MiB**, margin29486592; [ownership/accounting](V1_9_5C_MEMORY_AND_LIFETIME.md). Not a Job Object cap, whole-process physical measurement or4GiBproof. Fixed owned children≤30second compute timeout each; no concurrent reference/candidate arenas; no unbounded replacement workers.16-evaluationcap/reconstruction fallback/opt-in workspace stay unchanged.

The above conditions were approved once and exercised after software gates. Fresh prefix reproduced all Gate A stage/input/router bits **before request11**, then all required weights were available for a fresh complete prefix and native FFN/residual evaluation. No synthetic input replaced the real embedding. No model inference beyond layer0, GPU, source/dependency download, SSD benchmark, Qwen/chat/Windows change or automatic next milestone occurred. Reports/checksums and limitations in [parity](V1_9_5C_REAL_COMPLETE_LAYER_PARITY.md) and [memory](V1_9_5C_MEMORY_AND_LIFETIME.md).
