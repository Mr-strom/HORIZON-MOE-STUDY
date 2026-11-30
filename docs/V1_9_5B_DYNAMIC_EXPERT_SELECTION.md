# V1.9.5B — dynamic routing status

8 November 2026. **Gate A passed with separately approved real weights.** Authentic new layer-0 ordered expert IDs are **[41,13,6,53,31,18,39,47]**. They came from token50279's actual retrieved embedding row through learned attention/postnorm; neither old V1.9.4 nor synthetic-weight IDs were reused. No expert FFN executed.

Prepared path: explicit token50279Q4_K row → native get-rows/F32input → layer0input RMS → native Q/K/V → flattened Q/K RMS → NEOXRoPE → fresh F16KV/causal attention → output projection → first residual → post-attention norm → native64-way router/softmax/top8/gather. Original16-layer hparams,16Q/KVheads/head128, position0/seq0, KVcapacity256, epsilon1e-5F32 and pinned rotary parameters remain those verified in A.

The adapter's native router prefix is extracted unchanged from the pinned `build_moe_ffn` source. Fixed OLMoE arguments disable unrelated architectural branches, bias and selected-weight renormalization/scaling. Native selected order and F32gate bits were captured after successful synchronization. Ties follow that backend; no new tie rule or predictor. Reference and staged candidate **matched all19captured stages/34,953finite values**, original8IDs and gate bits, with zero absolute/relative/RMSE. No expert request followed.

Synthetic preflight evidence remains38stage/69,906finite values exact across initial parity+recovery,14check groups,0error. Those earlier observations are distinct from the new learned run. The original approval request envelope retains nullselection for digest consistency; the actual learned selection is recorded in `artifacts/v1_9_5b/gate-a-live/result.json` and `gate-b-proposal.json`.

Real raw report `gate-a-live/native.stdout.json`, SHA256 **315a9308fb6e6a8a2174d1acd2143107b4ffa762a18ee42eda2cc0d2b4d2c1d7**, retains decoded input/router-ready2048F32values, all64logits/probabilities, original8IDs/weights/bits, native dimensions/mask and parity statistics. KVcell0seq0pos0/F16roundtrip and equality checked in RAM; raw entire KVallocation is not claimed persisted. Source hashes, executable identity, recipe and receipts retained. Reports are model-derived activation traces, not source weights. Native/source owners exited; no waiting worker spans approvals.

|Native order|Original ID|F32gate value|Exact u32bits|
|---:|---:|---:|---:|
|0|41|0.06749801337718964|1032469606|
|1|13|0.06586998701095581|1032251096|
|2|6|0.05115421861410141|1028753174|
|3|53|0.046214327216148376|1027427132|
|4|31|0.03950975462794304|1025627387|
|5|18|0.037716079503297806|1025145901|
|6|39|0.03143914416432381|1023460949|
|7|47|0.028884518891572952|1022140218|

Selected probabilities sum **0.36828604340553284**, preserving the full64-way softmax's gathered probabilities rather than renormalizing top8.

The runner derived24projection descriptors from those **actual** IDs using the verified manifest and original expert-axis mapping. This branch is metadata-only and performed no Gate B request. Shared-kernel parity is not independent checkpoint correctness. A position0single-token prefix does not establish a full transformer layer, real FFNs, long context, sampling or token generation. Prior A two-token synthetic evidence remains separate.
