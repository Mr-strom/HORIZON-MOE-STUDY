# V2.0A-R — Synthetic logits and parity

## Result: not executed

No synthetic 16-layer forward pass ran. No logits or next-token ID were generated. There is no resident-reference versus provider-candidate comparison for this milestone.

The compiled OLMoE graph source contains final `output_norm` and `output` projection construction, but neither operation was linked into an executable or evaluated. V2.0A's metadata confirms a distinct output matrix and Q6_K metadata; metadata is not a computation result.

## Parity status

| Check | Result |
|---|---|
| 16 layer outputs compared | 0 |
| Router IDs/gate bits compared across layers | 0 |
| Final hidden states compared | 0 |
| Vocabulary logits compared | 0 |
| Argmax or tie behavior exercised | No |
| Maximum error / RMSE | Unknown; no values were produced |

The 4 V2.0A-R Python checks are source-wiring checks only. The 120 cache-prototype unit tests, 14 cache integration tests, and prior parity tests validate their own existing fixtures; they do not validate the new full-model path.

## Next parity requirements

Once an exact pinned native runtime is executable, compare a resident synthetic reference and the layer-aware provider path at each layer output, selected expert IDs/weights, final hidden state, Q6_K vocabulary logits, and deterministic argmax. Preserve native routing and reduction order. Report parity separately from any comparison to an independent implementation.

## Continuation: bounded synthetic logits wiring executed

The pinned CPU graph path now executed 16 sequential synthetic MoE FFN
subgraphs, then native RMS normalization, a small F32 16-by-32 synthetic
output projection, 32 logits and deterministic argmax (fixture index 6).
Resident and provider paths matched by exact F32 equality. This is only
control-flow/logits wiring. It does not execute the real full-vocabulary Q6_K
output matrix, the pinned model's final normalization weights, or a model
token. Detailed counts and limitations are in
`V2_0A_R_RUNTIME_RECOVERY_RESULT.md`.
