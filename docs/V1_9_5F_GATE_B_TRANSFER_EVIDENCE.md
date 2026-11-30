# V1.9.5F — Gate B transfer evidence

**Completed with explicit approval.** Approval scope SHA-256: `b9a2fabd2ce0f5f08c1e47f91adf0792eb1690e11c55cbb27ae5e4da110ae769`. No extra ranges, retries, HEAD/API requests, whole-file fallback or checkpoint download occurred.

- Repository: `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`
- Revision: `e26cdcd7368f20a8d5eb5926e07242ac69844819`
- File: `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf` (4,213,512,736 bytes)
- Exact source URL for every range:
  `https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`
- Exact ranges: **41** (11 prefix/embedding plus 30 expert projection regions); total response-body budget and actual: **51,874,048 bytes**.
- Actual HTTP exchanges: **82**, comprising 41 redirects (302) and 41 partial-content responses (206). Each logical range was requested once and redirected once. No retries.
- Durable journal: `artifacts/v1_9_5f/gate-b-live/journal.jsonl`; 41 fsynced reservations, 82 request starts, 82 response headers, 41 completed source receipts, zero incomplete requests. Replay charges exactly `51,874,048` bytes.
- Every 206 had the exact approved inclusive `Content-Range` and expected `Content-Length`; all regions fit the pinned file and passed descriptor/type/block checks. All range SHA-256 values were retained in the bounded result receipt. The first 11 were additionally matched to the prior verified V1.9.5E hashes and fresh native prefix before any expert request began.
- Raw checkpoint ranges were held in bounded process memory for the approved run and were not written as a model file. Reports remain under the 8 MiB bound. No local checkpoint file or physical SSD experiment was used.

## Complete requested-range table

| # | Tensor and identity | Type; dimensions | Inclusive file bytes | Length |
|---:|---|---|---:|---:|
| 1 | `blk.0.attn_norm.weight · layer 0` | F32; `2048` | 146618912–146627103 | 8,192 |
| 2 | `blk.0.attn_q.weight · layer 0` | Q4_K; `2048 × 2048` | 148986400–151345695 | 2,359,296 |
| 3 | `blk.0.attn_k.weight · layer 0` | Q4_K; `2048 × 2048` | 144251424–146610719 | 2,359,296 |
| 4 | `blk.0.attn_v.weight · layer 0` | Q6_K; `2048 × 2048` | 151353888–154794527 | 3,440,640 |
| 5 | `blk.0.attn_q_norm.weight · layer 0` | F32; `2048` | 151345696–151353887 | 8,192 |
| 6 | `blk.0.attn_k_norm.weight · layer 0` | F32; `2048` | 146610720–146618911 | 8,192 |
| 7 | `blk.0.attn_output.weight · layer 0` | Q4_K; `2048 × 2048` | 146627104–148986399 | 2,359,296 |
| 8 | `blk.0.ffn_norm.weight · layer 0` | F32; `2048` | 340916768–340924959 | 8,192 |
| 9 | `blk.0.ffn_gate_inp.weight · layer 0` | F32; `2048 × 64` | 340392480–340916767 | 524,288 |
| 10 | `token_embd.weight · token 50279` | Q4_K; `2048 × 1` | 144222624–144223775 | 1,152 |
| 11 | `token_embd.weight · token 50280` | Q4_K; `2048 × 1` | 144223776–144224927 | 1,152 |
| 12 | `blk.0.ffn_gate_exps.weight · layer 0, expert 6, gate` | Q4_K; `2048 × 1024` | 271972896–273152543 | 1,179,648 |
| 13 | `blk.0.ffn_up_exps.weight · layer 0, expert 6, up` | Q4_K; `2048 × 1024` | 348002848–349182495 | 1,179,648 |
| 14 | `blk.0.ffn_down_exps.weight · layer 0, expert 6, down` | Q6_K; `1024 × 2048` | 165116448–166836767 | 1,720,320 |
| 15 | `blk.0.ffn_gate_exps.weight · layer 0, expert 13, gate` | Q4_K; `2048 × 1024` | 280230432–281410079 | 1,179,648 |
| 16 | `blk.0.ffn_up_exps.weight · layer 0, expert 13, up` | Q4_K; `2048 × 1024` | 356260384–357440031 | 1,179,648 |
| 17 | `blk.0.ffn_down_exps.weight · layer 0, expert 13, down` | Q6_K; `1024 × 2048` | 177158688–178879007 | 1,720,320 |
| 18 | `blk.0.ffn_gate_exps.weight · layer 0, expert 18, gate` | Q4_K; `2048 × 1024` | 286128672–287308319 | 1,179,648 |
| 19 | `blk.0.ffn_up_exps.weight · layer 0, expert 18, up` | Q4_K; `2048 × 1024` | 362158624–363338271 | 1,179,648 |
| 20 | `blk.0.ffn_down_exps.weight · layer 0, expert 18, down` | Q6_K; `1024 × 2048` | 185760288–187480607 | 1,720,320 |
| 21 | `blk.0.ffn_gate_exps.weight · layer 0, expert 31, gate` | Q4_K; `2048 × 1024` | 301464096–302643743 | 1,179,648 |
| 22 | `blk.0.ffn_up_exps.weight · layer 0, expert 31, up` | Q4_K; `2048 × 1024` | 377494048–378673695 | 1,179,648 |
| 23 | `blk.0.ffn_down_exps.weight · layer 0, expert 31, down` | Q6_K; `1024 × 2048` | 208124448–209844767 | 1,720,320 |
| 24 | `blk.0.ffn_gate_exps.weight · layer 0, expert 32, gate` | Q4_K; `2048 × 1024` | 302643744–303823391 | 1,179,648 |
| 25 | `blk.0.ffn_up_exps.weight · layer 0, expert 32, up` | Q4_K; `2048 × 1024` | 378673696–379853343 | 1,179,648 |
| 26 | `blk.0.ffn_down_exps.weight · layer 0, expert 32, down` | Q6_K; `1024 × 2048` | 209844768–211565087 | 1,720,320 |
| 27 | `blk.0.ffn_gate_exps.weight · layer 0, expert 39, gate` | Q4_K; `2048 × 1024` | 310901280–312080927 | 1,179,648 |
| 28 | `blk.0.ffn_up_exps.weight · layer 0, expert 39, up` | Q4_K; `2048 × 1024` | 386931232–388110879 | 1,179,648 |
| 29 | `blk.0.ffn_down_exps.weight · layer 0, expert 39, down` | Q6_K; `1024 × 2048` | 221887008–223607327 | 1,720,320 |
| 30 | `blk.0.ffn_gate_exps.weight · layer 0, expert 41, gate` | Q4_K; `2048 × 1024` | 313260576–314440223 | 1,179,648 |
| 31 | `blk.0.ffn_up_exps.weight · layer 0, expert 41, up` | Q4_K; `2048 × 1024` | 389290528–390470175 | 1,179,648 |
| 32 | `blk.0.ffn_down_exps.weight · layer 0, expert 41, down` | Q6_K; `1024 × 2048` | 225327648–227047967 | 1,720,320 |
| 33 | `blk.0.ffn_gate_exps.weight · layer 0, expert 47, gate` | Q4_K; `2048 × 1024` | 320338464–321518111 | 1,179,648 |
| 34 | `blk.0.ffn_up_exps.weight · layer 0, expert 47, up` | Q4_K; `2048 × 1024` | 396368416–397548063 | 1,179,648 |
| 35 | `blk.0.ffn_down_exps.weight · layer 0, expert 47, down` | Q6_K; `1024 × 2048` | 235649568–237369887 | 1,720,320 |
| 36 | `blk.0.ffn_gate_exps.weight · layer 0, expert 53, gate` | Q4_K; `2048 × 1024` | 327416352–328595999 | 1,179,648 |
| 37 | `blk.0.ffn_up_exps.weight · layer 0, expert 53, up` | Q4_K; `2048 × 1024` | 403446304–404625951 | 1,179,648 |
| 38 | `blk.0.ffn_down_exps.weight · layer 0, expert 53, down` | Q6_K; `1024 × 2048` | 245971488–247691807 | 1,720,320 |
| 39 | `blk.0.ffn_gate_exps.weight · layer 0, expert 63, gate` | Q4_K; `2048 × 1024` | 339212832–340392479 | 1,179,648 |
| 40 | `blk.0.ffn_up_exps.weight · layer 0, expert 63, up` | Q4_K; `2048 × 1024` | 415242784–416422431 | 1,179,648 |
| 41 | `blk.0.ffn_down_exps.weight · layer 0, expert 63, down` | Q6_K; `1024 × 2048` | 263174688–264895007 | 1,720,320 |


**Totals:** prefix and embedding ranges: `11,077,888` bytes; unique expert projections: `40,796,160` bytes; total `51,874,048` bytes. The 30 expert ranges represent original experts `[6, 13, 18, 31, 32, 39, 41, 47, 53, 63]` in layer 0. Each range is individually mapped to gate/up/down and the GGUF tensor descriptor; Q4_K and Q6_K types were taken from metadata, not inferred from the file’s Q4_K_M name.

## Response safeguards actually used

Each request was made to the pinned HTTPS resolve URL. Responses required exact HTTP 206 and matching range, total-file size and length. Redirects were limited to one per logical range and validated against the six approved HTTPS Hugging Face/CDN hosts. Identity encoding was requested; transfer-encoded bodies, ignored ranges, full-file responses, incorrect lengths/ranges, short/oversized bodies and unapproved redirects were rejected without body consumption. A shared streaming ceiling was enforced. There were no automatic retries. A 300-second transfer deadline and 10-second socket timeout applied.

The journal persisted a full reservation before each request and fsynced bounded receipts; an uncertain interrupted request is charged at its full reserved length. This run completed cleanly; no recovery attempt was made.

## Integrity assurance

The selected revision and HTTPS endpoint were pinned; HTTP ranges and local SHA-256 consistency were verified. The prefix hashes also matched the established V1.9.5E bytes. **This does not independently authenticate every expert weight against a signed publisher digest or a verified whole-file digest.** Content-Range, TLS and hashes computed from received expert bytes do not establish that stronger authenticity claim. The successful numerical result is native resident-versus-cache parity using identical received bytes.

The durable result is `artifacts/v1_9_5f/gate-b-live/result.json`; detailed request accounting is in the journal. No approval remains for any additional weight reads.
