# V1.9.5E — verified real dynamic expert union

9 November 2026, Asia/Calcutta. **PASS — GATE A ONLY.** User explicitly approved question `call_734f849e1c444fbca798288170994fde`, answer **Approve Gate A only**. Scope SHA256 `372399de6b558d517b8d49bf75c59ee408c8f552051c7ef67bbac0c57e74d10d`. Checkpoint `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`, file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`; native source `a34de8618b25dfc32ee43749db47d767a9f0a25d`. Approval is **exhausted**. No Gate B, expert weight read, complete learned two-token layer, full-model inference or generated token.

Two native learned routes:

- Token0original orderedIDs: `[41, 13, 6, 53, 31, 18, 39, 47]`.
- Token1original orderedIDs: `[13, 18, 41, 53, 32, 63, 6, 31]`.
- **10distinct original experts:** `[6, 13, 18, 31, 32, 39, 41, 47, 53, 63]`.
- **6common experts:** `[6, 13, 18, 31, 41, 53]`. Newly selected by token1:32and63;39and47occur only in token0.

The set is used only to deduplicate **storage retrieval**. Both native ordered top8lists and exact gate-weight bits remain unchanged for execution, including repeated expert use across tokens. All64scores/probabilities and token-specific post-attention hidden states are captured in the native report. No prediction, substitution, selected-weight renormalization or top-kreduction.

## Exact future expert ranges — no reads authorized or performed

| Expert | Projection | Type; dimensions | Inclusive bytes | Length |
|---:|---|---|---|---:|
| 6 | gate | Q4_K; `[2048, 1024]` | 271972896–273152543 | 1,179,648 |
| 6 | up | Q4_K; `[2048, 1024]` | 348002848–349182495 | 1,179,648 |
| 6 | down | Q6_K; `[1024, 2048]` | 165116448–166836767 | 1,720,320 |
| 13 | gate | Q4_K; `[2048, 1024]` | 280230432–281410079 | 1,179,648 |
| 13 | up | Q4_K; `[2048, 1024]` | 356260384–357440031 | 1,179,648 |
| 13 | down | Q6_K; `[1024, 2048]` | 177158688–178879007 | 1,720,320 |
| 18 | gate | Q4_K; `[2048, 1024]` | 286128672–287308319 | 1,179,648 |
| 18 | up | Q4_K; `[2048, 1024]` | 362158624–363338271 | 1,179,648 |
| 18 | down | Q6_K; `[1024, 2048]` | 185760288–187480607 | 1,720,320 |
| 31 | gate | Q4_K; `[2048, 1024]` | 301464096–302643743 | 1,179,648 |
| 31 | up | Q4_K; `[2048, 1024]` | 377494048–378673695 | 1,179,648 |
| 31 | down | Q6_K; `[1024, 2048]` | 208124448–209844767 | 1,720,320 |
| 32 | gate | Q4_K; `[2048, 1024]` | 302643744–303823391 | 1,179,648 |
| 32 | up | Q4_K; `[2048, 1024]` | 378673696–379853343 | 1,179,648 |
| 32 | down | Q6_K; `[1024, 2048]` | 209844768–211565087 | 1,720,320 |
| 39 | gate | Q4_K; `[2048, 1024]` | 310901280–312080927 | 1,179,648 |
| 39 | up | Q4_K; `[2048, 1024]` | 386931232–388110879 | 1,179,648 |
| 39 | down | Q6_K; `[1024, 2048]` | 221887008–223607327 | 1,720,320 |
| 41 | gate | Q4_K; `[2048, 1024]` | 313260576–314440223 | 1,179,648 |
| 41 | up | Q4_K; `[2048, 1024]` | 389290528–390470175 | 1,179,648 |
| 41 | down | Q6_K; `[1024, 2048]` | 225327648–227047967 | 1,720,320 |
| 47 | gate | Q4_K; `[2048, 1024]` | 320338464–321518111 | 1,179,648 |
| 47 | up | Q4_K; `[2048, 1024]` | 396368416–397548063 | 1,179,648 |
| 47 | down | Q6_K; `[1024, 2048]` | 235649568–237369887 | 1,720,320 |
| 53 | gate | Q4_K; `[2048, 1024]` | 327416352–328595999 | 1,179,648 |
| 53 | up | Q4_K; `[2048, 1024]` | 403446304–404625951 | 1,179,648 |
| 53 | down | Q6_K; `[1024, 2048]` | 245971488–247691807 | 1,720,320 |
| 63 | gate | Q4_K; `[2048, 1024]` | 339212832–340392479 | 1,179,648 |
| 63 | up | Q4_K; `[2048, 1024]` | 415242784–416422431 | 1,179,648 |
| 63 | down | Q6_K; `[1024, 2048]` | 263174688–264895007 | 1,720,320 |


Exactly**30unique projection regions /40,796,160bytes**. Gate/upQ4_K[2048,1024], downQ6_K[1024,2048], original expertaxis2in64stack. Each expert4,079,616bytes. Rows/block/strides checked from actual metadata; starts32-byte aligned, exact256-valueblocks144/210bytes, checked tensor/file bounds and original layer0identities. Projection scales/metadata stay with their quantization blocks. Metadata-derived ranges are not evidence of payload integrity; bytes have **not** been retrieved by E.

Potential common-expert payload24,477,696bytes across sixexperts. This is an opportunity, **not measured cache hits or speedup**. Current Dsource/provider reconstructs pertoken; cross-token preservation would need stable immutable union-source identity and fragment keys. After token0CPUcompletion, release its leases, evict only unused/unleased entries, retain exact common IDs if the reviewed provider supports it, then load token1exact misses. Even without cross-token retention, shared immutable union-source data can deduplicate the future network fetch while per-token caches remain bounded.

`gate-b-live`does not exist. Only `gate-a-live/gate-b-proposal.json` stores checked metadata. It preserves each token's order and sourcequantization, contains no weights and is not authorization. No new adaptive cache policy or unrelated optimization.
