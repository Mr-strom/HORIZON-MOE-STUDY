# V1.9.5C — PASS: complete real layer0, staged native execution

9 November 2026, Asia/Calcutta. One separately approved experiment executed the real token50279embedding, native layer0attention/KV/normalization/router, eight learned expert FFNs, native weighted reduction and final residual. **26captured stages /96,393finite values bit-exact**, maximum absolute/relative error and RMSE0;255mask infinities checked separately. Final output F32 `[2048,1]`. No full model or token generation.

## Identity, approval and actual source

Checkpoint tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF, file OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf, revision **e26cdcd7368f20a8d5eb5926e07242ac69844819**. Native pin **a34de8618b25dfc32ee43749db47d767a9f0a25d**, existing verified CPU/base DLLs unchanged. Exact34ranges/conditions and approval call_33cbdea668164b1daea6918cec6f453e in V1_9_5C_GATE_B_APPROVAL. No previous approval reused.

Ten fresh prefix ranges11076736bytes plus24expert projections32636928bytes = **43713664new application response-body bytes**.68HTTPrequests/34redirects/34exact206responses, no retries, extras, source/HEAD/API or full download.79.7865392second transfer including prefix gate, under300. Journal fsynced each reservation/progress/completion; replay34complete, exact full charge. Prefix/local hashes and native source hashes match; independent checkpoint authenticity remains **unproven**. No raw source bank persisted. Approval exhausted.

## Actual native composition and reference

The original B target/9.4target remain unchanged. New generated targets live only under artifacts/v1_9_5c:

- Native prefix clone adds an explicitly **synthetic** quarantine mode for preflight. Real Gate B uses the preserved B learned-quarantine target, native model/attention/KV helpers and scheduler. It decodes the freshly retrieved one-row Q4_Kbank through native get-rows, retaining original token50279/localrow0.
- New native provider DLL derives from the verified V1.9.4adapter. It accepts checked owned2048F32postnorm and first-residual vectors instead of its old synthetic formula, retains original16-layer metadata where applicable, native scale0/no selected-weight renormalization, and calls the actual pinned `llm_graph_context::build_moe_ffn`. A checked selected-resident8expert bank is the reference; four unchanged Horizon caches/1024fragmentleases supply candidate banks. No64expert weight bank is fabricated.
- Final `ggml_add(mixture,ffn_inp)` plus native `build_cvec` with a valid empty control vector implements the exact pinned layer tail. The first attention residual, not normalized/router input, is the addend. An independent in-worker F32add check catches wrong residual operands.
- Separate fixed owned process/C ABI handoffs carry scalar/byte/F32data only. No private C++class, tensor/view or scheduler pointer crosses the stock-prefix and provider-extended layouts. Methods/classes are compiled consistently inside each target. No guessed cplan or production DLL replacement.

Reference and staged candidate prefix states are compared bitwise inside the native prefix; only after equality is established are identical owned state bits handed to the two suffix paths. Thus the candidate prefix genuinely executes, although the persisted shared handoff uses the reference capture known equal to it. This is a composition of pinned native helpers and native model math, **not** an unmodified monolithic llama_context/16-layer model execution. Shared source/kernels prove integration parity, not independent checkpoint correctness.

## Real execution sequence

1. After synthetic/code/hash/memory gates, retrieve fresh ranges1–10. Compare every old B prefix capture, input, original8IDs/order/gate bits,64logits/probabilities and all ten source hashes. Gate succeeded before range11.
2. Retrieve exactly24projections for **[41,13,6,53,31,18,39,47]**. Gate/upQ4_K `[2048,1024]`, downQ6_K `[1024,2048]`, model layer0/expertaxis2, exact whole blocks/ranges. No alternative expert requested.
3. With all34ranges now available in RAM, run a fresh prefix/reference-candidate pair with new KV, seq0/position0. This was CPU work only, no reread. It reproduced Gate A again; this is not continuation from a historical saved hidden state.
4. Current-run postnorm/residual plus the same learned router/expert bytes enter the native suffix. Native routing recomputes all scores and must match the prefix before expert use. Acquire verified leases, gather exact original expert bytes into checked local slots; native gate/up/SwiGLU/down/weighting/ordered sum/final residual execute. Reference/candidate arenas sequential.
5. CPUstatus plus synchronization, byte/generation/lease rechecks, owned capture, backend/context destruction, then lease release. Native/context and outstanding-work counters0, fixed children exit0/reaped. No raw checkpoint survives the completed run.

Gate bits **[1032469606,1032251096,1028753174,1027427132,1025627387,1025145901,1023460949,1022140218]**; original gathered probabilities sum0.36828604340553284. No forced IDs, replacement predictions or renormalization.

## Actual parity inventory

|Capture group|Finite values|Observed comparison|
|---|---:|---|
|19native prefix captures: input/scaled norms,Q/K/V,QKnorm/RoPE,KQ/softmax/value product,first residual,postnorm,64scores/probs,8weights,mask|34953|bit-exact;0absolute/relative/RMSE|
|Gate `[1024,8]`|8192|bit-exact /0|
|Up `[1024,8]`|8192|bit-exact /0|
|Native fused SwiGLU `[1024,8]`|8192|bit-exact /0|
|Down/individual FFNs `[2048,8]`|16384|bit-exact /0|
|Weighted contributions `[2048,8]`|16384|bit-exact /0|
|Native ordered mixture `[2048,1]`|2048|bit-exact /0|
|Native final residual/layer output `[2048,1]`|2048|bit-exact /0|
|**26captures total**|**96393**|**All exact; no divergent stage**|

255intended negative-infinity mask values compared separately. Relative denominatorfloor1e-12; no tolerance relaxed. Native F16KVconversion/readback and seq0pos0cell identity matched. All64router bits/probabilities, original IDs and gate-weight bits match across prefix, reference and candidate suffix.

**Capture limit:** `kqv_out` is the native attention value/head output **before WO**. WOprojection is executed by the pinned graph before the directly compared first residual; its standalone raw output is not separately captured. Unscaled internal RMS temporaries and unfused SiLU are not separate logged comparisons.26is the actual captured-stage inventory, not every ggmloperator. Neither absent metric is falsely reported as a direct zero-error measurement.

Primary files: `gate-b-live/complete-prefix.json`409293bytes/SHA256 **f21e945be1f907318a0595534b44b8faff1b6df14b69575cab67c6a768bcc9d2**; `complete-suffix.json`2634925bytes/SHA256 **abc1633f1d6b2e37beeaa83c79ded6400ebc02a08240ba52dfb1a0d8c4a1f79a**. Prefix retains reference arrays/shapes and internal comparison results; suffix retains both61440-value arrays and seven comparison records. Final2048values are the last2048suffix values. First four: −0.007446830160915852,−0.005538930185139179,−0.0022012759000062943,−0.001141129876486957. Full output min−0.2785924971103668/max0.5816598534584045; not a quality score.

## Preflight, failures and timing

Native attention/suffix builds succeeded from existing local verified source.7new worker/cache tests passed in debug and optimized profiles. Synthetic full-layer composition passed, including seven injected native failures/recovery with1024leases.19plan and15mocked transfer/handoff checks passed before retrieval. No learned corruption/negative rerun or extra download.

An initial Python tokenization typo prevented launch and was fixed. An initially successful debug synthetic run was followed by two30second timed-out debug attempts; only owned children were killed/reaped. Bounded phase logs proved continuing source/verification/failure-test work, reaching fault7at26.486seconds before recovery. No unexplained native crash. The isolated worker was rebuilt opt-level2 **with debug assertions, overflow checks and unwind retained**; no integrity pass was removed, native kernels unchanged. Final two optimized synthetic runs completed the same seven faults/recovery at about1.109/1.148seconds, inside the unchanged30second limit. No requests preceded those gates.

Header-audit development first misclassified authored horizon-provider.h as upstream, then matched the earlier preparation rather than the final slice script. The final audit verifies upstream Git blobs, frozen private graph-header hash and exact authored interface from the preserved slice script. It does not call authored edits upstream code. Source identities are in provider-header-check.json/native build receipts.

A post-run residual sanity assertion initially added parsed JSONdecimals as float64. Reconstructing each operand's F32bits before addition matched all2048native results; no native change, tolerance relaxation or learned rerun. All source/handoff hashes,34journal completions and complete reference/candidate arrays independently checked offline in final-result-validation.json.

One-run suffix observations: reference expert/final CPU16.0026ms, candidate17.1457ms; native candidate binding125.4595ms inclusive, pair254.4213ms inclusive. Construction/router/binding intervals overlap; no additive decomposition, A/Bspeedup, modeltok/s or SSD inference claim. More memory/timing evidence and exact commands in MEMORY_AND_LIFETIME/TEST_RESULTS.

## Scope and rollback

PASS for one complete **staged native layer0mathematical computation**, real learned bytes, explicit token50279, position0/emptyKV. Not full-model/token generation, learned long-context/multi-token correctness, stock scheduler/model-loader integration, independent checkpoint correctness, physical SSDstreaming or4GiBcompliance. No Qwen/chat/OS/runtime change. No new dependency versions or source retrieval: isolated manifest reused exact cachedsha2/serde_json and existing local cache crate.

Rollback: stop invoking the new Ctarget/scripts, retain receipts/source/build records. Existing A/B/9.4andproduction binaries/flags remain unchanged. Approval exhausted; do not rerun or advance automatically.
