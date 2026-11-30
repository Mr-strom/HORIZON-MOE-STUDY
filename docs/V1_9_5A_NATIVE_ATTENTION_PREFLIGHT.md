# V1.9.5A — pinned native attention preflight

8 November 2026, Asia/Calcutta. **READY FOR SEPARATELY APPROVED GATE A, native-preflight scope only.** The isolated CPU attention prefix compiles and executes with synthetic weights at authentic OLMoE dimensions. Sequential KV, prefill, nonzero RoPE, cancellation and staged ownership checks pass. No learned attention weights, real layer, full model, token generation or Gate A/B ran. Prior source-gate drafts are preserved in `artifacts/v1_9_5a/preapproval-docs`; their BLOCKED status is historical.

## Source recovery and provenance

Full source pin: **a34de8618b25dfc32ee43749db47d767a9f0a25d**, official ggml-org/llama.cpp, matching existing installed ggml0.28.0/b12015 provenance. Scoped offline lookup found no matching header in project source trees,19source archives or known ggml/llama Cargo package names. The user then explicitly approved **one source-header GET**, question `call_0ef30d0446734368bea43cfb45bccd47`, answer “Approve this one source-header read”.

Exact URL: `https://raw.githubusercontent.com/ggml-org/llama.cpp/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/models/models.h`.

**Actual126,257response-body bytes /one200response /zero redirects or retries**, under the fresh131,072cap. Exact Content-Length and Git blob **9a8602b9c4d66af6b1fe4e2c7878c8929c83b7ce** verified. Header SHA256 **7d28f36ce485af64557f45e28871e6cfdfdc795362ce5188b63226639ae9b337**. Full reservation was fsynced before the request; completed journal/atomic summary preserved. Source approval is exhausted. No other source, metadata, weight or checkpoint request occurred. HTTP/TLS overhead is not reported as body bytes.

Evidence: `offline-recovery.json`, `source-header/{models.h,journal.jsonl,summary.json}`, `source-approval.json` under artifacts/v1_9_5a. No production DLL, installed dependency or Windows setting changed.

## What actually compiled

The missing header's transitive attention include closure resolved locally:41verified files. Extending native model lifetime/support identified49verified sources and an unavailable Unicode header for **full tokenization**. Instead of fetching it or stubbing symbols, the target extracts the exact native empty-vocabulary constructor/destructor, original implementation structure and required native getters. Tokenization/loaders are not used. The final staging holds **50exact verified upstream files**; this is an inventory, not a claim that all50are compiled translation units.

The12compiled units are five generated units containing exact native method/structure definitions, original KV/memory/batch/hparams/I/O/mmap implementation units, and Horizon's authored attention harness.72source-span/method receipts bind generated definitions to pinned originals. The full **llama-kv-cache.cpp is unchanged**. The OLMoE attention-through-first-residual and post-attention normalization statements are extracted verbatim into a bounded `NativePrefix` test wrapper using the actual `llm_graph_context` helpers. Original models.h is compiled unchanged. A synthetic model subclass uses native base/model/vocabulary lifetimes and rejects loader calls; it is not a fake native ABI object.

This is **genuine pinned native attention-helper/KV execution**, not independently implemented attention or a standalone ggml numerical substitute. It is also **not** the unmodified full16-layer `llama_model_olmoe::graph` constructor, production `llama_context`, model loader or complete transformer layer. The test wrapper stops before router/experts and has no file/model input interface. Shared native methods/kernels are the reference, not independent checkpoint correctness.

Build: existing MSVC x64/SDK only, `/std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7 /DNDEBUG /DNOMINMAX /DGGML_SHARED /DGGML_BACKEND_SHARED`; fixed include paths/source/object whitelist; `/machine:x64 /debug /opt:ref,noicf`, existing exact-hash CPU/base import libraries plus Windows psapi. Exact commands: `scripts/build-v1_9_5a-attention.cmd`. No new CMake/dependency scripts or installs. MIT LICENSE retained alongside staged source.

Final executable `artifacts/v1_9_5a/native/bin/horizon_native_attention.exe`, SHA256 **816fa9e3cfbf35a33058ac8fe176b42d25febe649fb204935b65322277eb9762**. `native/native-build.json` records all input hashes before/after compile; driver verifies the binary and holds deny-write/delete locks on it and installed CPU/base DLLs through child completion. No backend auto-discovery or GPU DLL is used; CPU thread count1.

## Fixture and exact native mathematics

D2048,16queryheads/16KVheads, head128, original16-layer hparams with layer0KVfilter. All weights synthetic in memory. Q/K/output Q4_K, V Q6_K; four F32 normalization vectors. Synthetic F32 matrix element `( ((13*i+7*j+19*salt)%97)-48 )/4096`, salt1..4 for Q/K/V/output, quantized by the installed native implementation row-by-row. Norm scales `1+((i+salt)%11-5)/128`. Input token t: `(((37*i+11+29*t)%127)-63)/64`. No model weights are read.

Sequence: input RMS+scale → separate Q/K/V → flattened2048-value Q/K RMS+scale → head reshape → native NEOX RoPE → native F16KV stores/views → scaled causal attention/softmax → output projection → first residual → post-attention RMS+scale → F32 router-ready `[2048,T]` output. Epsilon1e-5F32 matches the recorded metadata; base10000, scale1, n_rot128, original context4096, extension0/attention factor1/betas32,1. Non-flash, no ALiBi/SWA/sinks/LoRA/control-vector modifications. No expert FFN or second residual is executed by this new fixture.

Reference evaluates this native prefix in one graph. Candidate evaluates native attention/first residual, synchronizes, copies the residual into owned F32 storage, retires/reset/frees that graph, then evaluates native post-attention normalization in a fresh graph. Immutable weights and KV outlive both. All captured graph intermediates are explicitly output-marked so allocator reuse cannot invalidate a stage comparison.

## Final numerical evidence

**48stage comparisons /104,452finite values bit-exact**, maximum absolute/relative error/RMSE **0**.764negative-infinity mask values are compared separately. This includes resident-versus-staged pos0, pos1 and fresh recovery after abort; it does not turn48into48independent model trials.

Two-token prefill versus sequential execution: **61,491finite values bit-exact**, max absolute/relative error/RMSE0. Raw QK entries for future/unused keys are excluded from this cross-scheduling comparison because the prefill cache already contains future K, while sequential padding does not; those logits are masked and unobservable. All softmax probabilities, observable attention outputs and final states are compared. The predeclared diagnostic bound `2e-5+1e-5*abs(reference)` was unused: observed results are exact, no tolerance was relaxed. Primary resident/staged comparisons always require bit equality.

Position0rotation is identity; position1Q rotation changes by up to **1.866391658782959**. The minimum pos1probability of attending the earlier token across16heads is **0.998916506767273**, with positive current-token probabilities. Mask cells/sequence IDs/positions, F16K/V conversion/readback and unchanged earlier KV entries pass. Two tokens are not long-context validation.

17named native check groups pass: one-token parity; sequential parity; causal/prior-token probabilities; position0/1rotation; F16KVroundtrip; retained KV across reconstruction; prefill; invalid positions; invalid capacities; native abort/fence; pre-entry cancellation; fresh recovery; native Q4_K single-row get-rows; stale views; premature-release/replay guards; teardown; unchanged packed bytes. The get-rows check uses a **synthetic** Q4_K row/local slot0, not real token50279weights.

Primary final raw report: `native-synthetic-7.stdout.json`, **675,843bytes**, SHA256 **6c3e9f9f7432cf73cb82034672feeb52078c91730f6613c6867b2f0157537560**. It retains complete reference stage arrays for positions0/1, dimensions, error summaries and test names. JSON null denotes masked negative infinity; finite floats use9significant digits, signed zero preserved. Candidate/prefill arrays were compared in memory and are not falsely claimed persisted. Derived `final-summary.json` excludes large arrays. Relative metric denominator floor1e-12; no NaN accepted. No throughput or SSD claims.

## Failures retained and corrected

Initial preparation referenced input-shift methods actually defined elsewhere. Initial compilation needed the native buft-list header, staged hparams.cpp, public KV memory metrics and NOMINMAX. Initial link exposed11missing native helper/getter symbols; exact pinned definitions resolved them. No guessed ABI or replacement numerical stubs were used.

**Three owned synthetic runs exited0xc0000005**, before parity success. Third fault was localized to scheduler allocation in ggml-base.dll,RVA1cb90. Size-only reservation followed directly by graph assignment was an invalid sequence for this tested allocator state. Corrected sequence: size query → checked **real `ggml_backend_sched_reserve`** → graph assignment → synchronous compute/fence. Explicit native backend-owned weight buffers also replace the earlier raw-arena backing. No claim of a general upstream bug or that every early fault was independently localized. No production process crashed or state changed. Failed receipts/stderr/build logs are retained. Subsequent four bounded synthetic runs succeeded, with the last two carrying17checks; final results above use the last run only.

## Commands and outcome

`python -B scripts/fetch_v1_9_5a_models.py --approved-source-only` ran exactly once after approval. Offline closure/preparation used `scripts/prepare_v1_9_5a_native.py`. Final build: `scripts/build-v1_9_5a-attention.cmd`. Final fixed-child invocations: `python -B scripts/run_v1_9_5a_native.py --plan-only` then the same driver without that flag.30-second child deadline/reap, bounded output and fixed executable/arguments; no arbitrary launch UI. Source retrieval, native fixture and regression commands/results are listed in TEST_RESULTS.

Read [KV/memory](V1_9_5A_KV_LIFETIME_AND_MEMORY.md) and [Gate A decision](V1_9_5A_GATE_A_DECISION.md). **Stop here; no Gate A/B request or complete-layer execution follows automatically.**
