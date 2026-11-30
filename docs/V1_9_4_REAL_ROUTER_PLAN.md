# V1.9.4 — real router Gate A

8 November 2026, Asia/Calcutta. **Gate A explicitly approved and completed; Gate B subsequently separately approved and completed.** Initial Gate A plan retained below; actual router evidence appended. The initial9offline tests were preparation, not real-router evidence.

## Exact proposed request

One fixed checkpoint URL:

`https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`

| Field | Verified local metadata |
|---|---|
|Tensor /layer|`blk.0.ffn_gate_inp.weight` /0|
|Type /shape|F32 (ggml0), `[2048,64]`; **not Q4_K**, despite file recipe|
|Strides|`[4,8192,524288,524288]` bytes|
|Tensor-relative offset|338,610,176|
|GGUF data base|1,782,304|
|Absolute inclusive range|**340,392,480–340,916,767**|
|Exact byte length /fresh body cap|**524,288**|
|File length|4,213,512,736|
|Alignment /block|32-byte source start; F32 block1value/4bytes|

Metadata snapshot SHA256 `e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8` is reverified locally before any request. Identity, dimensions, strides, arithmetic and source file bounds are checked independently in `scripts/real_router_plan.py`. V1.8.3 compared all195descriptors with the installed independent native GGUF parser. No new metadata/HEAD/API request is proposed.

## Transfer gate

- One logical Range GET only. At most4HTTP requests including up to3HTTPS redirects; **no retries** or full-file fallback. Fresh524,288application-consumed body-byte cap for the entire Gate A attempt, not an old budget.
- Require206, exact `Content-Range: bytes 340392480-340916767/4213512736`, exact Content-Length524288 and identity encoding **before** consuming a data body. Abort on200, other range/length/encoding, unsafe redirect or short body. Read chunks≤16KiB.
- Redirect hosts restricted to `huggingface.co`, `cas-bridge.xethub.hf.co`, `cdn-lfs.huggingface.co`, `cdn-lfs-us-1.huggingface.co`, `cdn-lfs.hf.co`, `us.aws.cdn.hf.co`. No cookie/credential forwarding. Signed queries are not persisted; exact request URL hashes and redacted host/path chains are recorded. Redirect bodies are not consumed. HTTP/TLS overhead, socket read-ahead and remote/CDN caching are not measured as body bytes.
-120-second transfer deadline/10-second socket timeout; cooperative cancellation between reads. An active read may finish, is charged, then cancelled output is suppressed. No assertion that kernel I/O is interrupted immediately.
- Fsynced full-range reservation **before the first request**; bounded durable hop/status/progress/hash/final journal. Any uncertain incomplete attempt is conservatively charged the full524288reservation. Exclusive output directory, no automatic recovery/retry. The old V1.9.3 uncertain receipt is irrelevant to this fresh allowance.
- RAM quarantine only. No raw router/weight/checkpoint file or persistent model cache. Only bounded parsed trace/receipts/descriptor proposal under `artifacts/v1_9_4/gate-a` (≤512KiBplanned reports); directory retained, no automatic deletion. Weight buffers/owned child disappear after completion; no secure-erasure claim.

## Native execution after approval

Synthetic activations **not from a transformer layer**: `x[i]=(((37*i+11)%127)-63)/64`,2048exact F32 binary fractions. No preceding norm/attention/residual/KV. One CPU thread, one native router request,16evaluation guard retained (two CPU graphs in this router-only target).

Reference: conventional resident F32 router using native ggml matmul/softmax/top-k/gather. Candidate: **pinned actual `llm_graph_context::build_moe_ffn` router prefix**, evaluated at its existing provider barrier, synchronization/readback, then a dedicated stop before any expert computation. Placeholder expert tensors are metadata-only/no_alloc; no expert weights or FFNs are evaluated. Both paths receive identical router bytes and activation. The two graph constructions share CPU kernels; agreement is not independent model-correctness proof.

Record64F32logits,64probabilities,8original IDs/order and8original gate-weight bit patterns. Native semantics: full64softmax, top8 native ordering/ties, **no selected-weight renormalization**, scale1. Exact bit mismatch rejects the entire trace. A separate Python f64 `math.fsum` logit sanity trace uses the same supplied weights; different arithmetic and shared source mean it is not independent checkpoint/model authentication and cannot override native selections.

## Memory plan and process scope

Named component plan **12,124,160bytes**, ceiling **16,777,216 (16MiB)**: four conservative512KiB transport/input/FFI copies (2MiB); two reserved2MiBnative arena capacities (4MiB, sequential);512KiBoutput/report;1MiBmetadata/input/native objects;64KiBwork allowance;4MiBsafety/transients. Router tensor bytes inside arenas are not added again. Native preflight checks its arena fits2MiB and known router/input/graph demand. Python/CRT/DLL/runtime heap and resident physical pages are **not** hard-capped by this named-buffer plan; no4GiB claim or production Job limit change.

Execution is a fixed isolated Python child with hash-checked installed CPU/base DLLs and a new hash-checked router DLL; stdin exactly512KiB, bounded schema/output,15-second timeout and reap. No shell/model tools/descendant launch. The child is a research fixture, not the production Qwen worker; no claim that the component plan is a Job Object process-memory cap. User cancellation suppresses a completed child result; timeout terminates/reaps only that child. Native CPU return and explicit synchronization precede context teardown.

## Prepared implementation and tests

New `native-router/real_router.cpp` and `scripts/build-v1_9_4-router.cmd` reuse read-only pinned methods/headers/import libraries from V1.9.3R, writing new objects/DLL only under v1_9_4. `record-v1_9_4-router.py` checks prior compiled-input/header hashes; no source retrieval/build-script/dependency change. Child `native_router_child.py`; gate driver `run-approved-real-router.py`; durable range transport `real_router_transfer.py`.

`scripts/build-v1_9_4-router.cmd > artifacts/v1_9_4/router-build.log 2>&1`: passed. `python -B scripts/test_real_router.py > artifacts/v1_9_4/router-preflight-tests.log 2>&1`: **9passed**, all offline, mockedHTTP or synthetic F32 bytes. These were preparation. Gate A approval and real evidence follow; no expert download follows automatically.

## Approved Gate A result

The user explicitly approved router-only Gate A. `python -B scripts/run-approved-real-router.py > artifacts/v1_9_4/gate-a-run.log 2>&1` exited0. **524,288body bytes**,2HTTP requests (approved redirect then206), complete durable reservation/final record, no retry/extra request. Exact Content-Range/length accepted. Local router SHA256 **b7607b07b18122a7badf26a4f49cee24cf6df282dba95b5a2c3bfeef83c87cac**; unchanged through native use, independent checkpoint authenticity still unproven.

Real native top8original IDs/order: **[16,41,9,20,61,38,5,35]**. Gate-weight bits: `[1038463386,1031007078,1030007678,1025092851,1022876432,1022645802,1021206697,1019748700]`. All64logits,64probabilities and8gate weights matched the resident native-kernel reference **bit-exact**, as did8IDs. The independent f64 logit sanity trace maximum absolute difference was5.21540641784668e-08; it did not determine routing.

Trace `gate-a/router.json`, SHA256 **e91286a403737a13338adc40455fb66deea18ba8ae2838c2f7d9006a1d32e9ce**. All64scores/probabilities preserved with bit patterns. `gate-a/receipt.json`/`journal.jsonl` preserve transfer/provenance; child exit0/empty stderr,2CPU graphs, native arena1,672,544bytes; reference/native used701,440/702,544bytes. No expert FFN executed **during Gate A**. Raw router bytes were released when that process exited. Gate B separately approved a fresh router read plus24expert ranges, then reproduced these exact router bits before expert requests and in both native block paths. See REAL_MOE_BLOCK_PARITY for the completed result. No full layer/model/token ran.
