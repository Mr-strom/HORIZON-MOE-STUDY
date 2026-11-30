# V1.9.3 — integration decision

7 November 2026. **One outcome: CONDITIONAL PASS — audit/current ggml components only. The actual native-seam completion criterion is NOT met.** The required C++ graph hook remains unbuilt/unexecuted because verified source retrieval stopped with an incomplete byte receipt. This is an operational build gate, not evidence that the proposed CPU seam is impossible or safe.

**Real OLMoE layer experiment: NO-GO at this point.** No weight or full-model execution is authorized or needed to finish the missing synthetic seam test.

## Required answers

1. **Actual pinned native graph seam executed? No.** Only previously implemented installed-ggml graph fixtures ran. C++ harness and patch are gated drafts.
2. **Native router exact IDs/weights?** Revalidated in the standalone ggml path; not yet through the new llama.cpp builder hook. Source identifies model-specific top-k/weight generation.
3. **Safe routing readback before binding?** Demonstrated in prior standalone fixture, source-supported native design documented; integrated hook untested.
4. **Selected FFNs on native CPU?** Yes in the regression (Q4_K gate/up,Q6_K down); not through the uncompiled new seam.
5. **Final result bit-exact?** Regression90 comparisons/157440values, errors0. There is **no new seam reference/candidate result**.
6. **Ownership/fences demonstrated?** Existing fixture lease/view/completion tests pass. Integrated prefix/suffix/backend/context/callback lifetimes not demonstrated.
7. **Stale slot/view risk?** Existing generation/source checks reject it. New native reuse must remain disabled pending equivalent tests. Shape equality or a native success status alone is insufficient.
8. **Reusable workspace safe?** Existing optional opaque CPU backend path retains flat context samples and abort/lease tests. This does not verify a guessed cplan ABI or the draft graph.
9. **Memory budget?** Executed regression plan41,750,528bytes; unexecuted native proposal44,896,256, both under48MiB component ceiling. Total-process/combined4GiB physical accounting unknown.
10. **Required backend change?** Default-null CPU provider at `build_moe_cache_slots` plus provider-specific source bank selection in `build_lora_mm_id`, explicit evaluated-router barrier, checked original-ID→slot mapping, completion/error channel, and provider-aware reconstruction/invalidation. Keep original IDs for LoRA/scales and native weights/reduction. Model loader/deferred residency is another later change, not solved by this hook.
11. **Ready for real layer? No.** First prove this native seam with synthetic weights, exact captures, cancellation and teardown. Do not treat prior learned single-expert parity as full-layer correctness or memory evidence.
12. **Smallest next milestone:** finish the **same pinned synthetic native-seam gate**, using an independently supplied verified offline source tree or a freshly approved source-only retrieval with durable per-body accounting before/through interruption. Then compile the isolated CPU target, validate arena/workspace preflight, run native reference/provider parity and failure tests. No new algorithms, workspace tuning, model reads or real-weight expansion.

## Architecture recommendation

Prefer the two-stage CPU router/provider/FFN boundary to integrating GPU-dependent `llama_moe_cache` or writing a new inference engine. Reuse native router, kernels, SwiGLU and reduction; provider controls only verified storage and mapping. Start with bounded owned copies and force graph reconstruction. Do not introduce live pointer mutation or claim zero-copy. A future scheduler path must explicitly separate asynchronous completion from submission, scheduler reset from synchronization, and cancelled callback traversal from a complete successful result.

This follows existing indexed/slot expert techniques; the proposed CPU provider is integration work, not a novel routing/cache algorithm. No performance superiority, sparse-model inference, coding quality gain or4GiB compliance is established.

## Preservation and rollback

All52 protected hashes are unchanged (`artifacts/v1_9_3-preservation-final.json`), covering production state/runtime/core and prior evidence. Existing debug binaries and source/check script were preserved under `artifacts/v1_9_3-before`. Normal desktop/frontend builds ran but no desktop/model was launched. No production DLL replacement, Qwen/backend/UI change, root dependency update, saved-chat edit, retained SSD-data read, OS setting change or new model access occurred.

To roll back, first preserve newer work, compare with `v1_9_3-before/source.zip`, and restore **only matching optional research crate edits** (Cargo feature/bin, runner/module declarations). Leave historical reports/source receipts/partial source and backups intact. Do not restore user state, models or runtime DLLs, and do not recursively remove project trees. New draft files are inert without their optional feature and validated native build. No source-recovery approval remains usable: its required clean accounting condition failed. Do not rerun source-fetch scripts automatically.

Stop after this decision. V1.9.4, real-weight retrieval and full-model integration have not begun.
