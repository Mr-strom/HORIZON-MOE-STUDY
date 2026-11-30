# V1.9.5E — approved Gate A completed

9 November 2026, Asia/Calcutta. **PASS — GATE A ONLY.** User explicitly approved question `call_734f849e1c444fbca798288170994fde`, answer **Approve Gate A only**. Scope SHA256 `372399de6b558d517b8d49bf75c59ee408c8f552051c7ef67bbac0c57e74d10d`. Checkpoint `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`, file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`; native source `a34de8618b25dfc32ee43749db47d767a9f0a25d`. Approval is **exhausted**. No Gate B, expert weight read, complete learned two-token layer, full-model inference or generated token.

## Exact source and actual transfer

Every approved Range GET used:

`https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`

| # | Tensor/token | Type; dimensions | Inclusive bytes | Bytes | Local SHA256 |
|---|---|---|---|---:|---|
| 1 | blk.0.attn_norm.weight | F32; `[2048]` | 146618912–146627103 | 8,192 | `b8acde8ba0ade5a39e038d555050ffebb7c3d839e620c71f4692581828ad657c` |
| 2 | blk.0.attn_q.weight | Q4_K; `[2048, 2048]` | 148986400–151345695 | 2,359,296 | `1d1bcdb1862a06e6aa122007bc029f71752548d2675dceb2f7c5cdca13056dc5` |
| 3 | blk.0.attn_k.weight | Q4_K; `[2048, 2048]` | 144251424–146610719 | 2,359,296 | `ac51758a9f2ad9ea9ccb117a94c20dd27f77caff9bb5c6ed1f71b5c2d4d3a2da` |
| 4 | blk.0.attn_v.weight | Q6_K; `[2048, 2048]` | 151353888–154794527 | 3,440,640 | `f10f70ffebaafe0b29dabd19a09f0aa0985b35fa68bcfdfc0ea5af7ab14d2aaf` |
| 5 | blk.0.attn_q_norm.weight | F32; `[2048]` | 151345696–151353887 | 8,192 | `f8870796ddb854c5d5c52ca621d158396c211df610381bb8ff5ad78844748c0c` |
| 6 | blk.0.attn_k_norm.weight | F32; `[2048]` | 146610720–146618911 | 8,192 | `9d781efbff8d009ce32e40892074693f6758f7b8b8c7f0d96fc7ce4011e26f9d` |
| 7 | blk.0.attn_output.weight | Q4_K; `[2048, 2048]` | 146627104–148986399 | 2,359,296 | `741d02d2f231c0ebbc8680e6d5f9155497fa90b3b0318a108c5d68442a0a37f0` |
| 8 | blk.0.ffn_norm.weight | F32; `[2048]` | 340916768–340924959 | 8,192 | `3703531a032956e4a1bdd5e7344fcc94e8ce211def93386e4403081df0320706` |
| 9 | blk.0.ffn_gate_inp.weight | F32; `[2048, 64]` | 340392480–340916767 | 524,288 | `b7607b07b18122a7badf26a4f49cee24cf6df282dba95b5a2c3bfeef83c87cac` |
| 10 | token_embd.weight /50279 | Q4_K; `[2048, 1]` | 144222624–144223775 | 1,152 | `a92baad35c92aee978ed5a4a404dfc5df26701584531fe07446f1a353979b3a5` |
| 11 | token_embd.weight /50280 | Q4_K; `[2048, 1]` | 144223776–144224927 | 1,152 | `cb85cad365265d8cf548d4cc05fb222775b3574753b2fdeb3ac7b77ff1db52df` |


Actual **11,077,888 application response-body bytes**,11complete logical ranges,22HTTPrequests:11initial302redirects +11exact206responses. No retries, extra ranges, HEAD/API/source calls or full checkpoint fallback. Journal replay charges exactly11,077,888; cap was not exceeded. Redirect bodies were unconsumed; HTTP/TLS/wire overhead is unmeasured. Actual hosts were approved HTTPS Hugging Face/CDN hosts. Transfer **21.6014586s** under120s/socket10s.

All11regions were independently derived from cached pinned GGUF metadata, then cross-checked against D. Alignment32, exact filebounds4,213,512,736bytes, checked relative→absolute offsets and block/stride arithmetic passed. Q/K/output Q4_K, V Q6_K, norms/router F32. Original numeric token IDs50279/50280 are within vocabulary50304; native get_rows consumed the actual approved Q4_Krows mapped to slots0/1. Each row is eight256-value/144-byte blocks,1,152bytes. Literal token strings remain unknown; no tokenization or textual-prompt claim.

Parent quarantine→framed pipe→child immutable source→shared native CPU backing/row/router buffers. All local transport hashes equal native before/after source hashes. Historical tenprefix hashes and token0Cinput/stages/routing bits reproduced exactly. The second embedding hash above is a new local consistency digest, not independent authentication. Pinned revision/HTTPS/Content-Range/ETag/local SHA cannot independently authenticate unseen checkpoint weights; full-file digest was not verified by partial retrieval.

## Approval, memory and failure behavior actually used

Fresh approval stored in `gate-a-approval.json`;141software/source/metadata/binary hashes frozen in `software-ready.json` and held deny-write/delete during the live run. Exclusive `gate-a-live` blocks reuse. Journal fsyncs reservation before each logical request and bounded progress/final records; uncertain in-flight reads charge their entire reservation. All11completed, no uncertain live transfer/recovery. Strict206/Content-Range/length/identity encoding and64KiBread cap applied; only the six approved HTTPShosts/≤3redirects accepted. No extra request was used for verification.

Named plan **113,855,048bytes /128MiBceiling(134,217,728)**; not a physical allocator cap or4GiBproof. Before retrieval, prelaunch RAM was2,982,428,672bytes and the3GiBguard stopped **before TLS, journal or any request**. Approval remained durable and budget unused. User freed memory and explicitly requested retry; recheck observed5,804,343,296bytes. The single actual transfer then ran. No app was closed automatically, no guard lowered, and no second retrieval attempt/retry occurred.

Fixed CPU1child30s deadline, RAMstop below1.5GiB, native status+synchronize before cleanup, cancellation suppression/owned kill-reap and bounded4MiBstdout/64KiBstderr remained. Native cancellation/recovery and parser corruption/length tests were synthetic preflight; learned execution included native abort/fresh-KV recovery without altering bytes. No fault required a new transfer. Sockets/journal/locks closed; raw source bank released, no persistent model cache or secure-erasure claim. Live reports **1,871,146bytes**, under8MiB.

## Receipts and rollback

Executed once: `python -B scripts/run_approved_v1_9_5e.py`. Live journal/result/native JSONL/stderr and metadata-only Gate Bproposal are retained. Native report SHA256 `10ff8dc52bd8f68eebccb67c71aa6237bb5f1def0bddf4f52ef9077de6a53145`. `actual-result-validation.json` independently reconciles source ranges/hashes/bytes/journal/native receipt and636protected/141executed-software hashes after the run. Approval exhausted; **do not rerun**. Rollback is to stop invoking Etargets and use unchanged C/D/Qwen binaries. No chat/model/Windows restoration is needed. Preapproval drafts are archived, not current execution claims.
