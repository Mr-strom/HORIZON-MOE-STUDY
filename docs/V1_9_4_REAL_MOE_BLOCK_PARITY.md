# V1.9.4 — real MoE block evidence

8 November 2026. **PASS for A: real learned router +eight selected learned FFNs +native weighted reduction, on deterministic synthetic activations.** Gate A and Gate B were independently approved and completed. This is not a complete transformer layer, model or token-generation result.

Preparation: new isolated router/MoE targets built;9offline router tests,11mocked batch-transport tests and159research tests passed. Actual-dimension synthetic preflight compared six native FFN stages and tested seven failure modes before any Gate B request. Prior V1.9.3R42comparisons/73472values remain historical synthetic evidence and are not reused as real results.

## Original acceptance plan (now executed)

The router-only Gate A acceptance requirement was to record all 64 scores/probabilities and exact original top-8 IDs/order/weights, rejecting any mismatch before publication. Gate A alone met only router preparation. The separately approved Gate B result below establishes the complete MoE block in the stated scope.

After independent Gate B approval, the primary comparison must use identical acquired learned router/expert bytes and synthetic input in a conventional native resident reference versus Horizon's verified cache-backed native provider. Compare native logits/IDs/weight bits; selected gate/up/native SwiGLU/down; individual expert FFNs; weighted contributions and original ordered reduction. Quantized source bytes, metadata and ownership are checked before/after. A compact selected-resident reference or sequential resident-expert reference must explicitly preserve original ID mapping; it must not pretend that unread64-expert weights have been authenticated or loaded.

Shared kernel/source parity is not independent model correctness. A secondary independently constructed reference can add evidence but must be labeled by its shared dependencies. No tolerance is to be relaxed if the first differing stage exposes wrong IDs, weights, layout or arithmetic. Stop on failure; do not request replacement weights automatically.

## Actual learned-weight execution

Pinned checkpoint: TensorBlock OLMoE-1B-7B-0924-Instruct Q4_K_M at `e26cdcd7368f20a8d5eb5926e07242ac69844819`. Router F32; selected gate/up Q4_K; selected down Q6_K. Original layer0, native IDs/order **[16,41,9,20,61,38,5,35]**. The same synthetic2048-element activation from Gate A was used; no preceding transformer state/norm/attention.

Fresh Gate B router reproduced Gate A's SHA and all native logits/weight bits before any expert request. Both block paths independently recomputed real routing and compared all64logit/probability bit patterns and original8IDs/weights; no renormalization. The reference's eight selected experts were native-resident before its router call; candidate retrieved the same projections after native router readback using four bounded cache shards. Both execute the pinned real `llm_graph_context::build_moe_ffn`, original indexed matmuls/SwiGLU/reduction, with checked original-ID→local-slot mapping. Unselected64-expert descriptors are metadata-only; no unread expert is fabricated/executed.

| Stage | Values compared | Equality /max abs /max relative /RMSE |
|---|---:|---|
|gate, [1024,8]|8192|bit-exact /0 /0 /0|
|up, [1024,8]|8192|bit-exact /0 /0 /0|
|native SwiGLU product, [1024,8]|8192|bit-exact /0 /0 /0|
|down /individual FFN outputs, [2048,8]|16384|bit-exact /0 /0 /0|
|weighted contributions, [2048,8]|16384|bit-exact /0 /0 /0|
|native ordered final sum, [2048,1]|2048|bit-exact /0 /0 /0|
|**Total**|**59,392 across6stages**|**All exact; no divergent stage**|

No tolerance change. All25transport/source hashes agree with the native report; source/cache/native packed bytes remain unchanged through computation. The final report includes both raw output arrays, fresh router bits, original IDs/gates, per-projection SHA256 and measurements.

`python -B scripts/run-approved-real-moe.py > artifacts/v1_9_4/gate-b-run.log 2>&1`: exit0. New fixed Rust worker `target/debug/real_moe.exe`, stdin-only approved payload; native child exit0/empty stderr. Raw `gate-b/parity.json` **2,508,064bytes**, SHA256 **4641162d315298803a423a828b8c39b5cb6f62b2f6d330f0708d3cb0c76e9f2f**. Derived `final-summary.json` does not alter primary results. No raw weight files persisted.

Cache:0hits/1024misses (single cold-ish materialization; no warm follow-up);32,636,928bytes source→cache,32,636,928peakpayload; max2outstanding, pending peak73,728included,1024leases through completion. Native/context and outstanding-work counters0at return. No repeated learned negative tests or downloads.

One-run observations: candidate router176.5µs; readback5.2µs; provider binding167,834.3µs inclusive of verification/wait/copy; candidate expert+reduction15,736.9µs; reference15,636.8µs; pair wall300,638.6µs includes validation/captures/comparisons. Reference router first-call1,412.7µs differs in warm-up state. No speedup/A-B/statistical claim, no tokens/sec or SSD extrapolation. Inclusive construction/binding intervals overlap and must not be added.

Primary reference and candidate share pinned model builder and CPU kernels. This proves cache/provider storage equivalence for these supplied weights/inputs, not independent model correctness/authenticity. Independent f64 router sanity comparison was retained at Gate A (max logit deviation5.2154e-08); no second independently implemented complete FFN/model was run.

Claim A is supported in this limited scope. Claims B/C/D remain **not executed**; see COMPLETE_LAYER_GATE.
