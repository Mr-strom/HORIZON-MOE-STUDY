# V1.8.3 — real OLMoE metadata inspection

5 November2026. **Completed metadata-only inspection and independent native-parser comparison.** No weights/model inference, Qwen changes or physical SSD experiment. The preparation/approval history below is retained; the completed results supersede its initial pending status.

## Published identity and approvals already exercised

The approved public API response for [the candidate repository](https://huggingface.co/api/models/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF?blobs=true) identified current revision `6f61086d221f58869e0e882cebe5e33ffae34f86`. It contains only a Q2_K checkpoint. Approved history lookup shows that revision removed the other GGUF files; the preferred Q4_K_M exists at the preceding published revision:

- Repository: `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`.
- Revision: `e26cdcd7368f20a8d5eb5926e07242ac69844819`.
- File: `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`.
- Published size: **4213512736 bytes**.
- Published LFS SHA-256: `52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002` — **not independently verified**, no full-file read.
- Source/base model: `allenai/OLMoE-1B-7B-0924-Instruct`; upstream API revision `7f1c97f440f06ce36705e4f2b843edb5925f4498`. Public upstream config reports64 experts,8 selected/token; that is not yet a check of this GGUF's metadata.
- Repository card/API license: Apache-2.0. The quantization is third-party TensorBlock, not an official AllenAI GGUF release.

Public metadata transfers, each with explicit user approval before request:

| Batch | Consumed response-body bytes | Outcome |
|---|---:|---|
|Four documentation/API GETs,1MiB shared cap|259970|Candidate/upstream API, Hub GGUF docs and format spec saved; no checkpoint URL|
|History plus one older-revision API,512KiB cap|6334|Preferred file found; stopped after two GETs|
|HTML viewer and b12015 GGUF header/source text,1MiB cap|256561|Viewer contains loading placeholders, no tensor descriptors; installed-version source reviewed|

Receipts and exact source URLs are under `artifacts/v1_8_3-public-metadata`, `v1_8_3-history`, `v1_8_3-viewer`. No client-side viewer JavaScript, automatic links or checkpoint download links were executed. API aggregate `gguf` summaries are repository-level and must not be attributed to the preferred file. Its actual version, tensor count/types/offsets and alignment remain unknown until an authorized header read.

## Prepared remote-header plan — requires separate approval

One fixed source:

`https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`

Expected header/metadata transfer is uncertain, provisionally0.5–3MiB. **Hard shared maximum4194304 response-body bytes for this entire new run**, including all consumed partial/failed transfers; no retries, warmups or integrity payload scans. At most256 HTTP GETs including redirects,180-second batch deadline,10-second socket timeout. Every data request carries Range; a valid206, exact Content-Range start/end/**4213512736** total, exact Content-Length and identity content encoding are required before body consumption. A200/incorrect partial response stops the run immediately; no full-file fallback.

The first range is bytes0–23. Thereafter the parser requests only lengths belonging to declared GGUF header/KV/tensor-directory fields. Safe coalescing uses lower bounds on remaining metadata (for example8 bytes per remaining string-array element), never a blind4MiB prefix request. It stops immediately after the final tensor descriptor; alignment padding is computed locally, not fetched. Under a valid GGUF structure no tensor payload is requested. Malformed/unsupported metadata, exhausted budget, time limit, or unexpected source result stops without expansion/retry. Returned content is untrusted and checked before native parsing.

Only HTTPS redirects to these exact provider hosts are allowed: `huggingface.co`, `cas-bridge.xethub.hf.co`, `cdn-lfs.huggingface.co`, `cdn-lfs-us-1.huggingface.co`, `cdn-lfs.hf.co`, `us.aws.cdn.hf.co`. Maximum3 redirect hops per logical range; redirect bodies are not consumed. No cookies/credentials forwarded, arbitrary hosts, external executables, package installs or telemetry. Unsafe redirects stop. Receipts omit signed redirect URL queries.

Memory: at most4MiB of raw metadata prefix in RAM, bounded≤64KiB range transfers, bounded temporary copies and a native metadata-only copy of at most4MiB plus computed padding. Descriptor count≤2048, KV count≤256, array count≤100000, string≤65535 bytes, key≤128 and tensor name≤63. Tokenizer arrays and long strings are redacted from saved reports. Native parser allocations/process memory are not a measured global cap. No weight context is requested. Whole-process physical usage and4GiB compliance remain unproven.

Only parsed JSON descriptors, an independent-parser comparison and receipts may persist in `artifacts/v1_8_3-real-metadata` (total report allowance≤2MiB). **No raw GGUF/header byte cache or weight file is written.** Existing-directory guards prevent rerunning over evidence. Files are retained for review, no automatic deletion. Model files, retained1MiB expert fixture and chats are never accessed. Standard user privileges only.

Prepared implementation: `scripts/olmoe_metadata_reader.py`, `read-approved-olmoe-metadata.py`, `compare_olmoe_native_metadata.py`. Offline preflight uses fake responses/in-memory metadata: checks exact directory stop, partial-content validation before reading, unsafe redirects, failed-body byte charging, bounds and short reads. The native comparison uses the installed exact-hash ggml-base.dll with a deny-write/delete handle, restricted DLL search, `gguf_init_from_buffer(no_alloc=true,ctx=null)` and RAII-style cleanup; no kernel/model execution. The b12015 source confirms this path does not load tensor data. Approval status and actual outcome will be appended after the explicit gate.

## First approved header run — request guard reached

The user explicitly approved the plan above. The run stopped at256 HTTP requests (128 logical ranges, each through an approved redirect) after **1782172 response-body bytes**. All consumed data responses were206 with exact Content-Range; zero tensor payload requested. Failure was the request-count guard, not the4MiB byte cap. The parser was in the tensor-directory phase. Exact metadata counts/descriptors were not persisted before this failure and must not be invented. Raw prefix buffers were memory-only and disappeared when the process exited. No native comparison ran. Original receipts/log remain under `artifacts/v1_8_3-real-metadata` and `v1_8_3-range-run.log`. The conservative reader's request-count estimate was too low; it correctly failed closed.

Prepared **separate-approval recovery proposal**: exactly one re-read of the same pinned metadata, since no raw prefix cache exists. Additional consumed file-body cap **2412132 bytes**, with initial1782172 permanently charged against the **original4194304-byte cumulative cap**. Up to512 additional HTTP requests/180seconds, no automatic retries; original redirect/range/no-payload rules unchanged. Expected additional transfer~1.8MiB, uncertain. New output directory `artifacts/v1_8_3-real-metadata-recovery`; original evidence cannot be overwritten. The next run would persist bounded partial descriptor JSON on failure (never raw bytes), and its cumulative ledger starts at1782172. `continue-approved-olmoe-metadata.py` verifies the old receipt before running. No recovery request has been made at proposal time.

## Approved recovery and final evidence

The user explicitly approved that recovery. It succeeded with **1782293 additional body bytes**,276 HTTP requests including redirects. Combined checkpoint-body consumption was **3564465 bytes**, below4194304. The initial request guard stopped only121 directory bytes short; because the prefix was not persisted, recovery legitimately re-read metadata with fresh consent. There were no automatic retries or budget expansions. Both receipt sets are retained. Counts describe application-consumed HTTP body bytes, not TLS/header traffic, socket read-ahead or physical network-interface counters. Redirect bodies were not consumed.

The complete directory ends at byte1782293; data starts at1782304 with32-byte alignment (default, no general.alignment key). Eleven padding bytes were computed locally, not fetched. Last requested byte1782292; **zero tensor payload bytes requested**. Raw prefix existed only in memory. The first recovery console message prints3564465 cumulative bytes; receipts correctly separate1782293 new bytes from1782172 prior bytes. The runner's wording was corrected for future clarity without re-running network access.

| Verified checkpoint property | Actual |
|---|---|
|GGUF version /KV count /tensor count|3 /39 /195|
|Architecture /layers /embedding /FFN width|olmoe /16 /2048 /1024|
|Experts per layer /selected per token|64 /8|
|Declared context /attention heads /KV heads|4096 /16 /16|
|Quantization version /file recipe enum|2 /15; individual types inspected separately|
|Tokenizer arrays|50304 tokens/types,50009 merges; contents not persisted|
|Tensor payload total|4211730432bytes; plus1782304 data base equals published file size|

Metadata-prefix SHA-256: `e863edabac8cd61e089349735a5bb66293c0059c0db1a598bfb0c629059ff3a9`. Saved redacted descriptor JSON SHA-256: `e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8`. These do **not** authenticate unread tensor weights. The GGUF's embedded base-model URL names the SFT ancestor, whereas the repository card identifies the Instruct model; this provenance distinction is preserved, not treated as proof of training lineage.

Independent check: installed exact-hash ggml0.28.0/b12015 `gguf_init_from_buffer`, using the original in-memory metadata prefix with locally added alignment padding, `no_alloc=true,ctx=null`. All195 tensor names, dimensions, types, relative offsets and byte sizes agreed, as did header counts/alignment/data base. Installed block properties agreed for F32/Q4_K/Q6_K. This C++ parser is independent of the Python acquisition parser. Native KV values were not independently checked getter-by-getter, and native strides were not separately exposed by a GGUF getter. Context freed, DLL reference and deny-write handle closed; no tensor context or computation was created.

Final artifacts: `artifacts/v1_8_3-real-metadata-recovery/{descriptors.json,independent-native.json,receipts.json}`. The checked-in regression fixture contains the same redacted metadata JSON only. Sources: [pinned published file viewer](https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/blob/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf), [b12015 parser](https://github.com/ggml-org/llama.cpp/blob/b12015/ggml/src/gguf.cpp), [format](https://github.com/ggml-org/ggml/blob/master/docs/gguf.md). No further network request is needed or authorized by this completed run.
