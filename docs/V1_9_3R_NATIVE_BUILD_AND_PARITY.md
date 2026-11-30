# V1.9.3R — actual native MoE seam build and parity

8 November 2026. **PASS for the isolated pinned native MoE-method seam, synthetic CPU execution only.** This target compiles and calls real `llm_graph_context::build_moe_ffn` at commit `a34de8618b25dfc32ee43749db47d767a9f0a25d`. It is not another standalone ggml graph simulation. It also is **not** the complete `llm_build_olmoe`/`llama_context`/scheduler/model-loading path. [Source/method evidence](V1_9_3R_SOURCE_CLOSURE.md).

## What compiled

`scripts/build-v1_9_3r-native.cmd` builds five small translation units: generated native-moe-methods.cpp (15pinned graph methods), native-support-methods.cpp (original logger/LoRA lookup), original llama-hparams.cpp, original precision-policy method, and Horizon's C++ provider harness. The source has only declared storage-boundary hooks; `verify-v1_9_3r-methods.py` verifies native method identity after inverse removal of those edits. Router/FFN math is untouched. The reference path uses original expert banks; candidate uses selected banks through the new hook.

New isolated DLL: `artifacts/v1_9_3r/native/build/bin/horizon_native_seam.dll`. Record `native/native-build.json` contains exact DLL SHA/length, compiled source/header hashes, pin and tool flags. Linker uses import libraries generated locally from verified installed `ggml-base.dll` and `ggml-cpu-x64.dll`; their hashes/deny-write handles and runtime identity checks remain. No production binary replacement, GPU backend, loader, new dependency install or internal-C++ object FFI.

Initial failures are retained: export generator incorrectly rejected unrelated exports, then whole-unit linking exposed73missing symbols; source-method extraction had a definition-regex/duplicate-member correction, then one missing original native helper was added. These were corrected without native execution on those failed builds. A later Rust test compile needed qualified `key`/`Kind` imports. Final native compile/link and all executed parity tests passed. No tolerance was relaxed and no numerical discrepancy was encountered.

## Fixture and true native boundary

One synthetic layer,64original expert identities, top8, D=F256, one token/CPU thread. Three projection matrices per expert; Q4_K gate/up, Q6_K down; total synthetic bank8,159,232bytes. Inputs are deterministic and fixed, no files/model payloads. Cases `[0,0,1,2,3,4,5]` cover repeated, changed, near-equal and tied logits, native ordering, full hits/misses/mixed states.

Native path:

1. Actual native router matmul, full64-way softmax, native top-k, gather original probability weights. OLMoE's selected-weight normalization remains **false**, scale1, weighting after FFN. No custom tie rule.
2. Candidate's default-null provider hook evaluates the native expanded router prefix using opaque CPU backend, then explicitly synchronizes and reads exact original IDs/weights.
3. Freeze those exact bits into native-owned I32/F32 leaves; clear only graph edges. Keep original identity separate from sorted CPU storage slots. Cache loads exact selected projections, returns24verified leases, and copies packed bytes into native-owned contiguous8-expert stacks.
4. Same native builder creates indexed gate/up, native fused SwiGLU, Q6_K down, gate weighting and ordered expert-view/add reduction. No live data-pointer replacement and no graph-view ABI workaround.
5. Native synchronous execution+explicit synchronization completes before capture and byte rechecks. Backend/context teardown completes before returning to Rust; only then are leases released. Error/cancel never publishes a Snapshot.

The reference executes the same native method with complete64-expert resident stacks and no CPU provider. Its router and expert operations are conventional native execution. Full model attention, tokenizer, KV and real learned weights are absent.

## Actual numerical result

Fixed child command (30-second timeout, actual exit0, empty stderr): `target/debug/native_seam.exe > artifacts/v1_9_3r/native-parity.json 2> artifacts/v1_9_3r/native-parity.stderr.log`. Parent used Python subprocess.run with fixed arguments/no shell. Earlier successful output is preserved separately; final raw SHA256 `db38e4990460fe698faf65e9fa2aa707bca115057728e683e980f50893b96f24`.

- **42 FFN-stage comparisons /73,472values bit-exact**, maximum absolute/relative error and RMSE0. Six captures per case: gate, up, fused activation-product, down/individual expert outputs, weighted contributions, final mixture. There is no separate unfused SiLU tensor because the native operation is fused.
- **56original expert IDs/order,56gate-weight bit patterns and448router-logit values** compared exactly between reference/candidate. Native-selected IDs are not independently predicted. No renormalization or slot substitution.
- All source/reference/candidate packed bytes remain identical before/after native computation; original layer0 and each expert/projection mapping remain checked. Shape `[256,256,64,1]` reference versus `[256,256,8,1]` selected; Q4_K strides `[144,144,36864,2359296]` full /last294912selected; Q6_K `[210,210,53760,3440640]` full /last430080selected. Native-owned data checked16-byte aligned.
- Exact equality is the acceptance gate; the inherited error reporter denominator floor1e-12 does not hide any mismatch (all error values0).

Seven cache hit counts `[0,24,3,3,6,6,3]`, misses `[24,0,21,21,18,18,21]`, maximum2outstanding, pending peak73,728, cache peak1,019,904bytes. Native live-context/backend counter0after every return, and outstanding source jobs0at end.

## Tests and boundaries

Combined `scripts/check-native-seam-preflight.cmd`: **152passed**,0failed/ignored (135library+3comparison+14cache integrations), including **five new compiled-seam tests** plus the pre-existing missing-build guard. Actual new tests exercise full seven-case native parity, cancellation before binding/queued loading/before expert compute, abort inside CPU evaluation with24leases, stale generation/wrong projection/provider failure/shutdown recovery, eviction pressure and owned captures across context reconstruction. Existing cache corruption/stale-completion/invalid-route/view/cap/source-worker tests also pass; they remain distinguishable from new native-seam tests.

The native test API exposes only owned result vectors, not reusable tensor pointers/view tickets. Changed requests reconstruct native contexts; no claim of persistent full-native graph replay. Existing graph fixture's stale-view/cap/workspace tests passed unchanged. No arbitrary native crash was induced, scheduler integration wasn't run, no GPU/weights/SSD/model-generated Python executed. Exact regression commands/counts are in TEST_RESULTS.
