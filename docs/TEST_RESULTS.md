# Eight real autoregressive tokens — PASS (2026-11-10)

**PASS:** one persistent Horizon session decoded positions0–7, predictions
**47111,570,13,500,15,313,7798,481**, from input50279. Separate standard pinned
llama_decode context used identical autoregressive inputs. All402,432 logits,
262,144 hidden values,1,024 gate values and2,048 prior-attention values bit-exact
(**667,648 F32**, max absolute/relative error/RMSE0);1,024 ordered expert IDs match.
All16 KV owners retained, all prior cells integrity-checked;1024 completion-held
leases/layer; position8 rejected, stale session rejected, no workers remain.

One candidate58.450818s, one sequential reference6.878773s including load;
median tokens2–8 **6.992848s**. Expert delivery/execution phase30.052706s dominates;
resolver15.221046s, lease verification13.188274s nested inside; graph remainder
0.387041s. Logical file API time4.444247s. No physical disk/cold-cache claim.
Cache each token0hits/16,384fragment misses/0evictions; policy unchanged.
Read total **8,647,906,848 /12,884,901,888 bytes**. Named plan
**1,042,900,864 /1,610,612,736 bytes**; observed candidate peak job commit
**424,525,824**, peak-WS407,519,232, private sample420,716,544. Reference peak job
commit4,311,150,592 under7GiB. No whole-system4GiB claim.

Builds: incremental native/output/launcher, clean reference wrapper, isolated
release Rust worker, frontend/typecheck all pass. Worker tests17pass; cache/native
137pass; core/reliability86pass,8approval-gated ignored; frontend6pass; trusted
static evaluator6pass; formatting pass. No production desktop/evaluator inference.
Protected702checked/700match, same2documented test-source exceptions,0new/missing;
saved-state excluded without access, original baseline unchanged. Prior14 rollback
copies and8JSON receipts verified unchanged. No network/dependencies/model writes,
UI launch, retries, ninth prediction or further experiments.

Exact commands, per-position timings/memory, limitations and source pins are in
`V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`; structured evidence in existing
`artifacts/v2_0a_r/real-token/{comparison-eight,eight-token-measurements,eight-preflight,eight-protected-check,eight-closeout}.json`.
Cancellation fault tests are synthetic; the one learned sequence completed normally.
# Two real autoregressive steps — PASS (2026-11-10)

**PASS.** Same native session/model and16 distinct retained F16 KV owners:
`50279@0→47111`, `47111@1→570`. One separate pinned standard `llama_decode`
context processed both explicit batches.100,608 logits,65,536 layer-output
values,256 gate values and512 prior-attention probabilities bit-exact:
**166,912 F32 values**, plus256 ordered expert IDs. All absolute/relative
errors and RMSE0. Token0 also matches the old validated logits. Native F16
cell/position, mask/RoPE, model/KV identity and unchanged first-cell hash checks
passed at every layer. All256 position1 head probabilities on token0 are
positive and bit-exact with the reference. No third decode or learned retry.

| Executed checks | Actual result |
|---|---|
| Native `horizon_learned_output`, owned launcher, clean `horizon_real_reference` builds | Passed; existing pinned libraries reused; CPU only. |
| Isolated worker `cargo test --offline --manifest-path artifacts/v2_0a_r/real-token/worker/Cargo.toml` |17passed,0failed/ignored; includes actual native synthetic retained-KV positions0/1 and abort/synchronization, source-budget and cache faults. |
| Same worker `cargo build --offline --release ...` | Passed;6.58s; retained unused legacy-helper warnings. |
| Candidate `--plan-real`; launcher `self-test` | Bounds and hard job-limit setup/query passed; no checkpoint reads. |
| Launcher `candidate-two` | Exactly once; exit0;17.178825s; one session,32 complete layer evaluations, two heads;1024 completion-protected leases per layer; safe destruction/stale handle and position2 rejection. |
| Launcher `reference-two` | Exactly once, sequential; exit0;6.180119s including model load; one standard context, explicit KV positions -1→0→1. |
| `scripts/compare-first-real-token.ps1 -TwoToken` | PASS; full logits/routes/layer outputs/prior probabilities and retained identities exact, no tolerance relaxation. No model execution. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` |123unit+14integration passed;0failed/ignored. |
| `cargo test --offline -p horizon-core --features reliability-tests` |86passed;0failed;8approval-gated ignored. Includes ordinary core checks. |
| `npm test`; trusted `python -B scripts/test_code_verification_static.py` |6+6passed; no generated candidate code executed. |
| Workspace and isolated worker formatting | Passed. |
| Exclusion-aware protected verification |702checked;700match, two same known source exceptions;0missing/new differences; actual saved-state path excluded without access. |

Per-token payload bytes1,228,254,336 /1,059,695,744, total2,287,950,080 plus
metadata1,782,304 =**2,289,732,384** /3,221,225,472 authorized. The cumulative
counter is not reset between tokens. Each token:0 cache hits/16,384 fragment
misses,487,587,840 expert bytes source-verified and separately loaded directly
by the actual Rust cache. Token1 reuses native non-expert weights; no cache
policy campaign. Logical file read seconds2.199760 /0.758383; physical SSD
traffic and OS-cache warmth unmeasured. No full-checkpoint hash repeated.

Named plan1,009,346,432 /1,610,612,736; no new KV allocation at position1.
Candidate cumulative job peaks through tokens403,124,224 /406,700,032;
lifetime peak-WS counters385,789,952 /388,804,608. Largest per-token private
samples398,102,528 /401,276,928. Reference peak job commit4,311,117,824 under
7,516,192,768. Peak counters are cumulative through each token, not reset.
Candidate token wall9.416056 /7.378379s; native expert graph intervals3.281448
/3.220538s include binding1.510825 /1.489727s. Reference decode/sync0.082247
/0.074322s excludes load; reference process wall above includes it. No sustained
rate, device-I/O throughput or whole-runtime4GiB compliance claim.

Updated only existing experimental native/Rust/comparator code and these
reports. New two-step receipts stay in the existing `real-token` evidence
directory, preserving the old one-token JSON outputs and11 hash-verified
software/source rollback copies. Full commands, measurements and limits are
in `V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md` and `real-token/two-preflight.json`.
No Qwen/production DLL/model writes, saved-chat/state access, Windows changes,
network, downloads, dependencies, or further generation. Production desktop
build/UI launch and approval-gated Qwen/evaluator inference were not run.
Cancellation fault evidence is synthetic; the one learned sequence completed
normally with abort callbacks, fences and owned-child timeout protections.

# First authentic OLMoE next-token prediction — PASS (2026-11-10)

**PASS — VALIDATED REAL TOKEN.** Explicit input `[50279]`, position0, no
automatic special-token insertion; deterministic argmax **47111**. Actual
local learned embedding, all16 complete native layers through the Rust cache,
final RMS norm and full-sized Q6_K head. Separate unmodified pinned standard
`llama_decode` reference selected47111. All50,304 logits +32,768 layer outputs
+128 gate values bit-exact (**83,200 F32 values**); 128 original expert IDs and
ordering exact. Maximum absolute/relative error and RMSE0. No learned reruns.

| Executed command/check | Actual result |
|---|---|
| CMake build `horizon_learned_output horizon_learned_exec horizon_once_launcher`, Release /2jobs | Passed; test-only libraries/owned launcher. Initial launcher C2664 fixed with C++17 before execution. |
| Clean pinned source configure/build `horizon_real_reference`, Release /2jobs | Passed; unmodified `source-pinned` core; build-log window368.35s (approximate wall). |
| `cargo test --offline --manifest-path artifacts/v2_0a_r/real-token/worker/Cargo.toml` | **17passed**,0failed/ignored;0.33s. Additional focused native ABI test1passed. |
| `cargo build --offline --release --manifest-path artifacts/v2_0a_r/real-token/worker/Cargo.toml` | Passed; final5.79s; four retained unused legacy-helper warnings. |
| `horizon_once_launcher.exe self-test`; candidate `--plan-real` | Job setup/query and computed read/component bounds passed; no payload reads. |
| `horizon_once_launcher.exe candidate` | Exactly once, exit0,8.832470s; all16 layers, head/logits,1024 protected leases per layer; opaque-session teardown/stale ID rejection. |
| `horizon_once_launcher.exe reference` | Exactly once, exit0,6.553709s, sequential; standard native model load/decode; complete independent logits and layer/route traces. |
| `scripts/compare-first-real-token.ps1` | **PASS**, all logits/layer outputs/expert IDs/gate bits exact. No checkpoint reads or inference. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | **123unit +14integration passed**,0failed/ignored. Unit phase29.22s. |
| `cargo test --offline -p horizon-core` | **84passed**,0failed;7real-experiment tests ignored. |
| `cargo test --offline -p horizon-core --features reliability-tests` | **86passed**,0failed;8ignored. Configurations overlap, not unique totals. |
| `npm test`; `npm run build` | **6passed**,0failed; TypeScript/Vite build passed. |
| `python -B scripts/test_code_verification_static.py` | **6passed**,0failed; trusted static tests only, no candidate code execution. |
| Workspace +isolated-worker `cargo fmt ... -- --check` | Passed. |
| Scoped protected-file comparison |702checked;0missing; two known test-only source exceptions; production saved-state path excluded without file access. No baseline rewritten. |

Candidate payload reads **1,228,254,336** plus metadata1,782,304 =
**1,230,036,640** bytes /1,610,612,736 authorized. The payload includes an
explicit487,587,840-byte selected-expert verification read and the same amount
loaded directly from file by actual Rust cache misses, plus253,078,656 mandatory
non-expert/embedding/head bytes.16,384 misses,0hits; cache peak32,636,928bytes.
Logical file API read time1.613977s; physical SSD traffic/cache warmth unknown.
Named plan992,569,216 /1,610,612,736; candidate job peak commit402,927,616,
observed peak WS385,900,544. Reference job peak commit4,311,093,248 /7,516,192,768;
observed peak WS4,275,195,904. Hard job ceilings are commit limits, not global
physical-memory guarantees. Minimum sampled available RAM5,624,483,840 candidate,
2,145,185,792 reference. No experiment process remains. No network, GGUF writes,
full-checkpoint RAM mapping, new dependencies, GPU compute, Qwen/chat/state or
Windows changes. Actual source used the existing acquisition receipt and exact
metadata hash; no repeated full-file hash. No throughput or4GiB claim.

New isolated source: `artifacts/v2_0a_r/real-token/worker`; native
`full_layer_learned.cpp`, `model_output_learned.cpp`, `learned_layer_exec.cpp`,
`once_launcher.cpp`, `real_reference.cpp`, test-harness CMake targets; comparator
`scripts/compare-first-real-token.ps1`. Passing synthetic sources/executables
preserved. Reference shares pinned kernels but uses the unmodified full-model
graph/controller; it is not an independent-kernel oracle. Independent per-op
KV/attention/FFN traces were not captured; all layer boundaries/logits were.
Cancellation fault regression used synthetic fixtures; the single learned run
completed normally with abort/fence protections enabled.
The production desktop/Tauri executable was not rebuilt or launched; its sources
were unchanged. Approval-gated Qwen/evaluator inference tests stayed ignored.
CPU utilization peaks and checkpoint-specific reference read counters were not
measured. Final `real-token/closeout.json` freezes output/software hashes and
records zero owned processes; `protected-final.json` repeats the exclusion-aware
702-file preservation check after all builds. No learned computation repeated.

Full absolute binaries/build/run commands, accounting, ownership and limitations:
`docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`. Receipts/logits/source pins:
`artifacts/v2_0a_r/real-token/{preflight,build,candidate,reference,comparison}.json`
and both `*-resources.json`. Stop after this one prediction.

# Authorized OLMoE partial resume — acquisition PASS (2026-11-10)

No inference. The exact pinned checkpoint was promoted without overwrite only
after complete size and published SHA-256 verification; post-promotion streaming
rehash passed. Size 4,213,512,736; SHA-256
`52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`.
New confirmed range bodies 4,112,152,879 bytes = 4,112,087,343 missing + 65,536
overlap. 247 range GETs / 494 HTTP messages, zero application retries, zero
unresolved in-flight range reservation. Elapsed 3,674.904 s. Original partial
and prior journal unchanged. Previous two conservative charges remain separate.

| Executed check | Actual result |
|---|---|
| `scripts/test-horizon-resume-bounds.ps1` | Passed: 246 contiguous 64-bit intervals totaling 4,112,087,343; last 1,669,423 bytes; valid overlap response; 9 malformed response/interval rejection cases; syntax checks. No network. |
| `scripts/resume-approved-olmoe.ps1 -RunDir artifacts/olmoe-acquisition/resume-79831efa862847ac8fe8695ce7e87c83` | PASS: verified/copied old prefix; exact overlap; 246 committed missing ranges; full hash; no-overwrite promotion. Only authorized pinned Range GETs. |
| Internally: `scripts/inspect-acquired-olmoe.ps1 -RunDir <same>` | PASS: 1,782,304 bytes inspected; GGUF3 / 39 fields / 195 descriptors match pinned manifest; gpt2/olmo / vocabulary50,304; exact directory hash. |
| `scripts/verify-olmoe-resume-receipts.ps1 -RunDir <same>` | PASS: every committed interval and response audited, cumulative byte sums, promoted file hash, original partial hash, prior journal preservation. |
| `scripts/test-horizon-acquisition-bounds.ps1` | Passed: 9 boundary cases, 4,019 simulated chunks / final334,368; syntax. No network. |

New scripts: `horizon-resume-bounds.ps1`, `test-horizon-resume-bounds.ps1`,
`resume-approved-olmoe.ps1`, `verify-olmoe-resume-receipts.ps1`. Updated existing
integration/readiness reports. No runtime or application source changed.
Native/Rust/frontend/evaluator builds and inference suites were not run for
this acquisition-only task. No model execution, saved-state access, protected
baseline rewrite or Windows configuration change. Full protected scans were
not run because saved state is excluded. Confirmed range bodies are an
application counter; transport prefetch/drain is unmeasured. Redirect advertised
body lengths total280,722; no redirect bodies explicitly read. The separate
earlier identity API consumed4,800 bytes. Detailed evidence and exact absolute
commands: `V2_0A_R_REAL_TOKEN_APPROVAL_READINESS.md` and
`artifacts/olmoe-acquisition/resume-79831efa862847ac8fe8695ce7e87c83/final-audit.json`.

# V2.0A-R — latest result: complete synthetic layer 0 (2026-11-10)

**PASS — COMPLETE HORIZON LAYER (synthetic only).** The reused native
V1.9.5F attention/KV prefix now feeds the pinned native router and
execution-time expert graph backed by Horizon's real Rust cache. The complete
layer-0 staged path, including attention, F16 KV, Q4_K/Q6_K expert FFNs,
weighted reduction and final residual, matched the resident native reference
bit-exactly across 26 stages / 96,393 values. No checkpoint weights, network
requests or production Qwen changes. This is not a normal `llama_context`
graph or pretrained-model inference. Details and limitations:
[`V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`](V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md).

| Command | Result |
|---|---|
| `cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_full_layer_prefix horizon_full_layer_exec --parallel 2` | Passed; incremental build 7.47 s. |
| `cargo test --offline --manifest-path artifacts/v2_0a_r/full-layer/worker/Cargo.toml` | **10 passed**, 0 failed. |
| `cargo build --offline --release --manifest-path artifacts/v2_0a_r/full-layer/worker/Cargo.toml` | Passed; 3.82 s. One test-only `IDS` dead-code warning. |
| `horizon-full-layer-provider.exe --synthetic-full-layer` | Exit 0; complete staged layer 0; 96,393 values exact; 9 safety cases passed; about 4.1 s whole command. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | **123 unit + 14 cache integration tests passed**, 0 failed. |
| `cargo test --offline -p horizon-core` | **84 passed**, 0 failed; 7 approval-gated tests ignored. |
| `cargo fmt --all -- --check`; worker manifest format check | Passed. |
| `python -B scripts/verify_v2_0a_r_protected.py` | 703 checked; 701 match; two previously intentional test-only source hash mismatches; no baseline changed. |

Resource samples: 378,545,152-byte component plan under 402,653,184 bytes;
cache payload/copy 32,636,928 bytes; peak 1,024 leases, zero outstanding at
exit. Candidate sampled private bytes 126,181,376 and working set 131,440,640;
not process peaks or whole-system RAM bounds. The measured suffix interval was
377.95 ms, including resident/provider evaluation and warm replay; the
candidate graph took 173.22 ms and its Rust binding 21.68 ms. No
frontend/evaluator build was run because application/UI/evaluator sources
were unchanged.

# V2.0A-R execution-time provider layer-identity continuation (2026-11-10)

**Verdict: PARTIAL.** Extended the test-only native resolver ABI to carry the
actual graph layer index into Horizon's Rust route/cache identity. A focused
FFI test bound the same eight expert IDs at layers 0 and 1 and verified that
all 24 projection leases in each binding carried the correct, distinct layer
identity. The genuine pinned CPU execution-time router/MoE fixture still
passed reference parity and lease/cancellation checks. The full OLMoE layer
was not executed: the native executable still calls `llm_graph_context::
build_moe_ffn()` directly with D=F=256 and no `llama_model_olmoe` graph or
KV-cache context. This is not a complete-layer result.

| Command | Result |
|---|---|
| `cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_native_seam_exec --parallel 2` | Passed; 7.87 s; test-only bridge DLL 2,059,776 bytes, SHA-256 `0a86785c981234b7c8bf1f5d8c87e2420557b7300f50850fa83ade65288f4951`. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam layered_ffi_uses_distinct_cache_identities_for_same_experts -- --nocapture` | 1 passed; Rust callback bound same original IDs in two layers; 24 lease identities distinct per layer. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam execution_time_resolver_runs_after_native_routing_with_real_rust_cache -- --nocapture` | 1 passed; native router/MoE FFN fixture; IDs/gate bits unchanged; all six captured FFN stage arrays (10,496 values) bit-exact; cancellation observed with 24 leases retained through CPU sync. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | 123 unit tests and 14 cache integration tests passed; 0 failed/ignored; 29.76 s. |
| `cargo test --offline -p horizon-core` | 84 passed, 0 failed, 7 approval-gated ignored; 14.12 s. |
| `cargo fmt --all -- --check` | Passed. |
| `python -B scripts/verify_v2_0a_r_protected.py` | 703 checked, 0 missing, 701 match. Two mismatches are the requested test-only bridge files documented with old/current hashes in `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`; protected baseline was not modified. |

The native resolver still executes with one task/thread, Rust panics are
contained at the FFI boundary, and lease cleanup occurs after synchronous
backend completion. The current fixture's sampled process values were
17,264,640 private bytes and 23,633,920 working-set bytes; these are samples,
not peaks. The only allocation plan measured remains the reduced FFN fixture's
44,896,256 bytes. An authentic-dimension full-layer allocation was not
calculated or executed. Frontend/evaluator checks were not run because no UI,
evaluator or application build inputs changed; full native application builds
were not needed for this test-only DLL change.

Protected file hash changes are deliberate and confined to the requested
test-only integration. Original hashes remain in
`artifacts/v1_9_5f/protected-before.json`; no protected baseline was rewritten.
The experiment used no network, checkpoint weights, GPU, production Qwen,
saved chats or Windows configuration. The next smallest engineering step is a
test-only authentic `llama_model_olmoe` graph setup with a valid pinned CPU
`llama_kv_cache_context` and provider injection through the real graph params;
do not promote the existing FFN fixture to a layer result.

# V2.0A — CONDITIONAL: full-model runner remains unimplemented

## Explicit checkpoint download recovery (2026-11-10)

**PARTIAL — HTTP response ended prematurely.** A fresh authorized logical
download made two HTTPS requests (one redirect, then 200/exact length), with
no automatic retry or additional API/model request. Confirmed consumed body
and written bytes both total 101,425,393. The partial file has the same size
and SHA-256 `64108ccc14c39c6a6a40327f5095ee281119f33ef01439cbfa380395a07469e6`.
The final destination is absent. Full-file verification, promotion and bounded
GGUF inspection were not completed. The new full in-flight reservation remains
charged conservatively; the previous attempt's reservation and zero-byte
partial were preserved separately. Transport prefetch bytes are unknown.

| Check | Actual result |
|---|---|
| `scripts/test-horizon-acquisition-bounds.ps1` | Nine offline cases passed; 4,019 simulated chunks, final length 334,368; syntax check passed. |
| `scripts/acquire-approved-olmoe.ps1 -Mode Download -RunDir <recovery run>` | Failed closed on `ResponseEnded`, 4,112,087,343 additional bytes expected; no retry. |
| Partial `Get-Item` / streaming `Get-FileHash` | Size equals durable consumed/written count; partial-only digest recorded. |
| `scripts/inspect-acquired-olmoe.ps1` | Prepared; PowerShell syntax check passed; no checkpoint inspection executed because acquisition is incomplete. |

Receipts and exact commands are in
`artifacts/olmoe-acquisition/recovery-7ab59c509b954642938fd8dfbaa460d7/`
and `docs/V2_0A_R_REAL_TOKEN_APPROVAL_READINESS.md`. No runtime code changed,
so native/Rust/frontend suites were not rerun. No inference, saved-state
access, production Qwen change or Windows/dependency change occurred.

## Approved OLMoE checkpoint acquisition attempt (2026-11-10)

**BLOCKED — no checkpoint acquired.** The pinned revision API returned
4,800 body bytes and confirmed the exact file, size 4,213,512,736 and published
SHA-256 `52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`.
The single logical model attempt followed one approved redirect and received
200/exact length, but failed locally before reading body bytes because
`Math.Min` selected a 32-bit overload. The newly created partial is zero bytes;
the final destination is absent. Entire in-flight reservation remains charged
conservatively; transport prefetch is unknown. No retry was performed.

| Command/check | Result |
|---|---|
| `scripts/acquire-approved-olmoe.ps1 -Mode Verify -RunDir <recorded run>` | Passed source identity, no-overwrite and disk guards; about 1.08 s. |
| Same script `-Mode Download` | Failed before first body read; about 3.10 s; no overwrite, hash verification or metadata inspection. |
| `scripts/test-horizon-acquisition-bounds.ps1` | Passed nine offline boundary cases, 4,019 simulated 1 MiB-or-smaller chunks and syntax check; zero network requests. |
| Protected hashes excluding saved state | 702 checked, none missing, only the two known test-only source differences. |

The corrected streaming helper was not retried on the network. Receipts and
the preserved partial path are in
`artifacts/olmoe-acquisition/run-1da5f494fe5f46d8b72327380c291180/`.
No runtime code changed, so native/Rust/frontend regression suites were not
rerun. No inference, tensor execution, saved-state access or Windows change
occurred. Fresh recovery approval is required before another network attempt.

## V2.0A-R — first authentic token source gate (2026-11-10)

**BLOCKED before checkpoint access.** Metadata-only filesystem inspection
found no target OLMoE GGUF in the known project model directory and no approved
local source in recorded provenance. Historical range experiments did not
persist weights. No model payload, tokenizer, saved state, personal directory,
network endpoint or native inference was accessed. No learned input/output,
reference result, runtime timing or memory measurement exists for this task.

| Read-only command | Result |
|---|---|
| `Get-ChildItem -LiteralPath models -File` | Only the approved Qwen checkpoint listed; names/size/timestamp only. |
| `Test-Path -LiteralPath models/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf` | False. |
| Scoped `rg` of existing OLMoE approval/provenance reports | Metadata-only sources and closed RAM-only range permissions; no reusable authorized local checkpoint evidenced. |

No code changed; tests/builds/protected-payload hashing were not run. The two
documented test-source differences and excluded saved-state discrepancy remain
recorded. Source-path/read approval and a separately approved authentic-run
memory/reference plan are required; see
`docs/V2_0A_R_REAL_TOKEN_APPROVAL_READINESS.md`.

## V2.0A-R — complete synthetic output (2026-11-10)

**PASS — 16 complete checkpoint-format synthetic layers plus native final
norm, full Q6_K vocabulary projection and deterministic synthetic token.**
418 groups / 1,594,640 values were bit-exact, including all 2,048 norm values
and all 50,304 vocabulary logits. Both paths selected synthetic token 13397;
finite-value and lowest-ID tie behavior is tested. Nonuniform layer-15 input
perturbation changed both norm and logits. Native head cancellation completed
before cleanup, retained KV fingerprints survived the head, and stale-handle
rejection passed. This does not establish learned-weight model correctness.

| Command / check | Actual result |
|---|---|
| `cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_model_output --parallel 2` | Passed. |
| `cargo test --offline --manifest-path artifacts/v2_0a_r/model-output/worker/Cargo.toml` | 13 passed. |
| `cargo build --offline --release --manifest-path artifacts/v2_0a_r/model-output/worker/Cargo.toml` | Passed. |
| `horizon-full-layer-provider.exe --plan` | 606,068,608-byte sequential component plan, retained 671,088,640-byte ceiling. |
| `horizon-full-layer-provider.exe --synthetic-full-layer` | Exit 0; 16 layers and 50,304 computed logits; 30.96 s wall, head 5.389 s including synthetic quantization. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | 137 passed. |
| `cargo test --offline -p horizon-core` | 84 passed, seven approval-gated ignored. |
| `npm test`, `npm run build` | Six tests and frontend build passed. |
| Workspace and output-worker format checks | Passed. |
| `python -B scripts/test_code_verification_static.py` | Six passed. |
| Protected checks excluding saved state | 702 checked; none missing; two documented test-only seam-source differences; no unexpected mismatch. |

Largest sampled process private/working-set readings were 347,877,376 /
335,548,416 bytes; these are not measured peaks. Details, exact commands,
orientation, allocation reuse proof and limitations are in
`docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`; the complete logits/evidence are
in `artifacts/v2_0a_r/model-output/result.json`. No network or learned-weight
access occurred. Saved state was excluded; its prior discrepancy remains.

## V2.0A-R — checkpoint-format mixed-quantization 16-layer run (2026-11-10)

**PASS — 16 complete synthetic layers:** format-guarded Q4_K/Q6_K native
attention and experts, real Rust cache, persistent KV, ordered hidden-state
handoffs and resident-reference parity. All 416 groups / 1,542,288 values
were bit-exact. This is shared-native-kernel synthetic parity, not learned
weights, output-head execution, independent model correctness or a token.

| Command / evidence | Result |
|---|---|
| `cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_mixed_layer_prefix horizon_mixed_layer_exec --parallel 2` | Passed. |
| `cargo test --offline --manifest-path artifacts/v2_0a_r/mixed-layer/worker/Cargo.toml` | 12 passed, including manifest/type/block and cache safety checks. |
| `cargo build --offline --release --manifest-path artifacts/v2_0a_r/mixed-layer/worker/Cargo.toml` | Passed. |
| `horizon-full-layer-provider.exe --plan` | 595,089,280 bytes / 671,088,640-byte ceiling. |
| `horizon-full-layer-provider.exe --mixed-focused` | Three layers exact, Q6_K-to-Q4_K transition; Q4_K suffix cancellation held 1,024 leases, then recovered. |
| `horizon-full-layer-provider.exe --synthetic-full-layer` | Exit 0; 16 layers, 1,542,288 values exact; 25.81 s wall. Prefix cancellation and stale-session cleanup passed. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | 137 passed. |
| `cargo test --offline -p horizon-core` | 84 passed; seven approval-gated ignored. |
| `npm test`, `npm run build` | Six tests and frontend build passed. |
| Workspace and mixed-worker `cargo fmt --check` | Passed. |
| `python -B scripts/test_code_verification_static.py` | Six passed. |
| Protected hashes excluding saved-state path | 702 checked, none missing; two known test-only seam-source mismatches. Saved state excluded and not rechecked. |

Largest candidate private/working-set samples were 347,729,920 /
335,441,920 bytes; process peaks and whole-system physical memory were not
measured. Full per-layer formats, routes, KV identities, timings, commands
and limitations are in `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md` and
`artifacts/v2_0a_r/mixed-layer/result.json`. No real weights or network were
accessed.

## V2.0A-R — sixteen-layer execution attempt (2026-11-10)

**PARTIAL — highest checkpoint-format-compatible layer 1.** The exploratory
16-index owned-session run executed and had 1,542,288 bit-exact resident /
cache comparisons, but used Q6_K V/down throughout. Verified checkpoint
metadata requires Q4_K V/down for layers 2, 3, 5, 6, 8, 9, 11 and 12. The
exploratory result is therefore not an authentic-format 16-layer PASS.

| Command / evidence | Result |
|---|---|
| `cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_sixteen_layer_prefix --parallel 2` | Passed. |
| `cargo test --offline --manifest-path artifacts/v2_0a_r/sixteen-layer/worker/Cargo.toml` | 10 passed. |
| `cargo build --offline --release --manifest-path artifacts/v2_0a_r/sixteen-layer/worker/Cargo.toml` | Passed. Initial E0631 fixed with array-to-slice closure. |
| `horizon-full-layer-provider.exe --synthetic-full-layer` | Final guarded run: expected exit 1 at layer 2; layers 0–1 completed; retained KV checks, zero live suffix work, session destruction and stale-handle rejection passed. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | 137 passed. |
| `cargo test --offline -p horizon-core` | 84 passed, seven approval-gated ignored. |
| `npm test`, `npm run build` | Six tests and build passed. |
| Workspace and sixteen-layer `cargo fmt --check` | Passed. |
| `python -B scripts/test_code_verification_static.py` | Six passed. |
| Protected hashes, excluding saved-state path | 702 checked, none missing, two previously documented test-only seam-source mismatches; saved-state mismatch not rechecked. |

Checked component plan 595,089,280 bytes / 671,088,640-byte ceiling. The
exploratory run took 26.97 s; its highest sampled private/working-set readings
were 356,667,392 / 344,174,592 bytes, not measured peaks. The guarded run took
3.62 s. See `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md` for the concrete
per-layer quantization blocker and receipts. No network or model-weight read
occurred.

## V2.0A-R — sixteen-layer owned-session preflight (2026-11-10)

**BLOCKED before execution:** the current session retains per-layer weight
backing and a 1 MiB GGML metadata context as well as each 2 MiB KV state. Adding
14 of each to the verified two-layer plan gives the conservative
595,089,280-byte plan documented in
`docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`, above the authorized 436,207,616
bytes by 158,881,664 bytes. No buffer reuse was assumed: the current API has
no proven completion-fenced weight-detach operation. No code, native build,
new layer execution or runtime test was performed.

Read-only protected checks excluded the saved-state path entirely. Of 702
other baseline entries, none were missing and the same two test-only seam
source mismatches were present. The previously recorded saved-state mismatch
was not rechecked. No baseline, saved state, model weights, network or Windows
configuration was accessed for modification.

## V2.0A-R — persistent native model/KV session (2026-11-10)

**PASS — two complete synthetic layers through one owned session.** The
Horizon-controlled native graphs and Rust cache matched their resident
reference across 52 stage groups / 192,786 values bit-exact. Both layer KV
buffers remained owned and their K/V backing fingerprints were rechecked after
layer 1; layer 1 consumed layer 0's computed hidden vector. Native prefix
cancellation, suffix cancellation with 1,024 leases retained, session
destruction and stale-token rejection passed. This does not establish real
model inference, independent model correctness or 16-layer execution.

| Command / evidence | Result |
|---|---|
| `cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_owned_layer_prefix horizon_owned_layer_exec horizon_owned_session_smoke --parallel 2` | Passed. |
| `horizon_owned_session_smoke.exe <owned-prefix-dll>` | Passed create, cancel, destroy and stale-handle checks. |
| `cargo test --offline --manifest-path artifacts/v2_0a_r/owned-layer/worker/Cargo.toml` | 10 passed. |
| `cargo build --offline --release --manifest-path artifacts/v2_0a_r/owned-layer/worker/Cargo.toml` | Passed. |
| `artifacts/v2_0a_r/owned-layer/worker/target/release/horizon-full-layer-provider.exe --plan` | 395,917,440 bytes / 436,207,616-byte ceiling. |
| same executable `--synthetic-full-layer` | Exit 0; 192,786 values bit-exact; 6.61 s wall; result in `artifacts/v2_0a_r/owned-layer/result.json`. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | 123 unit + 14 integration passed. |
| `cargo test --offline -p horizon-core` | 84 passed; 7 approval-gated ignored. |
| `npm test`, `npm run build` | 6 frontend tests and frontend build passed. |
| `cargo fmt --all -- --check`, `cargo fmt --manifest-path artifacts/v2_0a_r/owned-layer/worker/Cargo.toml -- --check` | Passed. |
| `python -B scripts/test_code_verification_static.py` | 6 passed. |
| `python -B scripts/verify_v2_0a_r_protected.py` | 703 checked; no missing files; same three recorded mismatches (two test-only seam sources and saved-state hash). |

The component plan is not whole-process memory. Largest sampled candidate
private/working-set readings were 155,365,376 / 158,527,488 bytes; no process
peak or whole-system physical-memory bound was established. See
`docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md` for ownership, routes, hashes,
failure history and limitations. No model weights or network were accessed.

## V2.0A-R — owned model/KV repair inspection (2026-11-10)

**BLOCKED — no persistent-session executable was built or exercised.** The
existing native prefix drops its locally owned model and KV on return, while
the cache stores model/hparams references. No safe opaque ownership interface
or complete allocation bound was implemented. No code or runtime binary was
changed; no native execution, build, or regression test was performed.
The prior two-layer parity evidence does not test persistent ownership.

`python -B scripts/verify_v2_0a_r_protected.py` checked 703 entries with none
missing and the same three previously recorded mismatches (two test-only seam
sources and the saved-state hash). State-file metadata and hash were inspected
without displaying contents. No saved-state or baseline modification, network
access or model-weight read occurred. The exact lifetime boundary and the
preliminary, incomplete memory estimate are in
`docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`.

## V2.0A-R — 416 MiB authorization follow-up (2026-11-10)

**BLOCKED before implementation/execution.** The new 416 MiB authorization
removes the earlier ceiling objection to the payload-only estimate, but the
two-layer prefix destroys its local KV cache and `SyntheticModel` on return.
The pinned `llama_kv_cache` holds model and hparams references, so a persistent
16-layer owner and its allocation/lifetime bounds must be implemented and
verified first. No 16-layer build, test or execution was performed. The exact
source locations and proposed ownership boundary are recorded in
`docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`.

`python -B scripts/verify_v2_0a_r_protected.py` checked 703 files: none
missing, three previously recorded mismatches (two test-only source changes
and the saved-state hash). The state-file metadata/hash was read without
displaying content; no state or baseline was modified. No code changed and no
network or model weights were accessed in this follow-up.

## V2.0A-R continuation — 16-layer preflight stopped at memory gate (2026-11-10)

**BLOCKED before execution.** Read-only preflight found that the prior
378,545,152-byte named-component plan includes 4,194,304 bytes for two KV
owners. Sixteen retained candidate layer caches plus one current resident
reference cache require 35,651,584 bytes at 2,097,152 bytes each. Substituting
that requirement yields 410,002,432 bytes (391.01 MiB), exceeding the fixed
402,653,184-byte ceiling by 7,349,248 bytes. No native allocation/build or
16-layer execution was attempted; no code changed.

The protected state file was checked without reading its contents:
`C:\Users\pkuma\AppData\Roaming\local.horizon.desktop\state.json`, 3,857
bytes, created 2026-11-02T11:11:53.4012442Z, last written
2026-11-02T11:12:07.7707209Z. Expected SHA-256 is
`09b83cd43f4121bb80e50eb4ea18ed16dcce790f16549f5b9d389ea7b2995250`; current
SHA-256 is `9464ed76f6f0097e95253eb32d84aa407052e2291617c37d01bdd60b050ca259`.
The mismatch predates this task by timestamp. The file was not read, written,
restored or rebaselined. The two previously documented test-only source edits
remain explicit protected-hash exceptions.

| Command | Result |
|---|---|
| `Get-Item -LiteralPath $p | Select-Object FullName,Length,CreationTimeUtc,LastWriteTimeUtc` and `(Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash` | Read-only metadata/hash only; no content output. |
| `python -B scripts/verify_v2_0a_r_protected.py` | 703 checked, 0 missing, 3 mismatches: saved-state hash discrepancy and the two previously documented test-only source modifications. |

No network, model-weight access, tests, builds, or other experiments were run.
See `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md` for the exact KV arithmetic
and the existing runner's fixed two-layer boundary. A later 16-layer attempt
requires an explicitly approved component ceiling of at least 410,002,432
bytes under the unchanged plan, or a separately verified smaller allocation
plan. No increase or next run was started automatically.

## V2.0A-R continuation — two connected complete synthetic layers (2026-11-10)

**PASS — two distinct complete OLMoE-shaped layers executed** through the
Horizon-controlled staged native CPU graph and Horizon's Rust cache. This is
not a normal `llama_context`, real-weight run, or full-model inference.

| Command / evidence | Result |
|---|---|
| `cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_full_layer_prefix horizon_full_layer_exec --parallel 2` | Passed; 5.78 s. |
| `cargo build --offline --release --manifest-path artifacts/v2_0a_r/full-layer/worker/Cargo.toml` | Passed; 0.14 s. |
| `cargo test --offline --manifest-path artifacts/v2_0a_r/full-layer/worker/Cargo.toml` | 10 passed, 0 failed; validates layer-separated cache identities, same expert across layers, metadata, capacity, leases, cancellation and recovery. One unused-field compiler warning. |
| `horizon-full-layer-provider.exe --plan` | Passed; checked component plan 378,545,152 bytes / ceiling 402,653,184 bytes; headroom 24,108,032 bytes. |
| `horizon-full-layer-provider.exe --synthetic-full-layer` | Exit 0; two complete staged layers, 52 comparison groups / 192,786 values; all bit-exact, max absolute/relative error 0, RMSE 0. Run result: `artifacts/v2_0a_r/full-layer/two_layer_result.json`; elapsed 7.175 s externally / 6.825 s worker timer. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | 123 unit tests and 14 cache integration tests passed; 0 failures. |
| `cargo test --offline -p horizon-core` | 84 passed, 0 failed, 7 ignored approval-gated tests; 13.59 s. |
| `cargo test --offline --release --manifest-path artifacts/v2_0a_r/full-layer/worker/Cargo.toml` | Not run; the release executable itself was built and run, and the worker's 10 tests ran in the debug test profile. |
| `npm test` / `npm run build` | 6 frontend tests passed; typecheck and production frontend build passed. |
| `cargo fmt --all -- --check` | Passed. |
| `python -B scripts/test_code_verification_static.py` | 6 evaluator tests passed; generated code was not executed. |
| `python -B scripts/verify_v2_0a_r_protected.py` | 703 checked, 0 missing, 3 mismatches. Two are the documented intentional test-only seam-source changes. The third is `%APPDATA%/local.horizon.desktop/state.json`, whose last-write timestamp is 2026-11-02 and whose baseline hash differs; this task did not write it. No protected baseline was rewritten. |

The native result records layer-0 route `[57,31,5,10,41,11,15,29]` and
layer-1 route `[14,45,30,40,56,61,51,29]`. Layer 1 consumed the SHA-256 of
layer 0's computed final hidden vector. The per-layer KV cache IDs were 0 and
1 and their content hashes differed. A layer-1 weight perturbation changed
layer 1's output without changing the already computed layer-0 output. Each
layer observed 1,024 leases held through cancellation/evaluation and zero
outstanding leases/native workers after teardown.

The component plan is bounded accounting, not measured process memory. Largest
recorded per-candidate process sample was 126,763,008 private bytes and
132,083,712 working-set bytes; these are samples, not process peaks. No network
or model-weight reads occurred. Existing production Qwen, runtime DLLs and
saved conversations were not intentionally changed. See
`docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md` for commands, hashes, detailed
timings and limitations. No 16-layer or real-weight experiment was started.

9 November 2026. No model weights were retrieved, no network requests were made, no model was loaded, and no full-model inference was run. This update adds an offline metadata audit and tests; it does **not** claim the requested 16-layer native runner exists. The pinned `olmoe.cpp` source contains the full 16-layer graph, while the Horizon native provider test path remains layer-0-specific.

| Command | Result |
|---|---|
| `python -B scripts/v2_0a_manifest.py` | Passed; parsed cached metadata only and emitted `artifacts/v2_0a/full-weight-manifest.json`, covering all 195 descriptors and checked ranges. No weight bytes read. |
| `python -B scripts/test_v2_0a_manifest.py -v` | 4 passed, 0 failed. |
| `cargo fmt --all -- --check` | Passed. |
| `cargo test --offline -p horizon-core` | 84 passed, 0 failed, 7 ignored for explicit approval/model-runtime reasons. Includes core, worker reliability and the offline evaluation case (1 passed; the approval-required case ignored). |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | 134 passed, 0 failed (120 library tests + 14 cache integration tests). Existing F32/Q4_K/native seam tests passed; they are regressions, not V2.0A full graph tests. |
| `npm test` | 6 passed, 0 failed. |
| `python -B scripts/test_code_verification_static.py` | 6 passed, 0 failed; static evaluator checks only, no model output evaluation. |
| `npm run build` | Passed (TypeScript check and Vite production build). |
| Pinned native 16-layer runner build/execution | Not run: no V2.0A native runner was implemented. Existing native library/binaries were not rebuilt or replaced. |
| Real checkpoint/reference/logit/sampler tests | Not run: no weights, tokenizer payload or model execution authorized. |
| Protected-file hashes | 703/703 matched the V1.9.5F baseline; zero missing or changed. |

The manifest calculation re-derived 311,027,712 bytes across all non-expert tensors; 253,078,656 bytes for the minimal one-token range set (embedding row, all layer non-experts, final norm and output projection); 3,900,702,720 bytes across all expert stacks; 487,587,840 selected-expert bytes per token with zero cache hits; maximum 32,636,928 selected payload for one layer. F16 KV payload calculates to 512 MiB at 4096 cells across 16 layers. These are metadata/formula results, not allocations or physical memory measurements.

Changes: `scripts/v2_0a_manifest.py`, `scripts/test_v2_0a_manifest.py`, generated metadata-only manifest, four V2.0A reports, and this test log. Qwen, chats, runtime DLLs, dependency manifests and Windows settings were not modified. The exact blocker and next engineering task are recorded in `V2_0A_FULL_MODEL_RUNNER.md`. No first-token approval request is ready because the full runner, workspace measurements, local checkpoint and independent full-model reference are still absent.

---

# V1.9.5F — PASS: first real two-token complete OLMoE layer-0 parity

9 November 2026, Asia/Calcutta. User explicitly approved Gate B scope `b9a2fabd2ce0f5f08c1e47f91adf0792eb1690e11c55cbb27ae5e4da110ae769`. The one bounded experiment retrieved **51,874,048 response-body bytes** across the 41 exact ranges listed in [Gate B evidence](V1_9_5F_GATE_B_TRANSFER_EVIDENCE.md): 11 prefix/embedding ranges and 30 unique expert projections for original experts `[6, 13, 18, 31, 32, 39, 41, 47, 53, 63]`. All 41 reservations completed with exact HTTP 206 ranges/lengths after 41 validated redirects; 82 HTTP messages, no retries, no extra ranges. The durable journal replays to exactly the approved byte cap, zero incomplete requests. Prefix hashes and fresh native prefix/router/KV outputs matched V1.9.5E before expert request 12.

The current run recomputed both token embeddings and the full layer-0 prefix, retained F16 KV from token 50279 at position 0, then independently routed token 50280 at position 1. Native routes stayed exact: token 0 `[41, 13, 6, 53, 31, 18, 39, 47]`, token 1 `[13, 18, 41, 53, 32, 63, 6, 31]`; all original gate-weight bits matched. Both tokens executed every selected learned expert, native Q4_K gate/up + SwiGLU + Q6_K down, original weighted reduction and final residual. Resident-reference and cache-backed outputs: **52 primary comparisons /192,787 finite values, bit-exact; max absolute/relative error 0; RMSE 0.** Two-token prefill comparisons added 122,880 exact FFN values. Shared-kernel parity is not independent model-correctness/authenticity proof.

Per token: 32,636,928-byte cache peak; 1,024 fragment misses/leases, zero warm hits, maximum two outstanding loads and 73,728 pending bytes. Completion-fenced leases, KV continuity and teardown passed. Named component plan 378,545,152/402,653,184 bytes (384 MiB); headroom 24,108,032. This is not total process/physical memory compliance. Parent process sampled peak working set 167,981,056/private 127,852,544 bytes; suffix child about 127.5/122.6 MB; these are overlapping per-process samples and cannot be summed into a system peak.

Transfer plus prefix guard 100.396s; complete approved runner 105.213s. Suffix resident/candidate compute was about 17ms/token, with ~94–98ms binding per token; these are single-run measurements, not an optimized benchmark. No model token generated, no other layer run, no SSD throughput or 4 GiB claim. Raw weights were not persisted; independent checkpoint authenticity remains unproven. Qwen and chats unchanged.

Focused F offline acceptance: 26 passed (approval phrase adapter recheck included); isolated worker tests 9 passed in debug and 9 in release. Existing suites/builds from the same finalized native/software preflight: research 159 passed; core 84 passed/7 ignored; reliability 86 passed/8 ignored; frontend 6 passed; evaluator 6 passed; source-journal 9 passed; app/native and frontend builds, formatting passed. A separate historical graph-config test was not rerun; compiled native integration was executed directly. Post-run SHA-256 comparison found all 703/703 protected-baseline files unchanged. The approval receipt, run journal, results and reports are new unprotected artifacts; no production files were changed.

Exact commands, hashes, timings, memory details and limitations are in the four linked V1.9.5F reports. The future first-token gate still requires all 16 layers, output head, native logits/tokenizer/sampler, model-level memory accounting and a separately approved experiment. Stop after this layer-0 milestone.

---

# V1.9.5E — PASS: real two-token attention/KV and dynamic routing (Gate Aonly)

9 November 2026, Asia/Calcutta. User approved **call_734f849e1c444fbca798288170994fde /Approve Gate A only**, scope**372399de6b558d517b8d49bf75c59ee408c8f552051c7ef67bbac0c57e74d10d**. The oneapproved actualread completed: **11,077,888bodybytes /11ranges /22HTTPrequests(11redirects+11exact206) /zero retries or extras**. No experts, fullcheckpoint, complete learned two-token layer, fullmodel or generated token. RawweightsRAM-only/discarded; approvalexhausted.

Real primary resident/staged prefix/router: **38comparisons /69,907finite values bit-exact**. Including fresh native recovery:54/104724(overlapping). Prefill/sequence61491finite values exact with identical KV. Absolute/relative/RMSE0; no tolerancechanged or divergent stage. Both actual Q4_Kembedding rows50279/50280 used. Real native normalization/QKV/QKnorm/NEOXRoPE/causalattention/KV/residual/postnorm/router; token0Cstage/input/router bits repeat. Original ordered routes `[41, 13, 6, 53, 31, 18, 39, 47]` and `[13, 18, 41, 53, 32, 63, 6, 31]`;10-expertunion `[6, 13, 18, 31, 32, 39, 41, 47, 53, 63]`. Allgatebits/sourcehashes preserved, no selectedrenormalization. Token1minimum previous-token probability0.4998197854, position1rotationdelta0.05024350814. All64scores/probs/hiddenstates/KV/positions retained.

Final reports: [real prefix](V1_9_5E_REAL_TWO_TOKEN_PREFIX.md), [approval/transfer](V1_9_5E_GATE_A_APPROVAL.md), [exact expert union/ranges](V1_9_5E_DYNAMIC_EXPERT_UNION.md), [actual/future memory](V1_9_5E_GATE_B_AND_MEMORY_PLAN.md). Preapprovaldrafts archived. Native reportSHA256**10ff8dc52bd8f68eebccb67c71aa6237bb5f1def0bddf4f52ef9077de6a53145**; actual-result-validation.json reconciles journal/source/native/protected/software evidence offline. Live reportbytes1,871,146under8MiB; no rawweightfiles. Shared-kernel parity/temporalrepeatability are not independent checkpoint correctness; authenticity remains pinnedHTTPS/localconsistency only.

Named Gate Aplan113,855,048under128MiB; twoF16KVowners4MiBpeak, sharedimmutableweightbacking11,076,736, row2,304, scheduler280,640/context20,032. ChildpeakWS36,171,776/private sample27,623,424; parentlivepeakunavailable. No4GiBphysicalclaim. Native completion/sync/KVownership/cancellation/reconstruction and16cap preserved. No learned expert/cache/lease result claimed inE. Future30expertregions40,796,160 +fresh11prefix11,077,888 = **51,874,048bytes /41ranges**, proposedcomponent378,545,152under384MiB; **not authorized or allocated**. Future learnedFFN/software/sourceunion/memorypreflight mandatory before Gate Breads.

Implemented isolated Eprefixclone128MiBplan/additionalreportfields, exact11rangeplanner, boundedapprovedsender/nativequarantineparent/metadataunion/recorders/tests; no native math/Qwen/cache/production/dependency changes. Files:scripts time_v1_9_5e.py,plan_v1_9_5e.py,prepare_v1_9_5e.py,build-v1_9_5e.cmd,native_v1_9_5e.py,transfer_v1_9_5e.py,run_approved_v1_9_5e.py,union_v1_9_5e.py,test_v1_9_5e.py,record_v1_9_5e.py,report_v1_9_5e.py plus post-run finalize_v1_9_5e.py; fourdocs/TEST_RESULTS; generatedsource/bin/receipts underartifacts/v1_9_5e. Frozen141executedsoftware/sourcefiles stayedunchanged; post-run finalizeronly renders evidence.

| Command/check | Actual outcome |
|---|---|
|`python -B scripts/plan_v1_9_5e.py`|Independently rederived11metadata ranges/dimensions/strides/filebounds/alignment andexact113855048component sum.|
|`python -B scripts/prepare_v1_9_5e.py`; `scripts/build-v1_9_5e.cmd`|Pinned nativeCPUtarget compile/link passed, unchangedprior closure/productionDLLs;21.395566s.|
|`python -B scripts/native_v1_9_5e.py`|Native-generated synthetic and exact11-regionquarantine both passed54/104724+61491prefill; syntheticonly source wire/cancel/integrity.|
|`python -B scripts/test_v1_9_5e.py`|**20passed** before and after actualrun (first19retained); fakeHTTP/approval/bounds/cancel/receipts/metadataunion, no network.|
|`python -B scripts/record_v1_9_5e.py`|Frozen native source/exe/CPUlibs/sender/scope/metadata/synthetic evidence,141hashes.|
|`python -B scripts/run_approved_v1_9_5e.py`|**One actual approvedrun exit0**, all11body/range/hash/partialcontentlimits passed; no Gate B.|
|`scripts/check-v1_9_4-moe.cmd`|**159passed**,0failed/ignored; cache/F32/Q4K/routing/provider/workspace features.|
|`scripts/check-core.cmd`|**84passed,7ignored**,0failed.|
|`scripts/check-reliability-core.cmd`|**86passed,8ignored**,0failed.|
|`scripts/check-desktop.cmd`|OfflineCPUfixture/inferenceworker/nativeTauri builds passed.|
|`npm.cmd test`; `npm.cmd run build`|**6passed**; TypeScript/Vitebuildpassed.|
|`python -B scripts/test_code_verification_static.py`|**6passed**; no model-generatedPython executed.|
|`python -B scripts/test_source_journal.py`|**9mockedtests passed**.|
|`cargo fmt --all -- --check`|Passed; newPython ASTchecked.|
|`python -B scripts/run_v1_9_5a_native.py`|Initial3GiBguardrejection duringbuilds; laterisolated **17nativegroups passed**,48/104452and61491prefill exact.|
|Post-run offline source/journal/native/protected checks|All11ranges/bytes/digests and141executedsoftware/636protectedhashes match. No checkpoint orretainedSSDfile read.|

Regressions/builds completed beforeapprovedread; executedcode unchanged afterward.20offlineacceptance tests and integrity/protected audit repeated afterread. No broad redundant real rerun. Counts overlapbetween configurations; ignoredtests are notpasses. Full learnedFFN/two-tokenlayer,16layer/token, independentcheckpointreference/authenticity, wholeprocess4GiBandphysicalSSDtests **not run**.

Failures/stops recorded: plannerKeyErrorfixedoffline; AregressionRAMguardblockedbeforecompute thenpassed; actualEprelaunchRAM2,982,428,672<3GiBblockedbeforeTLS/request/journal(0bytes), userfreedmemory/recheck5,804,343,296thenonesuccessfulrun. Approvalwasnotreusedforasecondtransfer. A docnotehelperdefaultencodingfailed; finalUTF8reportsregenerated, no source/weightschanged. No nativemismatch/crash, loweredguard, retries ororphanworkers.

Timing: research53.699329s(longestindividualmeasuredcommand), core20.957709, reliability24.731096, nativebuild21.395566, appbuild26.116882, frontendbuild6.058941. Approvednetwork21.601459s; nativechild0.589754s(includesvalidation/parity/prefill/recovery/capture). Token0nativeprefixref/cand8.1241/7.2167ms; token1 7.6603/7.3037ms. No speedup/tokenssec/SSDclaim. Sourceinspection/toolreasoning/idleexclusive timeunknown; prelaunchuser/RAMwaitseparatefromcompute/network. Weightvalidationnotisolated. Documentation/integritytimings in boundedtimings.jsonl.

STOP: Gate Aclosed, Gate Bnotrequested/executed. Nextis separately reviewed/approved complete two-token learned layersoftware+41exactranges/newmemoryscope, followed byexplicit16-layerforward/token planning. No automaticnextmilestone. Rollbackusesunchangedpriorbuilds; Qwen/chats/runtimes/Windows preserved.

---

# V1.9.5D — READY FOR APPROVAL: synthetic complete two-token continuity

9 November 2026, Asia/Calcutta. **No network request /no new learned weight bytes /no real two-token run.** Native pinned attention/KV, independent top8routes, actual native expert FFNs and native final residual executed using synthetic weights. Token0 completes before parent ACK permits token1 attention. Two-token attention prefill plus per-token native FFNs matches sequential output bit-for-bit. Primary sequential result **52comparisons /192,787 finite values**, error0. Prefix recovery diagnostics54/104724 and four suffix paths28/245760 overlap; not unique totals. Original routes `[57, 31, 5, 10, 41, 11, 15, 29]` and `[59, 1, 13, 29, 55, 44, 12, 28]` differ; exact gate bits/bytes preserved. No forced routing or learned IDs claimed.

Reports: [layer parity](V1_9_5D_TWO_TOKEN_LAYER_PARITY.md), [KV/routing](V1_9_5D_KV_AND_ROUTING_CONTINUITY.md), [memory/approval](V1_9_5D_MEMORY_AND_APPROVAL_PLAN.md), [timings](V1_9_5D_EXECUTION_TIMINGS.md).

New files: `crates/horizon-cache-prototype/native-attention/two_token.cpp`; scripts `time_v1_9_5d.py`, `prepare_v1_9_5d.py`, `build-v1_9_5d.cmd`, `record_v1_9_5d_worker.py`, `run_v1_9_5d.py`, `plan_v1_9_5d.py`, `test_v1_9_5d.py`, `report_v1_9_5d.py`; fourDreports/this entry, scoped generated sources/crate/builds/evidence under artifacts/v1_9_5d. No root Rust/feature/dependency lock/production change. Generated C++/Rust are recorded adaptations of preserved C; only source identity/storage boundary changed, not native routing or FFN math. Final native receipts bind pinned closure before/after compile; compiled two-row quarantine parser tested in memory. Learned source authenticity and full16layers/first token remain unproven.

| Actual command | Result |
|---|---|
|`python -B scripts/prepare_v1_9_5d.py`|Offline recorded provider/route-ID/checked ABI adaptation and exact pinned prefix-library extraction.|
|`scripts/build-v1_9_5d.cmd`|Final isolated native DLL/prefix CPU targets compiled/linked; no production DLL replacement.|
|`cargo build --offline --release -j2 --manifest-path artifacts/v1_9_5d/worker/Cargo.toml`|Passed, exact cached packages; optimized with safety checks retained.|
|`cargo test --offline -j2 --manifest-path artifacts/v1_9_5d/worker/Cargo.toml` and same `--release`|**8passed each profile**,0failed/ignored; same8unique cases.|
|`python -B scripts/record_v1_9_5d_worker.py`|Source/dependency/profile/executable receipt passed.|
|`python -B scripts/run_v1_9_5d.py`|Final native two-token complete synthetic layer passed; final wire run9.217407s. Three bounded synthetic versions retained; no learned rerun.|
|`python -B scripts/test_v1_9_5d.py`|**14passed**,0failed; final boundary tests after wire update.|
|`python -B scripts/plan_v1_9_5d.py`|11exact metadata-pinned prefix/embedding descriptors,11,077,888proposed bytes; no access. Gate Bunknown.|
|`scripts/check-v1_9_4-moe.cmd`|**159passed**,0failed/ignored, existing research/cache/F32/Q4K/routing/provider/workspace regressions.|
|`scripts/check-graph-boundary.cmd`|**142passed**,0failed/ignored, overlapping configuration.|
|`scripts/check-core.cmd`|**84passed,7ignored**,0failed.|
|`scripts/check-reliability-core.cmd`|**86passed,8ignored**,0failed; wall gap discussed in timings.|
|`scripts/check-desktop.cmd`|Existing CPU fixture/inference workers and native Tauri build passed offline.|
|`npm.cmd test`; `npm.cmd run build`|**6passed**; TypeScript/Vite build passed.|
|`python -B scripts/test_code_verification_static.py`|**6passed**; no preserved generated Python execution.|
|`python -B scripts/test_source_journal.py`|**9passed**, mocked only.|
|`python -B scripts/run_v1_9_5a_native.py`|Prior17native synthetic attention groups passed,48/104452primary and61491prefill exact; not learned evidence.|
|`cargo fmt --all -- --check`; isolated worker manifest formatting check|Bothpassed; new Python ASTchecked.|
|Protected-file verification|**536known files unchanged**, including all329previousCprotected files, old binaries/sources/Qwen/saved state. No checkpoint/retainedSSDfile opened.|

Actual commands were wrapped by `time_v1_9_5d.py`; journal records command vectors, exitstatus, monotonic wall time and owned-process samples. Logs/receipts retained. Initial cmd path syntax failed before starting the research suite; corrected backslash invocation passed. One extended link failed for missing existing bcrypt.lib; final link passed. No parity error, weakened tolerance or native crash. Seven injected provider failures/recovery per suffix, warm/cold cache, queued cancel, stale generation/projection/source checks, leases through completion and zero-native/pending teardown passed. Synthetic wire rejects corrupt/truncated/wrong-identity data before native use.

Specific synthetic plan335,544,320bytes/320MiB under384MiB; cache32,636,928,1,024leases,max2loads. Two active KVowners total4MiB. Prefix peakWS50,417,664; process/suffix/parent samples are separate, not unique combined residency or a physical cap. Expert provider is reconstructed per token; no cross-token expert-cache optimization claimed. Preserve16evalguard/opaque workspace fallback. Live child/reference/candidate contexts finish before release; no experiment processes remain after normal run.

Proposed Gate A11GET/11,077,888bodybytes under proposed128MiBceiling; no approval/sender execution exists. Real experts/routes and Gate Bceiling remainunknown until separately authorized native discovery. No Qwen/chat/Windows/GPU/SSD changes, models/downloads, complete model or generated token. Rollback: stop using Dtargets, retain evidence, use untouched prior builds. Next work is the separately gated real two-token layer test, then explicitly plan16-layer forward/token generation; no unrelated cache microbenchmark or automatic next milestone.

---

# V1.9.5C — PASS: complete staged native real OLMoE layer0

Final closeout: post-run log totals independently reconciled to **159 research, 142 graph, 84 core (7 ignored), and 86 reliability (8 ignored)** passing tests, with zero failures. All **329 protected files** and **151 executed-software hashes** remain unchanged after the builds. No owned experiment process remains. Bounded report files excluding build trees totaled 7,474,516 bytes before the small closeout receipt; live experiment reports totaled 3,661,663 bytes. Evidence: `artifacts/v1_9_5c/final-closeout-checks.json`. No additional network request or learned execution occurred during closeout.

**9 November 2026, Asia/Calcutta.** User approved contingent Gate B, question **call_33cbdea668164b1daea6918cec6f453e**, answer **“Approve contingent Gate B only”**, scope SHA256 **fe6844022eaae613c1fc42305f8713dde1269f0bea9598b626f7b6ee47180902**. The software/native/synthetic safety gate passed before any remote request. One approved real run completed: **26captured stages /96,393finite F32values bit-exact**, maximum absolute/relative/RMSE0;255mask infinities separate. Complete layer0output `[2048,1]`, including native final residual. **No full model or generated token.**

Preapproval8November docs/TEST_RESULTS/validation are preserved under artifacts/v1_9_5c/preapproval-docs and preapproval-validation.json. READY entries below are historical. Final reports: [approval/actual transfer](V1_9_5C_GATE_B_APPROVAL.md), [native parity](V1_9_5C_REAL_COMPLETE_LAYER_PARITY.md), [memory/lifetimes](V1_9_5C_MEMORY_AND_LIFETIME.md), [full-model limits](V1_9_5C_FULL_MODEL_READINESS.md).

## Actual approved read and complete computation

- **43,713,664new application response-body bytes**, exactly34ranges:11076736fresh prefix/embedding plus32636928for24expert projections. Pinned checkpointe26cdcd7368f20a8d5eb5926e07242ac69844819, fileOLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf.68HTTPrequests:34initial302redirects and34exact206partial responses; no retries/extra ranges/HEAD/API/source requests/full download. Redirect bodies unconsumed; wire/TLS overhead unmeasured. Journal replay34complete/exact43713664charged;79.7865392second transfer under300.
- Fresh token50279Q4_Krow→native attention/F16KV/first residual/postnorm/router reproduced **every Bcapture/input/router bit and ten source hashes before request11**. With all weights then available, a fresh complete prefix pair ran again from the real row/emptyKV. This is not a saved-hidden-state continuation. Original ordered IDs **[41,13,6,53,31,18,39,47]**, gate bits **[1032469606,1032251096,1028753174,1027427132,1025627387,1025145901,1023460949,1022140218]**; no selected renormalization/forced route.
- Actual pinned native `build_moe_ffn` uses learned Q4_Kgate/up andQ6_Kdown; original IDs→checked local slots, verified cache leases, native fused SwiGLU/weighted reduction. Native final `ggml_add(mixture,first_attention_residual)` plus valid empty control vector produces the full layer output. Reference selected-resident banks and cache candidate use identical real weights/current input, sequential contexts. Shared source/kernels are integration parity, not independent checkpoint correctness or an unmodified monolithic llama_context run.
- Prefix19captures/34953finite +native gate/up/SwiGLU/down/weighted/sum/finalresidual seven captures/61440values = **26/96393exact**. All64scores/probs,8IDs/order/gates match between prefix/reference/candidate. F16KVconversion/readback/seq0pos0identity matched. No tolerance relaxed, no divergent stage.
- **Capture limitation:** raw standalone WOprojection and unscaled internal RMS temporaries are not separately logged. `kqv_out` is pre-WO. WOexecutes in the native graph before the directly compared first residual; the full consumer/output parity passes. Do not call26captures everyinternalggmloperator or invent direct error metrics for omitted temporaries.
- Cache peak **32636928bytes**,1024fragmentleases through native final completion, max2outstanding, pending73728included,0outstanding/live native at return.0fragmenthits/1024misses (one materialization, not expert-level hit rate). Source→cache32636928; native expert-copy volume32636928per path/65273856total, already inside sequential arenas. All34local hashes agree with transport; tenprefix and25router/expert native hash inventories match. Quantized bytes, roles/types/strides/generations preserved.
- Whole learned weight bank was RAM-only/released; raw checkpoint files0; fixed children exit0/reaped. Native stderr empty in actual suffix. Live receipt/report total3661663bytes below8MiB. Independent checkpoint authentication remains **unproven**; no signed per-range digest/full-file verification. No Qwen/chat/runtimeDLL/Windows change or source/dependency download.

Primary prefix `gate-b-live/complete-prefix.json`,409293bytes, SHA256 **f21e945be1f907318a0595534b44b8faff1b6df14b69575cab67c6a768bcc9d2**. Primary suffix `complete-suffix.json`,2634925bytes, SHA256 **abc1633f1d6b2e37beeaa83c79ded6400ebc02a08240ba52dfb1a0d8c4a1f79a**; both61440-value vectors retained. `layer0-output.json` is a derived2048F32output/exact-u32bits artifact, not weights. `final-result-validation.json` rechecks all arrays/hashes/journal/complete F32residual arithmetic offline. No learned rerun.

## Source, implementation and allocation evidence

New13scripts: plan_v1_9_5c_layer.py, test_v1_9_5c_layer.py, prepare_v1_9_5c_worker.py, record_v1_9_5c_worker.py, build-v1_9_5c-layer.cmd, check-v1_9_5c-worker.cmd, record_v1_9_5c_prefix.py, build-v1_9_5c-prefix.cmd, native_v1_9_5c.py, prepare_v1_9_5c_transfer.py, run_approved_v1_9_5c.py, test_v1_9_5c_execution.py, record_v1_9_5c_software.py. FourCdocs/TEST_RESULTS updated. Generated sources/isolated crate under artifacts/v1_9_5c: native/{real_layer.cpp,native-residual-support.cpp,real-route.h}, prefix_for_layer.cpp, worker/{Cargo.toml,Cargo.lock,src/main.rs}; private build outputs/receipts and logs there. No production/Rustroot/feature/lockfile change.

Native pin **a34de8618b25dfc32ee43749db47d767a9f0a25d**. Original upstream headers checked against cached Git blobs; provider private graph-header hash and authored horizon-provider.h checked against preserved final slice implementation, not misrepresented as upstream. Three exact native control-vector methods extracted from verified local source. No C++class/view/scheduler pointer crosses the separate private layouts; fixed checked data and C ABI primitives only. Existing CPU/base DLLs/import libraries preserved.

Final native layerDLL SHA256 **1d0b61259fd10392ed3081b4d44cf87e73968a6a30a465202b8506430b706950**; optimized worker **17b016e71322abc4ef9f0b880e6f31ef640ef64ca12f99fa7cad0cd97d78e663**; synthetic-prefix clone **1eccfb33af5433d638cb099906c09793f758c3393194acad44a0c6a0a698dc3a**. Build/source/ABI receipts, exact commands and software-hash gate retained. Source/exe/DLL/receipt files held deny-write/delete during actual transfer/compute. Existing external package versions/checksums reused offline (sha2=0.10.9,serde_json=1.0.151), no installs/upgrades.

Named plan **373166592 /402653184-byte384MiBceiling**, not a whole-process/physical cap. Actual native suffix arena53510320/used38763952each, sequential; prefix nativeweights11076736,metadata3680,KV2097152,schedulerpeak141120,graphused22240. Opaque workspace8MiBremains an allowance. Reference/candidate suffix process private samples89333760/122531840 andWS94289920/127442944bytes; prefixprivate26284032/WS30261248/peakWS32681984. These are separate process samples, not combined unique physical memory or aggregate peak. No4GiBproof.

One-run suffix expert/final compute observations16.0026msreference/17.1457mscandidate; native candidatebinding125.4595msinclusive; pair254.4213msinclusive. Overlapping construction/router/binding timings are not additive or controlled A/Bresults; no tokens/sec or SSDperformance claim. CPU1/normalpriority, RAM≥3GiBbeforeallocation/read, stop below1.5GiB,30second child deadline/16evalcap unchanged. Source workers/leases drain safely; no raw pointer survives context retirement.

## Executed commands and checks

|Command|Actual result|
|---|---|
|`python -B scripts/plan_v1_9_5c_layer.py`|34exact descriptors/checked sums, immutable approval plan, no network.|
|`python -B scripts/test_v1_9_5c_layer.py`|**19passed**, offline.|
|`python -B scripts/prepare_v1_9_5c_worker.py`|Recorded C++/Rust activation/residual adaptation from unchanged bases; exact native method extraction, existingcached dependency manifests.|
|`scripts/build-v1_9_5c-layer.cmd`|Final native DLL compile/link passed; verified headers/classes/inputs and output hash.|
|`scripts/build-v1_9_5c-prefix.cmd`|Synthetic-labelled native prefix clone compiled/linked separately. Real run used unchanged Bprefix target.|
|`scripts/check-v1_9_5c-worker.cmd`|**7tests debug +same7 optimized passed**, both builds offline. Not14unique cases.|
|`python -B scripts/native_v1_9_5c.py`; `... --verify-repeat`|Full synthetic layer26primary captures/96393finite exact; seven injected native faults/recovery retained1024leases. Two final optimized runs inside deadline. Debug failures below.|
|`python -B scripts/prepare_v1_9_5c_transfer.py`|Separate34-range gated transport, preserves Btransport.|
|`python -B scripts/test_v1_9_5c_execution.py`|**15passed**, mocked HTTP/approval/handoff/partial/cancel/guard/bounds tests before and after real run.|
|`python -B scripts/record_v1_9_5c_software.py --worker-only`; same withoutflag|Bound final binary/source/dependency/profile/synthetic evidence to exact approved scope; no network.|
|`python -B scripts/run_approved_v1_9_5c.py`|Exactly one approved actual run, exit0/26stages exact/full body cap. Do not rerun exhausted approval.|
|`scripts/check-v1_9_4-moe.cmd`|**159passed**,0failed/ignored; research workerbuild. Post-run repeated.|
|`scripts/check-graph-boundary.cmd`|**142passed**,0failed/ignored; graphworkerbuild. Post-run repeated; overlapping config.|
|`scripts/check-core.cmd`|**84passed/7ignored**,0failed. Post-run repeated.|
|`scripts/check-reliability-core.cmd`|**86passed/8ignored**,0failed. Post-run repeated.|
|`scripts/check-desktop.cmd`|Native fixture/inference-worker/Tauri custom-protocol builds passed before and after.|
|`npm.cmd test`; `npm.cmd run build`|**6passed**; TypeScript/Vitebuildpassed before/after.|
|`python -B scripts/test_code_verification_static.py`|**6passed** before/after; preserved model-generated Python not executed.|
|`python -B scripts/test_v1_9_5b_prefix.py`; `test_source_journal.py`|**20 /9passed**, offline/mocked preflight.|
|`python -B scripts/run_v1_9_5a_native.py`; `run_v1_9_5b_native.py`|Existing A17groups/48stages104452finite+61491prefill exact; B14groups/38stages69906finite exact. Synthetic-only regression, separate from newreal result.|
|`cargo fmt --all -- --check`; `cargo fmt --manifest-path artifacts/v1_9_5c/worker/Cargo.toml -- --check`|Bothpassed; applicable builds passed. NewPython source ASTchecked.|
|Post-run saved-result/F32/source/journal/protected checks|All actualstage arrays,2048residualadditions,34sourcehashes,registry/binaries/sources and329protected files checked. No checkpoint/retainedSSDdata read.|

Logs/receipts: artifacts/v1_9_5c/{gate-b-live,final-result-validation.json,complete-software-ready.json,provider-header-check.json,adapter-source-receipt.json,worker-build.json,synthetic-ready*.json,synthetic-repeat-*.stderr.log,post-*.log,post-regression-status.json} plus named preparation/build/failure logs. Configurations/tests overlap; do not sum as unique totals. Ignored7/8cases are not passing. Full model/token generation, learned two-token/long-context, desktop responsiveness, independent checkpoint reference, physicalSSDandwhole-system4GiBtests skipped/unverified.

## Known failed attempts, corrected without learned retries

1. One initial Python token typo caused SyntaxError before native launch; fixed.
2. After an initial successful debug synthetic run, two debug repeats hit30seconds and were killed/reaped. Phase log reached fault7at26.486s, then recovery exceeded the limit; active CPU/source verification progress, no unexplained native crash. Isolated worker switched to opt-level2 **with debug assertions, overflow checks and panic-unwind retained**, all integrity checks/native kernels unchanged. Final two optimized full safety runs reached teardown at1.109/1.148s; deadline stayed30s. No requests until they passed.
3. Extra header audit initially treated the authored provider header as upstream, then checked the earlier preparation rather than final slice script. Correct exact authored source and preserved compiled-header hash verified; no header content was guessed/replaced. All staged includes then passed.
4. One offline post-run residual sanity assertion used float64parsed JSONdecimals directly. Reconstructing operandF32bits first matched all2048native additions; no native execution/data/tolerance changed and no learned rerun.

No actual transfer/native failure, unapproved extra request, source mutation, corrupted output or orphaned worker in the real run. All329protected hashes remain unchanged, including Qwen/chat/runtime/previous binaries. Approval exhausted; live-directory guard blocks reuse. Rollback: stop invoking the Ctargets/scripts, retain evidence, use unchanged prior builds. No Windows/model/chat restoration needed. **Next recommended milestone: separately plan/approve two-token learned layer0KVcontinuity before advancing layers/full model. No next experiment starts automatically.**

# V1.9.5C — preapproval record (superseded by executed result above)

**8 November 2026.** New offline Gate B preflight derives/checks exactly34ranges for checkpoint revisione26cdcd7368f20a8d5eb5926e07242ac69844819, token50279/pos0 and original orderedIDs[41,13,6,53,31,18,39,47]. **No network or weight read occurred in C. No complete-layer executable/result exists yet.** Proposed approval is contingent on compiling/testing the isolated complete-layer provider with synthetic data before any retrieval. The earlier B approval is exhausted and has not been reused.

Reports: [exact approval table](V1_9_5C_GATE_B_APPROVAL.md), [native parity contract/gap](V1_9_5C_REAL_COMPLETE_LAYER_PARITY.md), [memory/lifetimes](V1_9_5C_MEMORY_AND_LIFETIME.md), [readiness](V1_9_5C_FULL_MODEL_READINESS.md). New code: `scripts/plan_v1_9_5c_layer.py` and `scripts/test_v1_9_5c_layer.py`. Four reports/this entry and scoped artifacts only. No production/Rust/native/feature/dependency changes.

## Preflight findings

- Gate A raw bytes were RAM-only/discarded. Known retained directory contains only journal/result/activation-report/metadata; no retained source bank. Fresh ten-prefix11076736bytes plus24expert32636928bytes = **43713664new response-body bytes**,34logicalGET/max136HTTPrequests,300stransfer/10ssocket, no retry/extra/HEAD/API. All ten fresh prefix hashes and native current-run stage/input/router bits must reproduce B **before range11**. On mismatch stop, never force IDs or retrieve alternatives.
- The new planner independently derives addresses from the actual descriptor shapes/types/blocks/strides and original expertaxis2, checks checked-u64arithmetic/filebounds/nonoverlap/uniqueness, then compares the earlier24-range proposal. This is an arithmetic cross-check, not an independently implemented GGUF parser. Exactly8×3projection identities; typesQ4_Kgate/up,Q6_Kdown. Metadata SHA and nativeBbinary/report identity revalidated from existing local evidence; no source retrieval.
- Named component **373166592 /402653184-byte384MiBceiling**, margin29486592. Four unchanged cache shards8159232each,1024leases/max2globalpending, pending shares payload. Reference/candidate native arena/backing sequential inside96MiBallowance; separate8MiBworkspace/graph/outputs,2MiBKV,4MiBmetadata,32MiBreserve. Not a process/physical cap or4GiBproof. No384MiBcomplete-layer allocation was executed.
- Existing `real_moe.cpp`/Rustworker hardcode old synthetic activation/IDs and capture sixFFNstages only. They **cannot be used unchanged** as complete-layer execution. Need an isolated checked current-run postnorm/residual C ABI, native final `ggml_add(mixture,ffn_inp)`/empty control vector, exact new route guards and full synthetic lifetime/parity tests. Preserve old private graph-class layouts in separate target/process boundaries; no C++objects/pointers cross mismatched layouts. Verified source is locally available, but new combined build is not claimed tested.
- Proposed sequence: firstfreshprefix guards before expert requests; retrieveapproved24only; with allweights now available rerun freshprefix/currentKV in RAM (no reread), then resident/cache nativeFFNs/weighted reduction/finalresidual. A historical saved-state continuation is explicitly insufficient. Complete result/26nominalstage comparisons remain planned, not executed.

## Commands actually executed

|Command|Result|
|---|---|
|`python -B scripts/plan_v1_9_5c_layer.py`|Offline pinned metadata/report/binary checks,34-rangetable/JSON,329filebeforemanifest; no network.|
|`python -B scripts/test_v1_9_5c_layer.py`|**19passed**,0failed; earlier17-test run retained. Includes exact budgets/identities/hashinventory, wrong route/gates/token/position/pin/URL/prefix/type/stride, overflow, missing/duplicate projection, proposal mismatch and unavailable-source handling.|
|`python -B scripts/run_v1_9_5a_native.py`|Existing synthetic target17checkgroups;48stages/104452finite exact;61491prefill values exact. Not a new complete-layer test.|
|`python -B scripts/run_v1_9_5b_native.py`|Existing synthetic adapter14checkgroups;38stages/69906finite exact;0error. No learned data/network.|
|`scripts/check-v1_9_4-moe.cmd`|**159passed**,0failed/ignored; existing cache/F32/Q4K/routing/provider features and workerbuild.|
|`scripts/check-graph-boundary.cmd`|**142passed**,0failed/ignored; graph workerbuild. Overlapping configuration.|
|`scripts/check-core.cmd`|**84passed,7ignored**,0failed.|
|`scripts/check-reliability-core.cmd`|**86passed,8ignored**,0failed.|
|`scripts/check-desktop.cmd`|Native fixture/inference-worker/Tauri custom-protocol builds passed offline.|
|`npm.cmd test`|**6passed**,0failed/skipped.|
|`npm.cmd run build`|TypeScript/Vite frontend build passed.|
|`python -B scripts/test_code_verification_static.py`|**6passed**; preserved generated Python not executed.|
|`python -B scripts/test_v1_9_5b_prefix.py`|**20passed**, offline/mocked; no approved runner invocation.|
|`python -B scripts/test_source_journal.py`|**9passed**, mocked.|
|`cargo fmt --all -- --check`|Passed. Two new Python files also AST-checked.|
|Protected SHA256 verification|**329/329unchanged**, including prior254and Bsource/bin/approval/results. No checkpoint/retainedSSDdata read.|

Logs: artifacts/v1_9_5c/{plan.log,plan-tests-final.log,regression-status.json,native-attention.log,native-prefix.log,research.log,graph.log,core.log,reliability.log,desktop.log,frontend.log,frontend-build.log,evaluator.log,prefix-offline.log,journal.log,format.log,validation.json}. Tests overlap; do not sum configurations as unique totals. No new numerical performance measurement claimed from old synthetic regressions.

Skipped: new combined-layer native build/parity/lifetime tests (extension not yet implemented; mandatory contingent gate before reads), real Gate B transfer/execution (no approval), full model/token generation, desktop responsiveness, physical SSD/whole-system4GiBtests. Existing7/8ignoredcorecases remain ignored. No test failures/new native crashes reported; no PASScomplete-layer claim.

## Approval, integrity and rollback

The approval table lists all34inclusive ranges and lengths, sourceURL/revision, fresh total43713664, journal/cancel/timeout/redirect policy and384MiBcomponent ceiling. Proposed exclusive `artifacts/v1_9_5c/gate-b-live/journal.jsonl`; durable pre-GETreservation, uncertain transfers charged in full, no implicit recovery. Only approved six HTTPSHF/CDNhosts, strict206/exactrange/length/filetotal, bounded streaming. PinnedHTTPS/local SHA are not independent model-weight authentication. Reports≤8MiB/no raw checkpoint persistence.

If approved, first complete the isolated native source/activation/residual/ownership extension and synthetic gate; **stop with no requests** if it fails, source/ABIis uncertain, available RAM<3GiB or componentceilings cannot be validated. Do not install/fetch dependencies or enlarge budgets. Stop after this one layer0case; no full model/nextmilestone. Otherwise remain READY FOR APPROVAL with zero new weightbytes.

Rollback: remove the new planner from use/avoid the future isolated target; retain reports/receipts. Existing binaries/flags/16cap/reconstructionfallback, Qwen and saved data unchanged. No model/chat/Windows restore needed. **Next step: user review and explicit contingent Gate B approval or refusal.**

# V1.9.5B — PASS, approved real Gate A prefix; Gate B not authorized

**8 November 2026.** User separately approved question **call_4224e42eb74a4269b2960e7c7053eb5f**, answer **“Approve Gate A only”**, exact scope digest8d277fed694bf7c58692afac94b23a537bb30f32ead114b860815a4f58ec1263. One fixed run of `python -B scripts/run_approved_v1_9_5b_gate_a.py` completed. This approval is exhausted. Prior preapproval reports/summary retained under artifacts/v1_9_5b/preapproval-docs and preapproval-summary.json; the BLOCKED entry below is historical.

## Actual approved transfer and native result

- **11,076,736application response-body bytes**, exactly ten approved ranges at pinned revisione26cdcd7368f20a8d5eb5926e07242ac69844819.20HTTPrequests:10initial302redirects to the approved CDN and10exact206partial responses. No retries, HEAD/API/extra range or full checkpoint. Redirect bodies not consumed; wire/TLS overhead not measured. Durable journal replay:10complete reservations,11076736bytes charged. Transfer window19.5914836seconds within120s.
- Real token50279Q4_K row decoded by native get-rows, position0/seq0/emptyF16KV. Genuine pinned native input norm/QKV/QKnorm/NEOX/causal attention/output/first residual/postnorm/router executed. **19stage comparisons /34,953finite values bit-exact**, abs/relative/RMSE0;255mask infinities separately equal. F16KVconversion/cell identity/readback/equality passed. No expert FFN or second residual.
- Exact native ordered IDs **[41,13,6,53,31,18,39,47]**. Gate-weight bits **[1032469606,1032251096,1028753174,1027427132,1025627387,1025145901,1023460949,1022140218]**. Gathered probabilities sum0.36828604340553284; no selected-weight renormalization.
- All10quarantine/native before/after packed-byte SHA256 values agree. Historical router SHA matches. Pinned HTTPS/local consistency does **not** independently authenticate whole-checkpoint weights. No new independent numerical checkpoint trace obtained; reference/candidate share native source/kernels.
- Real native report `artifacts/v1_9_5b/gate-a-live/native.stdout.json`:409293bytes, SHA256 **315a9308fb6e6a8a2174d1acd2143107b4ffa762a18ee42eda2cc0d2b4d2c1d7**. All64logits/probabilities,2048input/router-ready values, reference intermediate arrays/shapes, IDs/gate bits and metrics retained.5real check groups passed; synthetic cancellation/corruption tests remain separate. Native child itself made0network requests; the parent made20.
- Native weights11076736, metadata3680, KV2097152, scheduler backing peak141120, graph used22240/max41nodes. Named plan **94638592 /96MiBceiling100663296**, not total-process memory. Real child private sample26279936; peak commitment counter31035392; WSsample30248960/peak32673792bytes. CPUworkspace8MiB is still an allowance. Parent/shared/system/physical4GiBaccounting unproven.
- Inclusive reference/candidate durations7126100/6830800ns, correctness observations rather than throughput/optimization claims. Available RAM immediately before runner6644101120bytes; no pressure stop. No minimum-RAM series invented. CPU1, no GPU, child exit0/live owners0, raw weights not persisted/retained. No crash or failed real attempt.

Full live receipt/report total479257bytes below8MiB. No saved chat/Qwen/runtime/Windows change. No raw weight files or persistent model cache created. Normal memory release is not secure erasure. Exact current evidence/checksums: [prefix parity](V1_9_5B_REAL_PREFIX_PARITY.md), [transfer/memory](V1_9_5B_GATE_A_TRANSFER_AND_MEMORY.md), [actual route](V1_9_5B_DYNAMIC_EXPERT_SELECTION.md).

## Gate B boundary and final checks

Metadata-only24ranges derived from **new actual IDs** and saved in `gate-a-live/gate-b-proposal.json` and [Gate B plan](V1_9_5B_GATE_B_APPROVAL_PLAN.md).32636928expertbytes; a separately approved fresh ten-prefix reread would add11076736, total43713664/34logicalGETs. This now agrees with the preliminary estimate after checking each actual selected descriptor; it is **not** an allowance. Proposed component373166592/384MiB remains unexecuted combined-layer planning.1024fragmentleases/max2pending/fourcache shards require the eventual combined implementation/preflight. No expert request followed. Do not rerun exhausted Gate A or begin Gate B automatically.

Executed regression results and exact commands in the preapproval record below remain valid for the unchanged tested software:20new offline,14native synthetic groups/69906finite exact,unchangedA17groups,159research,142graph,84core/7ignored,86reliability/8ignored,6frontend,6evaluator,9journal,11metadata-reader,11oldmocktransfer; formatting and native/frontend builds passed. **Post-run20offline tests passed;254/254protected hashes and current native/software input hashes remained unchanged.** Offline report checks confirmed64scores/probabilities,2048router-input values, original gate bits,24proposed ranges, journal totals and absence of raw files. No native child remained. Evidence: post-gate-offline-tests.log/post-gate-validation.json; no further learned reads. Counts overlap and are not unique totals.

Remaining: no complete transformer layer/FFNs/second residual, full model, first generated token, real multi-token context, desktop responsiveness retest, independent checkpoint correctness, SSD throughput or4GiBphysical proof. **Single next task: review the exact dynamically selected Gate B plan and combined-layer native ownership preflight; obtain fresh approval before any additional weights.**

# V1.9.5B — preapproval record (superseded by approved result above)

**8 November 2026.** The new bounded learned-format prefix adapter compiled and passed synthetic native attention/router tests. **No new network request or learned weight byte was retrieved.** Real learned attention, authentic new expert selection and Gate A/B remain unexecuted. This is not PASS—GATE A. The exact request is ready for separate user review.

Reports: [prefix implementation/parity](V1_9_5B_REAL_PREFIX_PARITY.md), [ten ranges/transfer/memory](V1_9_5B_GATE_A_TRANSFER_AND_MEMORY.md), [dynamic selection status](V1_9_5B_DYNAMIC_EXPERT_SELECTION.md), [deferred Gate B](V1_9_5B_GATE_B_APPROVAL_PLAN.md). Earlier A results below remain historical evidence, not new learned results.

## Actual changes

New isolated `crates/horizon-cache-prototype/native-attention/prefix_adapter.cpp`. New scripts: `prepare_v1_9_5b_native.py`, `record_v1_9_5b_native.py`, `build-v1_9_5b-prefix.cmd`, `prefix_v1_9_5b_plan.py`, `run_v1_9_5b_native.py`, `prefix_v1_9_5b_transfer.py`, `run_approved_v1_9_5b_gate_a.py`, `test_v1_9_5b_prefix.py`. Four reports above and this TEST_RESULTS entry. No Cargo/dependency/production/chat changes. Sources, protected baseline, build3objects/executable/PDB/map, receipts, mock-test logs and synthetic JSON under artifacts/v1_9_5b.

The adapter accepts only ten fixed tensor identities/lengths from an in-memory binary quarantine, validates SHA256, finite F32/scales, native Q4_K/Q6_K geometry and CPU tensor ownership before use. Native get-rows decodes the synthetic selected row; resident native prefix/router is compared to a synchronized staged residual/postnorm/router. Exact pinned router-prefix statements are extracted from verified local source; no independent routing algorithm is substituted. No expert FFN or new expert leases at this prefix stage. Original A implementation/target and its corrected reserve/assign sequence are unchanged.

Native pin a34de8618b25dfc32ee43749db47d767a9f0a25d; existing CPU/base DLLs unchanged. New exe SHA256 **22ec9f46e1578da06eb4759f2727789c627cafd9abd3e9121328d080a5f3b420**,314368bytes.12explicit compiled units, unchanged verified native closure and authored adapter, existing MSVC/SDK/import libraries plus Windows psapi/bcrypt. No install, downloaded code, guessed cplan or GPU backend.

## Executed numerical and safety evidence

Final `synthetic-3.stdout.json`:338838bytes, SHA256 **f79675a642b16cc4604b224e45da08d0ee05c463de7de01d60d1f7cdd35f51c5**. **14check groups;38stage comparisons/69906finite values bit-exact**, max abs/relative/RMSE0;510mask infinities separately compared. Includes initial parity and fresh recovery (19stages each). Original top8order/gate bits preserved. Native embedding/F16KV, fixed wire roundtrip, corrupt hash/length/identity/nonfinite F32/Q4K/Q6K scale rejection, abort points1/3, pre-entry cancel, recovery, unchanged packed bytes and teardown passed. Live engine/session counts0. Stage arrays and source hashes are synthetic, not checkpoint evidence.

Two final-code repetitions passed with the corrected allocation sequence; an earlier B synthetic run also passed before adding wire/scale checks. No new native crashes. Initial plan and synthetic launch were rejected **before child launch** by the3GiBavailable-RAM guard. User replied “now try” after freeing memory; guard unchanged. The A executable was rerun unchanged:17checks,48stages/104452finite exact;61491prefill values exact, including sequential KV/nonzero-position/lifetime/replay cases. No prior failed A receipt was overwritten or counted as a pass.

Calculated **94638592-byte component plan /100663296-byte96MiBceiling**. Source11076736, native backing11076736, metadata used3680in1MiBcontext, KV2097152, scheduler backend peak141120, graph used peak22240/max41nodes. OpaqueCPUworkspace8MiB is an allowance. Final synthetic child private sample26304512, peak commit counter35053568, WSsample30527488/peak39325696bytes. Reference/candidate inclusive local durations6988900/6799800ns, not a benchmark speedup claim. Transport/child copies, padding, output and reserve are included in the plan; no whole-process allocator cap or4GiBphysical compliance is established.

## Exact executed commands and outcomes

|Command|Actual result|
|---|---|
|`python -B scripts/prepare_v1_9_5b_native.py`|Preserved A inputs/binary,254file baseline, exact pinned router extraction; no network.|
|`scripts/build-v1_9_5b-prefix.cmd`|Three successful isolated builds as tests were added; final build3input/exe receipt.|
|`python -B scripts/prefix_v1_9_5b_plan.py`|Revalidated ten ranges/token50279;11076736bytes; metadata only.|
|`python -B scripts/run_v1_9_5b_native.py --plan-only`|Plan passed after initial RAM stop; no payload/network.|
|`python -B scripts/run_v1_9_5b_native.py`|Three synthetic child executions passed; last two final code; final14checks/parity above. Initial guarded launch failure retained separately.|
|`python -B scripts/test_v1_9_5b_prefix.py`|**20passed**, mock/offline; missing/wrong approval, range/HTTP/redirect/journal/cancel/bounds tests; earlier18-test passes also retained.|
|`python -B scripts/run_v1_9_5a_native.py`|Unchanged A target17checks and attention/KV/prefill parity passed; new evidence native-synthetic-8, old files retained.|
|`scripts/check-v1_9_4-moe.cmd`|**159passed,0failed/ignored**, existing cache/F32/Q4K/FFN/routing/native seam/workspace features; research worker build passed.|
|`scripts/check-graph-boundary.cmd`|**142passed,0failed/ignored**; graph-boundary worker build passed. Overlaps research.|
|`scripts/check-core.cmd`|**84passed,0failed,7ignored**.|
|`scripts/check-reliability-core.cmd`|**86passed,0failed,8ignored**.|
|`scripts/check-desktop.cmd`|Fixture/inference-worker and native Tauri custom-protocol builds passed offline.|
|`npm.cmd test`|**6passed**,0failed/skipped.|
|`npm.cmd run build`|TypeScript/Vite frontend build passed.|
|`python -B scripts/test_code_verification_static.py`|**6passed**; preserved generated Python not executed.|
|`python -B scripts/test_source_journal.py`|**9passed**, mocked durable receipts.|
|`python -B scripts/test_olmoe_metadata_reader.py`|**11passed**, offline.|
|`python -B scripts/test_real_moe_transfer.py`|**11passed**, old transfer mocked only.|
|`cargo fmt --all -- --check`|Passed. C++ checked by native compilation; no separate clang-format claim.|
|Protected SHA256 audit /fixed process query|**254/254unchanged**, including prior103/Qwen/state/runtime/binaries/Aassets; no prefix/attention child remained. No GGUF/retainedSSDfile read in this audit.|

Logs under artifacts/v1_9_5b: build1/2/3, research/graph/core/reliability/desktop, attention-regression, frontend/build, format, evaluator, journal, metadata-reader, mock-transport, offline-tests-final; summary.json/protected-final.json. Configurations overlap and are not unique-test totals. Ignored real-runtime/physical/evaluation cases remain ignored; no desktop UI/model launch, learned prefix, Gate A/B, full layer/token generation, SSD experiment, full model or independent checkpoint numerical check was run.

## Transfer approval and next step

Proposed one pinned ten-range Gate A:11076736body bytes,10logicalGET/max40HTTPincluding≤3approved HTTPS redirects each,120stransfer/10ssockets, no retries/extra/HEAD/API/full download. Explicit journal reservations charge uncertain transfers in full. Fixed childCPU1/30s and native completion fence; external cancellation/critical memory kills/reaps only the owned child and suppresses late output. All planned source bytes stay in RAM, reports≤8MiB. Independent weight authenticity remains unproven; historical router hash is a consistency check only.

The prepared approval-bound runner requires a fresh exact-scope approval record and software receipt before network access. **It has not been run; no approval record exists.** No original/synthetic expert list is reused. Gate B exact24ranges remain unknown until authentic Gate A routing, with fresh separate approval afterward.373166592/384MiB and43713664bytes are conditional B planning, not authorized execution.

Rollback: stop invoking the new B target/scripts, retain reports/receipts, use unchanged A/production binaries. No model/chat/Windows restoration needed. **Single next step: review and explicitly approve or decline the exact Gate A plan.**

# V1.9.5A — READY for separately approved Gate A: native attention/KV preflight passed

**8 November 2026, Asia/Calcutta.** Actual pinned native CPU attention prefix compiled and executed with synthetic weights at authentic OLMoE dimensions. **17native check groups passed;48resident/staged stage comparisons /104,452finite values bit-exact**, absolute/relative/RMSE0.764mask infinities compared separately. Two-token prefill versus sequential: **61,491finite values exact**, all error metrics0. No learned attention weights, real layer, full model, token generation or Gate A/B executed. Prior interim BLOCKED entries below are historical; their source gate has now been resolved.

Final reports: [native source/build/parity](V1_9_5A_NATIVE_ATTENTION_PREFLIGHT.md), [KV ownership/memory](V1_9_5A_KV_LIFETIME_AND_MEMORY.md), [Gate A decision and exact10ranges](V1_9_5A_GATE_A_DECISION.md). Original preapproval doc versions retained in artifacts/v1_9_5a/preapproval-docs.

## Approved source read, exact identity and source closure

User explicitly approved question **call_0ef30d0446734368bea43cfb45bccd47**, “Approve this one source-header read”. One GET to `https://raw.githubusercontent.com/ggml-org/llama.cpp/a34de8618b25dfc32ee43749db47d767a9f0a25d/src/models/models.h` completed: **126,257response-body bytes**, exact200/identity/Content-Length, no redirects/retries/extra requests; fresh131,072cap. Git blob **9a8602b9c4d66af6b1fe4e2c7878c8929c83b7ce**, SHA256 **7d28f36ce485af64557f45e28871e6cfdfdc795362ce5188b63226639ae9b337**. Write-ahead reservation/progress/complete journal and atomic final summary retained under source-header. Unknown interrupted requests would charge the full reservation, but this request is complete. No old allowance reused; this source approval is exhausted. No checkpoint endpoint/model data was requested.

The41-file attention include closure resolved locally after recovery. Extending model lifetime/support yielded49verified files plus a missing Unicode header for full tokenization. Exact native empty-vocabulary constructor/destructor/structure extraction avoids that unneeded loader/tokenizer dependency; no replacement ABI declarations or native numerical stubs. Final staging **50verified upstream files**,72method/source-span receipts. Source pin **a34de8618b25dfc32ee43749db47d767a9f0a25d**, existing ggml0.28.0/b12015CPU/base modules unchanged. MIT LICENSE retained.

Native target compiles12units: five exact-method/support units, original KV/memory/batch/hparams/I/O/mmap units and authored harness. OLMoE prefix statements are extracted verbatim into a bounded test wrapper; native normalization/QKV/attention helpers and **unchanged native KV implementation** execute. This is not independently implemented attention, but also not the complete stock16-layer constructor/production llama_context/model loader. No internal C++ object crosses installed-DLL ABI; only existing pinned public ggml C APIs/opaque backend handles. No guessed cplan or runtime replacement.

## Files and implementation

- New `crates/horizon-cache-prototype/native-attention/attention.cpp`: actual-dimension synthetic Q4_K Q/K/output and Q6_K V, four F32norms, native continuous reference versus synchronized/staged first-residual/postnorm candidate, F16KV, prefill/cancel/view/resource checks and owned captures. No Cargo feature/dependency/production source change.
- New scripts `fetch_v1_9_5a_models.py`, `test_v1_9_5a_source_gate.py`, `prepare_v1_9_5a_native.py`, `record_v1_9_5a_native.py`, `run_v1_9_5a_native.py`, `build-v1_9_5a-attention.cmd`; existing journal reused unchanged.
- Three final docs above, TEST_RESULTS, source/approval/closure/method/build receipts, isolated objects/executable/PDB/map, failed/successful logs, source LICENSE and bounded JSON captures under artifacts/v1_9_5a. Before-manifest protects103old assets. Existing production/Qwen/runtimes/saved chats/old fixtures/flags and16-evaluationguard untouched.

Existing MSVC x64/SDK used. The build CMD records exact `cl /std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7 /DNDEBUG /DNOMINMAX /DGGML_SHARED /DGGML_BACKEND_SHARED` source/include list and explicit12-object link whitelist with existing exact CPU/base import libraries and psapi.lib. No source archive, tool install, CMake/dependency script or GPU backend. New executable **SHA256816fa9e3cfbf35a33058ac8fe176b42d25febe649fb204935b65322277eb9762**. native/native-build.json hashes inputs before/after compilation; driver validates binary and locks it/runtime modules through execution.

## Actual native evidence

D2048,16heads/16KVheads/head128, original16-layer metadata with KVfilter0. Native input RMS, Q/K/V, flattened Q/K RMS, NEOXRoPE, causal non-flash attention, output projection, first residual and post-attention RMS executed. Inputs/weights are deterministic synthetic formulas in the report; no learned FFN or second residual. Norm epsilon/rotary parameters derive from the pinned source/existing metadata.

Reference uses a continuous native prefix. Candidate synchronizes and copies first residual to owned F32 storage, resets/reconstructs the graph, then applies native postnorm. Intermediate tensors are output-marked so gallocr reuse cannot invalidate capture. Original weights/KV stay owned throughout. Shared source/kernels establish integration parity, not independent checkpoint correctness.

Actual17check groups cover pos0parity; sequentialpos0→1parity; causal masks/prior-key probabilities; pos0identity/pos1rotation; F16KVroundtrip; old-cell preservation; two-token prefill; invalid positions/capacity; native abort/fence; pre-entry cancellation; fresh recovery; native Q4_Ksingle-row get-rows; stale-view rejection; premature-release/attempt17guards; teardown; packed-byte consistency. Invalid inputs fail before unsafe native calls. Abort is observed at supported native boundaries, not instant interruption of a matrix operation. Cancelled KV is discarded. Live engine/session counters end0; no pointer/view escapes.

Position1Q rotation delta maximum **1.866391658782959**; minimum prior-token probability acrossheads **0.998916506767273**, with positive current-key probabilities. F16cell0data survives cell1write. Prefill comparison excludes raw QK entries for future/unused keys (the prefill has stored those K values; sequential padding does not), while comparing all softmax/output values. No tolerance was relaxed: the predeclared secondary bound was not used because observed values are exact.

Primary `native-synthetic-7.stdout.json`: **675,843bytes**, SHA256 **6c3e9f9f7432cf73cb82034672feeb52078c91730f6613c6867b2f0157537560**. Full reference stage arrays for positions0/1persist; candidate/prefill arrays were compared in RAM, not falsely claimed saved. Null denotes masked negative infinity,9digit finite floats round-tripF32/signed zero. final-summary.json is derived. Fixed owned child exit0,30second timeout/reap; native stderr contains expected KVallocation/filter diagnostics, not a silent empty log. No desktop command or arbitrary executable input added.

## Allocation and process observations

Calculated **80MiB/83,886,080-byte component plan under96MiB/100,663,296**, checked before fixture execution. Weight/metadata16MiB, graph/scheduler8, intermediates8, workspace8, KV2, captures4, modelmetadata2, reserve32. No automatic ceiling increase.

Measured weight backing **10,551,296bytes** (router not part of this prefix); initial weight metadata2944bytes/8descriptors in1MiBcapacity, later row view adds368bytes (computed3312). Actual native K+V **2,097,152bytes**. Scheduler backend buffer peak **280,640**, graph used-context peak **20,032**, max35nodes under128capacity. Packed weights shared immutable across reference/candidate; no full F32matrix bank, quantizer uses2048-F32row. Staged residual capture/upload each8192bytes/token. No zero-copy provider claim.

Native CPU workspace is opaque and not isolated: **8MiBallowance**, not a fabricated measurement. Current process private sample **14,819,328bytes**, Windows PeakPagefileUsage **20,201,472** (peak process commit counter, not SSD/pagefile I/O), WSsample/peak **18,886,656/21,594,112**. System available before/after **6,388,731,904/6,377,566,208**; background effects prevent attribution of the difference. These are standalone child observations, not combined desktop/worker unique physical RAM or4GiBproof. No Job cap/allocator-interceptor was added for this research process.

## Failures and corrections — retained evidence

One initial source extraction wrongly looked for shift-input methods in the graph file; compilation then needed the real buft header, hparams staging, public memory APIs and NOMINMAX. An initial link had11unresolved helpers; exact pinned getter/support definitions resolved them without stubs. Native build logs1/2retain those compile/link failures.

**Three owned native attempts failed with0xc0000005.** The third was localized to scheduler allocation, ggml-base.dllRVA1cb90. The tested code incorrectly proceeded from size-only query to graph assignment. Explicit checked real backend reservation before assignment fixed the path. Weight storage also now uses native backend-owned buffers rather than raw unregistered arena backing. No claim all early faults were independently localized or that this is an upstream bug. No Horizon controller/unrelated process was crashed; failed children were reaped. Subsequent runs4–7passed; final counts above come only from7. No real weights or network retries were spent on negative tests.

## Exact final checks

| Executed command | Result |
|---|---|
|`python -B scripts/fetch_v1_9_5a_models.py --approved-source-only`|Exactly one approved source GET;126257body bytes. Do not rerun.|
|`python -B scripts/prepare_v1_9_5a_native.py`|Exact source/method staging; final successful preparation logs retained.|
|`scripts/build-v1_9_5a-attention.cmd`|Final native compile/link and input-hash record passed.|
|`python -B scripts/run_v1_9_5a_native.py --plan-only`|Native80/96MiBplan accepted without tensor experiment.|
|`python -B scripts/run_v1_9_5a_native.py`|Final17nativegroups,48stage/104452finite-value parity,61491prefillvalues exact; source/result hashes retained.|
|`scripts/check-v1_9_4-moe.cmd`|**159passed**,0failed/ignored; old native provider/cache/F32/Q4_K/routing/workspace checks retained; worker build passed.|
|`scripts/check-graph-boundary.cmd`|**142passed**,0failed/ignored; overlapping configuration, not added as unique tests.|
|`scripts/check-core.cmd`|**84passed,7ignored**,0failed.|
|`scripts/check-reliability-core.cmd`|**86passed,8ignored**,0failed.|
|`scripts/check-desktop.cmd`|Existing fixture/inference-worker and native desktop builds passed offline.|
|`npm test` / `npm run build`|**6frontend checks**, TypeScript/Vite build passed.|
|`python -B scripts/test_code_verification_static.py`|**6passed**, no preserved generated-code execution.|
|`python -B scripts/test_v1_9_5a_source_gate.py`|**5passed**, offline; missing-flag invocation stops before network.|
|`python -B scripts/test_source_journal.py`|**9passed**, offline mocked accounting.|
|`python -B scripts/test_olmoe_metadata_reader.py`|**11passed**, offline metadata reader.|
|`python -B scripts/test_real_moe_transfer.py`|**11passed**, mocked prior transport; no real read.|
|`cargo fmt --all -- --check`|Passed.|
|`python -B -` Gate A metadata arithmetic/source receipt/protected hashes|Nine descriptors and token50279row revalidated;11076736bytes/10ranges. **103/103protected hashes unchanged**.|
|`python -B -` final source/build/report audit|All build-input hashes match final executable record;675843-byte report has valid dimensions/finite non-mask arrays,509saved reference mask-null values and764primary mask comparisons; source receipt is one complete126257-byte request, source-header output130829bytes≤1MiB. Five new Python scripts parse; final103hashes unchanged. `completion-check.json`.|
|Read-only `Get-CimInstance Win32_Process` filtered to horizon_native_attention.exe|No matching owned test process remained; no process was terminated by this check.|

Core/reliability ignored cases keep existing real-inference/benchmark/environment approval gates; no skipped case counted as passed. No real learned attention, full layer/model/token, desktop responsiveness/Stop interaction, long-context/multisequence/KVshift, production llama_context scheduler or strict physical-RAM test ran. Windows/macOS GPU paths never executed. There was no unapproved download or additional source retrieval.

## Decision and rollback

**READY for separately scoped/approved Gate A**, native boundary only. Source/math/KV/lifetime blockers for this synthetic prefix are cleared. Existing metadata still specifies the exact9non-expert tensors plus token50279row; no real IDs were selected now. A future learned adapter must be fixed/bounded and preflighted before any approved read. Gate B's old43,713,664-byte figure remains preliminary until actual routing and ownership are rechecked; no old expert list or read approval is reusable.

Rollback: exclude new unreferenced native-attention source/scripts/target, retain all source receipts/failed-successful evidence. Do not restore/delete chats/models/runtime DLLs/old binaries. All existing103protected assets,16-evaluationguard, fallback and optional workspace remain unchanged. **Stop after V1.9.5A; no weight request is issued automatically.**

# V1.9.5A — interim source gate: exact header approval pending (historical)

**8 November 2026, Asia/Calcutta. BLOCKED at Phase2 pending source-only approval.** No new network request, checkpoint bytes, native build or attention/KV evaluation. This is an interim handoff, not a completed attention preflight or a claim that old MoE parity proves attention. Gate A/B remain unauthorized.

Read AGENTS, V1.9.5 architecture/manifest/memory/gates, V1.9.3R native integration evidence, V1.9.2A provenance and V1.9.1 graph/view-lifetime reports. Native full pin from verified provenance remains **a34de8618b25dfc32ee43749db47d767a9f0a25d**. Scoped offline recovery searched project artifacts/crates for `models.h`, inspected central-directory entries in **19existing source archives** without extracting/executing them, and checked known ggml/llama Cargo source-package names. **No candidate found.** No broad filesystem scan, external install modification, checkpoint/retained SSD fixture read or dependency upgrade.

Pinned missing header: **src/models/models.h /126257bytes /Git blob9a8602b9c4d66af6b1fe4e2c7878c8929c83b7ce**. Prepared one official raw.githubusercontent.com GET at that full commit: expected126257body bytes, fresh hard cap131072, maximum1request/120seconds/socket10seconds, no redirects/retries/HEAD/API/other sources. Exact-length/identity-encoding/status200/Git-blob verification, fsynced write-ahead reservation, bounded progress, incomplete-full-reservation charge, exclusive output and atomic final summary. **Not executed.** Output≤1MiBunder artifacts/v1_9_5a/source-header; no production source/DLL replacement or downloaded build-script execution. Any newly discovered transitive source dependency needs separate approval.

New files: `scripts/fetch_v1_9_5a_models.py` (fresh explicit approval required; invocation flag is only an accident guard), `scripts/test_v1_9_5a_source_gate.py`; `docs/V1_9_5A_NATIVE_ATTENTION_PREFLIGHT.md`, `docs/V1_9_5A_KV_LIFETIME_AND_MEMORY.md`, `docs/V1_9_5A_GATE_A_DECISION.md`; bounded offline inventory/test/protection artifacts under v1_9_5a and before-manifest under v1_9_5a-before. Existing journal helper and native/application/research implementations unchanged.

| Actually executed command | Result |
|---|---|
|`python -B -` scoped source/archive/package inventory|0loose/header archive candidates;19source archives checked;0matching Cargo packages;0network requests. `offline-recovery.json`.|
|`python -B scripts/test_v1_9_5a_source_gate.py > artifacts/v1_9_5a/source-gate-tests.log 2>&1`|**5passed**: pinned identity, wrong revision/size/blob rejection, missing-flag exit2before output/network. No source retrieval.|
|`python -B scripts/test_source_journal.py > artifacts/v1_9_5a/journal-tests.log 2>&1`|**9passed**, offline mocked journal/transport tests only.|
|`python -B -` protected SHA256/AST audit|**103/103unchanged**, includes prior95plus8V1.9.5planning/source-report assets. Both new scripts parse. No model reads/native evaluations.|

**Not run yet:** new native attention build/evaluation, pos0and sequentialpos0→1KV/prefill, native memory/reservation measurement, routing-input parity, cancellation/context teardown tests; existing native/Rust/core/reliability/frontend/evaluator/format/build reruns await actual native implementation. These skipped commands are not passes. Existing16-evaluationcap, optional workspace, reconstruction fallback, leases, CPU DLLs, Qwen and saved conversations unchanged. No new tensor allocations or whole-process/4GiBclaim.

Next: obtain the user's explicitly required **source-header** approval, then fetch only the verified header, inspect actual transitive includes and build the smallest genuine pinned native attention/KV target if safe within96MiB. Stop for any further source requirement; no weight retrieval, Gate A/B or full-model experiment follows automatically. Current blocker and exact request are reviewable in V1_9_5A_NATIVE_ATTENTION_PREFLIGHT. Keep old/new receipts, binaries and rollback artifacts; production needs no rollback.

# V1.9.5 — CONDITIONAL: complete-layer source, descriptor and resource plan

**8 November 2026, Asia/Calcutta.** Planning/source-audit/existing-metadata validation only. **Zero network requests, zero new checkpoint bytes, zero native layer/model evaluations.** No source download, dependency change, GPU use, Qwen change, saved-state write or physical SSD experiment. V1.9.4's completed real MoE result is preserved below; it is not a new complete-layer result. All earlier weight approvals remain closed.

Created:

- `docs/V1_9_5_COMPLETE_LAYER_ARCHITECTURE.md`: pinned layer operation ordering, flattened Q/K RMS normalization, NEOX RoPE, native causal attention/KV, residual/norm/router/FFN flow, concrete native/source blockers.
- `docs/V1_9_5_NON_EXPERT_TENSOR_MANIFEST.md`: all9required layer-0 non-expert tensors, actual mixed formats/dimensions/strides/relative and absolute ranges; explicit token50279's1152-byte Q4_K embedding row; no available retained payloads.
- `docs/V1_9_5_LAYER_MEMORY_AND_TRANSFER_PLAN.md`: exact proposed prefix ranges, separate dynamic expert gate, fresh-prefix re-read accounting, component allowances, full-model non-expert inventory and unmeasured physical-memory gaps.
- `docs/V1_9_5_REFERENCE_AND_APPROVAL_GATES.md`: selected-resident reference/provider design, scheduler reset/completion and owned snapshot rules, stage acceptance/failure tests,10explicit answers, readiness and rollback.
- `scripts/plan_v1_9_5_layer.py` and `scripts/test_v1_9_5_plan.py`: offline-only checked planning arithmetic and targeted source/descriptor audit; no arbitrary model path, network or native loading. No production/cache/Rust/UI code, dependencies or existing native fixture changed.
- `artifacts/v1_9_5/{layer-plan.json,source-audit.json,plan-run.log,plan-tests.log,metadata-regression.log,protected-final.json,completion-check.json}` and `artifacts/v1_9_5-before/{protected.json,comparison-to-v194.json}`. Small JSON/logs contain descriptors/hashes/plans, no learned weights.

## Actual findings

Native source pin **a34de8618b25dfc32ee43749db47d767a9f0a25d** and installed ggml0.28.0/b12015 unchanged. Targeted cached source audit: **21/22files** matched the previously approved pinned tree's exact Git blob and size. This is not a final compiler/linker closure. Original `olmoe.cpp` SHA256 `738ff3789f79f20c1ec8a1610f01d1677b7014581230e454d002eab1cc1637dd`; original graph blob `43eb46efb2db53f47f352181046d7965fb2ee2df`. The provider-edited graph copy was not mistaken for stock source.

Specific missing direct architecture header: **src/models/models.h**,126257bytes, Git blob `9a8602b9c4d66af6b1fe4e2c7878c8929c83b7ce`. No fresh retrieval approval requested or used. The previous compiled native seam has MoE methods; attention/KV/native scheduler are still uncompiled/unexecuted in the proposed complete-layer target. A reduced exact-method extraction might avoid this header, but that path is neither implemented nor claimed proven.

Key corrections: actual OLMoE Q/K norms operate across2048before head reshape; all4normvectors are required. V is Q6_K, Q/K/output Q4_K. Native KV uses padded visible capacity256; first-token F16K/V payload is2MiBper layer, not a one-token-only allocation. Scheduler reset invalidates scheduler-owned tensor views. A valid complete-layer design needs owned residual/normalized-state/route checkpoints and persistent KV backing across reconstruction, not just the old graph-clear operation. A real post-attention route must be discovered; the prior8IDs are deliberately absent/null in the new proposal.

Checkpoint is unchanged: TensorBlock OLMoE Q4_K_M at **e26cdcd7368f20a8d5eb5926e07242ac69844819**,4213512736bytes. Existing redacted metadata SHA256 **e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8** rechecked; all195tensor descriptors checked for geometry/file extent and non-overlap. No actual GGUF file was opened.

Prepared preferred CaseB: explicit token50279 embedding row **144222624–144223775 /1152bytes**, plus9non-expert tensors **11,075,584bytes**. **Proposed Gate A:11,076,736bytes/10ranges**, component plan **94,638,592bytes** under a **96MiB/100,663,296** ceiling. No current allocation/retrieval approval. A separate synthetic-hidden-state CaseA is documented, not automatically executed.

After future GateA has genuinely evaluated attention/norm/router, GateB must derive the new8IDs/24projections. Their layer-0 mixed-format payload is32,636,928bytes. With a separately approved fresh10-range prefix re-read, **proposed Gate B:43,713,664bytes/34ranges**, component plan **373,166,592bytes** under a **384MiB/402,653,184** ceiling. Future total across both separately approved gates54,790,400body bytes. Exact GateBexpert ranges are presently unknown; null IDs cannot authorize a read. No live worker/raw weight cache is kept while waiting for approval.

Both plans include transfer copies, native quantized backing, graph/scheduler metadata, F16KV, workspace, output/metadata and reserve. Scheduler capacity128is a strict proposed starting bound, not measured graph demand; allocator/workspace/ownership preflight must pass or stop. No silent increase or reuse of the old256MiBallowance. Primary resident-reference/provider parity would share native kernels and only the selected8experts; independent model/checkpoint correctness would remain a separate comparison. Pinned HTTPS/local SHA assurance cannot independently authenticate unread weights.

Longer-term exact encoded non-expert inventory: **147tensors/311,027,712bytes**, including embeddings, output head, all16layers' attention/norms/routers. F16KV at2048context=268,435,456bytes,4096=536,870,912. The2,918,967,296-byte full-model worksheet assumes future bounded source loading/layer bank reuse and unmeasured runtime/desktop/reserve allowances. It does **not** apply to keeping all expert source bytes in RAM and is not a measured minimum or4GiBphysical-compliance proof. No physical SSD traffic or token throughput is inferred.

## Commands actually executed

| Command | Actual outcome |
|---|---|
|`python -B scripts/plan_v1_9_5_layer.py > artifacts/v1_9_5/plan-run.log 2>&1`|Passed offline source/metadata/checked-budget audit, emitted two bounded JSON plans. No requests/evaluations.|
|`python -B scripts/test_v1_9_5_plan.py > artifacts/v1_9_5/plan-tests.log 2>&1`|**12passed**,0failed: exact9tensors, token-row address, unknown new route, re-read totals, ceilings, non-expert inventory/KV, overflow, wrong revision, missingQnorm, bad geometry/block/type/stride, overlap and cached source identity.|
|`python -B scripts/test_olmoe_metadata_reader.py > artifacts/v1_9_5/metadata-regression.log 2>&1`|**11passed**,0failed; offline/mock parser/transport regression, no remote read or model payload.|
|`python -B -` targeted before/final SHA256 and AST audit|**95/95protected hashes unchanged**: prior60plus35V1.9.4source/DLL/result/report assets. Both new planning scripts parsed. No model/retained SSD fixture read.|
|`python -B -` final documentation/plan cross-check|All9printed tensor rows match JSON offsets/lengths; all4new docs' relative links resolve; source21/22, null dynamic expert IDs, transfer/memory totals and logged12+11test results agree. `completion-check.json` records CONDITIONAL with0requests/weight bytes/layer evaluations.|

Initial offline invocations without log redirection also passed; final logged repeat counts above are not additional distinct tests. The GateBmemory proposal was conservatively revised during source review to explicitly budget scheduler metadata, before final audit/test logging and without allocating it. No numerical/transfer/native-layer test was performed. Two exploratory `rg` lookups used a wrong cached path/PowerShell-style argument, were corrected by the pinned inventory, and have no test-pass implication.

**Skipped deliberately:** native full-layer/attention/KV tests/build (not implemented/authorized); real inference/weights/desktop interaction (not authorized); Rust/cache/F32/Q4_K/core/reliability/frontend/evaluator/build/format reruns (their code/manifests were unchanged). Existing commands/results below remain intact and are not re-reported as newly run. Only the two Python planning files and four docs were added; no Rust or TypeScript formatting/build input changed. No skipped suite is counted as passed.

## Verdict and next scoped task

**CONDITIONAL, not READY FOR GATE A.** Exact descriptors, arithmetic and input plan are verified; native source closure, attention/KV/scheduler link/lifetime tests and bounded reservation/workspace proof must precede any learned-weight request. The smallest next work is that focused isolated native preflight, using the exact architecture body and trusted synthetic data only where necessary to establish safety—not another cache optimization. Any missing source fetch needs separate explicit approval. No Gate A execution or approval request starts automatically.

Rollback: exclude the two new planning scripts/docs if desired, retain audit evidence, and leave existing runtime/fixture/state untouched. No production binary/state restoration needed. Prior binaries/backups/receipts, Qwen, saved conversations,16-evaluationcap and reconstruction fallback remain intact.

# V1.9.4 — PASS: real routed MoE block, synthetic input activations

**8 November 2026, Asia/Calcutta.** The separately approved Gate A and Gate B experiments completed. Real learned layer-0 router weights selected **[16,41,9,20,61,38,5,35]**. All eight learned Q4_K gate/up and Q6_K down FFNs, native SwiGLU, original gate weighting and ordered reduction executed through the pinned native provider. Resident selected-expert reference versus cache-backed execution: **6 stage comparisons, 59,392 F32 values, all bit-exact; maximum absolute error, relative error and RMSE = 0**. Both paths also matched all 64 router logit/probability bits, eight original IDs/order and gate-weight bits. No tolerance changes.

This is claim A only: a real learned **MoE block on deterministic synthetic activations**. It is not a complete transformer layer, full model, token generation, independent model-correctness proof or SSD-streaming result. The reference holds only the eight approved selected experts; it does not load or fabricate the other 56 experts. Both paths share pinned native source and CPU kernels.

Reports: [router plan/evidence](V1_9_4_REAL_ROUTER_PLAN.md), [exact selected ranges](V1_9_4_SELECTED_EXPERT_RANGES.md), [actual block parity](V1_9_4_REAL_MOE_BLOCK_PARITY.md), [memory/integrity](V1_9_4_MEMORY_AND_INTEGRITY.md), [complete-layer gate and rollback](V1_9_4_COMPLETE_LAYER_GATE.md). Primary/derived evidence is under `artifacts/v1_9_4`; no raw learned weights were persisted.

## Approvals, identity and actual network consumption

Pinned source: `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`, file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`, 4,213,512,736 bytes. Existing metadata snapshot SHA256 `e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8` and checked source bounds/types/strides were revalidated locally. No new metadata/API/HEAD/source request was made.

- Gate A: user reply **"Approve Gate A router only"** to `call_e4c2b92798a04c6abfe1448db8542a2d`. One F32 `[2048,64]` router region, inclusive bytes **340392480–340916767**. Actual **524,288 response-body bytes**, two HTTP requests including one approved redirect, final 206, no retries. Router local SHA256 `b7607b07b18122a7badf26a4f49cee24cf6df282dba95b5a2c3bfeef83c87cac`. Native router matched the conventional direct-ggml router bit-exact. Additional f64 Python logit sanity check maximum difference `5.21540641784668e-08`; it did not determine routing. Raw bytes were released after the router process exited.
- Gate B: user reply **"Approve gated Gate B experiment"** to `call_6488bdce834d4a8f952fc070d24afba1`. Approved software/memory/synthetic preflight passed before requests. One fresh router plus 24 exact expert projections, **25 logical GETs / 33,161,216 body bytes**, exactly the new shared cap; **50 HTTP requests** including redirects, all final data responses 206. No retries, extra ranges, full-file response or additional requests. Fresh router hash and native route/gate/logit bits matched Gate A **before** any expert GET. Expert payload = 32,636,928 bytes.
- Gate A + B total **33,685,504 application-consumed response-body bytes**. This excludes HTTP/TLS headers, network read-ahead and redirect bodies not consumed; it is not disk/NAND traffic. Fsynced full-range reservations precede transfers; completed journals account for all ranges. Both approvals are exhausted. No repeat run is authorized.
- Exact per-range starts/ends, local SHA256 and original identities: `artifacts/v1_9_4/weight-range-checksums.json`; approval replies/receipt hashes: `approval-evidence.json`. Frozen proposal JSON fields saying `NOT APPROVED` record the earlier planning state, superseded by the explicit user replies and final receipt records; original evidence was not rewritten.

Assurance: pinned HTTPS, strict 206/Content-Range/file-total/length, finite quantization metadata and before/after local hashes/packed-byte comparisons. **Independent checkpoint-weight authenticity remains unproven**: published whole-file LFS hash was not verified by downloading the checkpoint, and no authenticated per-range digest was supplied. A local slice hash proves consistency, not origin authenticity.

## Implementation and actual changed files

- `crates/horizon-cache-prototype/Cargo.toml`: new opt-in `real-moe-study` feature and `real_moe` bin only; existing defaults, cache limits, dependency versions and root lock unchanged.
- New `src/bin/real_moe.rs` and `src/research/real_moe.rs` in that crate: fixed stdin-only research worker, immutable source bank, original-ID/projection/source-generation checks, four existing bounded cache shards, verified fragment leases, checked native callbacks, cancellation/drain, exact output comparison and seven small safety tests. No Chat/UI command added.
- New `native-router/real_router.cpp` and `native-router/real_moe.cpp` in that crate: actual pinned `llm_graph_context::build_moe_ffn` routing/FFN methods, CPU router barrier/readback, checked original-ID-to-slot map, selected native banks, synchronous completion/abort and stage capture. No alternate arithmetic engine or production graph modification. Existing V1.9.3R source/DLL/header/output preserved.
- New scripts: `real_router_plan.py`, `real_router_transfer.py`, `native_router_child.py`, `run-approved-real-router.py`, `test_real_router.py`, `build-v1_9_4-router.cmd`, `record-v1_9_4-router.py`; `real_moe_plan.py`, `real_moe_transfer.py`, `run-approved-real-moe.py`, `test_real_moe_transfer.py`, `build-v1_9_4-moe.cmd`, `record-v1_9_4-moe.py`, `check-v1_9_4-moe.cmd`, `record-v1_9_4-ready.py`, `summarize-v1_9_4.py`.
- Five reports linked above, this TEST_RESULTS entry, scoped build objects/DLL/import library, plans, local test logs, receipts, learned output traces, summary/checksum/protected-hash reports. Production core/frontend/Qwen code, registered models, saved conversations, installed runtime DLLs and prior evidence were not edited. No dependency installation, source download, OS change or GPU backend.

Native source pin **`a34de8618b25dfc32ee43749db47d767a9f0a25d`**, installed ggml **0.28.0 / b12015**, previously verified method/header/import closure reused read-only. New native MoE DLL SHA256 **`6d8537b2817a9c48778f2de4389d51ae09135cf7b312877a4f29abf9b7445bea`**. Build commands are expanded in the two new build `.cmd` files: existing MSVC x64 `cl /std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7 /DNDEBUG /DGGML_SHARED /DGGML_BACKEND_SHARED`, pinned includes/method/support/hparams/precision files plus the new C++ target; `link /dll /machine:x64 /opt:ref,noicf` with existing exact CPU/base import libraries. No production DLL replacement.

## Ownership, memory and observations

Synthetic input `x[i]=(((37*i+11)%127)-63)/64`, D=2048; actual FFN width=1024, 64 expert identities/top-8, one native CPU thread. Full softmax/native top-k, no selected-weight renormalization. Real gate/up Q4_K and down Q6_K blocks/strides checked before native execution. Original IDs and frozen gate-weight bits remain separate from local slots 0–7.

Four unchanged cache instances each cover two selected experts, 8,159,232 payload bytes / 256 fragments. Global materialization maximum **2 outstanding**, one bounded source worker/shard, sequential shard loading. **32,636,928-byte cache peak**, 0 hits / 1,024 misses for this one materialization; pending peak **73,728 bytes included in the cache bound**. **1,024 leases** survived through native computation, explicit synchronization, packed-byte verification and post-compute callback. Native live-context and outstanding-work counters returned to zero. Native backend teardown precedes graph/context destruction; no borrowed native views escape.

Approved component plan **256,507,904 bytes** under **268,435,456 (256 MiB)**: conservative source/handoff/input copies, 32,636,928 cache, one 64 MiB sequential arena allowance, outputs, metadata, work allowance and reserve. Actual arena capacity **53,510,320 bytes**, used reference/candidate **38,746,832 bytes** each, sequential. Selected native banks are inside arenas, not extra simultaneous allocations. Source→cache copies **32,636,928 bytes**; reference/candidate native copies each **32,636,928 bytes**, sequential total **65,273,856**. This is bounded copying, not zero-copy.

Read-only samples reference/candidate: private **89,280,512 / 122,441,728 bytes**; working set **94,547,968 / 127,692,800 bytes**. Available system RAM before / after reference / after candidate: **8,408,829,952 / 8,357,220,352 / 8,322,416,640 bytes**. These are samples, not continuous peaks or unique physical attribution. Parent/CRT/DLL/OS/file-cache residency is not fully accounted; 1 MiB native-work allowance is not a direct allocator trace. No Job cap or global **4 GiB physical-memory compliance** claim.

Single-run observations: candidate router 176.5 µs, readback 5.2 µs, provider binding 167,834.3 µs inclusive of validation/wait/copy, native FFN+reduction reference 15,636.8 µs / candidate 15,736.9 µs; pair wall 300,638.6 µs including captures/comparisons. Reference router first-call 1,412.7 µs had different warm-up state. Overlapping inclusive stages must not be added. No statistical speedup, model tok/s, SSD throughput or whole-model quality inference.

Primary `gate-b/parity.json`: **2,508,064 bytes**, SHA256 **`4641162d315298803a423a828b8c39b5cb6f62b2f6d330f0708d3cb0c76e9f2f`**; all six stages and raw arrays retained. `final-summary.json` is derived. Gate A trace SHA256 `e91286a403737a13338adc40455fb66deea18ba8ae2838c2f7d9006a1d32e9ce`. Both fixed workers exited 0 with empty stderr on real runs and were reaped. Only parsed reports/receipts persist; raw router/expert bytes were RAM-only, with no secure-erasure claim.

## Actual commands and regression results

Commands below ran from the repository, using existing dependencies only. Per-command logs live in `artifacts/v1_9_4`; stdout/stderr redirected to the named `*-final.log` or preparation/run logs. Overlapping feature configurations are **not** added together as unique tests.

| Executed command / operation | Actual result |
|---|---|
|`scripts/build-v1_9_4-router.cmd`|New isolated native router DLL compiled/linked; passed hash preflight.|
|`python -B scripts/test_real_router.py`|9 passed; offline/mock transport and synthetic native router. Final repeat `router-tests-final.log` passed.|
|`python -B scripts/run-approved-real-router.py`|One approved Gate A run, exit 0, exact 524,288 body bytes. **Do not rerun.**|
|`python -B scripts/real_moe_plan.py` and native plan check `target/debug/real_moe.exe --plan`|Exact 25-range / allocation plan validated without requests.|
|`scripts/build-v1_9_4-moe.cmd`|New isolated native MoE DLL compiled/linked; prior inputs hash-checked.|
|`scripts/check-v1_9_4-moe.cmd`|Final **159 passed** (135 library + 7 new worker + 3 comparison + 14 cache), 0 failed/ignored; fixed worker built. Features `real-moe-study,native-seam,file-latency,validation-study`, offline, one test thread / two build jobs.|
|Fixed `subprocess.run([real_moe.exe,"--synthetic-preflight"], timeout=30, capture_output=True)`|Before Gate B: actual-dimension six-stage synthetic parity + **7 injected failure cases** passed; abort retained 1,024 leases, all native counters zero, fresh recovery passed. Synthetic diagnostic stderr retained; expected rejections are passing tests.|
|`python -B scripts/test_real_moe_transfer.py`|11 passed, offline mocked boundaries/ranges/caps/redirects/cancellation/corruption/low RAM/router mismatch; final repeat passed.|
|`python -B scripts/record-v1_9_4-ready.py`|Software hashes, completed synthetic safety/parity and memory preflight accepted before any Gate B request.|
|`python -B scripts/run-approved-real-moe.py`|One approved Gate B run, exit 0, exact 33,161,216 body bytes; all real stages exact. **Do not rerun.**|
|`python -B scripts/summarize-v1_9_4.py`|Derived summary agrees with primary report/receipt. No network or native evaluation.|
|`scripts/check-graph-boundary.cmd`|Final **142 passed** (125 library + 3 comparison + 14 cache), 0 failed/ignored; existing graph-boundary bin built. Includes prior F32/Q4_K, routing/replay/workspace/cache checks.|
|`scripts/check-core.cmd`|Final **84 passed, 7 ignored**, 0 failed.|
|`scripts/check-reliability-core.cmd`|Final **86 passed, 8 ignored**, 0 failed; existing supervisor/IPC/lifecycle tests retained.|
|`scripts/check-desktop.cmd`|Fixture worker, inference worker and native Tauri custom-protocol desktop builds passed offline.|
|`npm test`|6 frontend checks passed; 0 failed/skipped.|
|`npm run build`|TypeScript and Vite frontend build passed.|
|`python -B scripts/test_code_verification_static.py`|6 evaluator checks passed, no preserved generated-code execution.|
|`python -B scripts/test_olmoe_metadata_reader.py`|11 offline reader checks passed.|
|`python -B scripts/test_real_ffn_transfer.py`|9 offline prior-transport checks passed. No real read.|
|`python -B scripts/test_source_journal.py`|9 offline durable receipt tests passed.|
|`cargo fmt --all -- --check`|Passed.|
|SHA256 comparison against V1.9.4-before protected manifests|**60/60 unchanged**: original 52 + 8 prior native fixture/metadata assets; 0 changes.|
|`python -B -` final offline completion audit|Parsed 13 new Python scripts with `ast.parse`; independently summed final Rust test logs, rehashed all 60 protected files, checked primary-result summary and retained report sizes. `completion-check.json`: Gate A reports **27,644 bytes**, Gate B reports **2,740,281 bytes**, within their respective 512 KiB / 8 MiB bounds.|
|Read-only `Get-CimInstance Win32_Process` filtered to `real_moe.exe`, `native_seam.exe`, `graph_boundary.exe`|No matching owned fixture processes remained. No process was terminated by this check.|

Core ignored suites retain existing approval/environment gates for real inference/benchmark/diagnostic cases; they were not forced or counted as passes. No real Qwen generation or desktop interactive responsiveness test was run. Existing frontend checks, core persistence tests and protected hashes are preservation evidence, not a new native UI end-to-end claim. No malformed buffer was deliberately passed unchecked into native ggml.

Safety coverage: new small tests exercise four-shard identity/source epoch, wrong projection, corruption/nonfinite metadata, insufficient capacity, cancelled queued/pending loads and drain, provider shutdown while a lease remains, stale generation and missing projections. Actual-dimension synthetic failures cover cancellation before FFN, CPU abort, stale generation, wrong projection, provider failure/shutdown and post-evaluation error. Active HTTP reads may finish and are charged; no immediate kernel interruption is claimed. Real run completed normally; no repeated learned-weight corruption/failure downloads. Unrecoverable fatal native invariant/forced process crash was not induced.

**Failures/regressions:** zero test failures, zero real transfer/parity failures, zero protected-file changes. One documentation patch-context mismatch was corrected without changing experiment evidence; initial unused-constant compiler warning was resolved before the final checks. No automatic retry or extra learned request occurred.

## Remaining limitations, rollback and next task

The selected-resident reference and provider share the native builder/kernels; no independent complete-model reference. All selected source weights remain RAM-resident plus cache/native copies, so this does not yet demonstrate bounded out-of-core operation. The fixed owned research child has timeout/reap and CPU cancellation, not a newly enforced production Job Object memory cap. No full attention/norm/residual/positions/RoPE/KV/`llama_context` scheduler or real preceding hidden states. Source authenticity and total physical RAM remain unresolved.

Rollback: preserve original/new artifacts and receipts; exclude the new optional feature/bin/scripts to return to prior research paths. Production rollback is unnecessary: protected production files/state and old native fixture remain unchanged. Do not reset chats/models/runtime or reuse approvals. The 16-evaluation guard, context-reconstruction fallback and existing opt-in workspace behavior remain active.

**Single next milestone recommendation:** prepare a complete-layer **reference, scheduler/ownership, exact-transfer and memory plan**, with separately scoped approval before any source/weight retrieval or execution. No complete layer/model experiment begins automatically. Stop after V1.9.4.

# V1.9.3R — PASS: isolated pinned native MoE seam compiled and executed

**8 November 2026, Asia/Calcutta.** Actual pinned `llm_graph_context::build_moe_ffn` router/FFN C++ methods compiled and linked to the exact installed ggml CPU/base DLLs, then executed through Horizon's staged cache provider. This supersedes the earlier uncompiled-draft gate for this **narrow native-method target**. It does not exercise the full `llm_build_olmoe` attention/KV or `llama_context` scheduler/model loader. No learned weights, models, GPU or SSD experiment. Production Qwen/state and52protected hashes unchanged.

Reports: [source closure](V1_9_3R_SOURCE_CLOSURE.md), [native build/parity](V1_9_3R_NATIVE_BUILD_AND_PARITY.md), [memory/lifetimes](V1_9_3R_MEMORY_AND_LIFETIMES.md), [integration verdict/rollback](V1_9_3R_INTEGRATION_GATE.md).

## Offline recovery and fresh source approval

Recovered full pin from verified local provenance: `a34de8618b25dfc32ee43749db47d767a9f0a25d`. Initial reduced closure41files/36local/5missing. Final compiler/link closure **36upstream files;9of originally283missing were actually needed**:4verified from prior local caches,5new source headers;274not needed. Exact source paths/sizes/Git blob IDs/used directories in `artifacts/v1_9_3r/compiler-closure.json`. No full clone/archive, current-master replacement or runtime rebuild.

User explicitly approved five header GETs from official raw.githubusercontent.com at that full pin: ggml/include/ggml-alloc.h, ggml-cpp.h, ggml-opt.h, gguf.h; ggml/src/ggml-impl.h. Fresh shared65,536body-byte cap/five requests/180seconds/no retries/redirects. **Actual58,649bytes**, all5status200, exact lengths/Git blobs verified, complete durable receipts; incomplete0. No other network request, no weight endpoint. HTTP/TLS overhead not measured as response-body bytes. Prior V1.9.3 unknown terminal transfer remains unknown and no old allowance was reused.

New source journal fsyncs each full reservation before request, then bounded status/progress/verification/final events. Missing/truncated final record charges an in-flight request its entire reservation. Exclusive output/journal creation prevents an implicit budget reset.9offline mock tests passed. Source/header/receipt storage stayed under1MiB; native compiler outputs are separate scoped artifacts. Original source tree/receipts/rollback directories retained.

## Actual implementation and changed files

- Existing optional `crates/horizon-cache-prototype/native-seam/seam.cpp`: actual native-method bridge, evaluated-router freeze/edge-clear/FFN suffix, strict layout/preallocation guards, abort/lifetime counters and read-only process-memory samples. No live weight pointer substitution. No production source patch.
- Existing optional `src/ggml_parity/ffi/routing/seam.rs`: new fixed verified build path, native plan/layout/live checks, exact route and stage captures,24lease lifetime, bounded diagnostics, five new compiled integration tests. The old missing-build rejection test remains. Native completion invariant failure would terminate the isolated fixture rather than release potentially live state; this fatal condition was not induced.
- New scripts: `prepare-v1_9_3r-closure.py`, `horizon_source_journal.py`, `fetch-v1_9_3r-headers.py`, `test_source_journal.py`, `prepare-v1_9_3r-native.py`, `slice-v1_9_3r-native.py`, `prepare-v1_9_3r-imports.py`, `build-v1_9_3r-native.cmd`, `record-v1_9_3r-build.py`, `audit-v1_9_3r-includes.cmd`, `verify-v1_9_3r-methods.py`, `summarize-v1_9_3r.py`.
- Four new docs above, TEST_RESULTS, scoped source/license/native DLL/objects/PDB/import declarations/receipts/output/backup artifacts. Root manifests/lock/dependencies, production core/frontend/runtime/model registrations/saved conversations unchanged. Existing native-seam feature remains optional; no desktop/UI command added.

The successful native target compiles15verified graph methods plus original native logger/LoRA/precision support and hparams. Method extraction avoids unrelated loader/attention/GPU link dependencies; an independent source comparison removes only declared storage-hook edits and verifies original method bytes. The original method's routing/quantized matmul/SwiGLU/weighting/reduction are not reimplemented. Copied MIT LICENSE retained. No uncertain cplan representation or private C++ object crosses Rust FFI.

## Actual native result and bounded ownership

Seven fixed synthetic cases `[0,0,1,2,3,4,5]`,64experts/top8/D=F256/one CPU thread, Q4_K gate/up/Q6_K down. Actual native resident and provider paths: **42stage comparisons/73,472values bit-exact**, maximum absolute/relative error/RMSE0;56original IDs/order,56gate-weight bit patterns and448logits equal. No tolerance change. All packed bytes unchanged before/after compute. Native router prefix6nodes executes/synchronizes before binding; suffix21nodes uses exact frozen leaves and native FFN/reduction.

Raw final `artifacts/v1_9_3r/native-parity.json`, SHA256 `db38e4990460fe698faf65e9fa2aa707bca115057728e683e980f50893b96f24`, exit0/empty stderr. Initial successful raw output preserved separately. New native-seam tests are distinct from prior standalone ggml regressions.

Native component preflight **44,896,256bytes** under48MiB. Native arena capacities13,377,696reference/3,344,848candidate, sequential; used peaks9,605,568/1,479,664. Cache peak1,019,904, pending73,728included, max2outstanding,24leases. Native context/backend counters0after success/error, jobs0at end. Cancellations before binding/queued/after binding/inCPU, stale generation/wrong projection/provider failure/shutdown and eviction pressure passed; recovery requests reconstruct contexts. Existing16-evaluation cap/reconstruction fallback/workspace feature preserved; no claim of persistent full-native graph replay.

Candidate quantized copies7,139,328 across7bindings; reference57,114,624; frozen IDs/weights448bytes; source→cache5,227,008 (logical in-memory copies, **no storage reads**). Native-owned selected banks duplicate cache payload inside already-counted arenas. No zero-copy claim.

Read-only GetProcessMemoryInfo sampled test-process private bytes up to29,736,960 and working set35,168,256; snapshots are not continuous peaks, whole-desktop accounting or a physical cap. Candidate C-call3,839.0–7,080.7µs, native router24.2–31.7µs, readback0.4–0.8µs, provider1,764.8–4,923.6µs, expert+reduction494.9–529.4µs. Provider wait0.4–2,846.8µs is inclusive subset. Construction includes router/provider time; no additive overlap/speedup/tokens/sec/SSD claims.

## Commands and results

All commands from repository root, existing installed tools; Cargo offline,-j2,single test thread. CMD native build uses MSVC x64,C++17,/EHsc,/MD,/O1,/Gy,/Gw,/Z7 and LINK /DLL,/OPT:REF,NOICF; exact source/include/import paths are in script and compiler logs. No CMake or downloaded build script ran.

| Command/action | Actual result |
|---|---|
|Scoped Get-Content/rg/runtime-bundle/Cargo-cache/compiler-path audit|No broad filesystem scan; exact full pin/local source identified.|
|Compress-Archive research source and Copy-Item protected manifest under v1_9_3r-before|Before-state optional research source/check scripts preserved; previous known-good binary backups untouched.|
|`python -B scripts/prepare-v1_9_3r-closure.py` (before/after approved fetch)|Initial41/5missing; final compiler closure later refined to36used.|
|`python -B scripts/fetch-v1_9_3r-headers.py > artifacts/v1_9_3r/header-fetch.log 2>&1`|Exactly5approved GETs/58649body bytes; full journal and hashes.|
|`python -B scripts/test_source_journal.py > artifacts/v1_9_3r/journal-tests.log 2>&1`|**9passed**, mock only.|
|`python -B scripts/prepare-v1_9_3r-native.py`|Verified isolated source staging/default-null hook; no original source overwrite.|
|`python -B scripts/slice-v1_9_3r-native.py`|Exact native method closure/receipts generated; no numerical substitute.|
|`scripts/build-v1_9_3r-native.cmd > artifacts/v1_9_3r/native-build.log 2>&1`|**Final C++ compile/link passed**, DLL under new artifacts path only. Early failures below.|
|`python -B scripts/record-v1_9_3r-build.py > artifacts/v1_9_3r/build-record.log`|Exact DLL/source/header hashes and build metadata; stale object/DLL timestamps rejected.|
|`scripts/audit-v1_9_3r-includes.cmd > artifacts/v1_9_3r/native-includes.log 2>&1`|MSVC syntax/include audit passed, standard SDK/MSVC paths recorded.|
|`python -B scripts/verify-v1_9_3r-methods.py`|**15native methods verified**, only declared storage-hook edits.|
|`scripts/check-native-seam-preflight.cmd > artifacts/v1_9_3r/native-tests.log 2>&1`|**152passed**,0failed/ignored:135library+3comparison+14cache integration. Includes **5new actual C++ integration tests**,1existing missing-build gate, F32/Q4_K/manifest/cache/routing/workspace regressions. Rust fixed bins built.|
|`target/debug/native_seam.exe > artifacts/v1_9_3r/native-parity.json 2> artifacts/v1_9_3r/native-parity.stderr.log` through fixed subprocess.run timeout30|**Exit0**, real native C++ seam result above; empty stderr. Earlier successful snapshot retained.|
|`python -B scripts/summarize-v1_9_3r.py > artifacts/v1_9_3r/summary.log`|Offline compiler closure/native result summaries generated.|
|`scripts/check-graph-boundary.cmd > artifacts/v1_9_3r/baseline-tests.log 2>&1`|**142passed**,0failed/ignored, baseline feature without workspace/native-seam; fixed bins built.|
|`scripts/check-core.cmd > artifacts/v1_9_3r/core.log 2>&1`|**84passed**,0failed,7ignored.|
|`scripts/check-reliability-core.cmd > artifacts/v1_9_3r/reliability.log 2>&1`|**86passed**,0failed,8ignored.|
|`scripts/check-desktop.cmd > artifacts/v1_9_3r/desktop-build.log 2>&1`|Native helper/desktop builds passed; no desktop/model launched.|
|`npm.cmd test > artifacts/v1_9_3r/frontend-tests.log 2>&1`|**6passed**,0failed.|
|`npm.cmd run build > artifacts/v1_9_3r/frontend-build.log 2>&1`|TypeScript/frontend build passed.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_9_3r/evaluator.log 2>&1`|**6passed**, no generated-code execution.|
|`python -B scripts/test_olmoe_metadata_reader.py > artifacts/v1_9_3r/metadata-tests.log 2>&1`|**11passed**, offline.|
|`python -B scripts/test_real_ffn_transfer.py > artifacts/v1_9_3r/transfer-tests.log 2>&1`|**9passed**, HTTP mocks only.|
|`cargo fmt --all`; `cargo fmt --all -- --check`|Passed; format log retained.|
|Python `ast.parse` over10newPython scripts, no fetch/build execution|Passed; `v1_9_3r/script-syntax.log`.|
|Final protected-file hashes|**52unchanged,0changed**, v1_9_3r/protected-final.json.|

Counts overlap; do not sum them as distinct tests. Early native attempts1–5 retained: rejected unrelated export names;73unresolved symbols from whole-object scope/unexported graph_view; corrected lexical definition parser/duplicate-member emission; added one missing **original native helper** rather than a stub. A Rust test compile initially missed qualified key/Kind imports; fixed and final152passed. Expected negative native tests print bounded error messages and pass; final positive CLI stderr is empty. No numerical mismatch or unsafe malformed-native-buffer execution.

Skipped/unverified: full llama_context scheduler/loader/attention/KV path; persistent native layer replay; actual-dimension/learned weights; native arbitrary subprocess crash/forced invariant abort; all ignored real-model/benchmark tests; desktop responsiveness; continuous heap/physical-memory profiling. These are not supplied by standalone tests or inferred from component bounds.

**Next:** plan a narrowly scoped native layer/provider integration and actual-dimension/reference memory strategy; the current48MiB synthetic plan cannot cover64real experts (261095424bytes of expert weights alone). No new weight/network/layer execution is authorized. Rollback only matching optional C++/Rust seam edits from v1_9_3r-before after saving newer work; disable native-seam to exclude target. Keep source/receipts/reports/binary backups, chats/models/production runtimes unchanged. Stop after V1.9.3R.

# V1.9.3 — CONDITIONAL PASS for audit/current components; native seam NOT demonstrated

**7 November 2026, Asia/Calcutta.** The pinned source audit and existing installed-ggml regressions passed. A gated Rust bridge and **uncompiled C++ draft** were prepared. The source tree remains incomplete; **no CMake configure, C++ build, native source patch or llama.cpp seam evaluation occurred**. This is not the requested native integration PASS. Real OLMoE layer execution remains NO-GO.

Reports: [native seam audit](V1_9_3_NATIVE_SEAM_AUDIT.md), [staged contract/draft](V1_9_3_STAGED_PROVIDER_INTEGRATION.md), [actual parity and proposed memory](V1_9_3_PARITY_AND_MEMORY.md), [integration decision/rollback](V1_9_3_REAL_MODEL_READINESS.md).

## Source retrieval approvals, failures and recovery stop

All retrievals were separately approved source/documentation only at installed commit `a34de8618b25dfc32ee43749db47d767a9f0a25d`; no model endpoint, checkpoint byte or retained SSD fixture access.

1. Six-file seam batch: **589,513 exact body bytes**; five complete files. Deadline ended batch before sixth body. Receipts preserved.
2. Backend-source/tree preflight: **1,048,576 exact body bytes**. Backend112,363 complete; tree936,213 consumed/discarded at shared byte cap. Not a completed recursive-tree result.
3. Five scoped directory-tree responses: **463,578 exact body bytes**, complete. Generated exact380-file whitelist/10,616,166bytes,18cached,362missing/8,835,659expected new source bytes.
4. Approved source/build job:12MiB body ceiling/30minutes, no retries/redirects, CPU-only isolated build with at most2jobs. Downloader was too slow. User approved recovery only if clean interruption preserved accounting. Tool Ctrl+C instead terminated Python without its final receipt. **No recovery requests executed.** Offline Git-size/blob audit confirms97saved/283missing; newly saved bytes give only **1,834,149 lower bound**, not exact transfer. Terminal partial-body count is unknown. Original in-process cap12,582,912 remains the upper bound, not a new allowance. No full-source receipt/build provenance can be fabricated from the subset.

First three batches total **2,101,667** accounted response-body bytes. Last source batch exact count unavailable; do not claim a combined exact total. Retain all partial-source/audit evidence. The conditional recovery approval cannot be used after its accounting condition failed. No further network requests were made.

## Actual source changes

- Research crate `Cargo.toml`: optional native-seam feature/bin. `src/exact_routing.rs`, `src/ggml_parity/ffi/routing.rs`: gated runner/module only.
- New `src/bin/native_seam.rs`, `src/ggml_parity/ffi/routing/seam.rs`: fixed-path/hash/pin/build-record-gated Rust bridge, bounded captures/callbacks and one missing-build test. Build-record rejection precedes synthetic-bank construction. Native target absent; no C++ invocation. This does not verify native ABI/lifetimes.
- New `native-seam/CMakeLists.txt`, `native-seam/seam.cpp`: **uncompiled draft**, CPU-only same-source isolated target, default-null copied-source provider concept, not used by desktop build.
- New scripts: `fetch-v1_9_3-seam-sources.py`, `fetch-v1_9_3-build-preflight.py`, `fetch-v1_9_3-scoped-tree.py`, `prepare-v1_9_3-source-plan.py`, `fetch-v1_9_3-native-source.py`, `audit-v1_9_3-source-subset.py`, `patch-v1_9_3-native-seam.py`, `check-native-seam-preflight.cmd`. Patch script **not run**; source-fetch scripts must not be rerun under exhausted approvals.
- Four reports above, this append-only historical handoff, bounded logs/source subset/receipts/backups under `artifacts/v1_9_3-*`. No root dependency/lock/production Rust/UI/runtime/state change.

## Commands and actual verification

All commands ran from the Horizon root using existing installed tools. CMD wrappers configure existing vcvars64, Cargo offline,-j2,single test thread. Test totals overlap.

| Command | Result/evidence |
|---|---|
|Scoped `Get-Content`, `rg`, tool/DLL/source inventory; `dumpbin /exports runtimes/llama-b12015/llama.dll`|Pinned native builder not exposed as usable public C provider API; export evidence retained.|
|Scoped `Compress-Archive`, `Copy-Item`, `Get-FileHash` preservation|Previous optional source/check script/debug binaries and52protected hashes in `v1_9_3-before`.|
|`python -B scripts/fetch-v1_9_3-seam-sources.py`|Approved batch failed at deadline; receipts589513bytes.|
|`python -B scripts/fetch-v1_9_3-build-preflight.py`|Approved batch hit1MiBbody cap; backend saved, incomplete tree discarded.|
|`python -B scripts/fetch-v1_9_3-scoped-tree.py`|Five scoped metadata responses463578bytes complete.|
|`python -B scripts/prepare-v1_9_3-source-plan.py`|Offline exact whitelist generated from scoped trees/cache Git hashes.|
|`python -B scripts/fetch-v1_9_3-native-source.py`|Interrupted owned process, exit1; final receipt absent. No patch/build/recovery.|
|`python -B scripts/audit-v1_9_3-source-subset.py`|Offline97verified files,283missing; unknown terminal body explicitly recorded.|
|`scripts/check-native-seam-preflight.cmd > artifacts/v1_9_3-native-rust-tests.log 2>&1`|Final **147passed**,0failed/ignored:130library+3comparison+14cache integration. Native F32/Q4_K/mixed/routing/reuse tests included; only new-seam test is fail-closed loader rejection. Rust `native_seam`/`workspace_reuse` binaries built, **C++ not built**.|
|`target/debug/workspace_reuse.exe > artifacts/v1_9_3-ggml-regression.json 2> artifacts/v1_9_3-ggml-regression.stderr.log`|Exit0, empty stderr. Existing ggml fixture **90comparisons/157440values bit-exact**, all errors0; not new native seam.|
|`scripts/check-graph-boundary.cmd > artifacts/v1_9_3-baseline-feature-tests.log 2>&1`|**142passed**,0failed/ignored with the original graph-boundary feature, without workspace-reuse/native-seam; baseline binary builds passed.|
|`scripts/check-core.cmd > artifacts/v1_9_3-core.log 2>&1`|**84passed**,0failed,7ignored.|
|`scripts/check-reliability-core.cmd > artifacts/v1_9_3-reliability.log 2>&1`|**86passed**,0failed,8ignored.|
|`scripts/check-desktop.cmd > artifacts/v1_9_3-native-build.log 2>&1`|Normal native helpers/desktop builds passed; no desktop/model launch.|
|`npm.cmd test > artifacts/v1_9_3-frontend-tests.log 2>&1`|**6passed**,0failed.|
|`npm.cmd run build > artifacts/v1_9_3-frontend-build.log 2>&1`|TypeScript/frontend build passed.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_9_3-evaluator.log 2>&1`|**6passed**; no generated Python execution.|
|`python -B scripts/test_olmoe_metadata_reader.py > artifacts/v1_9_3-metadata-tests.log 2>&1`|**11passed**, offline.|
|`python -B scripts/test_real_ffn_transfer.py > artifacts/v1_9_3-transfer-tests.log 2>&1`|**9passed**, mocked HTTP only, no weight request.|
|`cargo fmt --all`; `cargo fmt --all -- --check > artifacts/v1_9_3-format.log 2>&1`|Passed.|
|Python `ast.parse` over seven new scripts (no execution)|Passed; `v1_9_3-script-syntax.log`.|
|Final protected hash comparison|**52unchanged,0changed**; `v1_9_3-preservation-final.json`.|

Initial optional Rust build failed because serde does not serialize `[f32;64]` directly; changed report serialization to a slice and reran successfully. Initial failure log preserved as `v1_9_3-native-rust-tests-initial-failure.log`. Missing-build test was then made independent of ambient build-record existence and the final suite147passed. No native C++ compile/parity failure was observed because that target never compiled or ran. Several exploratory output/path/tool inventory commands failed or were truncated; those are not passing tests. Download deadline/cap failures and missing receipt are substantive limitations, not hidden successful transfers.

## Actual measurements, gaps and rollback

The existing ggml optional workspace fixture used a **41,750,528-byte component plan**, cache peak1019904, pending73728included, max2loads; context stayed1084000across14samples, growth0.16-evaluation cap preserved. Candidate CPU493.7–510.7µs/replay484.2–490.2µs, one regression observation without speedup claim. Planned native target budget **44,896,256bytes** is unexecuted/unverified; no claim of total-process RAM, complete heap bounds or4GiB compliance.

Skipped: actual C++ native seam/reference/provider parity, native seam cancellation/lifetime/crash tests, CMake configure/build, source patch application, real-layer/full-model inference, all ignored real-model benchmarks, UI responsiveness/end-to-end desktop interaction and process physical-memory measurements. No GPU/model weights/SSD experiment/OS changes. Existing installed-ggml safety tests passed but cannot stand in for the missing native hook.

Recommendation: **finish this same synthetic native-seam build/test gate**, using verified offline source or separately approved durable-accounted source retrieval. Native provider hook/default-null copied-source extension, prefix completion, original-ID preservation, suffix execution, error state and deferred-loader residency remain distinct responsibilities. Do not start real-layer work or more workspace micro-optimization.

Rollback: preserve newer work, restore only optional research changes from `v1_9_3-before/source.zip`/matching debug backups as appropriate; do not restore chats/models/runtime or delete evidence. No production DLL replaced. Partial sources/drafts remain disabled; no native-build record exists. Stop after V1.9.3; no automatic next milestone or retrieval.

# V1.9.2A — PASS: pinned source recovery and bounded opaque CPU workspace reuse

Final metadata-only correction replaces the workspace feature's inherited historical source_gap text (which described the old declined review). Raw A/B evidence/hashes remain unchanged; approved receipts/audit supersede that stale description. No extra CLI A/B run for metadata. `scripts/check-workspace-reuse.cmd > artifacts/v1_9_2a-tests-metadata-final.log 2>&1` and formatting were repeated afterward. Several atomic apply_patch context mismatches were corrected without partial edits; none was a test/native failure.

**7 November2026, Asia/Calcutta.** Source/provenance gate resolved sufficiently for the **public opaque CPU backend API**; direct Rust cplan layout remains unimplemented. One retained baseline/candidate synthetic comparison executed, unchanged16-evaluation cap. Candidate graph-context use stayed1084000bytes across14 calls; convenience grew1084000→1134624 (**50624bytes total /3616per call**). Both modes90 comparisons/157440values bit-exact, max abs/relative error/RMSE0; cross-mode primary arrays equal. No models/GPU/SSD experiment/Qwen/state/OS/dependency changes.

Reports: [source provenance](V1_9_2A_SOURCE_PROVENANCE.md), [ABI/workspace validation](V1_9_2A_ABI_AND_WORKSPACE_VALIDATION.md), [integration decision](V1_9_2A_INTEGRATION_DECISION.md). Previous BLOCKED result below remains historical.

## Provenance and source approvals

Two separately approved fixed source-only batches:4requests/203421bytes and5requests/327595bytes, each2MiB shared cap, no redirects/retries. **531016total response-body bytes**, text/API only; receipts/source hashes under v1_9_2a-source-review and v1_9_2a-pinned-comparison. No remote build scripts executed. Official ggml tag resolves facdc44a67da17df4433adcc468b424f48e9ded2; installed artifact/embedded commit identifies llama.cpp a34de8618b25dfc32ee43749db47d767a9f0a25d. CPU header/backend C++ are byte-identical between them; general header/CPU C differ, so use actual installed commit's implementation. No unpinned master substitution.

Archive hash f3a0097934526c7c937fbe33b8352ee305aa6605cceef1744427a84686edbc48 reverified; read-only ZIP entry hashes match installed base61a47e6f…465e and CPUca12e05d…3228. Canonical paths/complete hashes/empty Windows version fields in v1_9_2a-local-dlls.json. CPU PE is x64/PE32+,image0.28/linker14.00, imports base/OpenMP/C++ runtime; exact compiler/build flags/PDB unavailable. Existing loader checks runtime0.28.0/a34de8618 and exact DLL hashes. This supports chosen public extern-C pointer/int/callback signatures; **not independent binary cplan offsetof/packing or reproducible-build proof**.

## Minimal candidate and safety

New optional workspace-reuse feature/bin; CPU backend wrapper uses native init/set_threads/set_abort_callback, public graph_compute and free. No Rust cplan/backend struct, guessed offsets, C shim, DLL replacement or custom math. Matching C++ backend replans each call and retains/grows native work_data rather than ggml_new_buffer(ctx) every call; avoids persistent plan's shallow cgraph copy. Native CPU source confirms synchronous completion/disposable threadpool cleanup. Same one thread/defaultNULLpool/use_ref=false; callback token registered only through native call then removed. Backend freed before graph context, then leases. Original convenience mode unchanged.

Added64KiB conservative backend/workspace/metadata allowance: candidate plan **41750528bytes** under48MiB, checked before allocations; old plan41684992. Exact private work-data size/address/allocation count not exposed/measured; allowance is for fixed reviewed shapes, not a general allocator cap. Context-flat does not mean no heap allocations: disposable pool/runtime still allocate. No whole-process/4GiB claim.24leases, max2pendingloads, peakcache1019904/pending73728 included, original routing/source/view integrity checks preserved.16-call guard remains active even after rebind/edge-clear; attempt17 tested before native call.

Four new tests: complete exact/native reuse parity+flat context samples; native nonzero abort inside evaluation with leases retained/callback cleanup;16flat evaluations plus cap check; same backend first evaluates small F32 graph then a different quantized graph after old context destruction, validating replan/new work demand without stale state. No claim that private reallocation count was measured. Existing in-CPU-callback provider shutdown/leased eviction test exercises backend mode with the feature; baseline-only suite separately retained. Other stale view/routing/cancel/source tests passed. No arbitrary CPU-worker crash induced.

A/B one sequential retained observation: baseline CPU493.7–512.7µs and replay485.2–497.3µs; reuse499.0–522.9µs and replay485.1–497.6µs. Construction105.5/111.9µs, fresh context81.8/77.9µs, excludes backend init. No statistical latency speedup. Source and arena accounting, raw outputs/per-call deltas retained in v1_9_2a-baseline.json (SHA432fe7e2d0c7dabd6ec2c2b781dcfb2823f2093b677b831bd0e027043656308c) and reuse.json (SHA96f7d7cb19d7f893898cf5ceabc89ee18822dc2c65bed57ed534fb59e22c6419), empty stderr/exit0; summaries/cross-mode check retained. Unit fixture executions are correctness tests, not extra performance samples.

## Actual changed files

- Cache prototype Cargo.toml: optional feature/bin only; exact_routing.rs fixed gated runner.
- Existing graph boundary: optional backend field/branch, teardown order, bounded16 context samples, mode runner/new64KiB plan allowance. Baseline/default path preserved.
- New boundary/workspace.rs and bin/workspace_reuse.rs; four backend tests plus conditional existing provider-shutdown test.
- scripts/fetch-v1_9_2a-source-review.py, fetch-v1_9_2a-pinned-comparison.py, check-workspace-reuse.cmd; three new docs/this report and bounded evidence. No root manifest/lock/runtime/core/UI changes.

## Commands and results

| Command/action | Actual result |
|---|---|
|Scoped Get-Content/rg/local-runtime/Cargo-package inventory and Windows file-version queries|Missing sources confirmed before approval; no broad scan.|
|Compress-Archive/Copy-Item/Get-FileHash scoped preservation|Prior source/check script/debug binaries and52protected hashes in v1_9_2a-before.|
|`python -B scripts/fetch-v1_9_2a-source-review.py > artifacts/v1_9_2a-source-fetch.log 2>&1`|Four approved responses203421bytes; full release commit validated.|
|`python -B scripts/fetch-v1_9_2a-pinned-comparison.py > artifacts/v1_9_2a-comparison-fetch.log 2>&1`|Five approved pinned responses327595bytes.|
|ZIP read-only SHA comparison, source hashes, DLL version records|Both archive/installed DLL members match; official/pinned CPU comparisons recorded.|
|`scripts/check-workspace-reuse.cmd > artifacts/v1_9_2a-tests-final.log 2>&1`|**146passed**,0failed/ignored:129library+3comparison+14cache integration. Includes142previous+4new; native F32/Q4_K/mixed/routing/cache/manifest/cap tests. Cargo offline,-j2,single test thread; features workspace-reuse,real-ffn-study,file-latency,validation-study. Both fixed bins built.|
|`target/debug/graph_boundary.exe > artifacts/v1_9_2a-baseline.json 2> artifacts/v1_9_2a-baseline.stderr.log`|One retained unchanged-convenience baseline; exact parity.|
|`target/debug/workspace_reuse.exe > artifacts/v1_9_2a-reuse.json 2> artifacts/v1_9_2a-reuse.stderr.log`|One retained reuse candidate; exact parity, all14 context deltas0.|
|`scripts/check-graph-boundary.cmd > artifacts/v1_9_2a-baseline-feature-tests.log 2>&1`|**142passed**,0failed/ignored without workspace feature; optional baseline binary build passed.|
|`scripts/check-core.cmd > artifacts/v1_9_2a-core.log 2>&1`|**84passed**,0failed,7ignored.|
|`scripts/check-reliability-core.cmd > artifacts/v1_9_2a-reliability.log 2>&1`|**86passed**,0failed,8ignored.|
|`scripts/check-desktop.cmd > artifacts/v1_9_2a-native-build.log 2>&1`|Normal helper/native desktop builds passed; no model/app launched.|
|`npm.cmd test > artifacts/v1_9_2a-frontend-tests.log 2>&1`|**6passed**.|
|`npm.cmd run build > artifacts/v1_9_2a-frontend-build.log 2>&1`|Frontend/typecheck build passed.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_9_2a-evaluator.log 2>&1`|**6passed**, no generated-code execution.|
|`python -B scripts/test_olmoe_metadata_reader.py > artifacts/v1_9_2a-metadata-tests.log 2>&1`|**11passed**, offline.|
|`python -B scripts/test_real_ffn_transfer.py > artifacts/v1_9_2a-transfer-tests.log 2>&1`|**9passed**, mock only.|
|`cargo fmt --all`; `cargo fmt --all -- --check > artifacts/v1_9_2a-format.log 2>&1`|Passed.|
|Protected-hash audit|**52unchanged**,0changed; v1_9_2a-preservation-final.json.|

Counts overlap. Ignored real-model/benchmark tests not run; no physical-memory/heap-allocation instrumentation, native worker crash or production C++ model-provider integration tested. Initial three-test candidate suite145passed; final four-test suite146passed. One atomic apply_patch context mismatch corrected without partial edits; no test/compile/native parity failure. No unapproved retrieval/dependency or production change. Retained1MiB SSD file/models never opened.

**Retain opt-in public backend path and unchanged16cap; preserve reconstruction fallback.** Rollback only matching optional research additions from v1_9_2a-before after saving newer work; never restore chats/models/runtime or delete evidence/reuse approvals. Next proposal: actual pinned native CPU provider graph seam with synthetic data, not more workspace micro-optimization. Any source build/retrieval requires applicable approval; V1.9.3 not begun.

# V1.9.2 — reusable work-plan gate BLOCKED; bounded baseline retained

**7 November 2026, Asia/Calcutta.** No reusable work-plan candidate was implemented. Exact installed CPU DLL exports `ggml_graph_plan`/`ggml_graph_compute`, but matching CPU header/implementation and `ggml_cplan` ABI are not present in the scoped repository/runtime. Network is prohibited in this milestone; no requests were made. Declaring an inferred C struct would risk corrupting memory/callback/threadpool state. **Result BLOCKED**, not proof that the runtime is unsupported. Existing reconstruction fallback and16-evaluation cap unchanged.

Deliverables: [work-plan evidence](V1_9_2_WORK_PLAN_REUSE.md), [replay-cap decision](V1_9_2_REPLAY_CAP_DECISION.md). Source, tests, dependencies, production inference and cache algorithms unchanged; only these docs/this report plus bounded artifacts/backups were created.

## New evidence and actual measurements

Installed dumpbin export/import and bounded convenience-function disassembly show the wrapper calls planner→imported `ggml_new_buffer(ctx,size)`→compute. IAT0x1800DE220 is entry35 from0x1800DE108 and resolves to ggml_new_buffer; cached exact-version general header supplies that function's signature. This is evidence for context-owned per-call work allocation, **not** verification of the cplan layout, source-level padding/workspace split or worker completion internals. No new native binding or alternative math kernel. Missing CPU source was not replaced by upstream-master assumptions.

One unchanged synthetic baseline run preserved **90 bit-exact comparisons /157440 values**, maximum absolute/relative error and RMSE0. Context used1091232 after2calls→1134624 after14calls:43392bytes across12calls =3616bytes/call. **Growth eliminated0**, no candidate workspace allocated, no A/B speedup. Component plan41684992 under48MiB; peak cache1019904; max2outstanding; pending73728 included. Existing leases/view/replay/cancel/teardown behavior preserved. Whole-process physical memory unmeasured.

Initial construction114.0µs; sequential context reconstruction85.5µs/destruction68.6µs; native first execution502.0–691.0µs, replay490.3–641.3µs, rebuilt evaluation525.6µs. Single unoptimized bounded observation, affected by scheduling/concurrent checks, not statistical performance evidence. Full parity JSON `artifacts/v1_9_2-baseline.json`,3217241bytes,SHA-256 `3def1e45adaf372242af05177e3ade105ee8d01d0c0fb5eac2c806d7d4012554`; stderr empty/exit0. Summary/test totals retained. Quantized synthetic bytes only; no real weights/model or retained1MiB data-file reads.

## Exact commands/results

| Command/action | Result |
|---|---|
|Get-Content/rg scoped AGENTS/V1.9.1 reports/current code/cached headers; runtime file inventory|No ggml_cplan/ggml-cpu.h or corresponding implementation found. No private-directory scan.|
|New-Item/Compress-Archive/Copy-Item/Get-FileHash|Pre-check source/check script, prior binaries/protected hashes preserved in artifacts/v1_9_2-before.|
|Installed VS `dumpbin.exe /exports`, `/headers`, `/imports` on runtimes/llama-b12015/ggml-cpu-x64.dll|Succeeded; static existing-DLL inspection only. Logs v1_9_2-cpu-exports/headers/imports.txt.|
|`dumpbin.exe /disasm:nobytes /range:0x1800093A0,0x1800094FF` on the same DLL|Succeeded, bounded disassembly log. First command without0x prefixes failed LNK1147; corrected, no code/test mutation or native execution.|
|`scripts/check-graph-boundary.cmd > artifacts/v1_9_2-parity-tests.log 2>&1`|**142passed**,0failed/ignored (125library+3comparison+14cache integration). Existing F32/Q4_K/mixedFFN/routing/manifest/lifecycle/cap tests; no new tests. Optional fixture build passed. Cargo offline,-j2,features graph-boundary,real-ffn-study,file-latency,validation-study,single test thread.|
|`target/debug/graph_boundary.exe > artifacts/v1_9_2-baseline.json 2> artifacts/v1_9_2-baseline.stderr.log`|One bounded unchanged baseline completed; reference/replay/reconstruction parity exact.|
|`scripts/check-core.cmd > artifacts/v1_9_2-core.log 2>&1`|**84passed**,0failed,7ignored.|
|`scripts/check-reliability-core.cmd > artifacts/v1_9_2-reliability.log 2>&1`|**86passed**,0failed,8ignored.|
|`scripts/check-desktop.cmd > artifacts/v1_9_2-native-build.log 2>&1`|Normal helpers/native desktop builds passed; no app/model launch.|
|`npm.cmd test > artifacts/v1_9_2-frontend-tests.log 2>&1`|**6passed**.|
|`npm.cmd run build > artifacts/v1_9_2-frontend-build.log 2>&1`|Typecheck/frontend build passed.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_9_2-evaluator.log 2>&1`|**6passed**, no generated-code execution.|
|`python -B scripts/test_olmoe_metadata_reader.py > artifacts/v1_9_2-metadata.log 2>&1`|**11passed**, offline.|
|`python -B scripts/test_real_ffn_transfer.py > artifacts/v1_9_2-transfer-tests.log 2>&1`|**9passed**, mock transport only.|
|`cargo fmt --all -- --check > artifacts/v1_9_2-format.log 2>&1`|Passed, no formatting mutation.|
|Protected hash audit|**52unchanged**,0changed; v1_9_2-preservation-final.json. Baseline source/test files unchanged; prior source/binaries backed up.|

Counts overlap; ignored real-model/benchmark tests remain skipped. Candidate work-plan allocation/reuse/resizing, incompatible-plan invalidation, abort/threadpool behavior and plan-specific failure/teardown were **not run**, because the ABI was not verified. Baseline cancellation/provider-shutdown tests passed; native crash/nonzero CPU-status behavior remains unverified. No test/compiler/build failures. The one dumpbin argument error is recorded separately above. All build/check processes completed exit0.

No Qwen/model/state/OS/dependency changes, no network/GPU/SSD benchmark or generated-code execution. No new optimization retained. Preserve reconstruction; rollback requires no source change. Backups under v1_9_2-before are retained; do not restore chats/models/runtime or replay spent approvals.

**Smallest next step:** supply exact pinned CPU header/implementation locally, or separately authorize source-only review in a later task, then implement one checked caller-owned workspace/plan test while retaining the16-call cap. After that prerequisite, prioritize real CPU provider integration rather than further synthetic tuning. V1.9.3 not begun.

# V1.9.1 — installed CPU graph boundary, views and bounded replay complete

**7 November 2026, Asia/Calcutta.** Implemented an isolated optional graph-boundary fixture using the exact installed ggml0.28.0/a34de8618 CPU runtime and V1.9 provider. Persistent owned tensor buffers/native views survive checked rebindings and graph replay. **84 primary/replay stage comparisons/146944 values plus6 fresh-context comparisons/10496 values:90 comparisons/157440 values bit-exact, maximum absolute/relative error and RMSE0.** Native routers preserve all56 IDs/order/gate-weight bits across seven epochs. No models, weights, GPU, SSD experiment, Qwen or saved-chat changes.

Reports: [graph boundary/parity](V1_9_1_GRAPH_BOUNDARY_VALIDATION.md), [tensor-view ownership/memory](V1_9_1_TENSOR_VIEW_SAFETY.md), [integration decision](V1_9_1_INTEGRATION_DECISION.md).

## Exact source changes and provenance

- Cache prototype Cargo.toml: new optional `graph-boundary = ["exact-routing"]` and fixed `graph_boundary` binary; no dependency/lockfile change.
- Existing `src/ggml_parity/ffi/routing.rs`: gated child module declaration only. Existing `src/exact_routing.rs`: gated fixed runner only. Original router/provider/cache/quantizer/math algorithms preserved.
- New `src/ggml_parity/ffi/routing/boundary.rs`: fixed48MiB named plan,2MiB candidate context, fixed native tensor/data/view pointers, owned generation-bound binding, safe view tickets, actual graph clear/re-expansion, synchronous evaluation/replay,16-evaluation cap, context-before-lease Drop, timing and parity report.
- New `.../routing/boundary/tests.rs`: eight lifecycle/replay/view/cancellation/provider-shutdown/error/cap tests. Test-only native custom identity node copies F32 bytes unchanged and signals cancellation/gates; no substitute router or FFN kernel.
- New `src/bin/graph_boundary.rs`, `scripts/check-graph-boundary.cmd`; three requested docs plus this report and bounded JSON/logs. No production integration/UI execution route.

**User declined** additional pinned lifecycle source reads (ggml.c, CPU implementation, ggml-cpu.h): used only cached b12015 header/CPU ops, model graph and previous audit. **Zero new network requests.** No replacement library, dependency build or upstream-master substitute. Exact missing-source limits documented; no undocumented CPU-plan/threadpool struct bindings or external buffer pointers guessed. This test exercises installed ggml directly; it is not a patched llama.cpp model graph/scheduler test.

## Findings, memory and replay limits

Seven primary epochs cases[0,0,1,2,3,4,5], two CPU evaluations per binding. One primary candidate context,14 evaluations/13 replays after first,7 tensor bindings;2 edge builds including initial+one explicit clear/re-expand;7 explicit stale-view/cleared-evaluation rejections. Fresh context after old destruction adds1 context/build/binding/evaluation:2 candidate contexts sequential,3 total edge builds,8 bindings,15 candidate evaluations;29 native graph calls including7 full references+7 routers. All packed bytes/input bits/identities checked and original route order retained.

**Observed convenience-call used-memory growth3616bytes/evaluation** in fixed context:1091232 after2 calls→1134624 after14. Graph clear does not reclaim context arena storage. New strict16-call cap rejects attempt17 before native execution; tested with fixed data below2MiB arena/256KiB reserve. Clear/rebind does not reset the count; context destruction/reconstruction required. No indefinite production replay claim. Cached header identifies graph_reset as gradient/momenta reset; live ggml_reset(ctx) is not used.

Peak cache1019904bytes; pending73728 included in cache, max outstanding2,24 leases through CPU completion/context teardown. New checked component plan **41684992bytes under48MiB**, explicitly adds persistent candidate context alongside reference; no inherited40MiB assumption. Quantized buffers/scratch/view/graph objects are inside arenas; do not count them twice. No whole-process/private-commit/physical measurement or4GiB claim. Final raw evidence `artifacts/v1_9_1-graph-bounded.json`,3217237bytes, SHA-256 `f7d3ce8b7eeca9b8c5fb82bdea97f629b6615ca4c0ea70de9848db996a354376`, empty stderr/exit0; derived v1_9_1-summary.json. Earlier reports retained separately.

Initial graph construction112.9µs; fresh76.1µs. Router23.6–27.7µs; provider binding inclusive956.1–3016.9µs; materialization wait0.7–1910.1µs (subset), tensor copies/input binding75.8–256.7µs; first candidate CPU495.2–513.7µs, replay484.9–491.4µs; context destruction75.9µs, final lease cleanup2.5µs. Fresh CPU507.4µs/destruction64.6µs. One small unoptimized observation, no statistical speedup claim. Completion is synchronous-return boundary; separately isolating internal fence wait is unavailable/null. Full request21.77–24.99ms includes reference, repeated integrity/copies/captures/comparisons and two candidate evaluations. Detailed tracing stays off; fixed7 rows only. No model tokens/sec or SSD throughput.

## Safety evidence and exclusions

Actual tests: stale route/gate/activation/slot/packed bytes fail before native replay; view tickets fail after lease change and new context; context destroyed with provider alive; cache/provider destroyed during native callback while24leases remain alive; eviction refused; cancellation flagged inside native call suppresses publication after completion; pre-evaluation cancellation makes zero new CPU calls; source Error::Worker drains pending/no expert evaluation; controlled post-completion wrapper failure suppresses result. Existing queued/active materialization cancellation/stale completion tests also pass.

No raw pointers escape. No context is deliberately destroyed during active native computation. No native CPU-worker crash or nonzero-status backend failure was induced; wrapper failure is **not** that evidence. No external cache-buffer/zero-copy integration, production model-graph/scheduler replay, native abort/threadpool API, physical-memory measurement or desktop responsiveness test. Provider destruction alone is not automatic cancellation; request token must be signaled by the future controller. Whole-model/4GiB/SSD claims remain unproven.

## Exact commands and regression outcomes

| Command/action | Actual result |
|---|---|
|Scoped Get-Content/rg reads of attachment, AGENTS, current and historical reports/cache/native API/graph sources|Inspected before editing; no checkpoint/data-file access.|
|New-Item/Compress-Archive/Copy-Item/Get-FileHash scoped backup|Before/source.zip, prior debug binaries and51-file protected baseline under artifacts/v1_9_1-before.|
|`cargo fmt --all`; `cargo fmt --all -- --check > artifacts/v1_9_1-format.log 2>&1`|Passed.|
|`scripts/check-graph-boundary.cmd > artifacts/v1_9_1-tests-bounded.log 2>&1`|**142passed**,0failed/ignored:125library+3comparison binary+14cache integration. Cargo offline,-j2,features graph-boundary,real-ffn-study,file-latency,validation-study,single test thread. Includes previous134 plus8new; F32/Q4_K/mixedFFN/cache/manifest/routing tests passed. Optional native binary build passed.|
|`target/debug/graph_boundary.exe > artifacts/v1_9_1-graph-bounded.json 2> artifacts/v1_9_1-graph-bounded.stderr.log`|Installed CPU native graph/replay/rebuild experiment passed; no weights/network.|
|`scripts/check-core.cmd > artifacts/v1_9_1-core.log 2>&1`|**84passed**,0failed,7ignored.|
|`scripts/check-reliability-core.cmd > artifacts/v1_9_1-reliability.log 2>&1`|**86passed**,0failed,8ignored.|
|`scripts/check-desktop.cmd > artifacts/v1_9_1-native-build.log 2>&1`|Normal helper/native desktop builds passed after reliability mode; no application/model launch.|
|`npm.cmd test > artifacts/v1_9_1-frontend-tests.log 2>&1`|**6passed**,0failed.|
|`npm.cmd run build > artifacts/v1_9_1-frontend-build.log 2>&1`|Typecheck/frontend build passed.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_9_1-evaluator.log 2>&1`|**6passed**, trusted evaluator tests only, no generated Python execution.|
|`python -B scripts/test_olmoe_metadata_reader.py > artifacts/v1_9_1-metadata-tests.log 2>&1`|**11passed**, offline fixtures.|
|`python -B scripts/test_real_ffn_transfer.py > artifacts/v1_9_1-transfer-tests.log 2>&1`|**9passed**, mock transport only; no weight read.|
|Protected-hash comparison /JSON summary|**51 unchanged**,0changed in v1_9_1-preservation-final.json; state/runtime/core/prior-evidence/root manifests preserved.|

Counts overlap. Ignored real-model/benchmark tests intentionally skipped. First7new tests and their earlier141-test/JSON runs passed; observed context growth led to the extra cap/test, not a parity failure. One non-mutating apply_patch context mismatch was corrected. The user-interrupted turn left the first test process already finished; subsequent sessions completed normally. No compiler, native numeric or test failure and no new dependencies/source downloads. Source-gap/native-failure exclusions above remain despite passing tests.

Rollback source/binaries retained; restore only matching gated prototype additions after saving newer work. Do not overwrite state/models/runtime, delete evidence or reuse spent transfer approvals. Retained1MiB SSD fixture not opened/hashed/probed. **Next proposal only:** review exact pinned CPU plan/workspace lifecycle and test reusable work storage to remove observed per-call context growth, then revisit the C++ provider seam. Separate source/dependency approval required. No next milestone or real-model integration begun.

# V1.9 — native exact routing → CPU slot/lease mixture parity complete

**7 November 2026, Asia/Calcutta.** Added an isolated optional `exact-routing` research feature. Native pinned ggml CPU logits/softmax/top-eight/gather supplies exact original IDs and probabilities; checked cache-slot remapping and Q4_K gate/up + Q6_K down reproduce the conventional 64-expert graph. **Seven synthetic token epochs, 42 FFN/mixture stage comparisons, 73,472 bit-exact values, maximum absolute/relative error and RMSE zero.** All 56 selected IDs/order/weight bits, 448 logits and 448 probability bits match. No real model bytes, GPU, SSD experiment, model inference or production Qwen/chat change.

Reports: [routing parity](V1_9_EXACT_ROUTING_PARITY.md), [provider/memory/safety](V1_9_CPU_SLOT_PROVIDER.md), [native integration gate](V1_9_NATIVE_INTEGRATION_GATE.md).

## Exact changes

- Cache prototype Cargo.toml: optional `exact-routing` feature/bin, disabled by default; lib.rs and ggml_parity/ffi.rs: gated declarations only.
- New `src/exact_routing.rs`: fixed allocation plan, 64-expert immutable bank validation, original-route record, generation/source-bound lease bundle, two-load CPU slot provider. Old cache policies/numeric fixtures unchanged.
- New `src/exact_routing/tests.rs`: provider and full native parity/adversarial tests. New `src/ggml_parity/ffi/routing.rs`: reviewed C bindings, native router, complete reference graph, staged gathered expert graph, weighted ordered native sum, optional bounded diagnostics and native cancellation-barrier test.
- New fixed `src/bin/exact_routing.rs`; `scripts/check-exact-routing.cmd`; approved `scripts/fetch-v1_9-routing-sources.py`. No new dependency or lockfile changes.
- Three requested docs plus this report; bounded synthetic JSON/log/receipt artifacts. No UI/API execution route added.

## Network approval and source semantics

After fresh explicit documentation-only approval, exactly two pinned b12015 raw GitHub GETs, **548,529 body bytes** within 1,048,576 shared cap, no redirects/retries. `ggml.h` 118,452 and CPU `ops.cpp` 430,077 bytes; receipts/source hashes in artifacts/v1_9-routing-sources. Cached b12015 OLMoE/graph sources from V1.8.5 were reused. No checkpoint requests, weight reuse or upstream-master assumption.

OLMoE graph passes softmax gating, no selected-weight renormalization, weights after down, ordered left-associated sum. Scale explicitly 1 for the fixture; model-loader default/config is not independently established by this synthetic test. Native argsort has no explicit secondary tie key; observed exact ties return IDs0–7 on this build, not a portability contract. No alternative Rust router or FFN arithmetic. Matching-version native exports and layouts were verified by actual CPU calls.

## Actual resources, timing and safety

D=F256, 64 experts, eight selected, one token/thread; seven epochs include cold, all-hit, mixed, changing, near-tie and tie routes. One immutable bank8,159,232bytes, peak cache1,019,904, peak pending73,728 (included in cache), maximum outstanding2, 24 leases through each final synchronous computation and context destruction. One16MiB expert arena at a time; used8,303,040 reference /1,087,984 candidate. **Checked named component plan39,587,840bytes under40MiB ceiling**, including report/staging/reserve; not a whole-process or physical-memory measurement. No4GiB compliance claim. Actual-dimension eight-expert experiment not attempted.

Native weight-copy volume across seven cases64,253,952bytes; cold/mixed source→cache another5,227,008bytes. Projection hits45/misses123/evictions99. Native reference64-expert payload and candidate8-expert gathered payload are inside their arenas, not added twice. Raw numeric outputs/mappings/hashes retained, no model weights. Component/lifetime accounting and exclusions detailed in provider report.

Primary verified report: router25.1–66.7µs; combined stage construction/readback/context cleanup172.4–223.1µs excluding native router call; binding inclusive946.4–3300µs; native candidate experts+sum500.4–555.1µs. Single unoptimized observations, not a model throughput or speedup benchmark. Drain waiting is inside binding; optional trace queue/source intervals overlap across workers. Reduction-only diagnostic graphs are separate observations, not subtracted from the primary interval. Full tracing off by default; fixed26 aggregate metrics, no unbounded log. Earlier/final repeat observations are retained rather than combined into a statistical estimate.

Tests reject bad IDs/layer/type/shape/block/hash/missing projections/corrupt bytes/insufficient budget; old slot/source/request epochs, changed weights and corrupt/swapped leases fail closed. Selected resident hits are pinned before miss admission. Active+queued synthetic cancellation keeps reservations until drain, discards late valid results, blocks overlapping same-key reuse and recovers. Native pre-evaluation cancellation makes no CPU call and closes contexts/DLLs. Old binding prevents eviction, then new generation/reload succeeds after release. No mid-kernel interruption, persistent production graph replay, live memory-pressure exhaustion or desktop responsiveness test is claimed.

## Commands and actual verification

| Command | Result |
|---|---|
|Scoped Get-Content/rg reads of AGENTS/handoff/reports/cache/FFI/pinned sources|Inspected before changes. Some initial wildcard/path lookups returned no matches/errors and were corrected; no data-file read.|
|New-Item/Compress-Archive/Copy-Item/Get-FileHash scoped preservation|Source archive/prior debug executables/protected baseline in artifacts/v1_9-before.|
|`python -B scripts/fetch-v1_9-routing-sources.py > artifacts/v1_9-source-fetch.log 2>&1`|Exactly two separately approved documentation requests;548529bytes; no weights.|
|`cargo fmt --all`; `cargo fmt --all -- --check > artifacts/v1_9-format.log 2>&1`|Passed.|
|`scripts/check-exact-routing.cmd > artifacts/v1_9-tests-complete.log 2>&1`|**134 passed**,0failed/ignored:117 library +3 comparison binary +14 cache integration. Includes prior126 plus8new tests; F32/Q4_K/mixedFFN/manifest/cache regressions executed. Fixed optional binary build passed. Cargo offline,-j2, features exact-routing,real-ffn-study,file-latency,validation-study, single test thread.|
|`target/debug/exact_routing.exe > artifacts/v1_9-routing-final.json 2> artifacts/v1_9-routing-final.stderr.log`|Synthetic native reference/staged parity passed;21 CPU graph calls; outstanding0; owned contexts/DLLs closed; stderr empty.|
|`target/debug/exact_routing.exe --trace > artifacts/v1_9-routing-traced-final.json 2> artifacts/v1_9-routing-traced-final.stderr.log`|Same numerical parity with bounded tracing;28 CPU calls including7 reduction diagnostics; stderr empty.|
|`scripts/check-core.cmd > artifacts/v1_9-core.log 2>&1`|**84passed**,0failed,7ignored.|
|`scripts/check-reliability-core.cmd > artifacts/v1_9-reliability.log 2>&1`|**86passed**,0failed,8ignored.|
|`scripts/check-desktop.cmd > artifacts/v1_9-native-build.log 2>&1`|Normal helper/native desktop builds passed after reliability mode; no app/model launched.|
|`npm.cmd test > artifacts/v1_9-frontend-tests.log 2>&1`|**6passed**,0failed.|
|`npm.cmd run build > artifacts/v1_9-frontend-build.log 2>&1`|Typecheck/frontend build passed.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_9-evaluator.log 2>&1`|**6passed**, no model-generated source execution.|
|`python -B scripts/test_olmoe_metadata_reader.py > artifacts/v1_9-metadata-tests.log 2>&1`|**11passed**, offline fixtures only.|
|`python -B scripts/test_real_ffn_transfer.py > artifacts/v1_9-transfer-tests.log 2>&1`|**9passed**, mocked transport/timeout, no learned-byte request.|
|Protected hashes vs v1_9-before/protected.json|All49unchanged; saved state, runtime DLLs, old real/parity evidence, root manifests and protected production sources preserved; v1_9-preservation-final.json.|

Counts overlap between feature/core modes. Ignored real-model/benchmark tests deliberately not run. No compile, native numerical or test failure. First build had an unused test-only import warning, corrected; one atomic apply_patch context mismatch caused no partial edits. Early synthetic report/test logs remain separate; final small revision only corrected this fixture's inherited F32 identity-description text, without changing shared loader or math. Primary timing table intentionally refers to v1_9-routing-verified.json; final evidence identity describes mixed arithmetic explicitly.

The final log-total audit initially had a PowerShell foreach/pipeline syntax error; corrected with an explicit result array. No test or experiment was rerun because of that reporting error; totals are in artifacts/v1_9-test-totals.json. All owned build sessions returned exit0.

No dependencies, new native dependency build, GPU backend, arbitrary UI execution, Windows setting or conversation change. The retained1MiB SSD fixture was not opened/hashed/probed. No previous transfer approval reused. Original binaries are backed up; builds create new normal/optional binaries. Rollback restore only matching gated prototype declarations/features from before/source.zip after saving newer work; do not restore state/models or delete evidence.

**Single next proposal:** source-level synthetic testing at the pinned llama.cpp CPU router/provider graph seam, especially alias/view publication and replay-safe completion. Requires separate approval for any new native dependency/source checkout/build. No full-model integration, additional weights or next milestone begun. Whole-model parity, physical4GiB accounting and SSD-streaming feasibility remain unproven.

# V1.8.6 — approved real learned-weight FFN parity and slot audit complete

**5 November2026, Asia/Calcutta.** Following the separate explicit three-range approval, ONE quarantined real expert experiment completed: layer0/expert3 Q4_K gate/up +Q6_K down, native fused SwiGLU, CPU-only. **Five captured stage comparisons /6144 values bit-exact; maximum absolute/relative error and RMSE0.** Final unweighted expert output2048 values is the down tensor, not another independent comparison. No whole-model inference, GPU, SSD benchmark, dependency upgrade, Qwen or saved-chat change.

Full evidence: [real FFN parity/limits](V1_8_6_REAL_FFN_PARITY.md), [separate expert-slot audit](V1_8_6_EXPERT_SLOT_AUDIT.md), [integration decision](V1_8_6_INTEGRATION_DECISION.md). Preflight history below remains for review and is superseded where it says approval pending.

## Approved transfer and source assurance

Exact pinned source: tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF, revision e26cdcd7368f20a8d5eb5926e07242ac69844819, Q4_K_M filename. Before any request, verified local snapshot SHA, pinned endpoint/file size and all three range/type/shape/stride/bounds calculations. Actual gate268433952–269613599/1179648bytes, up344463904–345643551/1179648, down159955488–161675807/1720320. **4079616 new body bytes exactly**, three logical GETs with three allowed302 redirects and three exact206 responses. No retries, extra headers/source/verification reads or unrelated requests during the weight run. Redirect bodies not consumed; counts are application-consumed bytes, not TLS/NIC/read-ahead measurements. Raw weights never persisted. This approval scope is exhausted.

Local projection SHA-256, matching parent/native and before/after integrity checks:

- Gate `de99b47618679ec59d53812d85609d7b84fcfe4ccb583c85b5493f3f87c754a8` (also matches V1.8.4).
- Up `a397502a48379568669c79606277fab45dc422dc6edd15a7ff9478e777832a28`.
- Down `7d42551138435913ca9409520b536000e9736aaf97616086d0a024c3df583895`.

All1024 gate outputs also match V1.8.4 (offline comparison only). Independent checkpoint/range authentication remains **unproven**; published whole-file SHA was not verified. The approval explicitly accepted pinned-HTTPS transport and local-consistency provenance. Quarantine is not silently promoted to an authenticated model import. No learned weights were quantized/dequantized or changed during execution.

Raw `artifacts/v1_8_6-real-ffn/parity.json`:273245bytes, SHA-256 `2ca5aa30125b1881d14e45cc66e912f5dccd4deb75aa9479770ca1878e6b244c`, full reference/candidate stage arrays. Receipts2744bytes, empty native stderr. Summary in v1_8_6-summary.json (PowerShell array Count initially produced5 rather than sum6144 in this derived summary; corrected by explicit element enumeration, raw evidence unchanged).

## Actual resources and native behavior

Native ggml0.28.0/a34de8618 exact-hash CPU loader, two synchronous graphs, one thread/token/fixed signed input. Q4_K matrices[2048,1024,1,1], Q6_K[1024,2048,1,1], original expert3→temporary slot0; full layouts and unchanged packed-byte checks in raw metrics. Separate SiLU diagnostic captured; native fused product feeds down. Legacy loader identity text mentioning F32 is not the computation type; actual type12/type14 tensors/properties/layouts are recorded.

Cache peak4079616bytes, pending reservation peak73728 included inside cache, two maximum outstanding,128 fragment leases through final synchronous completion, bundle released/outstanding0 at end. Stdin capacity4079616 released before native arenas. Each sequential arena8388608 allocated,4118832 used before compute/4121488 afterward;2656 work/scratch delta is already inside. Major candidate live source+cache+arena+parent quarantine20627456bytes; named plan41730048 fits approved50331648 ceiling but is component budgeting, **not observed total process/malloc/physical memory**. Runtime/allocator/code/stacks/shared pages remain unmeasured;4GiB target not enforced.

Reference4079616 weight-copy bytes/3 calls; candidate4079616/128 calls; cold source→cache another4079616 derived from complete fragment population. Weight-copy volume12238848, excluding other transport/ownership/input/output copies. Reference/candidate CPU intervals2671200/1639000ns: single-run observations, not a speedup/throughput claim. Source worker threads joined, owned child exited0/reaped, native contexts/modules closed. Timeout/live cancellation branches were not triggered in the approved experiment; mocked cancellation/timeout and inherited cache safety tests are separate evidence.

## Exact commands and final checks

| Command/action | Actual outcome |
|---|---|
|Approved `python -B scripts/fetch-v1_8_6-slot-sources.py > artifacts/v1_8_6-audit-fetch.log 2>&1`|Seven source/API/discussion GETs,797379bytes, separate2MiB documentation approval; no weights.|
|Scoped local preflight via real_ffn_transfer.preflight /Get-Content/rg|Pinned snapshot/ranges independently revalidated; no checkpoint request.|
|`python -B scripts/test_real_ffn_transfer.py > artifacts/v1_8_6-transfer-tests.log 2>&1`|**9 offline tests passed**,0 failed; tiny fake bodies and mocked child timeout, no learned bytes.|
|`scripts/check-real-ffn.cmd > artifacts/v1_8_6-preflight-tests.log 2>&1`|**126 passed**,0 failed/ignored; existing synthetic native/cache/manifest regressions plus two real-adapter metadata/input checks; fixed real_ffn build passed. Cargo offline/-j2/features real-ffn-study,file-latency,validation-study.|
|**Exactly once** `python -B scripts/run-approved-real-ffn.py > artifacts/v1_8_6-approved-run.log 2>&1`|Fresh user approval; exit0, exactly4079616bytes, real native parity passed, no automatic retry/extra reads.|
|`scripts/check-core.cmd > artifacts/v1_8_6-core-tests.log 2>&1`|**84 passed**,0 failed,7 ignored.|
|`scripts/check-reliability-core.cmd > artifacts/v1_8_6-reliability-tests.log 2>&1`|**86 passed**,0 failed,8 ignored; no ignored real-model/benchmark tests run.|
|`scripts/check-desktop.cmd > artifacts/v1_8_6-native-build.log 2>&1`|Normal helper/native desktop builds passed after reliability mode; no model/app launch.|
|`npm.cmd test > artifacts/v1_8_6-frontend-tests.log 2>&1`|**6 passed**.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_8_6-evaluator-tests.log 2>&1`|**6 trusted evaluator checks passed**, no generated Python execution.|
|`python -B scripts/test_olmoe_metadata_reader.py > artifacts/v1_8_6-reader-tests.log 2>&1`|**11 passed**, offline/memory/native-metadata only.|
|`npm.cmd run build > artifacts/v1_8_6-frontend-build.log 2>&1`|Typecheck/frontend build passed.|
|`cargo fmt --all`; `cargo fmt --all -- --check > artifacts/v1_8_6-format.log 2>&1`|Passed.|
|Scoped hash/JSON audits|All49 protected source/state/runtime/prior-evidence/root-manifest hashes unchanged (v1_8_6-preservation-final.json); raw evidence preserved.|

Counts overlap; real learned-weight execution is the explicitly approved CLI run, not a silently added model test. No build, numerical or transport test failed. Two apply_patch context mismatches were corrected without partial edits. No raw model cache, system changes or new dependencies. Existing bytes/limits/cancellation policies remain intact; production code untouched.

Exact source changes/preparation are listed in the retained preflight section below. Rollback archive/nine binaries are in artifacts/v1_8_6-before. Restore only matching optional prototype feature/declarations and HTTP helper after saving newer work; leave new unreferenced files. Do not restore chats/models, delete evidence or re-run spent transfers automatically.

## Audit conclusion and single next proposal

Matching-release llama_moe_cache explicitly requires GPU/IGPU and pre-existing host-weight buffers. Fetched current cache files are identical; RFC28248 is accelerator-oriented prior art, not CPU-only SSD support or proof of a merged identical API. Reuse native CPU indexed kernels and graph/slot mapping concepts through an isolated CPU barrier/provider adapter; do not enable the stock GPU cache. No slot mechanism was integrated here. Proposed interface preserves original IDs/final gate bits separately from slots, atomic verified publication, per-graph/model epochs and completion fences.

**Next milestone proposal only:** synthetic native exact-router→CPU-slot/lease mapping parity, including stale-map/view-alias and cancellation tests, no models/network/GPU. Whole-model loading, SSD speed/coding quality/physical-memory compliance remain NO-GO/unproven. No next experiment begun and no new transfer approved.

# V1.8.6 — preflight history (superseded by approved results above)

5 November2026. Prepared separate real learned-weight FFN runner; **no weight retrieval or learned-weight computation yet**. Source audit completed with separately approved seven GETs:797379 text/API body bytes, no retries/redirects,2MiB cap. Tag b12015 resolves a34de8618b25dfc32ee43749db47d767a9f0a25d matching installed ggml commit family. Reviewed cache class requires GPU/IGPU and already-host-addressable weights; it cannot be enabled unchanged for CPU-only SSD-backed inference. Fetched master cache pair is byte-identical; observed master SHA5a081c0a70dbc48930949f072707553c43180cf2 is not an atomic whole-tree snapshot. RFC28248 accelerator claims were not reproduced or assumed merged.

New optional real-ffn-study feature/module/bin, `src/real_ffn.rs`, fixed exact-length `src/bin/real_ffn.rs`: quarantined source constructor with local compiled-manifest/range checks, prior gate hash and block validation; reuses existing Native.compute/typed fragment leases unchanged for both paths. `scripts/real_ffn_transfer.py`, `run-approved-real-ffn.py`: three-range shared cap, fixed preflight, strict206/range/length/host guards, cooperative cancellation, no retries/persistent weights, bounded owned-child output/timeout handling. `test_real_ffn_transfer.py`:nine tiny offline transport/failure tests. `check-real-ffn.cmd`:offline checks/build. `fetch-v1_8_6-slot-sources.py`:fixed approved audit batch; bounded documentation helper now accepts explicit allowlisted GitHub hosts, default behavior unchanged. Three requested V1.8.6 docs prepared. Production core/UI/Qwen, old feature defaults, cache/numeric kernels and dependency lock unchanged.

Commands: Get-Content/rg local reports/cache/native sources (runtimes source inventory found no shipped headers/C++ files); New-Item/Compress-Archive/Copy-Item/Get-FileHash saved source archive/nine executables/protected hashes in artifacts/v1_8_6-before. `python -B scripts/fetch-v1_8_6-slot-sources.py` succeeded with source receipts. `python -B scripts/test_real_ffn_transfer.py`:**9 passed**,0 failed; mocked timeout test validates publication suppression/receipt, not a live forced-kill exercise. `cargo fmt --all`; `scripts/check-real-ffn.cmd`:**126 passed**,0 failed/ignored (109 library +3 comparison binary +14 integration), followed by fixed binary build; includes existing native synthetic F32/Q4_K/full mixed FFN/cache/manifest regressions and two new metadata/input checks. Features real-ffn-study,file-latency,validation-study; Cargo offline/-j2. `cargo fmt --all -- --check` passed. No real input or new weight range exercised. Broader core/reliability/frontend/evaluator and application builds remain to be recorded. Logs: v1_8_6-preflight-tests.log, transfer-tests.log, format.log. Two evidence-only apply_patch context mismatches were corrected without partial file mutation; no build/test failure.

Independently recalculated exact ranges from cached dimensions, type/block sizes and relative data offsets: gate268433952–269613599/1179648, up344463904–345643551/1179648, down159955488–161675807/1720320. Sum4079616 matches prior plan and Rust constants. Proposed48MiB named ceiling (component plan41730048bytes) excludes whole-process physical/commit accounting. No4GiB claim. Pinned-HTTPS/local-consistency assurance only; whole-file/publisher-range authentication remains unproven. All three ranges, including gate re-fetch, require a fresh explicit approval. No extra header requests, retries, full model/GPU/SSD experiments or Qwen/chat changes.

Details/rollback: [real FFN preflight](V1_8_6_REAL_FFN_PARITY.md), [slot audit](V1_8_6_EXPERT_SLOT_AUDIT.md), [integration design](V1_8_6_INTEGRATION_DECISION.md). Original source/binaries/evidence preserved. No automatic next milestone or weight request.

# V1.8.5 — synthetic mixed-quantization single-expert FFN completed

**5 November2026, Asia/Calcutta.** Native CPU single-expert FFN parity passed for synthetic D512/F256 and actual OLMoE dimensions D2048/F1024, with Q4_K gate/up and Q6_K down. **24 cases,48 native CPU graphs,120 bit-exact stage comparisons, max absolute/relative error/RMSE0.** No new real-weight requests, model inference, GPU, physical SSD experiment, dependency installation, Windows change, Qwen or saved-chat modification.

Reports: [FFN parity](V1_8_5_FULL_FFN_PARITY.md), [mixed layout/memory](V1_8_5_MIXED_QUANTIZATION_AND_MEMORY.md), [future real-weight approval plan](V1_8_5_REAL_WEIGHT_APPROVAL_PLAN.md).

## Source review, changes and preservation

The user separately approved four pinned b12015 documentation/source-text GETs, hard1MiB shared cap. `python -B scripts/fetch-v1_8_5-source-review.py` received307846bytes, four200 responses, no retries/redirects/checkpoint URLs. Receipts/source hashes under artifacts/v1_8_5-source-review. Review found native **ggml_swiglu_split** rather than an unfused convenience substitute; draft graph was corrected before new FFN execution. The separate SiLU capture is a diagnostic, not the downstream product implementation. Source also already contains MoE cache-slot/evaluation hooks; CPU-provider compatibility remains unverified, so earlier "missing hooks" statements are superseded by this finding, not by a production integration claim.

Exact changed source/files:

- Prototype Cargo.toml/lib.rs and ggml_parity/ffi.rs: optional `ffn-study` feature and gated declarations; no lockfile/dependency change.
- New `crates/horizon-cache-prototype/src/ffn_study/mod.rs`: two fixed shape/role plans, native-produced immutable bank validation, Q4_K/Q6_K block checks, typed fragment/source/lease bundle, complete-live-set budget, waves of two and pending drain/cancel cleanup. Original cache limits/algorithms/source policies unchanged.
- New `.../src/ffn_study/tests.rs`: eight native parity, adversarial, cancellation/lease/teardown tests.
- New `.../src/ggml_parity/ffi/mixed_ffn.rs`: exact installed Q4_K/Q6_K quantizer/property/CPU-trait bindings, row-wise bounded quantization, Q6_K dequantization diagnostic, native indexed projections/fused SwiGLU and post-completion checks.
- New `.../src/bin/ffn_study.rs`, `scripts/check-ffn-study.cmd`, `scripts/run-ffn-study.ps1`: fixed input-free standalone runner; offline checks/build; owned childless memory fixture capture with30s watchdog (not triggered),1MiB serialized cap and no evidence overwrite.
- New `scripts/fetch-v1_8_5-source-review.py`: exact approved documentation-only batch, uses existing bounded HTTP helper.
- Three requested V1.8.5 documents and this prepend. No production controller/UI/inference changes, no real-range runner implementation.

Before edits, artifacts/v1_8_5-before/source.zip and eight prior executables preserved; scoped state/DLL/prior evidence/root manifests and application-source hashes checked afterward. **All48 protected files unchanged**, preservation-final.json. No retained1MiB expert-file or model-file probe. Existing gate weights were not retained by V1.8.4; no attempt to recover/refetch them was made. Source-text artifacts are review evidence, not a new compiled dependency.

## Commands and actual outcomes

| Command/action | Result |
|---|---|
|Scoped Get-Content/rg; New-Item/Compress-Archive/Copy-Item/Get-FileHash|Inspected prior reports/source, preserved rollback material; no destructive operation.|
|Approved `python -B scripts/fetch-v1_8_5-source-review.py`|307846 source-text bytes; successful four-request batch, no weights.|
|`cargo fmt --all`; existing MSVC environment then `cargo check --offline -j 2 -p horizon-cache-prototype --features ffn-study --all-targets`|Initial draft failed syntax: missing whitespace between extern C string and fn; corrected. A subsequent unused import warning was removed. No new FFN executed before source review.|
|`cargo test --offline -j 2 -p horizon-cache-prototype --features ffn-study,file-latency,validation-study -- --skip ffn_study --test-threads=1`|Existing116 tests passed while source approval was pending; six draft FFN tests intentionally filtered then. Not claimed as FFN execution evidence.|
|`scripts/check-ffn-study.cmd > artifacts/v1_8_5-ffn-tests.log 2>&1`|After source review/native fused correction:122 tests passed (six new tests), followed by fixed binary build.|
|`scripts/check-ffn-study.cmd > artifacts/v1_8_5-final-tests.log 2>&1`|After two further safety tests/pending metrics: **124 passed**,0 failed/ignored:107 library +3 comparison binary +14 integration. Features `ffn-study,file-latency,validation-study`; offline Cargo/two build jobs. Includes original F32/Q4_K/GGUF/cache parity and new full FFN. Fixed binary build passed.|
|`scripts/run-ffn-study.ps1`|Initial and final bounded synthetic captures; both exit0/empty stderr. Preliminary evidence retained; final file names changed intentionally rather than overwritten. No real-weight/file source.|
|`scripts/check-core.cmd > artifacts/v1_8_5-core-tests.log 2>&1`|**84 passed**,0 failed,7 ignored; includes21 core-library tests and existing supervisor/IPC/persistence coverage.|
|`scripts/check-reliability-core.cmd > artifacts/v1_8_5-reliability-tests.log 2>&1`|**86 passed**,0 failed,8 ignored. No `--ignored` real-model/runtime/benchmark tests invoked.|
|`scripts/check-desktop.cmd > artifacts/v1_8_5-native-build.log 2>&1`|Normal helper/native desktop builds passed after reliability mode, no application/model launch.|
|`npm.cmd test > artifacts/v1_8_5-frontend-tests.log 2>&1`|**6 passed**,0 failed/skipped.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_8_5-evaluator-tests.log 2>&1`|**6 trusted evaluator checks passed**; no generated Python execution.|
|`npm.cmd run build > artifacts/v1_8_5-frontend-build.log 2>&1`|Typecheck/frontend build passed.|
|`cargo fmt --all -- --check > artifacts/v1_8_5-format.log 2>&1`|Passed.|
|Scoped PowerShell JSON summaries/hash audits|final-summary.json and preservation-final.json; no model/retained expert-file reads.|

Suite counts overlap. No runtime numerical/safety test failed; initial syntax failure corrected before tests. Invalid inputs are rejected before native allocation/compute. Native methods use the existing pinned CPU loader, without backend autoload/GPU selection.

## Evidence, resource observations and gaps

Final raw `artifacts/v1_8_5-ffn-final.json`:246878bytes, empty stderr, SHA-256 `92226a0d23271bb17a8f993b54e13b386063ba8f69f1876cf8d6f1f710d973a6`. All120 stage comparisons bit-exact; output shapes and per-stage reference/candidate hashes recorded. First signed case/profile retains full reference stage outputs; other raw arrays are transient. No false claim that all raw arrays are saved. Source-projection digests and native layouts recorded. SiLU is diagnostic; actual product/down path uses native fused SwiGLU.

Tiny/actual backing and cache peaks254976/4079616bytes; fragment leases32/128; peak pending reservations18432/73728bytes (included inside cache), two maximum outstanding loads. Misses32/128; hits352/1408; outstanding end0. Native arena8MiB sequentially per path; largest observed used4156752bytes, scratch/work-object delta up to5152. Actual named plan25001984bytes including reserve/report allowances, below32MiB. Capacity/explicit-component accounting is not measured total allocation, committed memory or unique physical residency;4GiB remains unproven. Details, copy volumes and exclusions in memory report.

Safety evidence includes wrong layer/expert/role/source epoch, missing projection, unsupported shape/type, corrupted source/hash/lease, incomplete block/nonfinite scale, budget rejection, hits, leased eviction prevention, cancellation before CPU graph with context release, controlled active/queued cancellation with reservation retention, verified stale-success discard/reload and source weak-reference teardown. All leases borrowed until dependent synchronous operations finish. Mid-kernel interruption and forced watchdog branch were not exercised; no immediate OS read cancellation claim. Whole-process memory/UI responsiveness/physical SSD performance not measured.

Source review confirms existing b12015 slot-map callbacks/scheduler split hooks, but no audit of their complete CPU/storage/ownership implementation occurred. No new provider/routing/full-model interface is claimed operational. V1.8.5 is complete as synthetic compatibility evidence only.

**Approval stopping point:** future layer0/expert3 gate/up/down ranges require fresh approval, including re-fetching the absent gate. Cumulative proposed new bytes4079616; no additional verification reads/retries. Prepared real plan proposes48MiB named buffers for two-process transport/ownership overhead and retains independent-authentication caveats. No real-weight approval question authorizing execution was sent, no new three-range runner implemented, and no V1.8.6/next experiment begun. Restore matching optional prototype feature/declaration files from before/source.zip after saving newer work to roll back; leave unreferenced files/evidence and never restore chats/models automatically.

# V1.8.4 — approved real Q4_K projection parity completed

5 November2026. User explicitly approved ONE fixed layer0/expert3/gate weight range268433952–269613599,1179648byte cumulative body cap,32MiB named buffers, pinned revision/file, no retries/extra requests. Revalidated local manifest hash/revision/file/size/type/dimensions/offset/stride/end before retrieval. One logical Range GET followed one allowlisted302 redirect and received exact206 `bytes 268433952-269613599/4213512736`, Content-Length1179648. **1179648 bytes consumed**, no retry/header request/full-file fallback. No raw weights persisted. Redirect body not consumed; counts are application-consumed response bytes, not TLS/header/network-interface totals.

**Genuine native ggml0.28.0 CPU Q4_K computation passed:1024 outputs bit-exact; maximum absolute/relative error0,RMSE0.** Original expert identity3 maps to temporary slot0; both native weight shapes[2048,1024,1,1], strides[144,1152,1179648,1179648]. All8192 quantization blocks/scales preserved and checked before/after; finite-scale boundary check before native calls. Exact-hash loader and installed type/block properties retained. No F32 weight substitution or handwritten matmul.

Quarantine/local SHA-256 `de99b47618679ec59d53812d85609d7b84fcfe4ccb583c85b5493f3f87c754a8` matched Python/Rust. This proves local consistency, **not independent artifact authentication**. No trusted range digest was available; published whole-file digest remains unverified, as disclosed in the approved plan. Production imports and existing synthetic source verification unchanged.

Real evidence: artifacts/v1_8_4-real-projection/parity.json (SHA `0cbbdfe742fb83f6fbfd1aec251010f46db5d778c96d99e624aeb8c410cfa246`), receipts.json, empty native.stderr.log; artifacts/v1_8_4-approved-run.log. Reference/candidate graph duration1499300/517700ns, copy+check297700/300600ns. Single-run/order/warm-cache observations, **not a speedup benchmark**. Peak cache1179648bytes, pending/outstanding peak1 fragment,32 active fragment leases through synchronous computation, outstanding end0. Each native arena allocated8388608/used1198832bytes, sequential. No separate Rust gather; reference1 copy/candidate32 copies,1179648bytes each. Cache population adds1179648bytes; ingestion/pipe/Arc/input/output copies additional.32MiB allowance supported by explicit component bounds, not measured process/malloc peak; allocator/DLL/stacks and unique physical pages unmeasured.4GiB remains unproven.

Changes after approval: fixed HTTP runner now explicitly rechecks descriptor fields and records response range/length/local hash. Native runner records installed Q4_K properties, checks leases after completion and reports outstanding/fragment count. One additional micro-test corrupts a local lease and cancels pending work. Production core/UI/Qwen/cache algorithms/limits unchanged. Complete files/plan/rollback are in [parity report](V1_8_4_REAL_PROJECTION_PARITY.md) and [memory/integrity report](V1_8_4_MEMORY_AND_INTEGRITY.md); preparation history below retained.

Commands: `cargo fmt --all`; existing vcvars64 then `cargo build --offline -j 2 -p horizon-cache-prototype --features projection-study --bin real_projection` (approved-build.log); **exactly once** `python -B scripts/run-approved-real-projection.py > artifacts/v1_8_4-approved-run.log 2>&1`, exit0. Final `cargo test --offline -j 2 -p horizon-cache-prototype --features projection-study,file-latency,validation-study -- --test-threads=1` and fixed binary build passed: **116 tests**,0 failed/ignored (includes existing parity/cache/manifest tests and6 projection-adapter micro-tests). Final format check passed; final-tests.log retained. Earlier preparation checks: core84/7 ignored, reliability86/8 ignored, frontend6, evaluator6, reader11; frontend/native builds passed. These application sources were not subsequently changed; no real-model ignored tests run. No execution error or retry occurred in the approved experiment.

Protected saved state, old evidence, DLLs, root manifests and application sources unchanged in artifacts/v1_8_4-preservation-final.json. Owned child exited0/reaped, source workers joined/native contexts released; timeout/forced-kill branch not triggered. No global orphan-process census, real transfer cancellation, mid-kernel cancellation, physical SSD throughput, full-model inference, GPU or whole-process memory measurement performed. Existing controlled cancellation tests pass; do not infer instant OS read interruption. No V1.8.5 started. One proposed next milestone only: separately approved Q6_K down-projection parity after its own integrity and memory review.

# V1.8.4 — preparation history (superseded by approved results above)

5 November2026. Inspected existing metadata/cache/leases/native allocation and reports. Prepared optional projection-study feature: block-aligned fragment adapter (`src/projection_study.rs`), fixed native2048×1024 Q4_K projection (`src/ggml_parity/ffi/projection.rs`), bounded stdin binary (`src/bin/real_projection.rs`), fixed approval-gated HTTPS runner (`scripts/run-approved-real-projection.py`). Small gated declarations/features added; production cache limits/algorithms, Qwen and persistence untouched. Source archive and seven binaries preserved in artifacts/v1_8_4-before. No weight network request or full-sized projection/8MiB arena allocation performed during preparation.

Commands: scoped Get-Content/rg; New-Item/Compress-Archive/Copy-Item; `cargo fmt --all`; existing vcvars64 environment then `cargo test --offline -j 2 -p horizon-cache-prototype --features projection-study -- --test-threads=1` and `cargo build --offline -j 2 -p horizon-cache-prototype --features projection-study --bin real_projection` (artifacts/v1_8_4-preflight-final.log). **97 tests passed** (83 library +14 integration), zero failed/ignored; includes three new288-byte adapter tests and existing synthetic native Q4_K/F32/GGUF coverage. `python -B scripts/test_olmoe_metadata_reader.py` **11 passed** (HTTP regression log); `cargo fmt --all -- --check` passed. Broader application regressions and actual real-shape parity/lifetime/failure tests remain pending; no real-run success claimed. The fixed real native path compiled but was not executed with real or full-sized data.

Additional preparation: two micro-fixture tests added for successfully verified completion cancelled before actor publication and eviction prevention while leased. Final combined command uses `--features projection-study,file-latency,validation-study`: **115 passed**, zero failed/ignored, followed by successful fixed runner build (artifacts/v1_8_4-preflight-combined.log). `scripts/check-core.cmd`:84 passed/7 ignored; `scripts/check-reliability-core.cmd`:86 passed/8 ignored. `npm.cmd test`:6 passed; trusted static evaluator:6 passed; `npm.cmd run build`, native desktop/helper builds and formatting passed. Native build follows reliability checks to restore normal helpers. No ignored real-model tests invoked. Protected saved state/runtime/earlier evidence/root manifests remain unchanged in the preflight hash audit. No weight requests made.

Exact approval plan and limitations: [memory/integrity](V1_8_4_MEMORY_AND_INTEGRITY.md), [parity status](V1_8_4_REAL_PROJECTION_PARITY.md). Proposed one logical range268433952–269613599,1179648byte body cap,32MiB named managed-buffer allowance (not process physical cap). No independent range-authentication evidence exists in inspected metadata; requires explicit acceptance of quarantined transport provenance/local-integrity assurance. No strong source-authentication or4GiB claim. Pending next action is user approval, not an automatic read. Rollback preserves original prototype files/binaries; no chats/models/evidence restored/deleted.

# V1.8.3 — real OLMoE metadata compatibility

**5 November2026, Asia/Calcutta.** Completed approved metadata-only inspection of TensorBlock OLMoE Q4_K_M at revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`. Current main had removed that file, so explicitly approved history lookup established the older published revision. Published size4213512736bytes; no full checkpoint, tensor payload, inference or GPU execution. Qwen and chats unchanged.

Reports: [provenance/approvals](V1_8_3_REAL_OLMOE_METADATA.md), [real expert layout](V1_8_3_EXPERT_LAYOUT_COMPATIBILITY.md), [integration gate](V1_8_3_MODEL_INTEGRATION_GATE.md).

## Actual results and approvals

All new network batches were presented and separately approved: four API/docs GETs259970bytes; history/older-revision GETs6334bytes; viewer/pinned parser-source GETs256561bytes. No viewer JavaScript or linked downloads executed. The first separately approved range run stopped at256 HTTP requests/1782172bytes before finishing the directory. No native comparison ran in that attempt. A separately approved recovery permanently charged those bytes against the original4194304-byte cap; it consumed1782293 additional bytes/276 requests. Combined file-body total **3564465bytes**,532 HTTP requests (266 valid206 +266 approved302 redirects), zero other statuses/retries. Final byte1782292 is before the data section1782304. Eleven alignment bytes were computed, not read. No raw header/checkpoint cache persisted. Full receipts/logs and transfer-summary JSON are in artifacts/v1_8_3-*.

Actual GGUF v3:39 KV pairs,195 tensors,16 layers,64 experts/layer,8 selected/token,D2048/F1024,context4096,alignment32 default. Independent installed ggml0.28.0 native parser agreed on all195 names/shapes/types/offsets/sizes and header counts/data base. No tensor context allocated, no arithmetic executed in this metadata check. Native KV values were not independently compared individually; derived strides are not a separate GGUF getter result. Actual F32/Q4_K/Q6_K block sizes were confirmed through installed APIs.

Types:81 F32,97 Q4_K,17 Q6_K, zero F16/other. Expert gate/up are Q4_K; down uses Q6_K in layers0,1,4,7,10,13,14,15 and Q4_K elsewhere. The new adapter validates all3072 exact layer/expert/projection spans. Expected weight hashes remain absent; no metadata region can construct a verified payload lease. Real projection sizes1179648 or1720320bytes exceed unchanged64KiB cache payload limits.

Metadata-derived logical demand is465MiB/token at zero hits, replacing the uniform-Q4 hypothetical432MiB. Non-expert tensor payload296.619140625MiB; no physical-memory, SSD throughput or inference speed measurement. Conditional planning and limitations are in the gate report.

## Exact implementation changes

- New `scripts/fetch-v1_8_3-public.py`, `fetch-v1_8_3-history.py`, `fetch-v1_8_3-viewer.py`, `horizon_metadata_http.py`: fixed approved documentation/provenance GETs, shared caps, no automatic redirects/retries/checkpoint fallback.
- New `scripts/olmoe_metadata_reader.py`, `read-approved-olmoe-metadata.py`, `continue-approved-olmoe-metadata.py`: parser-directed bounded metadata ranges, strict206/range/file-size/encoding checks before body consumption, exact host allowlist, cumulative recovery ledger and bounded parsed-only reports. No arbitrary UI network/path/execution interface.
- New `scripts/compare_olmoe_native_metadata.py`: exact-hash installed base DLL with deny-write/delete handle, restricted DLL search, independent GGUF memory parser, no weight context, native context/DLL/handle cleanup.
- New `scripts/test_olmoe_metadata_reader.py`:11 trusted offline tests, fake HTTP/in-memory fixtures plus a valid metadata-only native parser check. No untrusted Python execution.
- New `crates/horizon-cache-prototype/fixtures/olmoe-e26cdcd-metadata.json`:72181bytes of approved redacted descriptors only; no raw checkpoint/tokenizer arrays/weights. SHA-256 `e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8`.
- New `src/olmoe_metadata.rs`, `src/bin/olmoe_metadata.rs`, optional `olmoe-metadata` Cargo feature/lib declaration and `scripts/check-olmoe-metadata.cmd`: fixed hashed snapshot adapter, six Rust tests and bounded report, no model-file/network/lease source.
- New `src/gguf_manifest/layout.rs`; small changes in GGUF module declaration/parse.rs to share checked geometry/source-bound arithmetic. Original synthetic layout/architecture/integrity restrictions remain. Q4_K/F32 arithmetic engines, cache policies/source verifiers/cancellation and production sources unchanged.
- Three V1.8.3 reports and this TEST_RESULTS prepend. Root dependencies/lock unchanged. Before archive and six executables retained in artifacts/v1_8_3-before.

## Exact commands and executed checks

| Command/action | Actual outcome |
|---|---|
|Scoped Get-Content/rg/Get-ChildItem; New-Item/Compress-Archive/Copy-Item/Get-FileHash|Inspection/preservation; no model or retained1MiB expert-file probe.|
|`python -B scripts/fetch-v1_8_3-public.py` /`fetch-v1_8_3-history.py` /`fetch-v1_8_3-viewer.py`|Approved requests only, receipt counts above.|
|`python -B scripts/read-approved-olmoe-metadata.py > artifacts/v1_8_3-range-run.log 2>&1`|Failed closed at request guard, no byte-cap overrun; evidence retained.|
|`python -B scripts/continue-approved-olmoe-metadata.py > artifacts/v1_8_3-recovery-run.log 2>&1`|Fresh approval; succeeded within original cumulative cap; independent native comparison passed. Original evidence not overwritten.|
|`python -B scripts/test_olmoe_metadata_reader.py`|Initial preflight had1 failed expectation:35 coalesced requests versus a test threshold30. Changed the test to a bounded64-request expectation without weakening production guards.9 tests then passed before first run;10 including recovery-ledger test passed before recovery; final **11 passed** (`v1_8_3-reader-tests.log`).|
|`scripts/check-olmoe-metadata.cmd > artifacts/v1_8_3-adapter-tests.log 2>&1`|**110 passed**,0 failed/ignored:93 library +3 compare binary +14 integration. Includes6 new descriptor tests and existing native parity/cache tests. Offline Cargo, two jobs; features `olmoe-metadata,file-latency,validation-study`. Fixed binary build passed.|
|`target/debug/olmoe_metadata.exe > artifacts/v1_8_3-adapter-report.json`|Passed; cached descriptor-only report, no network/model read.|
|`scripts/check-gguf-manifest.cmd > artifacts/v1_8_3-manifest-tests.log 2>&1`|**88 passed**,0 failed/ignored; original synthetic GGUF/native handoff preserved.|
|`scripts/check-q4k-parity.cmd > artifacts/v1_8_3-q4k-tests.log 2>&1`|**58 passed**,0 failed; existing108 bit-exact Q4_K stage comparisons preserved.|
|`scripts/check-ggml-parity.cmd > artifacts/v1_8_3-f32-tests.log 2>&1`|**44 passed**,0 failed; original F32 native parity preserved.|
|`scripts/check-cache-prototype.cmd > artifacts/v1_8_3-cache-tests.log 2>&1`|**25 passed**,0 failed.|
|`scripts/check-gguf-manifest-combined.cmd > artifacts/v1_8_3-existing-combined-tests.log 2>&1`|**104 passed**,0 failed before adapter change; final110 suite covers shared changes. No physical-I/O runner invoked.|
|`scripts/check-core.cmd > artifacts/v1_8_3-core-tests.log 2>&1`|**84 passed**,0 failed,7 ignored.|
|`scripts/check-reliability-core.cmd > artifacts/v1_8_3-reliability-tests.log 2>&1`|**86 passed**,0 failed,8 ignored. No ignored/model/benchmark test invoked.|
|`npm.cmd test > artifacts/v1_8_3-frontend-tests.log 2>&1`|**6 passed**.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_8_3-evaluator-tests.log 2>&1`|**6 trusted evaluator checks passed**; no generated source executed.|
|`npm.cmd run build > artifacts/v1_8_3-frontend-build.log 2>&1`|Frontend/typecheck build passed.|
|`scripts/check-desktop.cmd > artifacts/v1_8_3-native-build.log 2>&1`|Normal helper/native desktop builds passed after reliability checks; no app/model launch.|
|`cargo fmt --all`; `cargo fmt --all -- --check > artifacts/v1_8_3-format.log 2>&1`|Passed.|
|Scoped JSON/hash audit|All48 protected state/runtime/prior-evidence/root-manifest/application-source hashes unchanged (`v1_8_3-preservation-final.json`).|

Counts overlap. Apart from the initial offline threshold failure and deliberately bounded range-run failure, final executed checks passed. Two local text-inspection commands initially failed due console Unicode/quoting and were corrected; neither accessed checkpoints. No dependency installation/upgrade, real inference, GPU, physical SSD test, thermal/UI responsiveness test or whole-process memory profile was performed.

Adapter container capacities35688bytes plus4488 lookup-key bytes exclude BTree nodes, serde allocations, code/allocator/report memory. During acquisition the prefix and bounded native copies remained in RAM; no weight/cache payload allocated. This does not enforce4GiB physical memory. Existing source integrity is not bypassed: descriptor-only regions have no expected payload hash and cannot become trusted leases.

Rollback instructions are in the expert-layout report; preserve newer work then restore only corresponding prototype files from before/source.zip. Old binaries remain backed up; current rebuilt binaries are not claimed byte-identical. No destructive restoration, evidence deletion, chat modification or automatic network follow-up occurs.

**Next proposal only:** separately approved quarantined extraction/parity of one1179648-byte Q4_K gate projection, conditional on an explicit source-integrity and fragment/gather plan. No real-weight read or execution has been authorized or started. Whole-model integration remains NO-GO.

# V1.8.2 — in-memory GGUF manifest and expert ranges

**5 November 2026, Asia/Calcutta.** Implemented a narrow, bounded synthetic GGUF v3 parser/manifest and cache adapter. The installed ggml0.28.0 memory parser agreed on all six tensor descriptors and header/count fields. The same V1.8.1 Q4_K weights traversed validated ranges → verified cache leases → unchanged native arithmetic: **12 cases,24 CPU graphs,108 bit-exact stage comparisons, maximum absolute/relative error0**. This is not real GGUF checkpoint compatibility, sparse-model inference, a physical storage benchmark, zero-copy or4GiB compliance.

Reports: [manifest/ABI](V1_8_2_GGUF_MANIFEST.md), [ranges/cache/parity](V1_8_2_EXPERT_RANGE_VALIDATION.md), [real-model readiness](V1_8_2_REAL_MODEL_READINESS.md).

## Exact source changes

- `crates/horizon-cache-prototype/Cargo.toml`, `src/lib.rs`: optional `gguf-manifest` feature and fixed binary/module; uses already-cached sha2/serde_json, no added dependency or lockfile change.
- New `.../src/gguf_manifest/mod.rs`: sealed immutable buffer/manifest, checked expert-region identities/hashes, bounded report and existing native-engine handoff.
- New `.../src/gguf_manifest/parse.rs`: safe limited v3 little-endian metadata/directory parser; checked arithmetic, counts, lengths, names, types, profile/layout, alignment, bounds and overlap validation before native calls.
- New `.../src/gguf_manifest/fixture.rs`: entirely in-memory56,064-byte synthetic buffer, two layers/four experts/three independent projection tensors per layer, native-quantized V1.8.1 data; no GGUF file is created.
- New `.../src/gguf_manifest/adapter.rs`: exact layer/expert lookup, mandatory verified three-region gather into reserved cache payload, immutable typed leases and checked original-ID/slot mapping; no file/provider replacement/production entry point.
- New `.../src/gguf_manifest/tests.rs`:30 deterministic boundary/identity/hash/lease/cancellation/teardown/native-handoff tests.
- New `.../src/ggml_parity/ffi/gguf.rs`, gated declaration in `ffi.rs`: dynamic installed-GGUF memory parser comparison, RAII free, no allocated weight context; malformed fixtures never passed to native parsing.
- Modified `.../src/ggml_parity/ffi/quantized.rs`: internal `BatchView` input interface and exact projection-length check. Existing quantizer, graph arithmetic, native-byte validation, CPU selection and tolerances preserved.
- Modified `.../src/q4k_parity/cache.rs`: existing closed batch implements that internal interface with its original verification; `q4k_parity/mod.rs` exposes fixed cases crate-internally for reuse.
- New `.../src/bin/gguf_manifest.rs`, `scripts/check-gguf-manifest.cmd`, `scripts/check-gguf-manifest-combined.cmd`, `scripts/run-gguf-manifest.ps1`: offline tests/build, fixed no-input owned child fixture with10s watchdog and capped report; no overwrite of preserved evidence.
- Three new V1.8.2 documents and this TEST_RESULTS prepend. Production application, Qwen/controller/model registry/persistence, original cache algorithms and file providers unchanged.

## Actual commands and results

Commands ran from repository root, using existing MSVC tools and offline Cargo, two build jobs. Script results below include their exact inner commands where useful. Suite counts overlap; do not add them as unique tests.

| Command/action | Actual result |
|---|---|
|Scoped `Get-Content`, `rg`, `Get-ChildItem`; primary-source web inspection of GGUF spec/header and llama.cpp OLMoE code|Requested reports and implementations inspected; no matching local installed headers/source, no dependency fetched. One inventory command initially used unsupported shell brace syntax; corrected without a file change.|
|`New-Item`, `Compress-Archive`, `Copy-Item`, scoped `Get-FileHash`|Before source archive, five known-good executables and protected-data/source fingerprints saved in `artifacts/v1_8_2-before`. No model or retained expert-file probe.|
|`cargo fmt --all`; first `scripts/check-gguf-manifest.cmd`|Initial compilation failed with two E0616 private test-field access errors; corrected with a test-only setter and metrics accessor. No tests ran in that attempt. Subsequent first feature run86 tests passed; two additional parser tests later brought final count88. No runtime test failure.|
|`scripts/check-gguf-manifest.cmd > artifacts/v1_8_2-manifest-final-tests.log 2>&1`|**88 passed**,0 failed/ignored:74 library +14 cache integration tests. Runs actual GGUF parser and existing Q4_K/F32 native tests; builds fixed fixture binary. Inner test: `cargo test --offline -j 2 -p horizon-cache-prototype --features gguf-manifest -- --test-threads=1`; build same package/features `--bin gguf_manifest`.|
|`scripts/check-gguf-manifest-combined.cmd > artifacts/v1_8_2-combined-tests.log 2>&1`|**104 passed**,0 failed/ignored:87 library +3 comparison binary +14 integration tests. Inner features `gguf-manifest,file-latency,validation-study`; includes only normal in-memory/file-plan checks, **not** the retained physical experiment.|
|`scripts/run-gguf-manifest.ps1`|Initial evidence retained, then final capture after accounting/label corrections: `artifacts/v1_8_2-manifest-final.json`,153778bytes, empty stderr, exit0; watchdog not triggered. Same in-memory correctness scope, no model/file experiment.|
|`scripts/check-cache-prototype.cmd > artifacts/v1_8_2-cache-tests.log 2>&1`|**25 passed**,0 failed:11 library +14 integration.|
|`scripts/check-q4k-parity.cmd > artifacts/v1_8_2-q4k-tests.log 2>&1`|**58 passed**,0 failed; existing native Q4_K parity and build passed. Original evidence not overwritten.|
|`scripts/check-ggml-parity.cmd > artifacts/v1_8_2-f32-tests.log 2>&1`|**44 passed**,0 failed; original F32 native parity and build passed.|
|`scripts/check-core.cmd > artifacts/v1_8_2-core-tests.log 2>&1`|**84 passed**,0 failed,**7 ignored**. Includes21 core-library tests and normal supervisor/IPC/persistence/security/telemetry coverage.|
|`scripts/check-reliability-core.cmd > artifacts/v1_8_2-reliability-tests.log 2>&1`|**86 passed**,0 failed,**8 ignored**. Existing reliability behavior preserved.|
|`npm.cmd test > artifacts/v1_8_2-frontend-tests.log 2>&1`|**6 passed**,0 failed/skipped.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_8_2-evaluator-tests.log 2>&1`|**6 trusted static-evaluator tests passed**. No model-generated Python executed.|
|`npm.cmd run build > artifacts/v1_8_2-frontend-build.log 2>&1`|TypeScript/frontend build passed.|
|`scripts/check-desktop.cmd > artifacts/v1_8_2-native-build.log 2>&1`|Normal core fixture/inference-worker builds and desktop `custom-protocol` build passed after reliability checks; no desktop/model launch. Existing MSVC environment, `cargo build --offline -j 2`; ordinary helper binaries restored.|
|`cargo fmt --all -- --check > artifacts/v1_8_2-format.log 2>&1`|Passed.|
|Scoped PowerShell JSON summary/hash audits; read-only ZIP/sha256 comparison of root manifests|`artifacts/v1_8_2-summary.json`; all46 protected state/runtime/raw-evidence/application-source hashes unchanged in `v1_8_2-preservation-final.json`; root Cargo.toml/Cargo.lock also unchanged in `v1_8_2-root-manifest-audit.json`.|

Ignored core tests require separate real-model/runtime/benchmark/forced-worker approvals; no `--ignored` test was invoked. No UI responsiveness, real model, actual GGUF checkpoint, physical expert-file, GPU, thermal or whole-process physical-memory measurement was attempted. Existing regression suites use their ordinary owned temporary fixtures; none opens the retained1MiB research file or current chats. No package installation, cache flush, Windows setting change or downloaded executable.

## Measurements and limitations

Source buffer SHA-256 `9c35d8031d7c280414239fe16059773cccf207ca294851944a7c7ae0d6843b04`; final report SHA-256 `7550b35f87c84186ff7421024857e363f8ea745621eeb76866c2e30ff52e343f`. Native header/counts, names, shapes, types, sizes and offsets agree; metadata **values** are validated by Rust but not independently compared getter-by-getter. Native parser context freed; no native weight context requested. The old preliminary report's count label is clarified in the manifest document.

Every expert has three nonadjacent source regions, each2304bytes; total6912. Q4_K256-value/144-byte blocks/scales are preserved exactly. Source hash derives from a trusted in-memory builder; no real-model artifact authenticity is asserted. Arbitrary noncontiguous projections, mixed types, production names/metadata and real shards fail closed rather than being guessed.

Observed parser container capacities1513bytes; owned manifest2374bytes excluding immutable56064-byte source and allocator/Arc overhead. Cache peak13824bytes includes pending reservations (peak13824, not extra), two outstanding loads. Two leases remain active during CPU work;0 leases/outstanding at end. Cache12 hits/12 misses/10 evictions. Source miss gathering copied82944bytes; native candidates copied165888bytes total,13824/case. Each native computation allocates262144-byte arena; reference/candidate arena use peaked45040/30960bytes. Gathered tensors/workspace are inside that arena, not extra to its capacity. Reference bank27648bytes, input/quantization staging, metadata, native metadata allocation, reports, allocator, DLLs and thread stacks are outside the cache payload limit. These are component/capacity observations, **not total physical memory or4GiB enforcement**.

Rollback: preserve newer work, restore only matching prototype files from `artifacts/v1_8_2-before/source.zip` to remove feature/interface changes. Newly unreferenced files may remain. Five pre-build executables are preserved in before/bin; restore only intentionally with Horizon closed. Normal builds replace executables, so current binaries are not claimed byte-identical. Do not restore saved state, overwrite evidence, modify models/runtime DLLs or rerun old physical scripts. No automatic rollback/deletion performed.

**One next proposed milestone:** separately approved, byte-budgeted **real OLMoE GGUF metadata-only inspection**, without payload/model execution. Current parser profile deliberately cannot import a real model; actual names/shapes/types/shards and a source-authentication plan must be inspected before any inference or memory-fit claim. V1.8.3 has not begun.

# V1.8.1 — native Q4_K cache parity and separate quantization loss

**Execution4 November2026; handoff5 November2026, Asia/Calcutta.** Raw capture23:45:18 local on4 November, normal native build23:49:20. Genuine installed ggml0.28.0/a34de8618 CPU Q4_K computation ran on fixed in-memory data. All108 Q4_K-reference/cache stage comparisons were **bit-exact, maximum absolute/relative error0**. Original-F32 versus Q4_K differences were measured separately: combined-output max absolute0.0313928910, RMSE0.0115374156, relative L2~0.208134. This nonzero synthetic quantization/execution loss was not hidden or treated as a cache failure. No model download/load, real GGUF read, physical expert-file experiment, GPU backend or Qwen change.

Full reports: [V1_8_1_Q4K_PARITY.md](V1_8_1_Q4K_PARITY.md), [V1_8_1_QUANTIZED_EXPERT_LAYOUT.md](V1_8_1_QUANTIZED_EXPERT_LAYOUT.md).

## Exact changed files and preservation

- Modified prototype `Cargo.toml`/`src/lib.rs`: opt-in q4k-parity feature (reuses ggml-parity and cached dependencies), gated binary/module. No new package/lockfile change.
- Modified `src/ggml_parity/mod.rs`/`ffi.rs`: internal visibility and gated quantized child-module declaration; original loader/F32 algorithms/settings unchanged.
- New `crates/horizon-cache-prototype/src/ggml_parity/ffi/quantized.rs`: exact installed native Q4_K API/property checks; aligned quantization/DQ diagnostics; Q4_K and original-F32 native projection execution; packed-byte, shape/stride, route-bit and completion checks.
- New `.../src/q4k_parity/{mod.rs,data.rs,cache.rs,tests.rs}`: fixed three-region512×8 data, native quantization/checksums, closed immutable source/verified leases, bounded selected-set gathering, independent A/B error metrics and14 tests (10 cache/lifetime/adversarial,4 runner/API tests).
- New `.../src/bin/q4k_parity.rs`: no user paths/arguments; fixed12-row compact report capped512KiB. New `scripts/check-q4k-parity.cmd`, `scripts/check-q4k-parity-combined.cmd`, `scripts/run-q4k-parity.ps1`: offline checks/build, fixed owned childless capture with10s watchdog (not triggered), hidden process and no report overwrite.
- New two V1.8.1 docs; this TEST_RESULTS update. Production core/UI/Qwen/model-registry/persistence sources, original cache policies/file providers/timing and V1.8 source verifier remain unchanged.

Preservation before edits: `artifacts/v1_8_1-before/source.zip`, four matching executables in before/bin, scoped hashes including current saved state, approved runtime DLLs, V1.8 docs/raw evidence and existing sources. No retained-data/model probe. Final audit is artifacts/v1_8_1-preservation-final.json; intentional source/report edits and rebuilt application/F32-fixture binaries are distinguished from unchanged data/runtime/production sources. Original executables remain preserved, rather than claiming binary identity after rebuilding. V1.8 raw reports/checksums were not overwritten. New raw Q4_K report, summaries, compilation/regression logs and post-regression fingerprints are retained under artifacts/v1_8_1-*.

## Commands executed and outcomes

Repository-root PowerShell; existing MSVC toolchain; Cargo offline/two build jobs. Existing regression suites may use their normal owned temporary fixtures; none starts the retained expert-file experiment or real-model ignored tests.

| Actual command/action | Outcome |
|---|---|
|Scoped `Get-Content`/`rg` for AGENTS, requested reports, F32/cache implementations and installed runtime inventory |Inspected before edits. `rg --files runtimes -g '*.h' -g '*ggml*.c'` found no matching headers/source (exit1); no dependency installed.|
|Trusted inline `python -B -` PE export inspection and hash-gated ctypes property/CPU-trait queries |Type12=q4_K,256 values/144bytes,512-column row288bytes, CPU vec-dot activation15=q8_K/nrows1. Quantizer/DQ/indexed/size helpers exported. No new library or model used.|
|Public header/source web review |Matching pinned header URL retrieval failed; current declarations are guidance only. Runtime hashes/properties/layouts/actual executions establish narrow installed compatibility, not master equivalence.|
|`New-Item`, `Compress-Archive`, `Copy-Item`, scoped `Get-FileHash` |Before source/build/data fingerprints preserved; no destructive operation or model/retained-data hash.|
|`cargo fmt --all`; `cmd.exe /c scripts\check-q4k-parity.cmd > artifacts/v1_8_1-initial-tests.log 2>&1`|Initial compile failed: JSON macro rejected an indexed array expression. Corrected by binding its stage name before the macro. No tests executed in that attempt.|
|Same check to v1_8_1-second-tests.log, then v1_8_1-parity-tests.log |Intermediate46 then57 passes as tests were added. No compiled test/native assertion failed.|
|`cmd.exe /c scripts\check-q4k-parity.cmd > artifacts/v1_8_1-final-parity-tests.log 2>&1`|**58 passed,0 failed** (44 library+14 integration); native Q4_K and F32 tests actually run; standalone Q4_K binary built.|
|`& .\scripts\run-q4k-parity.ps1`|One standalone result capture, exit0, empty stderr; no watchdog/automatic retry or parameter sweep. Runtime report377,755bytes<512KiB.|
|`cmd.exe /c scripts\check-q4k-parity-combined.cmd > artifacts/v1_8_1-combined-tests.log 2>&1`|**74 passed,0 failed** (57 library+3 file-latency binary+14 integration); old file tests use memory/mocks/owned-process observation, no expert-file experiment.|
|`cmd.exe /c scripts\check-ggml-parity.cmd > artifacts/v1_8_1-f32-tests.log 2>&1`|**44 passed,0 failed**; original F32 numerical/lifetime checks preserved; did not rerun/overwrite the old standalone capture.|
|`cmd.exe /c scripts\check-cache-prototype.cmd > artifacts/v1_8_1-default-cache.log 2>&1`|**25 passed,0 failed**; original default feature path.|
|`cmd.exe /c scripts\check-core.cmd > artifacts/v1_8_1-core.log 2>&1`|**84 passed,0 failed,7 ignored**.|
|`cmd.exe /c scripts\check-reliability-core.cmd > artifacts/v1_8_1-reliability.log 2>&1`|**86 passed,0 failed,8 ignored**; no ignored model/runtime test executed.|
|`npm.cmd test > artifacts/v1_8_1-frontend-tests.log 2>&1`|**6 passed,0 failed**,227.15ms. Source checks, not native UI interaction.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_8_1-evaluator.log 2>&1`|**6 passed,0 failed**,0.015s; trusted static utilities, no generated-Python execution.|
|`npm.cmd run build > artifacts/v1_8_1-frontend-build.log 2>&1`|TypeScript+Vite passed;40 modules,1.17s bundle.|
|`cmd.exe /c scripts\check-desktop.cmd > artifacts/v1_8_1-native-build.log 2>&1`|Normal helpers/desktop built after reliability checks,2.92s/16.63s. No desktop/model launch.|
|`cargo fmt --all -- --check > artifacts/v1_8_1-format.log 2>&1`|Passed.|
|Trusted inline Python raw-report/checksum/route-bit/layout/error/log assertions |All packed expert/region hashes,108 zero-error stage checks,36 measured tensor-byte sums, bounds and lifetimes validated; derived v1_8_1-summary.json retained. No raw report edit.|
|Scoped SHA checks and documentation link/fence review |Final preservation audit/raw identity recorded; no model/retained-file access.|

The initial compile failure and intermediate warnings from not-yet-used test gates are historical; final checks have no warnings. One compile-time issue was fixed; **no tolerance was relaxed**. No administrator rights, new dependency acquisition/build, execution-policy/OS change or untrusted code execution.

## Actual results and limits

Raw Q4_K capture SHA-256 `a42f29ea9e9efb2ec509138f763ef4a94c82e2edae1d2250e6c30092b2699173`. Post-regression target/debug/q4k_parity.exe SHA `78fdf64365c7a96d0fa81b16b75febbc53f8467071b7fad83d11e5ff5c0e9945`; this fingerprint was collected after feature builds, not at capture launch. Exact DLL fingerprints are checked inside every native run. The one capture has12 cases/36 CPU graphs,12 quantizer and12 diagnostic DQ calls. Repeated suite executions are correctness checks, not performance benchmark samples.

| Counter | Observed |
|---|---|
|Geometry|4 experts,2 selected,3 independent512→8 regions,1/2 tokens; not a composed model FFN|
|Q4_K blocks|256 values/144bytes;2 blocks/row,16/region,48/expert|
|Source/reference bytes|6912/expert;27,648 total native-quantized backing bytes, outside cache|
|Primary A parity|108 stage comparisons bit-exact; max absolute/relative0; fixed atol1e-6/rtol1e-5|
|B combined-output error|Max abs0.0313928910; max relative6.84273; RMSE0.0115374156; relative L2~0.208134|
|Weight reconstruction|49,152 values; max abs0.0265173912; RMSE0.0135489653; relative L2~0.0594751|
|Cache payload /pending peak /jobs|13,824 /13,824bytes /2|
|Candidate gathered bytes /copy calls|13,824 /6 per computation; native weights remain type12, no F32 substitution|
|Q4_K reference copied bytes /calls|27,648 /12|
|Per thread-setting cache counts|6 hits,6 misses,4 evictions,6 verified loads,41,472 source-copy bytes,0 outstanding at end|
|Leases|2 through synchronous candidate computation;0 after release|
|Native arena allocation|262,144bytes; gather/intermediates/graph/scratch included|
|Maximum Q4_K reference/candidate arena used|45,232 /31,152bytes|
|Maximum original-F32 arena used|212,976bytes; F32 baseline separate from Q4_K reference|
|Q4_K additional scratch/work-object delta|Reference1120..2016bytes; candidate992..1760bytes; excludes thread stacks|
|Named component sum|310,592bytes: arena+backing+cache+largest3 raw snapshots+activation vector; not total process RAM|

Source verification includes all quantization scale/min/value bytes. Original IDs/order, role mapping, shape, block strides, gate bits and native packed buffers were checked; no prediction or skipped expert. Boundary tests cover block/dimension/hash/metadata/projection faults, negative/out-of-range IDs, missing region, insufficient live-set budget, leased eviction refusal, concurrent bounded loads, cancel before compute, queued/active cancel and verified stale-result discard/reload, and source/context/module cleanup. Bad packed data is rejected by Rust/source hashes, never deliberately fed to native assertions.

All tensor payload counters independently agree with captured native `ggml_nbytes` layout totals. Cache budget excludes the backing bank and ggml arena; report values, routing/manifest/allocator memory, DLL globals, threads/OS pages remain outside the named component figure. Whole-process commit/WS, unique physical memory and4GiB combined compliance remain **unknown**. Packed source bytes are deliberately resident in this memory fixture, not SSD-backed.

Single-observation Q4_K CPU graph durations: candidate11.3..23.0us, reference13.9..26.4us; candidate weight construction6.1..10.8us includes allocations/copies. Native quantization wall sum4.0772ms; DQ0.0373ms. No warmup/repeated A/B design or performance advantage claim. F32-versus-Q4_K differences include native Q8_K activation representation/numerical behavior; do not call them cache error or validated model quality. Near-zero/cancellation-sensitive synthetic outputs amplify relative error.

CPU-buffer constructor availability/32-byte alignment was queried only. No borrowed/scattered weight execution, actual GGUF expert layout, real router, quantized FFN/attention/KV, real model, SSD throughput, GPU or new UI responsiveness result. Watchdog and in-kernel interruption were not exercised. Synchronous acquisition is a research helper, not a production cancellation event loop. Normal core/reliability ignored model tests remain skipped; all requested non-model suites/builds above ran.

Next **proposal only**: bounded in-memory GGUF metadata-to-expert-range validation using tiny hand-authored headers and these synthetic bytes. No real file/model reads or downloads; no V1.8.2 implementation started. Rollback: preserve newer work, restore matching prototype Cargo/lib/ggml_parity module/FFI declarations from v1_8_1-before/source.zip; leave new files unreferenced. Restore an intended backed-up executable only with Horizon closed if needed. Never restore chats/AppData, replace approved runtimes/models, touch retained data or reuse old file-experiment approvals.

---

# V1.8 — actual ggml CPU / verified expert-lease parity

**4 November 2026.** Implemented and executed an opt-in standalone F32 expert fixture using the existing approved CPU ggml DLLs. Complete-stack reference and cache/gather candidate produced **bit-exact agreement in12 cases /72 stage comparisons /24 native CPU graphs per captured run**. Maximum absolute/relative error0. No real model, synthetic expert file, retained data, GPU backend, server, new dependency build/download or generated Python execution. Existing regression tests still use their ordinary owned temporary fixtures; this is not a new physical-I/O experiment.

Detailed specification/results: [V1_8_GGML_PARITY.md](V1_8_GGML_PARITY.md). Ownership, cancellation, missing model hooks and rollback: [V1_8_EXPERT_LEASE_INTEGRATION.md](V1_8_EXPERT_LEASE_INTEGRATION.md).

## Exact implementation changes

- Modified `crates/horizon-cache-prototype/Cargo.toml`: optional `ggml-parity` feature reuses existing sha2/serde_json; gated `ggml_parity` binary. `src/lib.rs`: Windows+feature-gated module declaration only. Original cache, policies, sources, read budget and timing unchanged.
- New `crates/horizon-cache-prototype/src/ggml_parity/source.rs`: deterministic four-expert F32 source, checked SHA/metadata before publication, sealed verified leases, bounded selected-set admission/remap;13 source/lifetime/adversarial tests.
- New `.../ggml_parity/ffi.rs`: restricted exact-hash installed CPU DLL loading, narrow C ABI, owned64KiB native arena, actual indexed expert FFN/weighting/reduction, shape/stride/accessor/ID/gate-bit checks, synchronous completion and context/module cleanup. No production llama.cpp changes.
- New `.../ggml_parity/mod.rs`: six deterministic fixture cases at1/4 threads, original-ID association, bounded raw output/metrics, fixed F32 tolerances and six fixture/real-CPU/cancellation tests. New `src/bin/ggml_parity.rs`: no arbitrary paths/arguments,256KiB report cap.
- New `scripts/check-ggml-parity.cmd`, `scripts/check-ggml-parity-combined.cmd`, `scripts/run-ggml-parity.ps1`: offline build/tests; direct owned childless runner with10s watchdog (not triggered), hidden process, fixed retained output paths, no overwrite.
- New two V1.8 docs and this TEST_RESULTS update. No Horizon core, UI, Qwen inference, runtime, model registry or persistence source change. Cargo.lock/package files unchanged.

Preserved matching source archive and three app/helper binaries under `artifacts/v1_8-before`; initial132-file hashes cover production/research sources/configuration, state and approved runtime DLLs. Current binaries were built normally after reliability testing; all three final app/helper executables differ from their predecessors and exact originals remain in before/bin. Source/hash audit separately records intended edits and rebuilt outputs; this does not claim binary identity after compilation. Saved state, approved DLLs, production source and lockfiles match. Final audit is artifacts/v1_8-preservation-final.json: six differences, comprising prototype Cargo.toml/lib.rs, this report and three rebuilt executables. No retained-file probe or model hash was used for preservation.

## Commands actually executed

From repository root, existing Windows/MSVC toolchain; no installations/network dependency fetches. Commands were also rerun as tests evolved; final result rows below refer to the final captured logs rather than adding repeat passes as distinct tests.

| Command/action | Actual result / evidence |
|---|---|
|Scoped `Get-Content` / `rg` of AGENTS, V1.7 reports, V1.6.4, memory/accounting/results, cache source/test/build files; approved runtime DLL inventory |Inspected existing architecture before changes. No model/retained expert-file access.|
|Trusted inline `python -B -` PE export inspection; separate ctypes version/commit/tensor-overhead query |Existing DLLs export real indexed operations. Base reports0.28.0/a34de8618/368. No matrix/model computation in this discovery query.|
|Public web API declaration review |Moving headers available; b12015-specific browser retrieval failed. Exact DLL hash/ABI checks and actual CPU execution used; no headers/dependencies downloaded into a build.|
|`New-Item`, `Compress-Archive`, `Copy-Item`, scoped `Get-FileHash` |Source archive, original binaries/state/runtime hashes preserved in v1_8-before. No destructive operation.|
|Trusted inline Python fixture formula/hash calculation |Four independent768-byte hashes and a mathematical expected vector computed; not the ggml reference. No preserved model-generated Python executed.|
|`cargo fmt --all`; `cargo fmt --all -- --check > artifacts/v1_8-format-final.log 2>&1`|Final passed.|
|`cmd.exe /c scripts\check-ggml-parity.cmd > artifacts/v1_8-parity-final-tests.log 2>&1`|**44 passed,0 failed**:30 unit+14 integration. Includes actual pinned CPU arithmetic and two cancellation-to-CPU-boundary tests. Gated binary built successfully.|
|`cmd.exe /c scripts\check-ggml-parity-combined.cmd > artifacts/v1_8-cache-combined-final.log 2>&1`|**60 passed,0 failed**:43 library+3 file-latency binary+14 integration. File-feature tests use memory/mocks/owned-process observations, not the retained expert file.|
|`& .\scripts\run-ggml-parity.ps1`|Two standalone evidence captures across development: initial report, then final after adding native ID/gate-bit readback and boundary cancellation test. Both exited0; no watchdog/automatic retry. First report/binary preserved; script now writes create-only final paths.|
|`cmd.exe /c scripts\check-cache-prototype.cmd > artifacts/v1_8-cache-default.log 2>&1`|**25 passed,0 failed**, original default feature path.|
|`cmd.exe /c scripts\check-core.cmd > artifacts/v1_8-core.log 2>&1`|**84 passed,0 failed,7 ignored**; chat/persistence/registry/mock/supervisor/IPC checks.|
|`cmd.exe /c scripts\check-reliability-core.cmd > artifacts/v1_8-reliability.log 2>&1`|**86 passed,0 failed,8 ignored**. Model/runtime checks remain ignored; no real inference.|
|`npm.cmd test > artifacts/v1_8-frontend.log 2>&1`|**6 passed,0 failed**; source/security/restoration checks, not a new native UI interaction.|
|`python -B scripts/test_code_verification_static.py > artifacts/v1_8-evaluator.log 2>&1`|**6 passed,0 failed**,0.017s; trusted static evaluator utilities only.|
|`npm.cmd run build > artifacts/v1_8-frontend-build.log 2>&1`|TypeScript check and Vite production bundle passed;40 modules,1.19s bundle.|
|`cmd.exe /c scripts\check-desktop.cmd > artifacts/v1_8-native-build.log 2>&1`; again to v1_8-native-final-build.log after reliability suite|Normal helper and custom-protocol desktop builds passed. Final normal build restores non-reliability helper configuration. No desktop launch.|
|Trusted inline Python raw-report assertions/log-count summary|All final shapes/mappings/weight bits/zero-error comparisons/leases/bounds verified; bounded artifacts/v1_8-summary.json generated.|
|Scoped final source/state/runtime/binary SHA checks and documentation link review|Preservation and report identities recorded; no model or retained expert-file reads.|

No compiled test, runtime assertion, numerical tolerance or build failed. Initial compilation reported unused-import/test-helper warnings while tests were being added; final builds/tests have no warnings. Earlier intermediate test logs and reports are retained, not treated as additional benchmark repetitions. No approval rejection, execution-policy change, source installation or parameter sweep occurred.

## Actual numerical and resource evidence

Final `artifacts/v1_8-parity-final.json`:226,124bytes, SHA-256 `45622722da19344d979d0cdc536e0f9eece4f1e83484106871ef8cb4c2e09716`; stderr0bytes. Final fixture executable SHA `5962a5558bf7ee90218f84e5c33f3b53c1af7a8157fcfa2fed95c272dc0fade7`. Initial `v1_8-parity.json` remains221,731bytes; its matching first executable is preserved under before. Final whole report is below256KiB.

| Result | Actual |
|---|---|
|Geometry|4 experts; D=F=8; three F32 matrices/expert;2 selected experts;1/2 token positions|
|Reference|Full expert stacks; actual ggml gate/up/down indexed matmul, SiLU/multiply, gate weighting and selected-slot addition|
|Candidate|Same native arithmetic from verified leased payload copied to2-slot native stacks; checked original-ID remapping|
|Comparisons|12 cases,72 stages; bit-exact; max absolute0 /relative0|
|Preselected tolerance|Absolute1e-6 +relative1e-5×abs(reference); no tolerance increase|
|Cache peak /payload budget /pending peak|1536 /1536 /1536bytes|
|Outstanding /active leases|At most2;2 during computation,0 after release|
|Candidate expert copies /gathered native payload|1536 /1536bytes per computation, not zero-copy|
|Native allocated arena|65,536bytes, one context at a time; includes gathered tensors/intermediates/scratch/metadata|
|Maximum used context /added work object|11,792bytes /352..800byte aligned-work delta|
|Native tensor payload reference/candidate maxima|4000 /2464bytes, already inside arena|
|Raw F32 snapshots outside arena|Up to704bytes/path; conservative arena+cache+two-snapshot component bound68,480bytes|
|Cache counts per thread setting|6 hits,6 misses,4 evictions,6 verified loads; source bytes4608; outstanding0 at end|
|Cleanup|All scoped contexts closed; owned DLL module references absent at explicit close; read handles closed; source workers joined|

Report/manifest/Arc/allocator memory, route vectors, DLL globals, CPU thread stacks and OS cache are outside the68,480byte component figure. Whole-process peak private commit/WS and combined physical memory are **unavailable**, not inferred from payloads. No4GiB enforcement/compliance claim.

Primary numerical capture uses full tracing off. Final single-observation CPU intervals: candidate2.9..22.2us, reference3.5..996.0us; first reference calls include initialization. Candidate weight construction1.2..8.5us includes three allocations/copies, not isolated memcpy. Inclusive fixture intervals504.7..1788.2us include both computations/cache/checks/capture/diagnostic assembly. No warmup/repeated A/B performance design, confidence intervals, speedup, inference tok/s or SSD latency claim. Raw values and population labels are retained.

Cancellation tests cover direct actor queued/active/verified-late discard, reservation retention/restart, pre-acquisition and post-gather/pre-CPU cancellation; source corruption/metadata faults never produce verified leases. A synchronous CPU operation is not interrupted mid-kernel; the post-compute suppression branch/watchdog were not deliberately triggered. This helper is not a responsive production I/O cancellation adapter or code-execution isolation system. No callbacks into Tauri or arbitrary executable launch were added.

## Skipped, limitations and next step

No real Qwen/OLMoE/new model, quantized arithmetic, shared-expert routing, GGUF tensor inspection, borrowed external buffer, fused/repacked tensors, physical storage experiment, native desktop responsiveness check or generated-code execution. Existing ignored model/runtime tests were not executed in either core mode. No temperatures, physical SSD attribution or total physical RAM figure fabricated. Both normal and reliability core regression suites and requested native/frontend/evaluator checks actually ran.

Next single proposal: a tiny **in-memory Q4_K indexed projection parity** fixture (256 input columns×8 rows;1152 packed bytes/expert), with the same exact-route/verified-lease/gather invariants and no model weights/files. It is not implemented or executed. Production still needs deferred expert loading and a CPU provider/slot-binding barrier after evaluated native routing; F32 fixture success does not supply that interface or authorize model downloads.

Rollback: preserve newer work, restore matching standalone Cargo.toml/lib.rs from artifacts/v1_8-before/source.zip to disable the experimental feature. New unreferenced files may remain. Known-good desktop/helper binaries remain in before/bin; only restore an intended binary with Horizon closed. Never roll back AppData/chats/models, alter runtime DLLs, touch retained test data or rerun old approved file experiments. Detailed safety gaps and storage-scale analytical caveats are in the two V1.8 reports.

---

# V1.6.4 — one approved buffered file-path latency experiment

**4 November 2026, Asia/Calcutta.** Prepared scope and memory-only calibration first, then obtained fresh explicit user approval and executed **one** fixed retained-file experiment. Counted data reads7,344,128bytes<=8MiB, data writes0; all hashes, byte checks, leases, cancellation/restart and handle/worker cleanup passed. Old approval not reused; no follow-up run authorized. These are buffered/cache-likely API measurements, not physical SSD latency/throughput or model inference. Scope, methodology and full results: `docs/V1_6_4_FILE_LATENCY_ANALYSIS.md`.

## Actual source changes and baseline preservation

- Modified prototype Cargo.toml/lib.rs: opt-in file-latency feature/gated fixed binary and pure geometry module only. No cache policy/scheduler/accounting/cancellation changes. Generic file path with full source+caller checks only; V1.6.3 optimization is never selected for files.
- New `crates/horizon-cache-prototype/src/file_latency_plan.rs`: fixed routes, expected normal7,344,128 data-read bytes, hard8,388,608 cap,192KiB payload,256KiB total experiment+analysis report allowance; two pure/memory tests.
- Modified `src/tiny_file.rs`: explicit read-only open_retained (never create/replace), held-handle metadata, fixed atomic source-pattern counters. Existing counted reads, hash and verification semantics retained. No factory invoked against retained data during preparation.
- New `src/bin/file_latency.rs`: safe default/--plan, generated-memory calibration, separately flagged create-only one-run report/approval attempt, original generic LRU rows, pre/post hash, lease/cancel/restart checks, bounded timing/reporting and owned-process/system memory/I/O observations. Three new binary tests use memory/owned-process APIs only. No arbitrary paths/commands/network/model input.
- New `scripts/build-file-latency.cmd`, `scripts/run-approved-file-latency.ps1`, `scripts/analyze-file-latency.py`: build/test separate from consented execution; child-only30s watchdog; bounded JSON report analysis. Launcher and --results executed once after fresh approval. Watchdog kill not triggered.
- New V1_6_4 report and this TEST_RESULTS update. New artifacts/v1_6_4-before/source.zip, bin/ backups, before hashes; tests/build/format/plan logs, initial/final memory JSONL, memory summary, baseline-source/preservation/prepared-run hashes. Approved-run artifacts/v1_6_4-file-latency/results.json, approval-used.txt, read-budget-receipt.json; run stdout/stderr; file-summary JSON/text and bounded size/provenance audit. Original transcripts, model registry, Qwen source and retained data content untouched.

Before changes, source/Cargo and existing app/helpers/tiny-file/study binaries preserved. Final state and app/inference/fixture binaries match before hashes exactly. Research tiny_file_io.exe and validation_study.exe differ after Cargo feature test/builds, with original backups retained. Lockfile, original synthetic comparison/latency/verified-source files, old tiny-file driver, read-budget and timing files match the source archive. No Git repo/automatic binary or data rollback. No retained data probe used for preservation.

## Commands and executed results

All commands from repository root; offline Cargo/two build jobs, existing MSVC environment. Ordinary compiler/regression/report filesystem activity is distinct from expert-file experiments.

| Actual command | Outcome |
|---|---|
| Get-Content AGENTS/required reports/cache/source/worker/read-budget/timing/config/test/scripts; scoped existing source inspection | Actual lifecycle/bounds/trust reviewed; retained data file not opened or metadata-probed. |
| New-Item artifacts/v1_6_4-before; Compress-Archive prototype/Cargo/original file scripts; Copy-Item five known executables into before/bin; Get-FileHash state/known executables | Matching known-good sources/binaries preserved. No model/retained-data hash. |
| `cargo fmt --all`; `cargo fmt --all -- --check > artifacts/v1_6_4-format.log 2>&1` | Passed. |
| `cmd.exe /c scripts\build-file-latency.cmd > artifacts/v1_6_4-feature-tests-build.log 2>&1` | Intermediate40 passed; final after process-observation test **41 passed,0 failed** (24 library+3 file_latency binary+14 integration), file-latency+validation-study. Fixed experiment binary compiled separately with file-latency only. No data-path execution. |
| `.\target\debug\file_latency.exe --plan > artifacts/v1_6_4-plan.json` | Printed exact path/digest/scope without any file probe. Current plan data writes0, submitted-read cap8MiB, reports256KiB. |
| `.\target\debug\file_latency.exe --memory > artifacts/v1_6_4-memory.jsonl 2> artifacts/v1_6_4-memory.stderr.log` | Final40 in-memory calibration rows +8 excluded warmup rows, all source/caller byte checks passed. Raw94,003bytes; summed measured caller loops1.6391188s. Initial run overlapped regression commands and is preserved as memory-initial-concurrent.jsonl; rerun after checks to resolve that known measurement confound, not to seek favorable results. No physical file branch entered. |
| `python -B scripts/analyze-file-latency.py --memory > artifacts/v1_6_4-memory-summary.txt` |40 rows validated same routes/hits/misses/transfers/budgets, mandatory checks, no FileApi stage, correct low-sample percentile withholding, zero outstanding/failures. Derived summary retained. |
| `cmd.exe /c scripts\check-cache-prototype.cmd > artifacts/v1_6_4-default-tests.log 2>&1` | **25 passed,0 failed**, original default cache. |
| `cmd.exe /c scripts\build-tiny-file-io.cmd > artifacts/v1_6_4-original-file-feature.log 2>&1` | **25 passed,0 failed**, original optional-file tests; old file binary built only, never run. |
| `cmd.exe /c scripts\check-core.cmd > artifacts/v1_6_4-core-tests.log 2>&1` | **84 passed,0 failed,7 ignored**; existing chat/mock/persistence/registry/supervisor/IPC/recovery integrations. Ignored model/runtime checks not executed. |
| `npm.cmd test > artifacts/v1_6_4-frontend-tests.log 2>&1` | **6 passed,0 failed**,228.3ms; source checks only. |
| `python -B scripts/test_code_verification_static.py > artifacts/v1_6_4-evaluator-tests.log 2>&1` | **6 passed,0 failed**,0.018s; trusted parser utilities, preserved generated Python not executed. |
| PowerShell Language.Parser.ParseFile scripts/run-approved-file-latency.ps1; Get-ExecutionPolicy | Launcher syntax passed without execution; RemoteSigned observed, no setting changed. No bypass/elevation. |
| Get-FileHash prepared executable/launcher; fixed bounded ZIP/source/hash comparisons | Prepared-run fingerprints recorded; current state/app/helper preservation verified. No retained-file access. |

No compiled test failed. Two patch attempts initially failed source-context matching and made no edit; corrected. Native desktop/frontend build and86 reliability suite were not rerun for this standalone change; their V1.6.3 results remain historical. Main binaries preserved byte-identically rather than rebuilt. No new UI responsiveness/model/temperature/physical-SSD result claimed.

## Fresh approval and actual one-run commands

User explicitly answered **“Approve this one bounded run”** to the exact retained path, expected7,344,128bytes/hard8,388,608 total,0 data writes,256KiB reports,192KiB payload/max2 jobs, cleanup/retention plan. Prepared executable/script SHA checks passed immediately before launch.

| Actual command/action after approval | Outcome |
|---|---|
| `powershell.exe -NoProfile -File scripts\run-approved-file-latency.ps1` | Windows PowerShell AuthorizationManager refused the script before startup. No new attempt directory/stdout/stderr existed afterward; no experiment child/file reads occurred. Cause not diagnosed; no policy/configuration/bypass change. |
| Check only new attempt/report paths absent, then `& .\scripts\run-approved-file-latency.ps1` in current PowerShell7.6.5 | Same unchanged launcher executed **one child**, exited0 normally; watchdog not triggered. Not a repeated file run. |
| `python -B scripts/analyze-file-latency.py --results > artifacts/v1_6_4-file-summary.txt` | One bounded report analysis passed all1793-call/hash/quota/row/phase/cancellation/receipt assertions; create-only derived JSON/text, no data-file reopening. |
| Bounded JSON inspection, report-size audit, prepared binary/script and current state/app hash checks | Results/provenance recorded; total runtime/analysis/audit contents125,156bytes<=256KiB. Main binaries/state and frozen run fingerprints unchanged. No additional data read, post hoc data hash or retained-file metadata probe. |

No repeated invocation or additional cases. The nested raw results.plan.status preserves its original PLAN ONLY proposal label; actual top-level status/receipt are completed and this fresh approval records authorization. Raw report was not relabeled/overwritten.

## Actual file-path results

| Measurement | Observed |
|---|---:|
| Counted submitted/completed data bytes |7,344,128 /7,344,128|
| Shared cap /unused allowance |8,388,608 /1,044,480; not reused|
| Read API calls |1793|
| Summed read API wall /maximum individual call |8.7542ms /316.8us|
| Data-file writes /integrity failures |0 /0|
| Pre/post SHA |Both583fd36bcc001f09ed8d6c9f99d43916cef868471dabc2a32906b3f9680059c6|
| Source pattern verifications /verified bytes |80 /5,242,880|
| Caller full-checked leases |165|
| Peak payload /outstanding |196,608bytes /2|
| Experiment wall before serialization |326.3596ms|
| Peak owned-process WS to final sample |6,098,944bytes (~5.82MiB)|
| Max sampled private commit |1,376,256bytes (~1.31MiB)|
| System available before/minimum/after |2,257,600,512 /2,256,482,304 /2,257,489,920bytes|
|18 observation intervals summed |447,700ns; not full profiling CPU-overhead bound|
| Physical SSD/NAND attribution |Unavailable|

File size/last-write/readonly-attribute metadata matched before/after. Windows readonly attribute was false and left untouched; held handles were read-only and denied write/delete sharing. Process logical read delta matched7,344,128bytes/1793operations, not proof of physical traffic; sampled write delta0 excludes marker/reports outside the observed interval.

| Generic LRU case | Hits/misses per mode | Trace-off/on caller wall ms | Trace-off/on pipeline ms |
|---|---|---:|---:|
|32 ID0 references|31/1|40.4991 /40.6763|1.6165 /1.4928|
|16 phase references|12/4|24.8240 /24.9476|5.3839 /5.6406|
|24 cyclic references|0/24|60.5372 /60.7236|31.4670 /31.5648|
|8 requests in four batches|0/8|15.5488 /15.5067|5.8226 /5.8625|

Traced cyclic matched-population mean: exact miss1314.954us, inclusive Source1259.579us, nested source pattern1203.888us, summed API49.179us/expert (16calls,3.074us/call), queue/send/scheduling18.983us, allocation+zero6.767us; caller full rescan adds1213.317us after Exact. **Do not sum overlapping parent/child stages.** Source verification dominates (~95.6% of Source); queue~1.44% and allocation~0.51% of Exact. Disjoint source+caller check spans account for~95.6% of matched serial caller intervals. No theoretical residual substituted for a measured phase.

Trace-off exact hit mean0.784us (31hits), versus cyclic exact miss1.311ms (24misses); full caller access1.214ms /2.522ms. Full tracing materially perturbs tiny hits (file pair0.784->1.377us); one pair gives no reliable run-level speedup/overhead significance. Initial/full-file hash warms cache; exclusive SHA CPU timing unavailable. Buffered API latency is not SSD service time. No V1.6.3 optimized file path attempted.

Correctness:192KiB leased/pending cap and refusal/release/replacement passed; active4KiB+queued0 cancellation retained reservations and discarded output, restart worked; full-read cancellation before verification/publication was discarded and reloaded. Mean/max active+queued explicit cancel retirement42.55/43.7us (N=2); full-read cancel1268.4us (N=1), includes remaining source verification/gate/drain. No claim of in-kernel interruption or production cancellation SLO. All workers joined/leases released; final exclusive read-only reopen succeeded; child exited0. Actual blocked-kernel/watchdog/error/corrupt-file scenarios were not injected; mocks cover short/error/quota paths. No model or desktop UI run.

## Calibration and approved scope recap

Five memory pairs/case,64KiB generated experts, generic LRU192KiB budget/max2 outstanding, full source and caller validation retained. Median paired pipeline overhead: hits0.62%, phase0.44%, cyclic1.08%, batch1.35%; ranges cross zero for most cases. **Tiny exact-hit means0.826us off /1.526us on (~85% overhead)**, so full tracing is materially intrusive there. Full-row validation masks that cost. Memory source has no FileApi probes, so this is not a measured file-probe overhead or storage latency. Stage overlaps are not summed; diagnostic timings never silently replace tracing-off timings.

Approved/executed exactly once: only `C:\Users\pkuma\projects\HORIZON\artifacts\v1_6_1-physical\experts-1mib.bin`,0 data writes/no replacement; all pre/post SHA/rows/cancel/internal attempts share8,388,608byte guard. Expected/actual7,344,128bytes,192KiB payload/max2 pending/two workers, one generic LRU off/on pair for each of four cases. No additional file warmup/repeat/policy/optimized path. Report+analysis cap256KiB; create-only report directory and bounded logs/summary. Ordinary permissions, held read-only/deny-write-delete handles; normal drain/join/close passed, all data/reports retained.30s watchdog not triggered. Old file/sentinel never removed/written. Missing/corrupt/redirected/quota failures never create a replacement; not tested by altering retained data.

Actual new data reads7,344,128bytes; approval consumed. Integrity/cancellation/handle-release/timing evidence above is real. Prehash read the whole file; buffered FileApi time cannot establish physical SSD/NAND latency/attribution. Process logical I/O/system RAM and payload memory remain distinct; combined4GiB is unproven. No follow-up read of the retained file, even to use margin, is authorized.

Next single milestone: sparse MoE tensor-layout/exact-routing/CPU-kernel compatibility research without model loads/downloads. Verified file-path correctness now provides a tiny baseline; debug pattern validation dominates and allocation/policy tweaks have little measured leverage. Do not infer production hash/kernel costs or larger-model throughput from it. No next milestone started.

Rollback: restore matching prototype/Cargo from v1_6_4-before/source.zip after preserving newer work; original binaries in before/bin if needed. Keep old optimization/baseline choices available. Never roll back chats/models or delete/modify retained data/sentinels/reports. Fresh approval and a new scope are required for any further experiment; this launcher now refuses the existing attempt.

---

# V1.6.3 — immutable synthetic verification ownership and controlled A/B

**4 November 2026, Asia/Calcutta.** Implemented one opt-in synthetic-only verification wrapper and measured retained caller rescanning versus omission of that redundant scan. Mandatory source verification, identity/length checks, immutable leases, cancellation and byte bounds remain. No Qwen/source/model/chat changes, physical expert-file experiment, retained-file access, model generation, dependency installation, networking or generated-Python execution. Full lifecycle, tables, safety analysis and limitations: `docs/V1_6_3_VALIDATION_OPTIMIZATION.md`.

## Actual files and preserved baseline

- New prototype `src/verified_synthetic.rs`: fixed ID/virtual offset/length/revision/SHA-256 manifest, mandatory source pattern+hash verification, private verified-lease construction, retained caller scan, bounded counters and11 new tests. Accepts synthetic sizes/revision only, never external source/data/path/hash. Generic Cache/Lease contracts unchanged.
- Modified `crates/horizon-cache-prototype/Cargo.toml`: optional validation-study feature and gated binary using cached sha2/serde_json. Modified `src/lib.rs`: feature-gated module declaration only. Cargo.lock unchanged. Old compare.rs, latency_analysis.rs, tiny_file.rs, policies, scheduler and file experiment unchanged.
- New prototype `src/bin/validation_study.rs`: fixed bounded memory-only A/B, no-cache/LRU/usage, five traces, five alternating-order pairs, warmups, optional diagnostics, Windows process CPU/cycle measurements and assertions.
- New `scripts/check-validation-study.cmd`, `scripts/compare-validation-study.cmd`, `scripts/summarize-validation-study.py`; new V1_6_3 report and this TEST_RESULTS update. No application/core/frontend/inference source edits.
- New artifacts/v1_6_3-before/source.zip / hashes.json / bin/ backups / check-combined.cmd / measure-layout.cmd; v1_6_3 default/study/combined/file-feature/core/reliability/frontend/evaluator/build/format/layout logs; validation.jsonl, validation-build.log, summary.json, summary.txt, provenance.json and preservation JSONs. Previous transcripts and reports preserved.

Before rebuilds, production state and all three application/helper executables matched the V1.6.2 hashes; matching binaries copied into v1_6_3-before/bin. Subsequent native/reliability builds produced new executable hashes, recorded separately. Production state unchanged: SHA09B83CD43F4121BB80E50EB4EA18ED16DCCE790F16549F5B9D389EA7B2995250. Retained experts-1mib.bin was not opened/hashed/metadata-probed/altered/deleted. No old read allowance reused.

## Commands and executed results

Commands from repository root. Routine source edits used apply_patch; inspections used scoped rg/Get-Content, bounded local JSON/log/ZIP reads. No broad model/private-directory scan.

| Actual command | Result |
|---|---|
| Get-Location; scoped rg --files / Get-Content AGENTS/master/first prompt/README/reports/source/tests/scripts | Inspected existing lifecycle before editing. Initial Windows rg wildcard failed and was corrected to its directory. |
| New-Item artifacts/v1_6_3-before; Compress-Archive prototype/Cargo/old latency scripts; Get-FileHash state/three known executables; Copy-Item binaries into before/bin | Source/build rollback preserved; no model or retained-data hash. |
| `cargo fmt --all`; `cargo fmt --all -- --check` | Final passed. Initial fmt preceded creation of the new declared binary and reported missing source; corrected by creating it. |
| `cmd.exe /c scripts\check-cache-prototype.cmd > artifacts/v1_6_3-default-tests.log 2>&1` | **25 passed,0 failed**, default cache. |
| `cmd.exe /c scripts\build-tiny-file-io.cmd > artifacts/v1_6_3-file-feature-tests.log 2>&1` | **25 passed,0 failed**, optional-file cache; file executable built only, never run. |
| `cmd.exe /c scripts\check-validation-study.cmd > artifacts/v1_6_3-study-tests.log 2>&1` | Intermediate35; final after variable-size/layer test **36 passed,0 failed** (22 unit+14 integration). |
| `cmd.exe /c artifacts\v1_6_3-before\check-combined.cmd > artifacts/v1_6_3-combined-tests.log 2>&1` | Offline cargo test --features validation-study,tiny-file-io: final **36 passed,0 failed**. No file experiment executed. |
| `cmd.exe /c scripts\compare-validation-study.cmd > artifacts/v1_6_3-validation.jsonl 2> artifacts/v1_6_3-validation-build.log` | One fixed memory-only run:150 primary+30 diagnostic rows;30 unreported warmup workloads. Build0.82s; primary loop intervals sum3.7613804s; raw226,684bytes. No post-result benchmark rerun. |
| `python -B scripts/summarize-validation-study.py > artifacts/v1_6_3-summary.txt` |180 rows validated: matched source/counter/byte results, zero failures/outstanding, byte/queue bounds, mandatory Verification, baseline-only caller scan, no FileApi and correct percentile withholding. Summary JSON saved. |
| `cmd.exe /c artifacts\v1_6_3-before\measure-layout.cmd > artifacts/v1_6_3-layout.log 2>&1` | One targeted test passed; Descriptor64 / VerifiedLease104 / Lease40 / wrapper384bytes. No new performance run. |
| `cmd.exe /c scripts\check-core.cmd > artifacts/v1_6_3-core-tests.log 2>&1` | **84 passed,0 failed,7 ignored**, including21 library and existing persistence/registry/mock/IPC/supervisor integrations. |
| `cmd.exe /c scripts\check-reliability-core.cmd > artifacts/v1_6_3-reliability-tests.log 2>&1` | **86 passed,0 failed,8 ignored**. Real-model/runtime/registration/failure tests remained ignored. |
| `npm.cmd test > artifacts/v1_6_3-frontend-tests.log 2>&1` | **6 passed,0 failed**,230.5ms. Source checks only. |
| `python -B scripts/test_code_verification_static.py > artifacts/v1_6_3-evaluator-tests.log 2>&1` | **6 passed,0 failed**,0.025s. Trusted utility tests; preserved model Python not executed. |
| `npm.cmd run build > artifacts/v1_6_3-frontend-build.log 2>&1` | TypeScript/Vite passed,40 modules,1.37s. |
| `cmd.exe /c scripts\check-desktop.cmd > artifacts/v1_6_3-desktop-build.log 2>&1` | Normal helper build3.25s and native custom-protocol build33.11s passed. No app launch or inference. |
| Corrected PowerShell Get-FileHash/JSON preservation checks; bounded Python ZIP/source/log comparisons | State unchanged; backup binaries match original hashes; rebuilt hashes separate; lockfile/old drivers unchanged. |

Two initial test commands used cmd.exe forward-slash script paths and failed before starting; corrected backslash commands passed. A later read-only PowerShell foreach pipeline parse error was corrected. An initial documentation patch failed to match the header and made no edit; corrected patch applied. No compiled test/assertion failed. Final test reruns followed additional correctness tests only; production benchmark logic and original180 performance rows remained unchanged.

## Actual result and retention scope

Unoptimized prototype dev profile, fixed4KiB synthetic bytes, identical source/config per A/B; phase tracing OFF for primary timing. Values are medians of five row means/totals; overlapping phases not summed.

| LRU caller measurement | Baseline | Candidate | Reduction / speedup |
|---|---:|---:|---|
| Cache-hit mean,511 hits/row |93.637us|0.796us|99.15% /117.65x|
| Alternating miss mean,80 misses/row |322.876us|223.668us|30.73% /1.444x|
|512-reference whole loop,including first miss |48.3281ms|0.7639ms|98.42% /63.26x|

Mandatory source passes/bytes identical. LRU hit row:1 source pass,4096 pattern+4096 SHA bytes; baseline caller512 passes/2,097,152bytes, candidate0. Alternating:80 source passes/327,680 pattern+327,680 SHA bytes; baseline caller80 passes/327,680bytes, candidate0. No extra payload buffer, max payload12,288bytes, max outstanding2, outstanding end0, correctness failures0. Payload cap excludes metadata/process/OS memory and does not prove combined4GiB enforcement.

Every policy improved caller-visible total wall time in this fixed suite. Miss-heavy rows' median paired exact-pipeline changes were -1.44..+1.35%, below5%. **Usage hit-heavy first-load +6.54% exceeds the literal5% guard**, with only one miss/row and five repeats; cause unresolved. Retain the candidate opt-in and synthetic-only with LRU's measured path; keep baseline scan and all generic/file/inference defaults unchanged. No unconditional all-policy promotion. Current source adds pinned SHA/revision handling in both variants, so current timing is not a direct regression/comparison against historical147us misses.

New11 adversarial/ownership tests exercise byte/hash/ID/offset/length/revision failures before publication, mandatory source-pass accounting, leased eviction refusal, concurrent immutable readers, queued/active/late cancellation, restart, repeat loads, revision replacement and variable-size/layer budgets. Process CPU counters were quantized0/15.625ms; cycles support less work without pretending they are elapsed seconds. Primary gains are synthetic harness gains, not model throughput or physical SSD latency. New native responsiveness untested; unchanged UI built and regressions passed. No generated Python or new isolation boundary.

**Next single proposal:** a separately approved tiny cached-file latency-decomposition experiment at a new explicit path/whole-run allowance, using existing optional queue/read/validation timing and integrity/cancellation gates. No retained-file reuse, cache flush, adaptive policy, allocation pool, new model or automatic follow-up. Rollback uses the source-before set and matching original binary backups after preserving newer work; never restore old chats or delete the prior experiment.

---

# V1.6.2 — optional phase timing and in-memory latency analysis

**Measurements2 November; handoff finalized3 November 2026, Asia/Calcutta.** Added bounded opt-in timing to the standalone cache, ran deterministic in-memory workloads and measured tracing overhead. **No new physical file experiment, model generation, generated-Python execution or retained-file access occurred.** Existing experts-1mib.bin and its one-run authorization remain untouched. No optimization/adaptive policy was enabled. Detailed stage definitions, raw-result provenance, limitations and next A/B criteria: `docs/V1_6_2_LATENCY_ANALYSIS.md`.

## Actual files / implementation

- New `crates/horizon-cache-prototype/src/timing.rs`:26 fixed aggregates; count/total/max plus65-bin power-of-two histogram. Mean reported from aggregate; p50/p95 are coarse bucket intervals and withheld below20 samples.14,144byte metric storage plus Arc/allocator overhead; no event-log growth or payload copies.
- Modified prototype `src/lib.rs`: optional timing constructor; request/lookup/admission/policy, job/worker timestamps, allocation/source/assembly/publication/completion/lease and cancellation timing. ExpertSource::load_traced defaults to existing load; default tracing disabled. Existing payload, queue, cancellation/error and policy behavior retained. Explicit lease Arc release allows timing/weak-reference lifetime test. Assembly scope includes cancelled buffer disposal.
- Modified prototype `src/tiny_file.rs`: optional file-API/verification timing hooks, **compiled only, not exercised against a file this milestone**. No change to one-run consent gate, path/read allowance or Qwen's inference code.
- New prototype `src/bin/latency_analysis.rs`: fixed verified memory source and bounded workload driver, no file/network/model opens;120 final rows with optional timing on/off, capped1MiB output and16KiB per row. Counts/bytes/leases checked under identical policies/traces. Source and driver validation timed separately.
- Prototype Cargo.toml: latency-analysis feature uses already cached optional serde_json; no new dependency install/fetch or package version change. No application/core source, frontend, model/runtime, IPC, Job Object or settings changes.
- New `scripts/analyze-cache-latency.cmd`, `scripts/summarize-cache-latency.py`; new report and this TEST_RESULTS update. Artifacts: `v1_6_2-before/source.zip` / before hashes / core-lib command wrapper, initial/final JSONL, summary, build/test logs and preservation JSON. Previous reports/data/rollback bundles remain intact.

## Exact commands and executed results

| Command | Actual outcome |
|---|---|
| Get-Content AGENTS/cache/source/reports; bounded inspection of existing V1.6.1 JSON/report | Actual lifecycle/timers documented before changes. No retained data-file read/hash/metadata probe used. |
| Compress-Archive prototype/Cargo files; Get-FileHash current state and3 desktop/helper executables | Before-source/current build fingerprints preserved in artifacts/v1_6_2-before. No model/data hash sweep. |
| `cmd.exe /c scripts\check-cache-prototype.cmd > artifacts/v1_6_2-first-tests.log 2>&1` | Intermediate instrumentation regression passed; final tests below supersede this count. |
| `cmd.exe /c scripts\analyze-cache-latency.cmd > artifacts/v1_6_2-latency.jsonl 2> artifacts/v1_6_2-latency-build.log` | Initial120-row memory-only run retained separately. Assembly disposal scope corrected and lifetime test added; final same fixed120 rows completed. **No physical-I/O command was run.** |
| `python -B scripts/summarize-cache-latency.py` |120 final rows validated: repeat/on-off counters identical, byte/queue bounds, zero outstanding work, lease release/cancellation counts, nested/sequential timing inequalities and percentile withholding. Summary JSON written; no payload/source execution. Final JSONL222,094bytes<1MiB. |
| `cmd.exe /c scripts\build-tiny-file-io.cmd > artifacts/v1_6_2-feature-tests.log 2>&1` | **25 cache tests passed,0 failed** (11 unit +14 integration), optional file hooks compiled; file binary built only. No create_once/approved-run call. |
| `cmd.exe /c scripts\check-cache-prototype.cmd > artifacts/v1_6_2-cache-tests.log 2>&1` | **25 passed,0 failed** in default configuration. Prior21 plus4 timing/lifetime tests. |
| `cmd.exe /c artifacts\v1_6_2-before\check-core-lib.cmd > artifacts/v1_6_2-core-lib.log 2>&1` | **21 core Rust library tests passed,0 failed**,0.12s. Wrapper initializes existing vcvars64 then cargo test --offline -j2 -p horizon-core --lib. No model generation/ignored real suites or application binary rebuild. |
| `npm.cmd test > artifacts/v1_6_2-frontend-tests.log 2>&1` | **6 passed,0 failed**. |
| `python -B scripts/test_code_verification_static.py > artifacts/v1_6_2-evaluator-tests.log 2>&1` | **6 passed,0 failed**; candidate strings parsed only. |
| `cargo fmt --all`, final `cargo fmt --all -- --check` | Passed. |
| Read-only state/executable/transcript SHA/byte comparisons | Production state and all3 known-good application/helper binaries unchanged; C/D originals equal preserved copies. Recorded v1_6_2-preservation.json. Retained expert file not opened/hashed. |

No compile/test failure occurred. Full84 normal/86 reliability integration suites, real model tests, native desktop build and UI checks were not rerun; previous outcomes remain historical. Relevant current regressions are cache default/feature, core library, frontend checks and trusted evaluator tests. Current app binaries remain byte-identical, and existing rollback bundles are preserved.

## Actual synthetic findings

Fixed4096byte verified experts,8 IDs,3-expert cache except alternating1-expert cache; max2 outstanding/two worker threads (one for deterministic cancellation). Six workloads×two policies×five paired off/on repeats =120 final rows. Optional timing off/on order alternates;1.9306876seconds summed workload elapsed, excluding build/reporting. Source generation/validation is CPU work in memory. Source/caller full scans both retained, no workload optimization applied.

| LRU alternating misses,80 samples | Median of5 row means |
|---|---:|
| Inclusive exact miss |147.336us |
| Queue submission-to-worker |11.162us |
| Inclusive verified source |119.505us |
| Source generation (child) |43.002us |
| Source verification (child) |76.264us |
| Allocation+zero-fill |0.468us |
| Victim policy selection |0.168us |
| Ready-to-actor receive |8.453us |
| Caller verification, outside exact call |79.231us |

Queue is roughly7.6% and verified source81.1% of the observed inclusive synthetic miss; matching populations here, not a disjoint whole-pipeline sum. Admission contains Policy; Source contains generation/verification; publication overlaps delivery; blocking receive overlaps worker work. Do not sum overlapping clocks or assign old unmatched aggregate time to these phases. Wall measurements include preemption/probe overhead and are not CPU-only measurements or SSD latency. No payload copy exists; Vec buffer ownership moves into Arc.

Full tracing is bounded but **material on the hit path**: hit-heavy LRU off/on pipeline medians525.4/849.8us over501 calls (one miss), median paired overhead63.45%; usage65.62%. Rough amortized addition~0.65us/call; clock/atomic/Arc cost distorts very small phases. Default remains off. Miss-heavy paired medians~2.17% LRU/1.92% usage, with noise crossing zero in some runs. Batch/cancellation negative differences are scheduling noise/controlled barriers, not tracing wins. All raw pairs and ranges are retained; disabled mode still includes legacy coarse timers and new dormant metadata, whose difference from the pre-change binary was not separately measured.

Policy computation LRU/usage~0.168/0.170us on the alternating workload is not a significant bottleneck at this tiny candidate count. **Policy effectiveness** still differs: phase LRU76/4 hits/misses versus usage19/61; cyclic0/80 both. Allocation reuse isn't justified by the measured4KiB cost. Driver full rescans dominate hits and add work after misses; no source integrity checks were removed.

## Limitations / next single candidate

Histogram percentiles are power-of-two intervals, not precise tail latencies; fewer than20 observations gives null. Snapshots taken after worker/lease drain; live relaxed-atomic snapshots are approximate. Weak-reference test verifies payload reclamation after last lease; bounded pending and finite shutdown checks are not a universal allocator/handle leak proof. Controlled cancellation intervals include a diagnostic in-memory pause; no kernel/file cancellation was tested. No Source FileApi observations in this memory run; optional hooks need a separately approved file experiment.

V1.6.1 API duration5.7431ms and full-run275.8666ms are historical measured aggregates. Its missing queue/allocation/verification breakdown cannot be reconstructed, and today's4KiB synthetic loop ratios cannot be assigned to its64KiB cached file reads. Physical/NAND attribution and combined4GiB remain unproven. No retained-file access, cache flush, OS change, new model, GPU inference, generated Python or new caching algorithm occurred.

Choose one future controlled **in-memory** A/B: reduce only redundant caller rescans of already verified immutable synthetic payloads; mandatory source-side full validation stays. Exact gates: same frozen workloads/policies/budgets/bytes/cancellation behavior, every admitted load verified, corrupted source rejected before publish, five alternating-order pairs with phase tracing off for speed, at least20% median hit-workload total-wall improvement, no>5% median miss-pipeline regression, no extra buffers/leaks/test failures. Keep original driver if gates fail. This is a future test-harness optimization, not an implemented product or model speedup. No additional SSD reads are needed for it.

Rollback: after preserving newer work, restore prototype/Cargo source set from artifacts/v1_6_2-before/source.zip to correct paths; no app/history/model restoration needed. Preserve retained file/sentinel and earlier matching binary/source rollback bundles. A future file-timing experiment requires new explicit path/budget/approval; the old allowance is consumed.

---

# V1.6.1 — approved tiny cached-file validation

**2 November 2026, Asia/Calcutta.** User approved exactly one bounded run after reviewing the concrete path/write/read/cleanup plan. It completed successfully with **6,885,376 submitted and completed file bytes <=8,388,608**, including the full initial hash and all policies/correctness checks. No further physical experiment was run; unspent allowance is not reused. File retained as approved. No Qwen, chat, model registry, GPU, VM, OS setting, model download or generated-Python execution change.

## Actual implementation / changed files

- Modified `crates/horizon-cache-prototype/src/lib.rs`: trusted ExpertSource abstraction/with_source, existing synthetic compatibility, storage errors separate from cancellation, load/wait timing, in-memory storage-error/restart test. Existing lease/payload/reservation/policy behavior retained.
- New `src/read_budget.rs` in that crate: one shared atomic precharge/read cap,4096-byte counted-read loop; five pure budget/short-read/EOF/overflow/concurrency tests. Cancelled/failed/short calls never refund submitted allowance.
- New optional Windows-only `src/tiny_file.rs`: fixed approved path, create-new1MiB file, read-only deny-write/delete handle, shared budget, deterministic bytes/hash, bounded diagnostic gates, per-call counts/times.
- New `src/bin/tiny_file_io.rs`: default plan-only behavior, explicit one-run mode, six fixed policy cases/four correctness groups, bounded reports and process I/O snapshots. It spawns only the cache's fixed background threads, no child processes or arbitrary commands.
- Modified prototype Cargo.toml and Cargo.lock: optional tiny-file-io feature uses already cached sha2/serde_json; no registry package/version changes or installs/downloads. No root/app/core source/dependency changes.
- New `scripts/build-tiny-file-io.cmd`, `scripts/run-approved-tiny-file-io.ps1`: compile/tests separated from execution; fixed owned-process30s watchdog, no automatic retry. Normal exit observed; forced-watchdog branch untested.
- New `docs/V1_6_1_PHYSICAL_IO_VALIDATION.md`; updated this file. Artifacts: source/hashes/baseline archive under v1_6_1-before; compile/regression logs; one physical directory containing approved experts-1mib.bin, authorization-used.txt, results.json; separate owned stdout/stderr logs. Previous artifacts/rollback bundles unchanged.

## Commands and outcomes actually executed

| Command | Result |
|---|---|
| Get-Content AGENTS/reports/cache lib/tests; Test-Path artifacts/v1_6_1-physical/experts-1mib.bin | Read before editing; approved data path initially absent. Current lifecycle/budget limits documented before modification. |
| In-memory Python hashlib over deterministic pattern | Prepared expected SHA583fd36bcc001f09ed8d6c9f99d43916cef868471dabc2a32906b3f9680059c6; no experiment file created/read. |
| Compress-Archive prototype/Cargo files; Get-FileHash state and3 known-good binaries | Preserved in artifacts/v1_6_1-before/source.zip / hashes.json. No data/model hash sweep. |
| `cmd.exe /c scripts\check-cache-prototype.cmd` before edits | **15 existing cache tests passed**, no physical data file. |
| `cargo fmt --all`, final `cargo fmt --all -- --check` | Passed. |
| `cmd.exe /c scripts\build-tiny-file-io.cmd > artifacts/v1_6_1-build-tests.log 2>&1` | Optional feature tests **21 passed,0 failed** (7 unit +14 integration); fixed experiment binary built offline/two jobs. All these tests are in memory; none invokes create_once. Final build passed. |
| `target\debug\tiny_file_io.exe --plan`; Test-Path experiment directory | Plan printed; directory still absent. No data reads/writes. |
| `& .\scripts\run-approved-tiny-file-io.ps1` | **One approved run**, owned executable exited0, no watchdog termination, no retries. Captured completed result and stdout; stderr empty. |
| `cmd.exe /c scripts\check-cache-prototype.cmd > artifacts/v1_6_1-default-cache-tests.log 2>&1` after changes | **21 passed,0 failed** with optional file feature disabled; prior15 preserved plus6 new in-memory tests. |
| `npm.cmd test > artifacts/v1_6_1-frontend-tests.log 2>&1` | **6 passed,0 failed**. |
| `python -B scripts/test_code_verification_static.py > artifacts/v1_6_1-evaluator-tests.log 2>&1` | **6 passed,0 failed**; candidate strings only parsed, no generated-code execution. |
| Read-only Python assertions over results.json/report metadata | All4 correctness groups passed; all6 policy rows satisfy payload/outstanding bounds; matching SHA; total reads under8MiB; report/sentinel/stdout/stderr total8187bytes<=64KiB. This validation reads reports, not the data file again. |
| Read-only SHA-256 checks against before state/executable hashes | **state.json and all3 application/helper executables byte-identical**. No application rebuild or old-state replacement. Original C/D raw artifact copies remain unexecuted/untouched. |

No compile/test/run failure occurred. Negative budget/EOF/IO/integrity tests intentionally return errors and pass their assertions. The single experiment includes a deliberately denied write-open probe against its own read-only held data handle; no data write occurs in that probe. Metadata/exclusive-read reopen checks do not read data or rehash the file. Ordinary compiler/source/document/regression filesystem I/O is separate from the explicitly instrumented test-data/report allowances. No cached-read physical/NAND attribution is inferred.

## Real cached-file results

Data path: C:\Users\pkuma\projects\HORIZON\artifacts\v1_6_1-physical\experts-1mib.bin. Created1,048,576 payload bytes only, verified full SHA once through the shared counter. File API: **1681 calls,6,885,376 submitted/completed bytes**, including1MiB hash and528,384 correctness bytes. Peak payload196,608bytes; peak outstanding2 in cancellation fixture. No corrupted payload, stale lease delivery or cancellation failure observed.

|16-token trace | No-cache hits/misses | LRU hits/misses | Usage hits/misses | LRU / usage completed file bytes |
|---|---|---|---|---:|
| phase-change | 0/16 | 12/4 | 3/13 | 262144 /851968 |
| cyclic | 0/16 | 0/16 | 0/16 | 1048576 /1048576 |

Every row logically demanded1,048,576bytes. No-cache completed that many bytes in both traces. No-cache/LRU/usage phase evictions/discards15/1/10; cyclic15/13/13. Individual row elapsed25.0927..41.2154ms; mean4KiB cached read calls3.205..3.494us. Global read API time5.7431ms, maximum42us; full run to result serialization275.8666ms. Timings include validation/allocator/scheduling effects and are not physical SSD service times or model tok/s.

Process read-counter delta happened to match6,885,376bytes/1681ops; write delta before result JSON/stdout1,048,640bytes/17ops covers payload plus64-byte sentinel. Two process-I/O snapshot calls cost75.1us total. System-wide physical disk and Horizon-attributable SSD reads are **unavailable** in this short standalone run. The initial write/hash warmed cache; no cold run, cache bypass or standby flush.

Correctness groups: leased+pending192KiB bound and non-eviction; exact last/distant offsets and no-read unknown-ID rejection; queued cancellation (zero bytes) plus active multi-chunk cancellation (4096bytes then stop, reservations retained until drain); full64KiB read cancelled before commit, discarded and cleanly reloaded. All workers joined; exclusive read-only reopen after dropping sources/caches succeeded; owned process exited0; file retained, no deletion.

## Limits / next action

Cancellation is cooperative between chunks and discards/drains completion. Diagnostic barriers pause after completed reads: **interruption of an executing kernel read was not demonstrated**. No CancelIoEx/CancelSynchronousIo or TerminateThread was used. Hung-device/forced-watchdog/crash paths were not exercised. Real short/error reads were not forced; counted-loop/storage-error mocks passed. Policy comparisons were serial (peak1); fixture observed2 queued/active loads, not device parallelism. Payload bound excludes maps/threads/allocator/OS cache and does not establish4GiB physical usage.

Full84 normal/86 reliability core suites and native/frontend builds were not rerun for this standalone-only change; their prior passes remain historical. Current known-good application binaries are preserved byte-for-byte; frontend checks and prototype default/feature build/tests are this milestone's relevant regression checks. No native responsiveness claim is added.

Next architecture question: isolate byte-validation/allocation/queue/driver overhead from cached API read time before another physical run. Candidate design only: bounded periodic frequency decay with LRU recency, evaluated first in memory against frozen traces and plain LRU; no new policy, prediction or extra I/O experiment implemented. Larger/cold SSD/model performance remains unknown. A new physical run needs separate approval; remaining allowance is not reused.

Rollback: preserve new work, then restore prototype/Cargo source set from artifacts/v1_6_1-before/source.zip to its correct paths. App binaries/state/models need no restoration. Keep retained test data/sentinel for review; do not delete them to evade the one-run gate. Earlier full source/binary rollback bundles remain untouched.

---

# V1.5.4 isolation / V1.6 synthetic cache foundation

**2 November 2026, Asia/Calcutta.** No suitable existing VM located in scoped read-only checks; C/D remain unexecuted. Independently implemented a standalone dependency-free Rust synthetic expert cache/scheduler. No change to Qwen inference, model/runtime, application commands, saved chats or registry; no physical expert-file experiment or model generation. Payload budget compliance is measured separately from total physical/process memory.

## Exact files and scope

- New `crates/horizon-cache-prototype/Cargo.toml`, `src/lib.rs`, `src/bin/compare.rs`, `tests/cache.rs`: in-memory deterministic store; layer/expert IDs; byte-reserved cache; LRU and cumulative usage policies; read-only leases; bounded fixed-thread async scheduler; cancellation/discard; exact-route fallback; bounded stats; fixed comparison;15 tests.
- Modified root `Cargo.toml`: standalone workspace membership only. `Cargo.lock` adds only horizon-cache-prototype0.1.0, no dependencies fetched/installed/changed. Core/default-member/desktop dependency paths unchanged; desktop never imports the new crate.
- New `scripts/check-cache-prototype.cmd`, `scripts/compare-cache-prototype.cmd`; existing installed Visual Studio environment, Cargo offline and two build jobs.
- New `docs/V1_5_4_ISOLATION_FEASIBILITY.md`, `docs/V1_6_CACHE_PROTOTYPE_FOUNDATION.md`; updated this TEST_RESULTS.md.
- New artifacts/v1_6 cache test/comparison/build/regression logs and preservation records. `v1_6-known-good/` preserves pre-change Cargo.toml/lock and pre-build executable hashes. Existing full binary/source rollback bundles under artifacts/v1_5_1-recovery/20261102-120001-107 and v1_5-rollback are untouched. New normal debug builds are rebuilt outputs, not claimed byte-identical originals.

## Commands and actual outcomes

| Command | Outcome |
|---|---|
| Get-Command VBoxManage,VirtualBox,vmrun,vmplayer,prlctl,qemu-system-x86_64 equivalents | No PATH candidate returned. |
| Test-Path conventional Oracle VirtualBox/VMware Workstation/VMware Player/QEMU executables, associated HKLM/HKCU/WOW6432Node product keys and user .VirtualBox/VirtualBox.xml | All checked paths/keys absent. No recursive private-directory or VM-disk scan; custom installations remain unknown. No VM to inspect network/shares/devices/snapshots: those properties remain unverified. |
| Get-FileHash production state and3 debug executables; Copy-Item Cargo.toml/Cargo.lock into artifacts/v1_6-known-good | Before-evidence preserved; existing older full rollback bundles retained. |
| `cargo fmt --all`, final `cargo fmt --all -- --check` | Passed. |
| `cmd.exe /c scripts\check-cache-prototype.cmd > artifacts/v1_6-cache-tests.log 2>&1` | Initial12 tests passed; added full-queue fallback and200-step mixed trace. Final **15 passed,0 failed** (1 unit +14 integration). Includes deterministic completed-before-cancel discard. |
| `cmd.exe /c scripts\compare-cache-prototype.cmd > artifacts/v1_6-cache-comparison.csv 2> artifacts/v1_6-cache-comparison-build.log` |27 fixed tiny in-memory runs (3 traces×3 policies×3 repeats), all exact-byte/budget assertions passed. Initial CSV retained separately before final accounting/fallback changes. Final aggregate trace elapsed288.192ms; not a model/SSD benchmark. |
| Read-only Python CSV assertions |27 rows, repeat-consistent counters, peak payload<=12288bytes and peak outstanding<=2; final comparison peak1 because serial demands. Tests exercise2 outstanding jobs. Validation artifact retained. |
| `cmd.exe /c scripts\check-core.cmd > artifacts/v1_6-core.log 2>&1` | **84 passed,0 failed,7 ignored**; existing supervisor/IPC/registry/persistence/recovery/completion/mock behavior. No ignored model tests executed. |
| `cmd.exe /c scripts\check-reliability-core.cmd > artifacts/v1_6-reliability.log 2>&1` | **86 passed,0 failed,8 ignored**; no real failure injection/model tests. |
| `npm.cmd test > artifacts/v1_6-frontend-tests.log 2>&1` | **6 passed,0 failed**. |
| `npm.cmd run build > artifacts/v1_6-frontend-build.log 2>&1` | Typecheck/Vite passed,40 modules,1.29s; frontend source unchanged. |
| `python -B scripts/test_code_verification_static.py > artifacts/v1_6-static-tests.log 2>&1` | **6 trusted evaluator tests passed**,0.039s. Candidate strings only parsed; C/D not executed. |
| `cmd.exe /c scripts\check-desktop.cmd > artifacts/v1_6-normal-build.log 2>&1` | Offline normal helpers and custom-protocol native build passed (3.09s/22.86s). Restores normal configuration after reliability tests rebuilt helper binaries. No new native UI interaction claimed. |
| Read-only Python state/transcript/hash comparison | State SHA09B83CD43F4121BB80E50EB4EA18ED16DCCE790F16549F5B9D389EA7B2995250 unchanged; C/D originals equal preserved copies. Current executable hashes recorded; all3 rebuilt files differ from initial hashes. No bitwise preservation claim for rebuilt outputs. |

One interim preservation assertion failed because test builds had changed the helper executables; split checks confirmed state unchanged and desktop initially unchanged, then completed the normal desktop/helper rebuild. Final preservation JSON honestly records new executable hashes. Prior matching source/binary rollback bundles were not overwritten. No Rust/cache/regression test failed. Source/report inspection used Get-Content/rg, fixed local JSON/CSV reads and scoped path/registry probes. Public Colibri/Edge0 source and Oracle documentation were read as prior art; the legacy VirtualBox manual URL returned402, current official Oracle documentation was accessible. No third-party source copied.

## Measured research outcome

| Trace | No-cache hits | LRU hits | Usage hits | LRU / usage transferred bytes per token |
|---|---:|---:|---:|---:|
| hot_scan,72 tokens | 0 | 46 | 45 | 1479.111 /1536 |
| phase_shift,80 tokens | 0 | 76 | 19 | 204.8 /3123.2 |
| cyclic,80 tokens | 0 | 0 | 0 | 4096 /4096 |

All repeats matched counters. Every token logically requested4096bytes; no-cache transferred4096bytes/token. Cache+pending-reservation peak12288bytes<=budget; no-cache peak4096bytes. The real bound covers synthetic resident/leased/pending payload, not allocations/threads/OS cache or combined4GiB memory. Active request/completion wall time62,200..863,000ns/run; Windows controller/trace-driver cycles20,154,780..25,651,977 (includes validation/startup, excludes worker CPU). Coarse CPU time0/15.625ms is resolution-limited, not zero overhead. Simulated stall uses an explicit164us/miss formula; no SSD or model-throughput interpretation. Full removals/bytes/stalls/CPU data retained in CSV/report.

Usage-informed policy was worse on hot_scan and markedly worse after a phase shift due to stale cumulative hot counts; no proven benefit claimed. Cyclic traces thrash both caches. Background loads/cancellation/leases are implemented, while experts and stall costs are synthetic. Exact routing is never replaced by a guessed expert. Queue/budget backpressure is explicit. Metadata/history are bounded by the256-entry synthetic manifest; no unbounded logs/history in the module.

## Limits, rollback and next scope

VM properties remain unverified because no candidate found. A supported hypervisor plus minimal disposable offline guest would require explicit installation/image/provisioning approval and a separately approved C/D run. No unrestricted host Python, WSL-only or Job-only fallback.

No native responsiveness check, real model/quality measurement, physical SSD attribution, learned prediction, quantization/kernel/route integration or4GiB physical enforcement. Leases may outlive Cache; production would need lifetime-wide budgets and kernel/task joining. Current worker shutdown is safe for finite synthetic loads; real I/O cancellation/deadlines/crash recovery remain separate work. CPU statistics do not isolate policy cost, and synthetic hit rates do not predict tok/s.

Rollback: use preserved pre-change Cargo.toml/lock to remove the new workspace member; standalone files need not be deleted. Existing matching source/binary rollback bundles remain available; preserve newer chats and never replace AppData with an old snapshot. Native inference source was not refactored.

Smallest proposed physical step, **not performed or authorized**: one approved1MiB synthetic expert file, at most8MiB logical read traffic,192KiB cache+in-flight payload limit and2 outstanding reads; validate read-only offsets, exact bytes, cancellation and resource accounting. Record Windows cache state as unknown/cache-likely; no flush, driver or cold-device claim. Full plan in the cache report. Before real sparse MoE: approved architecture/model, exact router/kernel hooks, verified quantized manifests, full trunk/KV/scratch/desktop budget, real I/O cancellation/crash tests, and full-resident logit/coding-quality parity.

---

# Horizon V1.5.3 — static verification and isolation assessment

**2 November 2026, Asia/Calcutta. Static-only milestone: no generated function was executed.** C/D originals and metadata were preserved and syntax/security-screened. Twelve independent expected cases are prepared. No adequate ready execution environment was verified: Windows Sandbox executable absent on CoreSingleLanguage/Home edition; Docker engine named pipe absent; WSL lists Docker's managed distribution only. No service/VM/container was started. Following the user's explicit fallback, no execution backend was implemented or run and no run approval requested. Approval alone would not remove the isolation prerequisite.

## Files and implementation

- New `scripts/code_verification_static.py`: fixed C/D input paths,256KiB artifact and8KiB response/source bounds, exact outer-fence extraction, AST parse/512-node/32-depth traversal limits, narrow function/call/attribute screen, create-new preservation with refusal of differing existing bytes, independently authored Counter reference and12 fixed cases. No eval/exec/import of candidates, subprocess, network, runtime launch, execution switch or Chat command.
- New `scripts/test_code_verification_static.py`: six trusted utility tests. Suspicious-code test strings are only parsed, never executed. Temporary test files contain evaluator fixtures only.
- New `docs/V1_5_3_CODE_VERIFICATION.md`: preserved source/checksums/metadata, static versus functional findings, available-isolation assessment, future runner constraints and consent gate, proposed quotas, all12 cases, risks and next milestone.
- Updated this TEST_RESULTS.md. No application/frontend/Rust/config/dependency/lockfile changes.
- New `artifacts/v1_5_3-static/`: C/D original JSON copies, raw fenced response text, exact extracted source text, analysis metadata, cases.json. Plus v1_5_3 state-before/preservation/isolation JSON and static/core/frontend logs. Original transcripts and production state preserved unchanged.

## Exact commands and outcomes

| Command | Result actually observed |
|---|---|
| `Test-Path` for `$env:SystemRoot\System32\WindowsSandbox.exe`; `Get-ItemProperty HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion`; `Get-Command python,wsl,docker` equivalents | Sandbox absent; EditionID CoreSingleLanguage, build26300/display26H2, registry ProductName Windows10 Home Single Language. Existing Python3.13/WSL/Docker clients found; this is not proof of an isolated guest. |
| `docker version --format '{{json .Server}}'`; `docker image ls --filter 'reference=python:*' --format '{{.Repository}}:{{.Tag}} {{.ID}}'`; `wsl --list --quiet` | Restricted read-only checks: Docker engine pipe missing, image inventory unavailable, WSL access denied. |
| Read-only ordinary-user retry: `docker version --format '{{.Server.Os}} {{.Server.Version}}'`; same Python image listing; `wsl --list --quiet` | Docker pipe still missing; WSL lists docker-desktop. No Docker/WSL startup or image/container execution. This was not administrator execution. |
| `python -B scripts/test_code_verification_static.py > artifacts/v1_5_3-static-tests.log 2>&1` | **6 passed**,0 failures. Fence rejection, syntax/size/depth/node bounds, dangerous constructs, function shape, non-overwrite/bounded reads and reference cases. These are evaluator tests, not model-function tests. |
| `python -B scripts/code_verification_static.py > artifacts/v1_5_3-static-prepare.log 2>&1` | C/D exact source extracted, both AST parses valid, named function found, no suspicious constructs detected.26/50 AST nodes.12 oracle expectations prepared. Generated functions **not executed**; functional result fields null/NOT RUN. |
| Same static preparation redirected to artifacts/v1_5_3-static-idempotence.log | Passed idempotent rerun; preservation bytes not replaced. |
| `cmd.exe /c scripts\check-core.cmd > artifacts/v1_5_3-core.log 2>&1` | **84 Rust tests passed,0 failed,7 ignored**. Existing supervision/IPC/registry/recovery/persistence/completion/mock and payload behavior preserved. No ignored model/evaluation tests run. |
| `npm.cmd test > artifacts/v1_5_3-frontend.log 2>&1` | **6 passed,0 failed**. |
| `cargo fmt --all -- --check` | Passed. No Rust modifications. |
| `Get-FileHash` before; read-only Python SHA-256 comparison after | Production state unchanged; original C/D container hashes unchanged. Evidence artifacts/v1_5_3-preservation.json. |

Read-only source/report inspection used Get-Content, fixed JSON reads and Get-ChildItem. One initial ad-hoc metadata-inspection expression raised Python SyntaxError (assignment expression in comprehension iterable); it did not execute candidate source or alter files; corrected fixed JSON inspection succeeded. Official Microsoft documentation was read to verify Sandbox edition/configuration behavior. No OS feature query requiring elevation, package installation, image/model download, service start, generated-code execution, real inference or benchmark occurred.

## Results and limitations

Extracted C/D syntax passed; raw fenced responses fail code-only compliance (0/1 each). Extraction removed only14 wrapper bytes; function bytes unchanged. C source99bytes SHA654a4a804dc43b44987a3c75a4f3670dc0e5adc8f9edac80c1f433744470e56b; D219bytes SHA3a0be1b94b1c2ec96904b70221364ab4ca2ba26c80a505579a485881a05e6b3c. Complete original/raw hashes and saved generation settings/timings/memory are in the report/analysis artifacts.

**Executed model functional scores: NOT RUN /12 for both.** Prior manual eight-case scores remain historical C2/8 and D8/8, not converted into execution passes. C's repeated-occurrence logic is visibly wrong; D's guided two-set logic agrees with prior manual review but lacks execution proof. No broad coding reliability or4GiB claim. No inference-worker/host-Python execution fallback was introduced. AST eligibility is not a security boundary; allowed syntax can still exhaust resources or have unsafe runtime behavior.

No frontend/native builds, reliability-feature rerun, UI interaction or native injected save-failure test was needed/performed for these standalone scripts. Previous build/reliability/native evidence remains historical. The6 new Python tests and84 normal Rust/6 frontend regression checks are this milestone's executed tests. Future execution-resource limits, guest cleanup and result extraction remain design-only and unverified.

Next: assess an already available disposable guest without changing Windows settings, then seek approval for exactly C/D on the frozen12-case suite with a concrete isolation/runtime/limits/cleanup plan. No additional generation is needed. If isolation cannot be approved/verified, remain static-only. Rollback is ceasing use of these scripts; no app/history migration to undo.

---

# Horizon V1.5.2 — coding intelligence evaluation

**2 November 2026, Asia/Calcutta.** Exactly two additional prompts C/D were approved and generated using the same Qwen1.5B Q4_K_M, CPU4/context2048/temperature0/cap256, fresh supervised workers, unchanged embedded template and security. No generated Python executed. C scores **2/8**, D **8/8 by manual function traces**, while both fail the raw code-only requirement by emitting Markdown. D's explicit two-set guidance fixes uniqueness on the supplied cases; it is not evidence of independent algorithm discovery or general coding reliability. A/B historical scores on this request's eight cases are2/8 and5/8. Complete source/output/classification and measurements: `docs/V1_5_2_CODING_QUALITY.md` and `artifacts/v1_5_2-review.json`.

## Exact implementation and files

- Modified `crates/horizon-core/src/inference.rs`: extracted unchanged chat-completions JSON into validated `chat_completion_body`; HTTP client uses it. Added SHA-256 of the actual client payload and bounded sampling-help excerpts to metrics. No decoding, template, default cap, thread/context, model or lifecycle optimization.
- New `crates/horizon-core/tests/quality_v152.rs`: one routine contract test for exact escaped/Unicode message text, roles, settings, closed payload keys and invalid cap; one ignored single-use two-request test for the exact C/D prompts, raw reports, payload hash, CPU/authentication/cleanup. Retry preflight records actual memory before consuming its own sentinel. No UI execution feature added.
- New `scripts/check-v1-5-2-quality.cmd`: explicit ignored-test wrapper; never run automatically.
- New `scripts/review-v1-5-2-results.py`: fixed saved artifacts, syntax parsing and explicitly declared human traces against the user-supplied eight cases. No generated-code execution; automated score arithmetic is not an executed functional test.
- New `docs/V1_5_2_CODING_QUALITY.md`; updated this file. Existing V1.5/V1.5.1 evidence unchanged.
- New `artifacts/v1_5_2-recovery/inference.rs` and state-hash-before.json preserve the previous source and data fingerprint. New log/evidence files use v1_5_2 names: core/reliability/frontend/native logs, initial refused attempt, successful retry/preflight/C.json/D.json/sentinel, review, bounded GGUF metadata and preservation result. Rebuilt normal debug native/helpers; frontend generated assets are byte-equivalent to the preceding build.

## Exact commands and executed outcomes

All commands use this existing workspace/toolchain/dependencies; no installs/downloads. Full console logs retained under artifacts/.

| Command | Actual result |
|---|---|
| `cmd.exe /c scripts\check-core.cmd > artifacts/v1_5_2-core.log 2>&1` | **84 passed, 0 failed, 7 ignored**; includes new HTTP payload contract plus existing recovery, supervisor, IPC, registry, persistence, completion and mock checks. |
| `cmd.exe /c scripts\check-reliability-core.cmd > artifacts/v1_5_2-reliability-core.log 2>&1` | **86 passed, 0 failed, 8 ignored**. Approval-dependent model/failure/evaluation tests remain ignored in routine runs. |
| `cmd.exe /c scripts\check-v1-5-2-quality.cmd > artifacts/v1_5_2-quality-run.log 2>&1` | Initial targeted test **failed before launching any worker** at the existing3GiB memory guard. Zero real requests. Original sentinel/log preserved. Exact first RAM value not recorded; unavailable RAM also fails this guard. |
| `cmd.exe /c scripts\check-v1-5-2-quality.cmd > artifacts/v1_5_2-quality-retry-run.log 2>&1` | After user explicitly freed memory/requested retry and a separate retry directory was selected: **1 targeted test passed**, two real requests total,11.85s. Preflight available RAM6,048,288,768 bytes; no extra generation/repeat. |
| `python scripts/review-v1-5-2-results.py` | Passed saved C/D payload-hash/lifecycle/CPU/auth assertions, syntax checks and score reporting. Six complete responses parse after fence removal; two old incomplete responses do not. Functional scores are human traces, not generated-code execution. |
| Read-only Python import of existing `scripts/inspect-approved-gguf.py`, `inspect()`, equality assertion against artifacts/v1_5-gguf-metadata.json | Current bounded GGUF metadata matched; saved separately as artifacts/v1_5_2-gguf-metadata.json. No tensors loaded/model generation. |
| `npm.cmd test > artifacts/v1_5_2-frontend-tests.log 2>&1` | **6 passed, 0 failed**, including selection, completion labels and security checks. |
| `npm.cmd run build > artifacts/v1_5_2-frontend-build.log 2>&1` | Typecheck/Vite passed,40 modules,1.12s. |
| `cmd.exe /c scripts\check-desktop.cmd > artifacts/v1_5_2-desktop-build.log 2>&1` | Normal fixture/inference helpers and custom-protocol desktop built offline with two jobs;3.19s helpers/38.12s native. |
| `cargo fmt --all`, then `cargo fmt --all -- --check` | Passed final formatting check. |
| Get-FileHash before; read-only Python hashlib equality afterward | Production state.json hash unchanged; saved artifacts/v1_5_2-preservation.json. No chat/history mutation, migration or pending-file manipulation. |
| `Get-Process horizon-inference-worker,llama-server -ErrorAction SilentlyContinue` | No matching workers after tests. |
| `Get-CimInstance Win32_OperatingSystem` | Read-only secondary RAM inspection denied access to CIM; not used as a measurement. Successful retry uses existing Windows GlobalMemoryStatusEx evidence. |

An initial Python source-file preparation failed with cp1252 UnicodeEncodeError while writing a **new** test file; regenerated explicitly as UTF-8 before compilation. No existing source/history lost. Source inspection used Get-Content/rg and fixed local JSON reads; reference browsing used official Qwen/llama.cpp pages. Hugging Face tokenizer-config and guessed template/server-task source URLs could not be fetched; no exact upstream tokenizer comparison is claimed. No generated code or model-written asserts were executed. Old real/model smoke/failure/nine-request suites were not rerun.

## Actual inference and integration evidence

C/D: stop28/51 tokens; whole request6911/4931ms; load1642/1434ms; first content650.060/773.597ms; decode37.556/36.067tok/s. First content excludes load/probe and is not proven first tokenizer-token time. Both had one terminal, exit0, no errors or owned active processes. CPU-only devices/modules, pinned hash, authenticated loopback ownership and model read-only handles verified. Raw responses and exact memory/CPU/storage counters are in retry C/D artifacts and the report. Comparing these short runs to earlier A/B is not a controlled speed improvement; output lengths/cache/machine state differ.

The payload contract and worker digest confirm exact prompts/cap/settings at the HTTP send boundary. Embedded GGUF role framing, assistant prefix, BOS/EOS metadata and no custom stop strings were inspected. Installed help defaults captured; omitted sampler fields are not independently echoed effective runtime settings. Exact server-rendered token sequence unverified. A/B/C semantic errors are in raw backend output with successful stop, not truncation/UI-only cuts. Legacy native truncation cause still unknown.

## Limits, rollback and next step

No new native UI/Stop/persistence interaction test; preceding native evidence remains historical. Existing recovery tests pass, including Retry save/pending-file protection; native injected save-failure guard remains unverified. Model files and production saved state unchanged. Job commit/WS/system RAM remain distinct; full desktop/file-cache unique physical memory and Horizon-attributed SSD reads remain unknown. No4GiB enforcement claim.

Rollback this milestone by restoring preserved inference.rs, retaining existing tests/docs/evidence as desired, rebuilding normal helpers/desktop with existing scripts; do not replace AppData. V1.5.1 matching-source/binary backup and prior rollback instructions remain available. No global prompt change needs undoing.

Next: separately review/approve a constrained isolated correctness runner for frozen responses, then a tiny held-out quality suite if approved. Algorithm guidance improves this task; raw-format compliance and reliable unaided coding remain weak. The current model is useful only with independent review, not demonstrated ready for demanding autonomous coding or larger-than-RAM inference. No other model, engine, SSD algorithm, OS setting, GPU computation or automatic execution was introduced.

---

# Horizon V1.5.1 — recovery and controlled coding quality

**2 November 2026.** Persistence corrections and native Mock/Real selection, older-chat selection restoration, and isolated mock conversation restart checks passed. All five pre-existing saved sessions (four historical plus one empty), registry and settings were preserved by deep JSON comparison. Exactly one authorized mock test chat was added. The missing original prime chat's historical save/path provenance remains unknown; its separately preserved transcript was not silently imported or presented as recovered original state.

## Actual changes

- Modified `crates/horizon-core/src/repository.rs`: bounded preservation of leftover pending data, create-new pending writes, exact-byte retry, visible pending-only startup failure.
- Modified `crates/horizon-core/src/controller.rs`: unsaved-response/error/last-save status, blocked mutations until recovery, Retry save, read-only native path/file status.
- Modified `src-tauri/src/main.rs`: asynchronous persistence status/retry commands; normal close blocked for known unsaved response or busy controller.
- Modified `src/api.ts`, `src/App.tsx`, `src/styles.css`: storage diagnostics, visible retry warning, valid active-chat restoration, bounded sequential three-second status polling; cancelled footer says retained rather than claiming saved.
- New `src/sessionSelection.ts`, `tests/sessionSelection.test.mjs`; six deterministic tests in `crates/horizon-core/tests/recovery.rs`.
- New `crates/horizon-core/tests/quality_v151.rs`, `scripts/check-v1-5-1-quality.cmd`: ignored single-use two-request evaluation with fixed prompts and authorization sentinel. Not an automatic benchmark.
- New `scripts/review-v1-5-1-results.py`: read-only saved-report assertions and syntax parsing, never generated-code execution.
- New `docs/V1_5_1_RECOVERY_AND_QUALITY.md`: full outputs, manual traces, measurements, native observations, uncertainty, rollback and next experiment.
- Rebuilt generated dist/index.html and hashed CSS/JS assets, plus normal debug native/helper executables; final native rebuild passed (helpers3.43s, desktop15.68s).
- New local evidence under `artifacts/v1_5_1-recovery/20261102-120001-107/`, `artifacts/v1_5_1-quality/`, and `artifacts/v1_5_1-native-*.json` / `v1_5_1-preservation.json`. Source/dist/executables and live state were backed up before edits. Existing V1.5 artifacts unchanged.

## Commands and actual outcomes

Commands run from `C:\Users\pkuma\projects\HORIZON`; wrappers initialize existing Visual Studio vcvars64 and use existing dependencies offline. No package installation or download.

| Command | Outcome |
|---|---|
| `cmd.exe /c scripts\check-core.cmd` (`cargo test --offline -j 2 -p horizon-core`) | **83 passed, 0 failed, 6 ignored** in final routine run. Six new recovery tests included. |
| `cmd.exe /c scripts\check-reliability-core.cmd` (`cargo test --offline -j 2 -p horizon-core --features reliability-tests`) | **85 passed, 0 failed, 7 ignored**. Includes prior supervisor/IPC/accounting/handles and mock/registry/persistence behavior. |
| `cargo fmt --all`, then `cargo fmt --all -- --check` | Applied formatting; final check passed. |
| `npm.cmd test` | **6 passed, 0 failed**: previous five plus selection restoration behavior. |
| `npm.cmd run build` (`tsc --noEmit && vite build`) | Passed, 40 modules; final frontend build1.08s. |
| `cmd.exe /c scripts\check-desktop.cmd` | Passed: fixture/inference helper binaries and native custom-protocol desktop built offline. |
| `cmd.exe /c scripts\check-v1-5-1-quality.cmd` | Ran exactly the two explicitly approved real CPU requests; A/B reports saved. Final runner console/exit status was not retained across context compaction, so no additional captured Rust pass is claimed for this runner. No rerun. |
| `python scripts/review-v1-5-1-results.py` | Passed independent saved-report checks: both completed, single terminal, exit0/no owned active PIDs/errors, CPU/authentication/hash/cap verified; both syntax-parse after fence removal. Does not execute generated code. |
| Read-only Python JSON comparison of backup/live/pre-restart state | Passed all original-session and non-session equality checks; exactly one test session added, whole pre/post-restart state equal. Saved to `artifacts/v1_5_1-preservation.json`. |
| `Get-Process horizon-inference-worker,llama-server -ErrorAction SilentlyContinue` | No matching workers after tests. |
| `git status --short` | Failed: this directory is not a Git repository; rollback uses preserved source/binaries, not a claimed commit. |
| `Get-Content scripts/check-core-reliability.cmd` | Failed inspection of nonexistent wrapper name; corrected to existing `check-reliability-core.cmd`. No mutation. |

Other read-only inspection used Get-Content/Get-ChildItem, rg, hashes and bounded JSON/Python reads; backup used file copies/source archive. Native input used the computer-use skill, not shell/UI Automation scripts. No real-model smoke/cancellation/crash/old-nine-request suite was rerun. Routine ignored counts include real/model-dependent tests and approval-gated evaluation; feature mode adds owned failure test. No new storage fault was injected into the user's real state.

## Native and real-request evidence

Native: Real -> Mock -> Real selection and labels verified, one mock scripted response observed streaming/complete, older chat selected before closing and restored after reopening, new mock user/assistant contents restored accurately under Real selection while retaining MOCK badge. Storage path/status visible. No unsolicited inference or downloads. Normal controls worked during these short checks; this is not a fresh real-inference UI responsiveness/Stop test. One index click missed focus and one scroll used a tiny related screenshot; fresh screenshot/keyboard targeting corrected them. No concurrent desktop interruption during the completed checks.

The two approved Qwen1.5B requests both used256 tokens, four CPU threads,2048 context, temperature0, fresh supervised servers and unchanged embedded template/security. Both stopped below the cap (A104/B50 tokens). A31.766tok/s, B30.214tok/s; first content468.961/1128.537ms, load1742/1639ms, whole request7122/5830ms. Both transported/cleaned up correctly but **neither solved the full task**: both return multiple copies for triple occurrences; A additionally applies abs() and breaks negative identity. Shared manual cases: A2/7, B5/7; raw Markdown violates code-only in both. No generated code executed, no correctness pass inferred from syntax or natural completion. Full raw outputs, exact counters and reviewed examples are in the dedicated report/artifacts.

## Limits and next task

Historical missing-prime root cause unresolved; current disk history did not contain its record. Native injected save failure/Retry save/close-guard flow is unverified (controller failure/retry tested deterministically). A partial/different pending file intentionally blocks saving pending manual review; neither file is deleted/adopted. Forced process loss can lose streaming chunks. Active/backend selection is UI-origin local, not a history schema migration. Power-loss durability not guaranteed.

No inference performance optimization was enabled. Physical-memory attribution, combined4GiB enforcement and Horizon-specific SSD traffic remain unproven. CPU-only evidence and read-only handles preserved; filesystem ReadOnly attribute is false. No model, dependency, OS/GPU change or generated-code execution. Next: narrowly scoped coding-quality prompting/counterexample evaluation with separate approval for an isolated correctness runner; preserve current raw results. Resident-worker reuse remains design-only despite measured2.8–2.95s startup/hash/load cost. Larger models remain unjustified.

---

# Horizon V1.5 — truthful completion and current-model research

**2 November 2026, Asia/Calcutta.** V1.5 implements bounded completion metadata and explicit output caps, not a new inference engine. Public primary-source research and a future design are delivered separately from measurements. Exactly nine short real CPU requests were explicitly approved and executed; no other real request, runtime-only test, failure injection, model download, GPU computation, generated-code execution or OS change was performed in this milestone.

## Outcome

Normal chat still defaults to **128 tokens**, with explicit 256/384 choices; fixed V1.4 benchmarks remain 128. New completed messages preserve server finish reason, requested cap and generated-token count through terminal event and JSON persistence. Length is labeled incomplete; stop remains EOS/stop-word ambiguous; legacy reason is unavailable. Cancellation/errors override finish labels. No automatic continuation or default increase.

The five fixed baseline cases completed transport/cleanup; manual full-instruction success was **2/5**. Prime128/256 returned the same complete 89-token function (but disallowed Markdown). Duplicates128 ended at the cap; duplicates256 finished in 185 tokens but **incorrectly discarded negative numbers**. Extra output alone did not produce a correct answer. No generated assert was executed or counted as a pass. Original old-app prime output was later observed natively ending at assert is_prime(0) == with an inaccurate complete label; its original raw finish reason is unavailable.

All raw outputs, prompts, metrics, errors and owned-job reports are in artifacts/v1_5-evaluation. See HORIZON_V1_5_OPTIMIZATION.md for exact per-case measurements and manual correctness traces; HORIZON_V1_5_RESEARCH.md for primary-source comparison; HORIZON_SSD_ARCHITECTURE.md for a design-only future sparse runtime and explicit byte estimates. No 10B–30B feasibility or combined 4 GiB claim.

## Exact changes

New:

- `crates/horizon-core/src/completion.rs`: bounded, serializable completion evidence, closed UI cap validation and conflict/type/size handling; unknowns are not guessed from token count.
- `crates/horizon-core/tests/completion.rs`: metadata bounds, legacy load/persistence and per-ticket limit tests without real model loading.
- `crates/horizon-core/tests/evaluation.rs`: ignored, single-use nine-request approved real test, with raw report retention and cleanup checks; separate handwritten prime/duplicates reference-case test.
- `src/completionLabel.ts`, `tests/completionLabel.test.mjs`: honest label decisions including length, stop ambiguity, legacy unknown, error/cancel precedence.
- `scripts/inspect-approved-gguf.py`: fixed approved-model metadata read-only inspector, 32 MiB position budget, no tensors; selected metadata artifact.
- `scripts/review-v1-5-results.py`: ast.parse syntax review and metrics/output-hash summary; never executes generated code.
- `scripts/check-v1-5-evaluation.cmd`: explicit offline wrapper for the approved ignored batch, not part of routine tests or UI launch.
- `docs/HORIZON_V1_5_RESEARCH.md`, `docs/HORIZON_V1_5_OPTIMIZATION.md`, `docs/HORIZON_SSD_ARCHITECTURE.md`.

Modified:

- `crates/horizon-core/src/lib.rs`: completion module export.
- `crates/horizon-core/src/domain.rs`: optional bounded completion on Message, serde default for existing chats; state version/status vocabulary unchanged.
- `crates/horizon-core/src/controller.rs`: explicit real per-ticket cap, finish-with-evidence persistence, default 128 (test feature 512), updated approved registry description. Generic future settings do not silently set the cap.
- `crates/horizon-core/src/inference.rs`: normal validation ceiling384/default128, bounded finish extraction and runtime-help control excerpts in evidence; model/runtime integrity/CPU/device/authenticated endpoint unchanged.
- `crates/horizon-core/src/worker_ipc.rs`: terminal-only metrics in lightweight ChatReport; no progressive resource-ring cloning or IPC quota changes.
- `crates/horizon-core/tests/worker_ipc.rs`: replace 80 ms sleep in ignored-cancel fixture test with observed WorkerReady/request state, preserving the forced-termination assertion.
- `src-tauri/src/main.rs`: optional trusted maxOutputTokens argument, raw completion persisted/emitted with request terminal.
- `src/types.ts`, `src/api.ts`, `src/App.tsx`, `src/styles.css`: typed completion, explicit selector/disclosure, existing message labels and approved registry text; mock controls/persistence retained.
- `README.md`, `docs/TEST_RESULTS.md`, `docs/INFERENCE_BASELINE.md`, `docs/BENCHMARK_V1_4.md`, `docs/MEMORY_ACCOUNTING.md`, `docs/WORKER_IPC.md`, `docs/COMMANDS.md`: current evidence, usage and boundaries. No dependency/lockfile/model/runtime or supervisor implementation change.

Before editing source, saved `artifacts/v1_5-rollback/source-before.zip` and three matching old executables. The known-good desktop SHA-256 is 2481dac113b912298fba7f8fcd50fa0abe9162c8e3c864b079e2bd7d42adc8a3. Rollback instructions are in HORIZON_V1_5_OPTIMIZATION.md. The workspace is not a Git repository; no commit/diff claim. User AppData was not edited to fabricate a demonstration.

## Commands and actual checks

All commands use `C:\Users\pkuma\projects\HORIZON`. Inspection: Get-Location/Get-ChildItem/Get-Content/Select-Object/rg, scoped process and approved-model file observations, bounded saved chat/benchmark JSON reads. Primary source browsing covered the named repositories' docs and implementation plus Microsoft I/O APIs; no third-party installation or setup command was run. Edits used apply_patch and local UTF-8 Python writes.

| Command | Actual result |
|---|---|
| `cmd.exe /c scripts/check-core.cmd` | Final normal suite **77 passed, 0 failed, 5 ignored**: 21 unit, 6 benchmark, 3 completion, 1 reference oracle, 14 foundation, 2 non-model inference, 1 IPC handles, 14 supervision, 2 telemetry, 13 IPC. |
| `cmd.exe /c scripts/check-reliability-core.cmd` | Feature suite **79 passed, 0 failed, 6 ignored**; includes two extra fixture benchmark Task tests. Final post-sanitization run recorded below. |
| `npm.cmd test` | Five checks passed: four existing + finish-label behavior. |
| `npm.cmd run build` | TypeScript + Vite passed: 39 modules; JS265.61 kB/gzip82.14, CSS18.10 kB/gzip4.46; final frontend build1.14 s. |
| `cargo fmt --all`; `cargo fmt --all --check` | Applied/check passed; no formatting error. |
| `python scripts/inspect-approved-gguf.py` | Passed: fixed GGUF v3/qwen2/filetype15, 339 tensors, selected metadata through byte5,931,202; no tensor load. Artifact v1_5-gguf-metadata.json. |
| `cmd.exe /c scripts/check-v1-5-evaluation.cmd` | **1 targeted test passed** (nine actual CPU requests), 1 reference test filtered; 54.53 s. Ordinary Windows user outside tool restrictions for existing TCP owner check. No admin privileges. |
| `python scripts/review-v1-5-results.py` | Syntax-only review ran: prime both parse after fences removed; duplicates128 syntax failure, duplicates256 syntax pass but manual semantic failure. Not a generated-code execution test. |
| `Compress-Archive ...`; `Copy-Item ...`; `Get-FileHash ...` | Preserved reviewed project source/dist/scripts/config and three existing executables before edits; no unrelated project overwritten. |
| `cmd.exe /c scripts/check-desktop.cmd` | Initial replacement failed while old desktop was open. Closed only observed idle Horizon normally; rebuild passed (1.32 s helpers /18.77 s desktop). Final normal delivery rebuild and native UI evidence follow below. |

Routine ignored tests remain untouched: registry, runtime probe, prior real smoke/cancellation and, with feature, owned real crash/reload; plus the now-consumed evaluation test stays ignored. The single-use authorization marker prevents an accidental second nine-request run; a new run needs separate approval. No real request beyond nine occurred. Tests/builds use offline Cargo and two build jobs, cached npm dependencies; no installs/downloads.

Coverage: bounds/invalid finish metadata and missing/oversized token counters, no guessed reason at128, legacy JSON load, metadata save/reopen, explicit ticket caps128/256/384, UI labels and cancel/error precedence, reference prime and duplicates edge cases, plus all prior supervisor/tree/handles/IPC/queue/quota/timeout/cancel/mock/chat persistence checks. The actual model code was syntax-checked and manually traced only; negative-number correctness **failed** for complete duplicates output.

## Measurements and limitations

The batch ran 16:57:26–16:58:20 local time, one owned worker at a time in the test harness. Every report verified pinned model/runtime hash, no inference devices, CPU backend modules, loopback owner, API-key enforcement, one terminal and empty final job. Model handles remain read-only; no file attribute was changed. Existing2,560 MiB job commit/output/event/time/memory-pressure guards retained. No true cold-cache condition, real384 generation, thermal/stress test or full desktop+active-inference run was performed.

Per-case prompt throughput93.93–113.67 tok/s, decode30.11–34.87 tok/s; generation CPU24.39–25.15% of16 logical capacity. Peak job commit888,356,864 bytes, sampled summed worker WS1,779,081,216, minimum available system RAM4,310,630,400. Read these as worker/harness samples, not unique physical desktop totals. Logical reads were about1.18 GB/job due to integrity/probes/data; machine-wide sample-window reads0–2,106,368 bytes reflect cache/background traffic, not model-specific SSD bytes. Full raw coverage/counters retained. No raw tokenizer timing, CPU/SSD temperature, frequency, SSD health or unique mapped/cache accounting is fabricated.

Changing max_tokens128→256 added1.673 s for duplicates and still produced wrong code. Prime output was byte-identical. No engine throughput optimization is claimed from different historical speeds or one noisy pair. Strict whole-instruction latency is unavailable for wrong/incomplete answers, not replaced by TTFT. 4 GiB combined physical-memory enforcement remains unresolved.

## Failed attempts and corrections

- First routine test run failed ignored_cancel_forces_job_termination: cancellation raced startup before the 80 ms sleep, so the fixture correctly acknowledged cancel before receiving its Request and exited without forced kill. The test now waits for streaming/request state; forced assertion and deadline remain. Subsequent full normal/feature suites passed.
- Initial native build could not replace the running desktop executable (Windows access denied). Computer-use inspection confirmed idle model/empty composer/disabled Send; normal Alt+F4 closed only Horizon, then rebuild succeeded. No unrelated process was killed.
- An early PowerShell inspection piped directly from foreach and hit a parser error without mutation. Corrected the expression. Several guessed public source paths returned404/cache miss; actual architecture-linked sources were retrieved, missing experiment reproduction was explicitly excluded.
- Old original-prime UI initially produced a sparse/occluded accessibility snapshot; activating/reobserving Horizon revealed the completed response. No screenshot of another app was used to drive an action.

## Remaining gaps and next task

No resident-worker/thread/batch/KV/SSD optimization or learned routing is implemented. Normal384-cap actual inference and new message metadata through a real **native UI** request have not been separately exercised; approval was consumed by nine backend requests. Native selector/legacy-label/persistence checks are recorded below. Actual interruption/recovery guarantees rely on preserved routine fixture regressions and prior V1.3.1 real UI evidence; no new real forced-failure test was run.

Next model experiment, after resolving the native history question below: obtain separate approval for two fixed duplicates requests at128, changing only task wording to require negative preservation and exact output format, then review correctness before latency. Investigate paired-history handling separately; only afterward consider an opt-in bounded resident server to remove repeated1.2–1.6 s probe/hash/load overhead. Study architecture-specific sparse CPU kernels/bytes-per-token before selecting any larger model. Bigger-than-RAM inference is **not ready**.

## Final native verification and unresolved recovery discrepancy

Final post-sanitization normal Rust suite passed **77/0 failed/5 ignored**; reliability-feature suite passed **79/0 failed/6 ignored** (56.98 s compilation). Formatting check passed. The final normal `check-desktop.cmd` rebuilt helpers in5.21 s and desktop in45.27 s. Delivered desktop SHA-256: **bb4e962216fa8792e5b4dca56908f996407c1e459dc968f4a9a9af6f55a6c30c**. It is a normal custom-protocol build, without the failure-injection feature. No Rust/dependency/model changes followed this build.

Used the updated [computer-use skill](C:/Users/pkuma/.codex/plugins/cache/openai-bundled/computer-use/26.1027.51404/skills/computer-use/SKILL.md), @oai/sky through node_repl. Inventory/selection/activation was scoped to Horizon; no unrelated app was controlled. The new native UI showed the default128 cap, real backend restored/unloaded, existing saved chat text, honest unknown-completion labels on old truncated messages, and all three128/256/384 options. No new Send/Run/failure action occurred. A dropdown selection click was rejected as targeting an owned WebView popup; reactivation then reported concurrent user input. We stopped further input. **Actually changing the selector was not confirmed**, and fresh real completion metadata was not exercised through the native frontend. Typed request-cap/lifecycle/persistence tests and the nine backend runs supply their separate evidence; they are not claimed as native end-to-end passes. Text observations: artifacts/v1_5-native-controls.json.

**Recovery discrepancy remains open:** the old idle desktop showed two manual chats, including the original prime response; the new desktop loaded four older saved chats from `%APPDATA%/local.horizon.desktop/state.json`. The user said no alternate launch folder/account/custom data location. Read-only checks of that Horizon folder found no state.pending, and checking only Horizon/Tauri-named Roaming/Local folders did not locate a second native state file. The old storage path/last successful save cannot now be proven. We did not overwrite AppData, import a reconstructed chat, fabricate a history pass or silently discard this issue. Original prime UI text remains at artifacts/v1_5-original-prime-native.json; accessibility text has rendering separators and is not an exact original JSON backup. Preserved old binaries/source can support a subsequent read-only investigation.

During concurrent desktop input a new empty conversation appeared. Removing **only that empty entry in an in-memory read-only comparison**, the serialized current saved state hashes to **662b5a921b0b9368a3937b069d79d79345fbc7b1b1690649ab8e85487d45e6ea**, exactly matching the pre-control-check file hash. Thus all four previously saved chats/settings/registry content were preserved; this does **not** resolve the old window's unsaved/differently sourced manual history. Neither the new empty entry nor file changes are attributed to an unobserved action. Evidence: artifacts/v1_5-history-comparison.json. No persisted file was rewritten for this comparison.

Final ordinary-user scoped process check observed **zero horizon-inference-worker/llama-server processes**, nine raw reports, and no production benchmark history file (the approved evaluation saved artifacts, not UI history). Each report independently confirms an empty owned job. The application remains open, without an agent-started model request.

Immediate next task is a scoped storage-path/save-status investigation and recovery review before more UI inference tests. No destructive recovery is authorized or needed to preserve the captured evidence. After that, prioritize instruction quality, not a larger model. V1.5's code/research/bounded backend evaluation is delivered; complete native selector/new-terminal/persistence validation is **not fully passed**.

---

# Horizon V1.4 — profiling implementation, real benchmarks deferred

31 October 2026, Asia/Calcutta. This entry is the current implementation record; earlier milestone evidence below is preserved as historical.

## Scope and actual result

The user explicitly answered **“Build profiling only; let me start benchmarks later.”** No new model inference, benchmark batch, runtime probe, model registration/hash scan, large-model experiment or real inference forced-failure test was performed. Performance/quality/resource conclusions for V1.4 await explicit user initiation through the new controls. Earlier 29.49 tok/s and V1.3.1 reliability evidence are not relabeled as V1.4 results.

Implemented real Windows resource observations, a bounded fixed-prompt benchmark runner, separate bounded history, and optional native profiling controls. Automated validation uses small supervised fixtures and read-only OS counter queries, never fake metrics claimed as model output. Existing chat persistence, mock streaming, supervisor/IPC cancellation, small memory enforcement, tree cleanup and handle tests remain passing. CPU/authenticated loopback/integrity paths remain the existing pinned backend; newly added server metadata is not newly verified against real generation.

## Exact files

New source/tests/script:

- `crates/horizon-core/src/telemetry.rs`: one cached local PDH sampler, freshness/reset handling, CPU deltas, bounded samples, explicit unsupported sensors, low-memory/page-in heuristic and five unit tests.
- `crates/horizon-core/src/benchmark.rs`: closed five/seven-case plans, fresh-context fixed CPU requests, cancellation/deadlines, exclusive reservation, metric validation, manual review labels, bounded history and seven unit tests.
- `crates/horizon-core/tests/benchmark.rs`: six normal fixture tests; two additional feature-gated full Task fixture orchestration/shutdown tests.
- `crates/horizon-core/tests/telemetry.rs`: actual harmless-fixture accounting and read-only machine-counter availability/fallback tests. Artifacts are explicitly no-model observations.
- `scripts/check-telemetry.cmd`: existing MSVC environment plus offline targeted telemetry tests, no inference.

Modified source/tests:

- `crates/horizon-core/Cargo.toml`: enable the cached windows-sys Performance API feature; no new dependency/package version.
- `crates/horizon-core/src/lib.rs`: export new modules, benchmark Windows-only.
- `crates/horizon-core/src/supervisor.rs`: per-process image/CPU/peak WS/fault/I/O and job CPU/I/O/fault accounting; 1 Hz cached resources plus explicit boundary sampling; error-list cap. Existing owned handle/job launch semantics preserved.
- `crates/horizon-core/src/worker_ipc.rs`: 128-sample telemetry ring, optional sampling and independent basic memory guard; lightweight chat report; complete-only aggregate resource observations; explicit cleanup confirmation.
- `crates/horizon-core/src/controller.rs`: single benchmark reservation, fixed adapter launch, overlap/cleanup checks, actor shutdown before releasing ownership, lightweight chat snapshot.
- `crates/horizon-core/src/inference.rs`: explicit first-output vs unknown token metrics, monotonic generation total, server finish/truncation/token counters, recorded fixed settings and distinct read-only-handle/file-attribute metadata. Normal template/weights/decoding preserved.
- `crates/horizon-core/tests/supervision.rs`: identify controlled fixture descendants rather than assume every job member is a fixture; explicit subsecond sample for owner-exit test while production accounting stays 1 Hz.
- `src-tauri/src/main.rs`: async profiling view, cached status, trusted fixed-plan start/cancel/result commands, isolated history errors, shutdown ordering and lightweight acknowledged chat bridge.
- `src/App.tsx`, `src/api.ts`: benchmark busy state and optional diagnostics control; honest unsupported/full-memory labels.
- `src/InferencePanel.tsx`, `src/styles.css`: compact profiling, expandable measurements/limits, explicit real benchmark buttons, bounded history/result display. No raw HTML, arbitrary command, endpoint or model input.

Documentation changed: `README.md`, `docs/TEST_RESULTS.md`, `docs/INFERENCE_BASELINE.md`, `docs/SUPERVISOR.md`, `docs/WORKER_IPC.md`, `docs/COMMANDS.md`. New `docs/MEMORY_ACCOUNTING.md` and `docs/BENCHMARK_V1_4.md`. Ordinary chat storage schema, approved model/runtime artifacts, dependency versions and lockfiles are unchanged. Workspace remains outside Git; there is no Git diff or commit claim.

## Commands and test evidence

Working directory: `C:\Users\pkuma\projects\HORIZON`. Inspection used `Get-Content`/`Select-Object` for required docs and Rust/UI/tests, `rg` for symbols, `Get-ChildItem`/`Get-Item`/`Get-Process` for scoped files/build processes. Existing Windows SDK winperf.h was read to verify the raw disk-counter type; Microsoft PDH/job API documentation was consulted. Edits used apply_patch and local UTF-8 file writes. No installation/download command was run.

| Command | Actual outcome |
|---|---|
| `cmd.exe /c scripts/check-core.cmd` | 73 passed, 0 failed, 4 intentionally ignored: 21 unit, 6 benchmark, 14 foundation, 2 non-model inference, 1 IPC handles, 14 supervision, 2 telemetry, 13 IPC. |
| `cmd.exe /c scripts/check-reliability-core.cmd` | 75 passed, 0 failed, 5 intentionally ignored. Includes two additional full benchmark Task tests with fixtures, not model runs. |
| `npm.cmd test` | Four checks passed, zero failures/skips: restored approved backend selection, CSP, no raw HTML/network/process renderer path, and honest mock/unavailable disclosure. |
| `npm.cmd run build` | TypeScript and Vite production build passed; 38 modules, JS 264.20 kB / gzip 81.64 kB, CSS 17.84 kB / gzip 4.41 kB; 1.09 s final frontend build. |
| `cargo fmt --all`; `cargo fmt --all --check` | Formatting applied; check executed successfully. |
| `cmd.exe /c scripts/check-telemetry.cmd` | Read-only targeted probe executed; ordinary-user counters available outside tool restrictions, explicit unavailable path inside restrictions. No inference. Later closing evidence records the final probe. |
| `cmd.exe /c scripts/check-desktop.cmd` | Earlier milestone-development helper and normal native builds passed. Final delivered build and native control observations are recorded in the closing evidence below. |

The wrappers invoke existing vcvars64.bat, offline Cargo, at most two build jobs. Reliability routine tests do not execute the ignored forced-failure/model cases. Tests skipped deliberately: approved registry, runtime probe, real smoke, real load/generation cancellation; feature mode also skips owned inference crash/reload. No new unit benchmark output was inserted into production history. Test histories live under target/test-data.

Tests cover CPU time units and zero/invalid intervals; missing/invalid sensors; counter wrap/reset/provider change; repeated/stale sample rejection; 1 Hz sampling/128 retention; threshold logic without exhausting RAM; partial/invalid runtime metadata; exact-format checks; history size/count/corrupt preservation; pre-start/user/deadline cancellation; startup failure; repeated fixture runs; reservation release; shutdown/tree cleanup; existing chat registry/mock/persistence/security behavior. A returned fixture stream without real runtime metrics is deliberately marked partial, not a successful model benchmark.

## Resource evidence and limits

The ordinary-user, no-model system-counter probe obtained real local PDH readings. Example first successful observation: 1,657,361.77 read bytes/sec, 5,708,121.84 write bytes/sec, 0.87205 ms mean read latency and 441.87 system pages input/sec; collection call 232 microseconds. These are **all-machine/all-disk activity while development tools were running**, not inference, not an SSD-only attribution, not a whole-run delta or an overhead guarantee. Restricted-tool executions correctly returned null readings/unavailable status. Fixture tests measured actual process/job CPU, WS/private commit and logical I/O, then confirmed zero active job members after cancellation. The fixture's 64 MiB job is not a model-memory result.

Existing real-job commit cap remains 2,560 MiB. Retained IPC output is 32 KiB, stderr 256 KiB, frames 64 KiB, event queue 256. Detailed sampling is about 1 Hz, at most 128 observations; one PDH reader/cache; run history 12 / 4 MiB. Job/accounting observations occur at startup/exit too. Peak memory is sampled except direct Windows peak counters. Monitoring can be paused; startup minimum RAM and critical-memory termination remain independent.

Worker private commit, working set and shared/mapped pages remain distinct. WebView2 and Windows file cache are not attributed; no unique combined physical-memory number is claimed. System disk counters include every application and every physical disk; Horizon-specific physical SSD reads/writes are unavailable. Logical I/O includes pipes/cache effects, not physical media traffic. CPU frequency/temperature and SSD temperature/health are unavailable. No thermal guarantee is claimed. See MEMORY_ACCOUNTING.md for exact definitions and safety gaps.

## Failed attempts and corrections

- Early tree test assumed exactly two job members; Windows also created owned console helpers. Updated the assertion to require both named fixture processes and still verify cleanup of all owned members. No unrelated PID is terminated.
- Owner-exit fixture completed within the new one-second accounting window; the test's instrumentation now explicitly samples that short lifecycle. Production sampling was not increased.
- A summary conversion initially mixed usize and u64 Options; corrected the explicit conversion and compiled/tests passed.
- Several shell inspection attempts used unsupported PowerShell brace expansion or a mistyped check-core-reliability.cmd filename; they failed without mutation. Used explicit paths and the actual check-reliability-core.cmd.
- Review found suite-idle publication could precede RAII release and cancellation's extra allowance was tied to the original case deadline. Idle now follows worker/reservation release; cleanup allowance is seven seconds from the cancellation request. Fixture repeat test checks availability before calling Task shutdown.
- Partial per-process accounting no longer fabricates an incomplete aggregate as a complete peak sum. Available complete observations are retained; unsupported observations remain unknown.

## Remaining verification and next step

No new real token throughput, model-load latency, CPU/physical-memory peak, SSD inference traffic, performance overhead, instruction-quality score, thermal behavior or real-inference responsiveness result is claimed. A machine-counter test cannot establish inference performance. Real pressure thresholds are unit-tested only, not stress-tested. Newly instrumented server finish/token fields await actual approved server output.

Recommended next scoped task: user starts five fixed prompts on the same 1.5B model, reviews real output/format/truncation, and compares sampled memory/CPU/I/O with the historical baseline. Prioritize instruction quality/context handling if reproducible failures appear; improve unique memory/cache accounting before considering a larger model. **Bigger-than-RAM inference is not ready.**

## Final closing evidence

After the last ownership/cancellation/aggregate corrections, normal core again passed **73/0 failed/4 ignored**, and reliability-feature core passed **75/0 failed/5 ignored**. No ignored real test was activated. Final formatting check passed. `cmd.exe /c scripts/check-desktop.cmd` rebuilt normal helpers successfully (0.76 s), then normal embedded-frontend desktop successfully (28.57 s), without the reliability feature/failure control. This executable was the one launched for profiling-only native checks.

Final `cmd.exe /c scripts/check-telemetry.cmd`, ordinary user outside tool restrictions: **2 passed, 0 failed**, 2.64 s compilation / 1.71 s tests. The new read-only measurement had source epoch 1 / sequence 2 / age 94 ms; read/write **458,670.45 / 2,629,164.53 bytes/sec**, mean read latency **1.82172 ms**, pages input/sec **0**, local collection **224 microseconds**. Raw provider totals 31,509,155,840 read / 17,181,939,712 write bytes are cumulative system counters, not benchmark deltas. Artifact `artifacts/v1_4-system-counters-no-model.json` retains that final observation. `artifacts/v1_4-fixture-telemetry-no-model.json` records actual owned fixture accounting and cancellation: 64 MiB limit, peak job commit 2,191,360 bytes, final exit 0, zero active members, no errors. It includes owned conhost accounting where present; it is not inference or desktop-memory evidence.

Native checks used the [computer-use skill](C:/Users/pkuma/.codex/plugins/cache/openai-bundled/computer-use/26.1027.30824/skills/computer-use/SKILL.md), `@oai/sky` through node_repl, scoped to the project-built Horizon window. The app opened with the restored approved real backend selected but **model unloaded**. Live machine-wide disk counters and freshness changed across observations; unavailable worker/token metrics were not fabricated. The monitoring checkbox produced the explicit paused/basic-safety-retained message; resuming restored local PDH readings. Expanded details showed 1.04 GiB model size, file readonly attribute **Not set**, separate read-only inference-handle policy, and unavailable token/frequency/temperature/health values. `Get-Item` independently confirmed 1,117,320,768 bytes and readonly attribute false; V1.4 did not change the model file/attribute or rehash the weights.

Sidebar scrolling, detail expansion, Model library, Settings open/Escape without saving, and Diagnostics hide/reopen responded while optional counters were active. An initial scroll targeted a tiny auxiliary screenshot and was rejected; refreshed the window and used the full-window screenshot. Early coordinate/accessibility clicks either missed or opened Model library instead of Settings; only the subsequently observed Settings modal counts as its pass. Immediate UI snapshots sometimes preceded the next 1 Hz poll; refreshed observations confirmed the actual toggle result. These are limited profiling-only responsiveness checks, not a latency benchmark or a new active-inference responsiveness pass. No Run, Send, registry mutation, fixture-launch or failure-injection control was activated.

Local text-only evidence: `artifacts/v1_4-native-profiling-no-inference.json`. Before/after SHA-256 of existing `%APPDATA%/local.horizon.desktop/state.json` matched exactly, **E61DEA1B4452B2E4662D28410612C872BBF0D705F6677B2F043CDC4861B18F5C**. `Test-Path` confirmed benchmark-v1_4.json does not yet exist; scoped `Get-Process horizon-inference-worker,llama-server` found zero inference processes. `artifacts/v1_4-no-inference-final.json` records all three checks; `artifacts/v1_4-chat-hash-before.json` retains the before hash. No chat content was sent elsewhere. Horizon was left open idle for later explicit user work.

All requested documentation is updated. The implementation is ready for **user-started small-model evaluation**, with its real-run metrics/parser compatibility, profiling overhead, semantic quality and physical-memory gaps explicitly unresolved. V1.4's real-model measurement acceptance criteria are deferred by the user's build-only instruction, not represented as passed.

---

# Horizon V1.3.1 — desktop reliability and recovery

Date: **31 October 2026, Asia/Calcutta**. This current record supersedes earlier reports below where native streaming/Stop/recovery are described as unverified.

## Actual outcome

Real CPU output streamed progressively in the native desktop. Diagnostics, search input and scrolling responded during active requests. Mutating chat/model/settings controls intentionally disable while busy; Settings opened and closed normally after recovery. Stop interrupted an opt-in, clearly labeled **512-token maximum** real generation and saved its partial response. Repeated observations and later requests did not change that cancelled text. Normal builds retain **128 tokens** and have no working failure-injection capability.

With explicit user approval, only owned supervised root workers were terminated. Horizon displayed an error/Response failed, confirmed zero active job processes, then reloaded the same approved model and completed new real requests without restarting the controller. Native real-chat text/backend/status survived close/reopen; the validated selected real backend was restored, with the model unloaded and ready to load on request. Existing mock chats remained labeled MOCK.

Final routine checks: **53 Rust tests passed, 0 failed, 4 intentionally ignored** in the normal build. Reliability-feature routine checks: **53 passed, 0 failed, 5 intentionally ignored**. The added registry and real abrupt-failure/full-reload tests were each explicitly executed and passed separately. Four frontend checks, TypeScript/production build, formatting and native builds passed. The ignored runtime/smoke/cancellation tests from V1.3 were not all independently rerun this turn; native cases and the new real recovery test supply this milestone's actual inference evidence.

No new model/runtime/package downloads, external inference services, GPU inference, OS changes, elevated Windows token, training or SSD caching were used. This is reliability validation of the same approved 1.5B model, not a larger-model experiment or a strict 4 GiB physical-memory result.

## Fixes and exact source files

New:

- `crates/horizon-core/src/delivery.rs`: one outstanding cumulative chat update per request, revision acknowledgement after React commit, stale/future/duplicate-ack rejection; three tests including 10,000 attempted deliveries to a frozen consumer.
- `src/backendSelection.ts`, `tests/backendSelection.test.mjs`: restore only the registered approved real model or mock; safe fallback for missing/untrusted stored selection.
- `scripts/check-reliability-core.cmd`, `scripts/check-reliability-desktop.cmd`: explicit offline feature builds; ordinary build script remains the normal delivery path.
- `scripts/observe-owned-worker.ps1`: best-effort, read-only observer of fixed Horizon-owned processes and local Windows counters. Final script contains no termination path. Its missed-lifecycle results are recorded below, not treated as product verification.

Modified:

- `crates/horizon-core/Cargo.toml`, `src-tauri/Cargo.toml`: opt-in reliability-tests feature; no new dependencies.
- `crates/horizon-core/src/lib.rs`: delivery module export.
- `crates/horizon-core/src/controller.rs`: convert only the fixed approved canonical Windows path before general local-path inspection; optional event revision; feature-selected request cap; owned-failure helper only in test feature.
- `crates/horizon-core/src/inference.rs`: compiled output limit (normal 128/test 512), small verified-file write/delete-lock regression.
- `crates/horizon-core/src/supervisor.rs`: test-feature duplicate of the existing root handle with PROCESS_TERMINATE rights; no caller PID/path API.
- `crates/horizon-core/src/worker_ipc.rs`: RAII test handle, bounded post-root-exit pipe drain, initial/final system available-memory samples. Valid completion/root-exit-0 remains successful while descendants are cleaned.
- `crates/horizon-core/tests/inference.rs`: approved baseline registration/persistence test; feature-gated actual root-failure/reload test, frozen terminal and closed-listener checks; validation uses the compiled limit.
- `src-tauri/src/main.rs`: bounded delivery credit and acknowledgement command, build-capability query and failure command that fails closed in normal builds. Terminal delivery/cleanup never waits for a UI acknowledgement.
- `src/App.tsx`, `src/api.ts`, `src/types.ts`: persisted validated backend selection, post-commit acknowledgement, test-build disclosure and clarification that generic settings do not override the fixed CPU baseline.
- `src/InferencePanel.tsx`: owned-worker failure button only when the opt-in backend capability is present; normal build hides it.
- `README.md`, `docs/WORKER_IPC.md`, `docs/SUPERVISOR.md`, `docs/SAFETY.md`, `docs/INFERENCE_BASELINE.md`, `docs/COMMANDS.md`, `docs/TEST_RESULTS.md`: usage, evidence, limits and next scope.

No dependency versions/lockfiles or existing storage schema were changed for V1.3.1. The workspace is still not initialized as a Git repository. Existing projects/chats were preserved; native test conversations and the approved model registry entry were added through the actual app.

## Native evidence and procedure

Used the computer-use skill with @oai/sky via node_repl: list_windows, get_window, activate_window, get_window_state, state-derived click/set_value/scroll/press_key, launch_app for the workspace-built executable. No unrelated app, authentication/security UI or terminal was controlled. Some screenshots were occluded by foreground activity; conclusions use refreshed Horizon accessibility state, observed app output and persisted data, not unrelated foreground content.

1. Initial native registration failed with the real error `Choose an absolute path on a local drive`. The internally canonicalized path began with the Windows extended prefix. Converted that fixed trusted path before the existing inspector, without relaxing the general network/device/reparse policy. The targeted real-model registry test then passed; native registration succeeded.
2. Submitted `Horizon reliability: write a Python function fibonacci(n) with comments and two assert tests. Return only code.` Successive observations showed a partial function, then a longer real code response. The 128-token cap truncated code; generated code was never executed or declared correct.
3. Diagnostics toggle responded during generation; scrolling and later search input updated while the request remained active. Settings was deliberately disabled while busy and reopened after recovery. No event-loop stall was observed in these interactions; a formal latency benchmark is not claimed.
4. Several 128-token Stop attempts raced normal completion, including an Escape shortcut attempt. These are **not cancellation passes**. Introduced an opt-in reliability build with a visible 512-token label, while preserving normal 128-token behavior. The native Stop button then interrupted a binary-search-tree response, displayed `Stopped · partial response saved`, and reported zero active job members. Its saved 1,334-character response remained exactly unchanged later.
5. Approved test-only failure button interrupted a real linked-list request. UI displayed `Worker exited while diagnostic pipes remained open` and `Response failed`, with zero active job members. A following square(x) request reloaded and completed real output. Earlier eight messages, cancelled text and the failure status were preserved.
6. Closed/reopened the normal build. Exact JSON equality verified all 16 messages of that test chat, including user/assistant text, IDs, backend and statuses. Native UI restored Qwen selection and real labels; normal 128-token disclosure appeared and the failure button was absent. A further normal request produced a real clamp function; search updated while that request was active.
7. Added the one-update delivery window, then repeated the native cases in a fresh `Delivery reliability:` conversation. Observed an AVL class grow through multiple committed updates while scrolling; Stop saved a 1,681-character partial response and zero workers. Injected another approved owned-root failure during a real request; UI error and zero workers were observed. A subsequent real request completed through the new terminal path.
8. That final request asked for identity(x), but the small model actually answered: `Sure, I can help you with that. Please provide me with the details of the tasks you need me to complete.` It is recorded as a successful transport/lifecycle recovery, **not a coding-quality pass**. The earlier square/clamp/fibonacci examples and all actual text are retained in test chat evidence. No quality claims are inferred from throughput.

Final saved JSON checks confirm cancelled text frozen, failure saved, and new real completion persisted. Final normal-build restart verification is recorded in the closing note below. Ordinary app state remains at %APPDATA%\local.horizon.desktop\state.json; only test-chat subsets were copied into project artifacts.

Local ignored evidence: `artifacts/native-reliability-observations.json` (timestamped accessibility observations), `native-chat-before-restart.json`, `native-chat-final-before-restart.json`, `native-cancelled-message.json`, `delivery-cancelled-message.json`, `delivery-chat-before-restart.json`, `reliability-recovery.json`, `native-observer-missed-worker.json`, `native-owned-worker-observation.json`. Existing V1.3 smoke artifacts remain historical.

## Commands and actual outcomes

Inspection used Get-Content for AGENTS, handoff/build prompt, README, current test/inference/supervisor/IPC docs and source/tests/native/UI wiring; rg for precise definitions; Get-Item/Get-Process for scoped artifact/process observations. Edits used apply_patch and explicit UTF-8 local Python/PowerShell. No installs/downloads were invoked.

| Command | Actual result |
|---|---|
| `cmd.exe /c scripts/check-core.cmd` | Final 53 passed, 0 failed, 4 ignored: 9 unit, 14 foundation, 2 non-model inference, 1 IPC handle, 14 supervision, 13 IPC. |
| `cmd.exe /c scripts/check-reliability-core.cmd` | Final same 53 passed, 0 failed, 5 ignored (includes opt-in root-failure test). Handle/fixture/persistence regressions pass with test handle enabled. |
| `cmd.exe /c scripts/check-inference.cmd baseline_registration_and_persistence -- --ignored --nocapture` | 1 passed; fixed approved model header/registry path and persisted entry verified, 0.02 s test time. |
| `cmd.exe /c scripts/check-inference.cmd --features reliability-tests owned_failure_and_full_reload -- --ignored --nocapture` | Final 1 passed in 8.52 s. Abrupt owned root exit, single error/frozen terminal, cleanup under the asserted 3 s, full model reload and real completion, old server listeners unreachable. Standard-user execution outside tool restrictions was required for TCP owner query. |
| `npm.cmd run build` | Final TS + Vite build passed: 38 modules, JS 256.16 kB / gzip 79.58 kB, CSS 17.44 kB / gzip 4.33 kB; 1.06 s. |
| `npm.cmd test` | Final 4 checks passed, 0 failed/skipped (three prior security/source checks plus selection behavior). |
| `cargo fmt --all`; `cargo fmt --all --check` | Applied and final check passed. |
| `cmd.exe /c scripts/check-reliability-desktop.cmd` | Passed opt-in helper/native builds; final delivery-window build reported 12.35 s helper / 24.36 s desktop. |
| `cmd.exe /c scripts/check-desktop.cmd` | Normal helper/native builds passed; final post-test restoration recorded in closing note. |
| `Get-FileHash -LiteralPath models\qwen2.5-coder-1.5b-instruct-q4_k_m.gguf -Algorithm SHA256` | After real tests: unchanged cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046. |
| PowerShell Parser.ParseFile on observer script | Passed syntax checks. |
| `.\scripts\observe-owned-worker.ps1 -FailOwnedWorker` (early development version) | Did not find the worker; no process killed. Returned explicit no-worker error. The final script removes termination code entirely. |
| `.\scripts\observe-owned-worker.ps1` (read-only final observer) | Captured root PID and before counters but missed the short server/listener lifecycle. No during/after interval or cleanup confirmation from this observer; not counted as a product failure/cleanup pass. |
| Explicit UTF-8 Python JSON comparisons | Passed exact 8/16-message restart/preservation checks; cancelled message freeze; later failure/recovery persistence. Final delivery chat checked separately. |
| `git status --short` | Failed: not a Git repository; no Git diff available. |

Wrappers use existing vcvars64.bat, offline Cargo and two jobs. Normal core: `cargo test --offline -j 2 -p horizon-core`. Reliability adds `--features reliability-tests`. Normal desktop builds both helpers then `cargo build --offline -j 2 -p horizon-desktop --features custom-protocol`; test desktop uses matching helper feature and `custom-protocol,reliability-tests`. Do not mix normal/test helper builds during native testing. No Windows administrator elevation was requested; outside-tool-restriction execution retained the ordinary user token.

## Failures and corrections

- Initial path validation failure fixed at the trusted baseline boundary and verified natively/through registry integration.
- First feature compile referenced an unavailable SYNCHRONIZE constant; reduced the duplicated handle to the only required right, PROCESS_TERMINATE. Final compile/tests pass.
- First real failure test under tool restrictions failed closed at TCP ownership inspection, access denied. Approved standard-user retry outside restrictions reached real inference.
- That first ordinary-user failure run exceeded 60 seconds because descendant diagnostic pipes stayed open after the root died; it was interrupted. Added 250 ms drain/cleanup. Initial fix marked the completed descendant fixture as error; preserved Completed/root-exit-0 semantics, then all existing tests passed.
- Several native clicks required screenshot coordinates/refreshed state; concurrent input interrupted some operations. The user explicitly approved a quiet window, and subsequent final native checks were executed. No blocked click is counted as successful.
- Short capped generations completed before initial Stop actions; these failures motivated the disclosed test-only cap, not a false cancellation claim.
- One normal rebuild failed to replace the running desktop executable (access denied). Closed only the idle Horizon test window and reran the build.
- Observer probes missed worker/server lifecycles. Final script is read-only and explicitly reports missing evidence; do not use it as authoritative job accounting or an SSD benchmark.

## Memory, SSD and safety evidence

Job committed-memory limit remains **2,560 MiB**, CPU threads 4, context 2,048, one model/request. Normal output limit 128; opt-in long reliability requests at most 512, still within the same frame/queue/retained-output/stderr/job/deadline guards. Available-memory preflight 3 GiB and sampled stop below 768 MiB remain intact.

Latest standalone failure/reload report (bytes):

| Measure | Forced root failure | Successful fresh reload |
|---|---:|---:|
| Initial system available | 5,756,002,304 | 5,597,405,184 |
| Minimum sampled available | 3,861,004,288 | 3,612,626,944 |
| Final sampled available | 3,854,098,432 | 5,401,411,584 |
| Peak job commit | 887,709,696 | 887,578,624 |
| Peak observed summed worker working set | 1,771,962,368 | 1,771,880,448 |
| Final active job processes | 0 | 0 |

Windows file cache/availability can recover after the final sample; immediate final available memory is not a leak verdict. Summed working sets may double-count shared pages. UI/WebView2 and system cache are outside the worker job cap. No combined physical 4 GiB enforcement claim is made.

Fresh reload measured 1,191 ms integrity/probes, 1,640 ms model loading, 328.92 ms first output, 29.63 runtime decode tokens/sec (17 tokens). A native recovery with longer history measured 1,534 ms load, 5,939 ms first output, 28.37 decode tokens/sec, 852.8 MiB commit and 1.71 GiB observed worker working set. The longer first-output delay is reported rather than substituted with the earlier 429 ms smoke number. Final delivery recovery showed 1,535 ms load and 826 ms first output; its actual response-quality limitation is recorded above.

CPU-only list-devices/module/authentication/loopback-owner checks passed in actual reload: no inference devices; ggml-base.dll, ggml.dll, ggml-cpu-haswell.dll. Model SHA remains unchanged; a small fixture verifies the exact locking mechanism denies write and deletion, without writing the real model.

The observer returned a before-only system physical disk sample (0 read bytes/sec, 317,941 write bytes/sec); earlier before-only sample was 95,269 read / 0 write. These are machine aggregates, not model-attributed SSD traffic. No valid during-inference physical byte totals, SSD temperature, CPU temperature, cold SSD throughput or file-cache attribution were obtained. Hashing warms cache. Physical SSD inference measurements remain for V1.4.

## Final closing verification

The final normal helper/native build passed (helper 1.05 s / desktop 15.08 s) after closing the test window; it excludes reliability-tests. Reopened that actual executable and verified native Qwen selection, 128-token disclosure, absent failure button, unloaded/Ready-to-load state, saved Stopped and Response failed labels. Exact JSON equality verified all six final delivery-test messages across this last restart; the cancelled message and the original eight earlier real messages remained unchanged. The normal Horizon window is left open, with no inference running. Final frontend build/test and formatting passed as listed above; no source changed afterward except documentation.

## Remaining limitations and next scoped milestone

The one-update window bounds application progressive events (plus one terminal chat event), while the worker actor keeps its existing bounded queue/output. Unit tests simulate a frozen consumer; native streaming/Stop/recovery exercise real acknowledgements. No whole-WebView memory ceiling, universal UI latency target, OS scheduling proof or deliberately frozen native renderer test is claimed.

This is lifecycle/recovery validation, not a coding-quality benchmark. The small model sometimes failed instructions, and failed/cancelled conversation context merits separate quality evaluation. Thermal/physical SSD counters and total app residency remain incomplete. Release packaging, enterprise job-policy fault injection and endurance are still future work.

**V1.4 can safely begin as short, read-only memory/SSD profiling of this same approved Qwen 1.5B CPU baseline, preferably fresh-chat prompts.** Keep existing memory pressure guards, one worker and bounded output. Do not increase model size or attempt bigger-than-RAM experiments; that requires a separately reviewed profiling result and explicit model approval.

---

# Controlled real CPU baseline — current verification record

Date: **31 October 2026, Asia/Calcutta**. This section supersedes historical V1.2/V1.1/V1 records below where they describe real inference as absent.

## Outcome and scope

Implemented a real asynchronous llama.cpp CPU worker behind the existing suspended-start Job Object and bounded JSON IPC. Approved model/runtime were downloaded locally, sizes and SHA-256 verified, and real coding output streamed in a controlled Rust integration test. Real loading and generation cancellation passed with empty job membership; mock, persistence, registry and fixture tests remain passing. No model output was executed. No GPU inference, OS/system settings, global install, training, large-model experiment or SSD caching engine was used.

The desktop UI is wired for fixed approved-model verification/registration, explicit real-versus-mock selection, asynchronous streaming, Stop, loading/error state and runtime metrics. **Native desktop responsiveness during real inference is not verified.** Real runtime forced-crash/reload, repeated full load/unload endurance and several real HTTP fault paths remain unverified. This is implemented and partially verified infrastructure, not a claim that every acceptance criterion is complete.

## Exact new and modified files

New:

- `crates/horizon-core/src/inference.rs`: validated real request, pinned hash/read-only artifact locks, runtime probes, loopback owner/auth checks, bounded HTTP/SSE, CPU module checks, cancellation, cleanup and measurements.
- `crates/horizon-core/src/bin/inference_worker.rs`: trusted supervised adapter executable.
- `crates/horizon-core/tests/inference.rs`: bounded SSE/request tests plus three explicitly invoked runtime/real-model tests.
- `src/InferencePanel.tsx`: sequential bounded diagnostic polling and honest real baseline metrics.
- `scripts/check-inference.cmd`, `scripts/download-approved-baseline.ps1`.
- `docs/llama-b12015-manifest.json`, `docs/INFERENCE_BASELINE.md`.

Modified:

- `Cargo.toml`: optimized dev integrity hashing/core so startup does not spend roughly a minute hashing in unoptimized debug code.
- `Cargo.lock`, `crates/horizon-core/Cargo.toml`: cached reqwest/sha2/rand and Windows TCP ownership bindings; no package downloads.
- `crates/horizon-core/src/lib.rs`, `backend.rs`: real module export; clarify older synchronous placeholder remains disabled.
- `crates/horizon-core/src/supervisor.rs`: separate inference executable capability and committed-memory budget; existing fixture policy retained.
- `crates/horizon-core/src/worker_ipc.rs`: real Status/Metrics, bounded input, real time/output limits, sampled memory guard, terminal report retained on shutdown.
- `crates/horizon-core/src/controller.rs`: fixed approved baseline registration, real chat tickets, shared worker gate, cancellation, bounded history and pre-launch cancellation guard.
- `crates/horizon-core/tests/foundation.rs`: regression for cancellation before real launch and persisted real message metadata.
- `src-tauri/src/main.rs`: trusted registration/start/status commands, off-handler integrity work and batched chat bridge.
- `src/api.ts`, `src/App.tsx`: model verification/selection, explicit real labels, existing chat/Stop integration and metrics panel.
- `scripts/check-desktop.cmd`: build both trusted helpers before desktop.
- `.gitignore`: project model/runtime artifacts excluded.
- `README.md`, `docs/SAFETY.md`, `docs/SUPERVISOR.md`, `docs/WORKER_IPC.md`, `docs/COMMANDS.md`, `docs/TEST_RESULTS.md`: current scope, usage and verification.

Downloaded data: approved GGUF under models; verified CPU ZIP/extraction under runtimes; optional RPC DLL moved outside active search folder. Local ignored evidence artifacts: inference-smoke.json and inference-smoke-sandbox-error.json. The workspace remains **not a Git repository**; git status cannot produce a diff and no existing projects/user chats were deleted.

## Commands and actual results

Inspection: Get-Content of project instructions/handoff, README, supervisor/IPC/test docs, Rust controller/backend/model/supervisor/IPC/fixture/tests, native commands and frontend state; rg/Get-Item/Get-ChildItem for scoped project/runtime and cached dependency inspection. Official metadata fetched from Hugging Face repository API and GitHub releases API; no indiscriminate private-directory scan.

| Command / action | Actual outcome |
|---|---|
| PowerShell approved-artifact script / `Invoke-WebRequest` | Runtime downloaded and verified. Initial Invoke-WebRequest model transfer stalled at zero and was stopped; curl streamed the approved pinned model into its .partial file instead. Both byte sizes and SHA-256 matched before final use. |
| `curl.exe -L --fail --output <approved model path>.partial <pinned official URL>` | Approved 1,117,320,768-byte model transfer completed in about 154 seconds; no model server network downloads. |
| `Get-FileHash -Algorithm SHA256`, `Expand-Archive`, `Move-Item` | Approved ZIP/model hashes verified, ZIP extracted within project; optional ggml-rpc.dll relocated out of runtime DLL search folder. No system changes. |
| Offline Cargo dependency resolution/build | Cached reqwest 0.12.28, sha2 0.10.9, rand 0.8.7 and transitive packages resolved offline. Cargo.lock updated. |
| `cargo fmt --all`; `cargo fmt --all --check` | Passed on final Rust source, including the pre-launch cancellation guard/regression. |
| `cmd.exe /c scripts/check-core.cmd` | Final **49 passed, 0 failed, 3 ignored**: 5 unit, 14 foundation, 2 inference, 1 IPC handle, 14 supervision, 13 IPC. The three intentionally ignored runtime/model tests were each explicitly executed and passed separately earlier. All original 44 tests pass. |
| `cmd.exe /c scripts/check-inference.cmd runtime_probe -- --ignored --nocapture` | Passed; no model load; runtime help/version/devices verified inside owned job. |
| `cmd.exe /c scripts/check-inference.cmd real_coding_smoke -- --ignored --nocapture` | First sandbox run failed closed at TCP ownership query (access denied); authorized standard-user retry outside tool sandbox passed. Final authoritative smoke passed in 10.31 s, 108 real generated tokens. |
| `cmd.exe /c scripts/check-inference.cmd real_cancellation_and_recovery -- --ignored --nocapture` | Passed in 13.69 s; loading cancel 40.40 ms, generation cancel 264.10 ms, repeated calls, empty job members; following runtime probe passed. |
| `npm.cmd run build` | Final frontend TypeScript + Vite build passed: 37 modules, JS 255.14 kB / gzip 79.20 kB, CSS 17.44 kB / gzip 4.33 kB; 1.04 s. |
| `npm.cmd test` | Final 3 source/security checks passed, 0 failed/skipped. Not a comprehensive browser/native interaction suite. |
| `cmd.exe /c scripts/check-desktop.cmd` | Final build passed after pre-launch guard/UI status fix: helper stage 1.09 s, native desktop stage 31.75 s. Offline, two jobs, existing MSVC environment. |
| Proposed forced-runtime-failure/reload patch and real test | **Not executed.** Automatic approval review failed due account usage limit before command execution. No abort API or that proposed test was added; no workaround was attempted. |
| PowerShell Parser.ParseFile on scripts/download-approved-baseline.ps1 | Passed after adding reproducible RPC DLL relocation; syntax-only check, no repeat download. |
| `git status --short` | Failed: workspace is not a Git repository. |

All scripts use the existing Visual Studio C++ environment. Core command is `cargo test --offline -j 2 -p horizon-core`; targeted inference adds `--test inference %*`. Desktop builds `cargo build --offline -j 2 -p horizon-core --bin horizon-fixture --bin horizon-inference-worker` then `cargo build --offline -j 2 -p horizon-desktop --features custom-protocol`. No global installation or Windows elevation occurred. Running outside the tool sandbox for the authorized real test used the ordinary user token, not administrator permissions.

## Native desktop observation

Used the computer-use skill and supported @oai/sky API via node_repl: list_windows; launch_app with the existing built project horizon-desktop.exe; get_window and get_window_state; activate_window and state-derived click on Model library. The rebuilt desktop launched, rendered the prior saved mock conversation, and showed the new Verify and register approved Qwen CPU baseline control. No existing chat was overwritten or deleted.

The first input failed with `coordinate input geometry is unavailable`; activation/screenshot refresh restored observation. Subsequent inputs were interrupted twice by `user input was detected in this window; call get_window_state before continuing`. The model dialog did open, but the model-verification click was not confirmed. Automation stopped to avoid interfering with active desktop input. The app was left open. No real generation or Stop was exercised through this native UI attempt; it is not evidence of real-inference UI responsiveness or saved real-chat recovery. No terminal or unrelated app was controlled through UI automation.

## Verified limits and measurements

The real adapter enforces 16,000 serialized input bytes / 30 messages, max 128 generated tokens, 32 KiB retained output, 64 KiB protocol/SSE line, 256 queued protocol events and 256 KiB stderr. Fixture quota/deadline/flood/tree/handle tests still execute. Real worker Job Object limit is 2,560 MiB committed memory; preflight requires 3 GiB available and sampled available below 768 MiB triggers cleanup. Actual real-limit exhaustion/pressure behavior was not deliberately stress-tested. Earlier small 24/96 MiB fixture allocation tests continue to pass; this is separate evidence from inference memory measurements.

The authoritative real smoke recorded: load **1,851 ms** (after **3,824 ms** integrity/probes), first content **428.91 ms**, prompt **112.75 tokens/sec**, decode **29.49 tokens/sec**. Peak job commit **887,820,288 bytes**, peak observed summed worker tree working set **1,772,097,536 bytes**, minimum observed system available **2,249,662,464 bytes**. Generation CPU was **24.29%** normalized to 16 logical CPUs. SSE chunk gap median/p95/max **33.11 / 37.73 / 57.95 ms**, not exact tokenizer inter-token latency.

Runtime listed no inference devices, used explicit device none / zero GPU layers, and loaded only ggml-base.dll, ggml.dll and ggml-cpu-haswell.dll backend modules. Unauthorized loopback request was rejected and listener PID matched the owned server. Final smoke root exited 0 with zero active job processes. Actual response, sources/checksums and metric caveats are preserved in INFERENCE_BASELINE.md.

Full model integrity reads warm file cache. Physical SSD traffic, temperatures, cold storage throughput, controller+WebView2+cache total residency and genuine SSD out-of-core behavior are **not measured/proven**. Summed working sets and commit are distinct; the approximately 4 GiB combined physical-memory target is **not enforced or achieved by evidence here**.

## Failures, limitations and exact next task

Early unoptimized debug hashing took roughly a minute; optimized only the relevant dev packages. Initial JSX edit/build errors were corrected; final frontend build passes. The first real sandbox run failed safely (Windows access denied) and preserved evidence; the standard-user retry passed. Runtime emitted a token-type metadata warning for `</s>`; no model bytes changed. The optional RPC backend was disabled before inference to restrict runtime backend loading.

New automated non-model tests cover bounded SSE, request roles/size, corrupt small hash fixture, hash cancellation, and cancellation-before-launch/persistence. Existing fixture tests cover malformed/oversized output, queues/slow consumer, stderr/output quota, cancellation races, forced cleanup, crash, shutdown/restart, descendants and handles. Those are not claims that every analogous real HTTP/runtime fault was exercised.

Remaining safety gaps: native real-stream/Stop responsiveness and saved real-chat desktop recovery; real-runtime forced crash/reload; repeated complete model load/unload endurance; corrupt/incompatible tensor-level GGUF and real HTTP timeout/flood injection; whole-application memory/physical disk accounting; release sidecar packaging. Model/runtime paths are pinned to this development checkout. Loopback authentication does not isolate secrets from a malicious process under the same user. Existing supervisor is a lifecycle/resource boundary, not a hostile-code sandbox. No claim of hard UI latency or globally bounded WebView event delivery is made.

**Exact next step:** verify the built desktop interactively with the already approved Qwen model (register, real request, diagnostics, Stop, app restart/history), then implement and execute deterministic owned-runtime failure/timeout/reload integration tests. Keep max 128 tokens and CPU-only limits. Do not advance to larger models or bigger-than-RAM experiments yet.

---

# Horizon V1.2 — bounded asynchronous fixture IPC

Date: **30 October 2026, Asia/Calcutta**. This is the current milestone record; earlier V1.1/V1 reports below remain historical.

## Actual outcome

Implemented versioned newline-delimited JSON over restricted stdin/stdout pipes, separate stderr capture, bounded background readers/actor, quotas and deadlines, cooperative cancellation with job-wide fallback, cleanup/restart, and a labeled native diagnostic panel. Mock chat remains separate. **44 Rust tests passed, 0 failed, 0 skipped in the final run. Three frontend source/security checks passed. TypeScript/frontend production and native desktop builds passed.** No model inference, dependencies/network fetches, elevated execution, OS settings or SSD engine work occurred.

## Exact changed files

New:

- `crates/horizon-core/src/worker_ipc.rs`
- `crates/horizon-core/tests/worker_ipc.rs`
- `crates/horizon-core/tests/ipc_handles.rs`
- `src/FixturePanel.tsx`
- `scripts/check-ipc.cmd`
- `scripts/check-ipc-handles.cmd`
- `docs/WORKER_IPC.md`

Modified:

- `crates/horizon-core/Cargo.toml`: enabled cached windows-sys Pipes bindings; no dependency downloaded.
- `crates/horizon-core/src/lib.rs`: Windows IPC module export.
- `crates/horizon-core/src/supervisor.rs`: optional restricted stdio handle list and IPC scenario launch; existing suspended/job assignment path retained.
- `crates/horizon-core/src/controller.rs`: IPC ownership, one-fixture gate shared with legacy tests, status/cancel and shutdown cleanup.
- `crates/horizon-core/src/bin/fixture.rs`: finite structured/failure/flood/tree scenarios.
- `src-tauri/src/main.rs`: fixed-scenario start, status and ID-checked cancellation commands, dispatched on blocking task pool.
- `src/App.tsx`, `src/styles.css`: fixture panel in diagnostics and bounded output presentation.
- `scripts/check-desktop.cmd`: build fixture before desktop, colocating approved debug binaries.
- `README.md`, `docs/SUPERVISOR.md`, `docs/TEST_RESULTS.md`, `docs/COMMANDS.md`: current usage, architecture, verification and limitations.

`Cargo.lock` was not changed by enabling a feature on an already cached dependency. Existing model/chat domain schema, backend implementation and original project instructions were preserved. No user chats were deleted; native diagnostic runs do not enter the chat repository.

## Commands and actual outcomes

Inspection used Get-Content (raw or selected sections) for AGENTS.md, README.md, SUPERVISOR.md, TEST_RESULTS.md, supervisor/controller/fixture modules, existing tests, frontend state/commands, native wiring and manifests; rg/Get-Item inspected edited APIs/artifacts. Local Python/apply_patch edits and Set-Content created sources. No installer or network command ran.

| Command | Actual result |
|---|---|
| `cargo fmt --all` | Applied Rust formatting after edits. |
| `cargo fmt --all --check` | Passed after final Rust source changes. |
| `cmd.exe /c scripts\check-core.cmd` | Final **44 passed**, 0 failed/skipped: 3 unit, 13 foundation, 1 IPC handle, 14 supervisor, 13 IPC integration tests. Durations: 0.16 / 1.84 / 0.46 / 3.08 / 1.90 seconds respectively. Fixture/doc harnesses contained zero tests and succeeded. |
| `cmd.exe /c scripts\check-ipc.cmd` | Targeted IPC run after normal-exit fix: 12 passed, 0 failed. Later controller integration expanded this target to 13, all passing in final full run. |
| `cmd.exe /c scripts\check-ipc-handles.cmd` | Passed; eight sessions after runtime warmup left handle count **66 -> 66**. Final full run also passed this check. |
| `npm.cmd run build` | Passed TypeScript and Vite production build: **36 modules**, JS 251.71 kB / gzip 78.28 kB, CSS 17.44 kB / gzip 4.33 kB; Vite reported 1.03 s. |
| `npm.cmd test` | **3 passed**, 0 failed/skipped. Source checks, not a complete browser test suite. |
| `npm.cmd run typecheck` | Separately passed on final frontend source. |
| `cmd.exe /c scripts\check-desktop.cmd` | Passed with updated script building the fixture first. Last runtime-code build reported **23.66 s** for desktop; all source changes after that were test-only and documentation. Builds used existing MSVC, offline Cargo, two jobs. |

The scripts contain the exact Cargo commands: `cargo test --offline -j 2 -p horizon-core`; focused scripts add `--test worker_ipc %*` or `--test ipc_handles -- --nocapture`. Desktop script runs `cargo build --offline -j 2 -p horizon-core --bin horizon-fixture` and `cargo build --offline -j 2 -p horizon-desktop --features custom-protocol` after existing vcvars64.bat setup. Builds/tests were repeated after actual edits/failures; no long stress test was run.

### Failures corrected during this milestone

- Initial IPC test suite: 11 pass / 1 fail. Normal completion was marked forced because Windows job membership briefly lagged the root process exit signal. Added a bounded 50 ms settling check, and stderr EOF draining before normal finalization. Targeted suite then passed.
- A Python edit attempted to read existing App.tsx with the Windows default encoding and failed; switched to explicit UTF-8. No truncated file was written by that failed read.
- A later local editing variable error replaced worker_ipc.rs with fixture source and caused compilation failures. Restored the IPC module, reran all checks, and verified the final passing source. This was an editing failure, not worker-driven behavior.
- The first cold-process IPC handle test measured 66 -> 72 and failed. Added explicit thread/channel runtime warmup before assessing repeated-session ownership. Eight subsequent sessions measured 66 -> 66; the final test passes. This is a bounded leak regression check, not an exhaustive OS handle audit.
- Some native input actions required refreshed observations or scrolling; initial select set_value did not change the scenario. Keyboard selection was observed to select cooperative. Cancellation clicks raced with normal completion and are not counted as verified native cancellation.

## Tests actually executed

Original V1.1: all **28** retained tests pass, including chat persistence, registry, mock streaming, allocation refusal, assignment failure, nested/descendant cleanup and old handle checks.

New **16** tests cover:

- Bounded parsing, version rejection, malformed JSON and endless/oversized lines; ID association and ordered output.
- Normal completion and slow snapshot consumer; duplicate/late completion leaves one terminal state; invalid, wrong-ID, oversized and abrupt-exit fixtures fail safely.
- Output/stderr quota enforcement with **8 KiB test quotas**; parser's **64 KiB** bound; configured upper limits reject out-of-range values. Default 2 MiB/256 KiB retention caps are enforced in code but were not separately filled to exact boundaries in the automated quota test.
- Queue capacity (two-item unit test and one-item finite-flood integration test); full queue fails safely instead of unbounded growth.
- Handshake, idle and overall deadlines using 100–150 ms test settings; forced termination when cancellation is ignored; cooperative acknowledgement and exit.
- Repeated cancel, cancellation/output races, immutable terminal output, one terminal publication, and clean restart after failure.
- Normal completion with a live descendant cleans the entire job; early/broken pipe and abrupt worker exit produce errors.
- Shutdown reaps a hanging worker; pipe/thread handles are released across repeated sessions.
- An empty pipe with its write end still open can stop its reader using the explicit stop flag, without relying on worker death to unblock ReadFile.
- Controller restricts concurrent fixture launches across IPC/legacy APIs while a complete real MockBackend stream is generated and persisted/reopened unchanged.

The finite flood fixture emits at most 10,000 small chunks. Excessive output attempts at most about 2.4 MiB, and stderr at most 320 KiB; the supervisor can kill them sooner. No gigabyte output, real model allocation or GPU computation occurred.

## Native desktop observations and responsiveness scope

Launched the built Horizon executable using the installed computer-use skill. Native accessibility and one screenshot confirmed the labeled fixture panel, existing saved mock chat, scenario selector, start/cancel controls and resource fields. A cooperative fixture progressively reached 218 chunks in one observation and completed at 300 chunks with **worker exit code 0**. A further run displayed streaming state and a dialog close control about **4.55 seconds after Start**, demonstrating interactive UI behavior during a roughly six-second fixture stream. This elapsed time includes test orchestration; it is not an input-latency benchmark or performance guarantee.

Cancellation attempts in native automation reached an already completed request, so **native cancellation timing was not verified**. Automated IPC cancellation/grace/termination tests passed. Hang-mode UI interaction, shutdown during a native live request, minimum-size/light-theme layouts and comprehensive accessibility/performance testing were not performed. The native observations preceded a final core reader-stop refinement; final core tests and native compilation cover that refinement, while frontend/native command wiring remained the same.

Closed only the Horizon test window through Alt+F4 after native verification; list_windows confirmed its graceful exit. No unrelated application was acted on and no OS process enumeration/termination command was needed. The desktop build was then completed. No diagnostic worker is intentionally left running.

## Current guarantees and limitations

Version 1 supports WorkerReady, Request, OutputChunk, Completed, Error, CancelRequest and optional CancelAcknowledged. stdout framing is independent of stderr. Fixed limits are 64 KiB frame, 2 MiB retained output, 256 KiB retained stderr, 256 queued items and one active platform fixture. Default deadlines are 2 s handshake, 2 s idle, 8 s overall and 250 ms cancellation grace; job cleanup retains its five-second confirmation deadline. PeekNamedPipe plus a stop flag avoids blocked reader joins on an empty pipe even if termination reports an error. Detailed wire schema and memory scope are in WORKER_IPC.md.

**Deviation:** frontend uses sequential 250 ms snapshot polling rather than per-chunk Tauri events. This batches presentation and removes an unbounded WebView event backlog. No terminal event emitter exists; one actor publishes one terminal report. Only a fixed scenario enum can be launched; executable path is the approved sibling horizon-fixture.exe, with no renderer arguments or request payload. A missing binary errors visibly; there is no automatic download or compilation.

Job memory limits remain **committed-memory limits**, not total resident physical RAM. The approximately 4 GiB combined Horizon objective is still unenforced/unproven. Reader queue payloads may occupy up to about 16 MiB at worst, in addition to bounded output/stderr/snapshots. The job does not include WebView2/controller/file cache. Executable approval is not signing; hostile same-user actors, all Windows policy variants, OS resource-exhaustion/thread-creation faults and failed-termination fault injection were not exhaustively tested. Release installer/sidecar packaging and a generalized multi-request writer protocol remain unimplemented. This interface is infrastructure, not a verified llama.cpp adapter.

**Recommended next scoped milestone:** connect an explicitly approved small CPU-only inference worker behind this supervised protocol, first verifying binary/backend CPU configuration and adapter framing/cancellation. This is a recommendation only: no model loading/download or permission to run inference is inferred or requested in this task.

---

# Windows process supervisor milestone � 30 October 2026



This section is the current milestone record. The earlier foundation report below is preserved as historical evidence; its binary hash and statements that Job Objects were unimplemented describe that earlier build.



## Actual outcome



Implemented a Windows Job Object supervisor, harmless fixture executable and trusted Rust controller integration. Final executed results: **28 Rust tests passed (1 supervisor unit test + 14 supervisor integration tests + 13 existing foundation tests), 0 failed, 0 skipped**. **Three frontend source checks passed**. Frontend production build/typecheck and native desktop build passed. No real inference, UI launch capability, package installation, network fetch, elevated privilege, OS tuning or unrelated process termination was performed.



## Exact files for this milestone



New: `crates/horizon-core/src/supervisor.rs`, `crates/horizon-core/src/bin/fixture.rs`, `crates/horizon-core/tests/supervision.rs`, `scripts/check-supervisor.cmd`, `docs/SUPERVISOR.md`.



Modified: `crates/horizon-core/Cargo.toml` (cached windows-sys features and fixture binary), `Cargo.lock`, `crates/horizon-core/src/lib.rs`, `crates/horizon-core/src/controller.rs`, `README.md`, `docs/ARCHITECTURE.md`, `docs/SAFETY.md`, `docs/TEST_RESULTS.md`, `docs/COMMANDS.md`. No frontend or Tauri command code changed. Existing persistence schema and mock backend are unchanged.



## Commands executed and actual results



- Read-only inspection: `Get-Content -Raw` on AGENTS.md, README.md, docs/TEST_RESULTS.md, controller.rs, backend.rs, main.rs, Cargo manifests, lib.rs and foundation.rs; targeted `Get-Content`/`rg`/`Select-String` for cached Windows API definitions and edited supervisor code; `Get-Content -Raw .cargo/config.toml`. `git status --short` confirmed this is still not a Git repository.

- `cargo fmt --all`: applied Rust formatting. `cargo fmt --all --check`: final check recorded below.

- Initial `cmd.exe /c scripts/check-core.cmd`: failed command parsing because the forward slash path was interpreted by cmd. Corrected to the existing backslash convention.

- `cmd.exe /c scripts\check-core.cmd`: initial compilation failed on Windows symbols imported from the wrong module/feature gates. Fixed to Diagnostics::Debug and enabled the cached Kernel feature required for RaiseFailFastException. No package installation was involved.

- First compiled suite: existing 13 tests passed; supervisor integration suite had 9 pass / 3 fail. The real failure was an overstrict assertion that Windows peak commit could never exceed the configured cap; two subsequent tests encountered the test serialization mutex poison. Corrected the memory test to verify allocation refusal against a successful higher-limit control, and made serialization recover from poison.

- `cmd.exe /c scripts\check-supervisor.cmd`: 12 integration tests passed at that intermediate point, printing memory observations. Two further tests were added for OS owner-exit cleanup and independent job isolation.

- Final `cmd.exe /c scripts\check-core.cmd`: **1 unit + 13 foundation + 14 supervision tests passed**, 0 failures/skips. Final durations: 0.12 s supervisor unit, 1.82 s foundation, 3.17 s supervisor integration. Zero-test fixture/doc-test harnesses also succeeded.

- `npm.cmd run build`: passed TypeScript check and Vite production build, 35 modules; unchanged frontend bundle 248.74 kB JS, 17.17 kB CSS. Vite reported 1.63 s.

- `npm.cmd test`: **3 passed, 0 failed, 0 skipped** (118.6 ms). These remain source-level checks, not UI automation.

- `cmd.exe /c scripts\check-desktop.cmd`: final offline native build passed, 49.60 s. Uses the existing MSVC environment, two jobs, and no download.



Commands were rerun only after relevant fixes/changes or to capture the actual memory observation. Python local file edits and apply_patch created/updated the files above. No new dependency sources were downloaded. `windows-sys` 0.61.2 was already cached and used transitively by Tauri; it is now an explicit core dependency.



## Behaviors verified



1. Successful suspended launch/assignment/resume and exit code 0.

2. Controlled failure exit 7 and real fail-fast crash classification.

3. Graceful event-based cancellation, cancellation flag and exit reporting.

4. Ignored cancellation escalates to job-wide forced termination after a 50 ms test grace period.

5. Small job commit enforcement: fixture attempts at most **48 MiB** in 1 MiB VirtualAlloc blocks. At a **24 MiB** job cap, VirtualAlloc refused an allocation and fixture exited **42**. The same bounded workload succeeded with exit **0** at **96 MiB**. No gigabyte-scale allocation/stress was run.

6. Observed peak at the small cap: **25,178,112 bytes**, configured cap **25,165,824 bytes**. Windows peak accounting can include an attempted/rejected charge. This is evidence of allocation refusal, not a strict reported peak or physical-RAM ceiling.

7. Parent/descendant job membership and whole-tree termination; an independently supervised second job remains running when the first job is terminated.

8. Invalid/missing executable and CreateProcess startup failure.

9. Job assignment failure from a zero-process-limit job: the suspended worker was terminated and waited successfully before any fixture user code could execute. Error includes parent membership, original assignment error and cleanup outcome.

10. Supervisor Drop and controller shutdown cleanup. A separate owning fixture exits via process::exit (bypassing Rust destructors); the OS closes the final inner job handle and cleans its worker. This also exercises nested jobs on this Windows environment.

11. Handle ownership: twelve repeated successful launch/exit/drop cycles leave process handle count within one of baseline. All owned Windows handles use RAII; no job handle is inherited.

12. Process working set, private bytes and supported job commit are separately sampled. Unsupported/racy readings are optional; current job PID list is bounded by the enforced four-process limit.

13. Existing chat, persistence, model registry and deterministic streaming tests still pass. A new controller test runs a fixture while creating/completing a mock request, then verifies fixture cleanup on shutdown.



## Integration, limits and remaining gaps



The controller owns the supervisor through a separate mutex and exposes trusted Rust-only fixture launch/report/cancel methods. No UI command accepts executables, arguments or PIDs; only explicitly approved fixture paths and enum modes can be launched through this milestone API. Approval is a trusted caller decision, not a binary authenticity check. No breakaway flag is set, handles are non-inheritable, and no shell or priority adjustment is used. Setup failures never fall back to an unsupervised worker.



Windows nested-job restrictions vary by host/sandbox policy. This machine passed nested owner-exit tests and deterministic assignment rejection, but all possible enterprise policies were not tested. Commit limits restrict a job's commit allocations, **not physical working-set residency, WebView2, total Horizon memory or system file cache**. The approximately 4 GiB Horizon research objective remains unproven and unenforced as a combined physical footprint. Query class 28 may be unsupported on other Windows versions; unavailable values remain None. Process memory can disappear during sampling.



Drop cleanup is best effort and cannot report an error. Explicit termination confirms root exit plus empty job membership within a five-second deadline and returns an error on timeout. The fixture event protocol is not a llama.cpp protocol. There is no hostile-worker security sandbox, executable signing/hash policy, bounded worker IPC, CPU governor, completion-port notification service, or real model adapter. Named cancellation events use process/counter names; same-user tampering is outside this fixture boundary. Crash behavior remains subject to the machine's existing Windows Error Reporting policy; no OS policy was changed.



**UI responsiveness:** not verified end to end during worker execution in this milestone. There is no fixture UI launch endpoint. The core coexistence test passed, and the unchanged frontend/native app built successfully. Blocking supervisor wait/cancel operations must remain on background tasks if later exposed via Tauri. The application was not foreground-automated or relaunched in this milestone.



**Next scoped milestone:** implement a bounded fixture IPC protocol and asynchronous controller adapter, with cancellation/deadline/output-quota tests. Keep real inference disabled until that protocol and its integration are verified. No permission to connect a real LLM is requested or implied here.



---



# Horizon V1 foundation — actual verification



Date: **30 October 2026 (Asia/Calcutta)**. Workspace: `C:\Users\pkuma\projects\HORIZON`.



## Outcome



**Built and launched a native Windows Tauri desktop application.** The frontend typecheck/bundle, native build, 13 Rust integration tests and 3 Node source-level checks pass. A completed, visibly labeled mock conversation was observed in the native UI, confirmed in the local JSON store, and observed again after a cold relaunch of the final executable. No language model ran.



The three original project instruction files were read and preserved. The directory initially contained no code and was not a Git repository. No unrelated project was changed. No Git commit or repository initialization was performed.



## Environment observed



| Item | Actual observation |

|---|---|

| OS via Node | win32, release 10.0.26300 |

| CPU via Node | AMD Ryzen 7 6800HS with Radeon Graphics, 16 logical CPUs |

| Total physical memory via Node | 16,354,062,336 bytes (about 15.23 GiB) |

| Available memory during discovery | About 2.2–2.4 GiB; a later post-build observation was 2.88 GiB. These are snapshots, not workload safety guarantees. |

| Node / npm | v24.18.0 / 12.2.0 |

| Rust / Cargo | rustc 1.97.1 / cargo 1.97.1 |

| MSVC | Visual Studio 18 Community, MSVC 14.51.36231; compiler tools initially absent from shell PATH but present on disk |

| WebView2 | Installed application directory 156.0.4314.56 |

| Rust dependencies | Existing registry cache; Cargo resolved/builds ran with `--offline` |

| Frontend dependencies | 25 project-local packages installed after explicit user approval, with scripts/audit/funding requests disabled |

| llama.cpp | No `llama-cli` or `llama-server` executable found on PATH; no wider model/executable scan or launch attempted |

| CIM hardware queries | Denied by environment; Node and the implemented Windows APIs supplied supported observations instead |



Resolved frontend top-level versions: React/react-dom 19.3.1, TypeScript 5.9.3, Vite 7.3.7, Tauri JS API/CLI 2.12.4, dialog JS plugin 2.8.4, React type definitions 19.3.0. Native Tauri 2.11.5, tauri-build 2.6.3 and dialog plugin 2.7.2 were available offline. Exact dependency graphs are in `package-lock.json` and `Cargo.lock`.



## Commands and outcomes



Commands below ran from the project root unless indicated otherwise. Read-only discovery commands and native UI calls are detailed further in `docs/COMMANDS.md`. Source changes used `apply_patch` and small local file-formatting/edit commands.



| Actual command | Result |

|---|---|

| `npm.cmd install --ignore-scripts --no-audit --no-fund --cache .npm-cache` | Initial restricted attempt hit repeated `ENOTFOUND` for registry.npmjs.org; stopped with Ctrl+C. No successful install claimed. |

| `npm.cmd install --ignore-scripts --no-audit --no-fund --cache .npm-cache --fetch-retries=0 --fetch-timeout=30000` | Approved network retry succeeded: **added 25 packages in 15s**. |

| `npm.cmd list --depth=0` | Succeeded; versions recorded above. |

| `npm.cmd run build` | Passed, including `tsc --noEmit`; final bundle 35 transformed modules, 248.74 kB JS / 77.42 kB gzip, 17.17 kB CSS / 4.27 kB gzip. Final recorded run: 1.14 s Vite build. These are bundle sizes, not app RAM. |

| `npm.cmd run typecheck` | Passed separately on final frontend source. |

| `npm.cmd test` | **3 passed, 0 failed.** CSP, source restrictions and disclosure checks only; not a browser end-to-end test suite. |

| `cmd.exe /c scripts\check-core.cmd` | Final: **13 passed, 0 failed**, 1.83 s test execution. Script initializes the existing MSVC environment and runs `cargo test --offline -j 2 -p horizon-core`. |

| `cargo fmt --all` | Applied standard Rust formatting. |

| `cargo fmt --all --check` | Passed after final Rust edits. |

| `cargo metadata --offline --no-deps --format-version 1` | Passed after adding project-local offline/two-job Cargo defaults. |

| `python scripts\make-icon.py` | Generated the local code-native PNG/ICO resources with the Python standard library; no downloaded artwork/packages. |

| `cmd.exe /c scripts\check-desktop.cmd` | Final: **passed**, 19.87 s incremental build. Runs `cargo build --offline -j 2 -p horizon-desktop --features custom-protocol` inside the existing MSVC environment. |

| `Get-FileHash target\debug\horizon-desktop.exe -Algorithm SHA256` | Final SHA-256: `DD0B9E643336EA970313A5EC0DD5748CDC3B5AAE4DEC545E45B39AB72A305C17`. |



Final executable: `target\debug\horizon-desktop.exe`, **12,828,672 bytes**, debug/unoptimized build with production frontend embedded. It is directly runnable and does not require a Vite server. Release packaging/installer/signing were not attempted.



### Failures encountered and resolved



1. A direct quoted `cmd.exe` invocation of `vcvars64.bat` failed shell parsing before compilation. Explicit `.cmd` wrappers fixed this.

2. First Rust run: **9 passed, 1 failed**. The test fixture passed a Windows canonical `\\?\` path, intentionally rejected by the inspector. The fixture was changed to a normal absolute local path. Re-run: 10/10; final expanded suite: 13/13.

3. First desktop compile failed because `src-tauri/icons/icon.ico` was absent. Added deterministic icon sources/generator and rebuilt successfully.

4. An incremental rebuild could not replace the running test executable (`Access is denied`, Windows file lock). The completed demo was confirmed saved, then only the process matching this workspace's executable was stopped through the approval system. Rebuild succeeded. The final binary was relaunched in the background and its saved conversation verified read-only.

5. Foreground UI automation was interrupted by concurrent desktop input. A screenshot later showed another foreground app despite Horizon accessibility text; it was not used to infer Horizon layout or saved as project evidence. Further input automation was paused. No unrelated app was acted on.



## Test coverage



Rust integration tests in `crates/horizon-core/tests/foundation.rs`:



- Session create, rename, save, reopen and delete round trip.

- One active generation; stale cancel/finalization rejected; real-model requests rejected; deletion/settings blocked during generation.

- Condition-variable cancellation wakes a live mock stream in under the test's 500 ms bound and returns partial output. This is a test assertion, not a production latency benchmark.

- Exact deterministic mock response; load/unload/shutdown behavior; no inference timing metrics.

- Missing/relative/network/wrong-extension model paths and malformed/truncated header rejection; plausible header remains Unknown; original file unchanged.

- Pending response recovers as interrupted; corrupt JSON is preserved.

- Settings/prompt/profile limits and failed-save rollback.

- llama.cpp load/generate fail closed.

- Supported Windows memory API values are nonzero; unsupported sensors/process-tree values remain absent.

- Registry persists Unknown metadata, rejects duplicate paths, removes only metadata, and leaves fixture bytes unchanged.

- Shutdown signals cancellation and terminal partial output persists as cancelled.

- Unsupported schema and a 16 MiB + 1 byte state fixture are rejected. The test fixture is cleaned up; this is not a model checkpoint.



Node tests inspect production CSP, absence of raw HTML/eval/network/process-execution code in the renderer, and visible mock/advisory-memory disclosures. These limited source checks are not a vulnerability audit or a substitute for runtime UI tests.



### Native desktop observations



- Initial cold launch succeeded; native accessibility tree exposed labeled controls for chat, model selection, Quick/Deep, diagnostics, library and settings.

- Initial dark UI was visually inspected. A welcome-screen auto-scroll issue was corrected; final UI source compiles. Narrow/light layouts and the corrected empty-screen position were not visually rechecked.

- A scripted prompt produced a completed mock answer, a TypeScript code block with Copy code control, timestamps, explicit MOCK label and Ready status.

- A native snapshot showed controller working set **33.9 MiB**, private bytes **6.2 MiB**, and system available memory **2.63 GiB**. These time-varying controller-only readings exclude WebView2 and file cache. No total Horizon memory claim follows.

- Actual `%APPDATA%\local.horizon.desktop\state.json` contained the completed demo, profile/status metadata and settings.

- After rebuilding/relaunching the final executable, its accessibility tree again showed the saved conversation, code-copy control, Demo complete and Ready status. This verifies native persistence across process restart.

- Native Stop/Escape, rename/delete confirmation, clipboard behavior, native file-picker interaction, settings/theme changes and resizing were **not fully exercised through UI automation**. Core cancellation, persistence, validation and registry behavior were tested as described above. Do not interpret untested UI controls as end-to-end verified.



## Implemented versus scaffold



| Feature | State |

|---|---|

| Tauri/React/TypeScript/Rust desktop shell | Built and launched |

| Deterministic mock streaming | Implemented; native completed response observed |

| Cancellation | Implemented; live backend cancellation test passes; native Stop button not fully tested |

| Local sessions/settings/registry | JSON repository implemented; native chat restart verified; Rust CRUD/registry tests pass |

| GGUF import inspection | Read-only 24-byte header inspection implemented/tested; architecture/tensors/tokenizer/hash/license remain unknown |

| Controller memory/system memory | Windows APIs implemented/tested; values observed in native UI |

| Real llama.cpp inference | **Disabled scaffold**; no binary loaded or invoked |

| Real worker process supervision / Job Objects | **Design only**, not implemented or tested |

| ~4 GiB combined footprint | **Research target only**, not enforced or demonstrated |

| CPU utilization / temperatures / physical SSD I/O / full process tree | Unavailable |

| Quick/Deep/thread/context/output settings | Persisted bounded configuration; no model effect in mock mode |

| SQLite / model metadata parser / checksum / KV cache | Not implemented |

| SSD engine / training / model benchmarks / cloud | Not implemented or run |



## Exact file inventory



New source/config/documentation files (relative to the workspace):



```text

.gitignore

.cargo/config.toml

Cargo.toml

Cargo.lock

package.json

package-lock.json

index.html

tsconfig.json

vite.config.ts

README.md

src/main.tsx

src/App.tsx

src/api.ts

src/components.tsx

src/styles.css

src/types.ts

src-tauri/Cargo.toml

src-tauri/build.rs

src-tauri/tauri.conf.json

src-tauri/capabilities/main.json

src-tauri/src/main.rs

src-tauri/icons/horizon.svg

src-tauri/icons/icon.png

src-tauri/icons/icon.ico

crates/horizon-core/Cargo.toml

crates/horizon-core/src/lib.rs

crates/horizon-core/src/domain.rs

crates/horizon-core/src/repository.rs

crates/horizon-core/src/controller.rs

crates/horizon-core/src/backend.rs

crates/horizon-core/src/model.rs

crates/horizon-core/src/diagnostics.rs

crates/horizon-core/tests/foundation.rs

tests/security.test.mjs

scripts/check-core.cmd

scripts/check-desktop.cmd

scripts/make-icon.py

docs/ARCHITECTURE.md

docs/SAFETY.md

docs/RESEARCH_BOUNDARY.md

docs/TEST_RESULTS.md

docs/COMMANDS.md

```



Generated/ignored outputs: `node_modules/`, `.npm-cache/`, `target/`, `dist/`, `src-tauri/gen/`. Runtime created the Horizon-specific AppData directory, `instance.lock`, and `state.json`; a completed scripted demo conversation is retained there for reopening. No model/checkpoint files were added. Original `AGENTS.md`, `PROJECT_HORIZON_MASTER_HANDOFF.md` and `CODEX_FIRST_BUILD_PROMPT.md` were not edited.



## Limitations and single next task



Startup/storage errors disable controller operations and preserve data; manual recovery is documented. The persistence file is unencrypted. Current state writes occur at prompt acceptance and completion/cancellation, so a hard kill may lose the in-flight partial text. The code includes a Windows single-instance lock, but its concurrent-launch error path has not been tested end to end. The scripts reference the installed Visual Studio path and would need adjustment on another machine. No release installer or full accessibility audit exists. No package vulnerability audit was performed.



**Next scoped task:** Implement a Windows Job Object worker supervisor and automated tests using only tiny, harmless fixture processes (normal exit, cancellation, timeout, crash, child cleanup). Keep llama.cpp inference disabled and do not download a model or begin Phase 2. Real CPU inference needs separate binary/backend verification and explicit approval for a short selected small-model test after that supervisor is verified.

# V2.0A-R — Layer-aware native runner recovery (2026-11-09)

## Outcome

**BLOCKED — no executable 16-layer runner.** The exact pinned OLMoE graph and the isolated layer-aware provider call seam compile as C++ objects, but the locally verified source closure does not provide a complete linkable llama.cpp runtime or a test harness that can safely instantiate and execute the complete model graph. No model weights or network requests were used. No native output, logits, or synthetic token were produced.

## Commands and results

| Command | Result |
|---|---|
| `python -B scripts/prepare_v2_0a_r.py` | Passed; prepared isolated copies from local source pin `a34de8618b25dfc32ee43749db47d767a9f0a25d`, recorded original and patched hashes, no model weights read. |
| `cl /nologo /std:c++17 /EHsc /MD /c artifacts\v2_0a_r\native\source\llama-graph.cpp ...` | Passed; patched full graph translation unit compiled to 1,915,990-byte object. One C4244 conversion warning in pinned graph code. |
| `cl /nologo /std:c++17 /EHsc /MD /c artifacts\v2_0a_r\native\source\models\olmoe.cpp ...` | Passed; pinned OLMoE graph builder compiled to 61,402-byte object. |
| `python -B scripts/test_v2_0a_r_native_seam.py` | 4 source-wiring tests passed. These validate layer-index plumbing and pinned graph structure; they do not execute a graph. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | 120 library tests and 14 cache integration tests passed; 134 total. Existing native seam/parity tests only; no new 16-layer runtime. |
| `cargo test --offline -p horizon-core` | 84 passed, 0 failed, 7 ignored. |
| `cargo fmt --all -- --check` | Passed. |
| `npm test -- --run` | 6 passed, 0 failed. |
| `npm run build` | Passed; TypeScript check and Vite production build. |
| `python -B scripts/test_code_verification_static.py` | 6 trusted evaluator tests passed; generated code was not executed. |
| Protected-file SHA-256 comparison against `artifacts/v1_9_5f/protected-before.json` | 703 entries checked, 0 mismatches. |

## Measured elapsed time

| Phase | Wall time |
|---|---:|
| Patched graph plus OLMoE object compilation | 5.96 s for the final combined compile command. |
| Cache prototype tests | 24.04 s test execution as reported by Cargo; command also waited for the shared package lock during parallel startup. |
| Core tests | Approximately 11 s command wall time including Cargo startup; individual Rust suite durations are recorded in `artifacts/v2_0a_r/core-tests.log`. |
| Frontend tests | 0.21 s reported by Node. |
| Frontend production build | 1.02 s reported by Vite (plus command startup). |
| Native graph execution / resident-vs-provider parity | Not run. |
| Full runner memory / working set | Not measured; no runner executable exists. |
| Network / model transfer | Not run; 0 bytes. |

An initial compile mixed the patched header with an unmodified quoted include and failed with duplicate declarations. The isolated include closure was corrected to copy the locally verified pinned internal headers; both final native object compilations then passed. An exploratory evaluator discovery command targeted a nonexistent directory and ran zero tests; the repository's actual evaluator command above passed all six tests.

## Explicitly not tested

- No C++ provider implementation was linked to the cache or run from the native full OLMoE graph.
- No two-layer or 16-layer native graph evaluation, layer-specific KV, FFN output parity, final output projection, logits, argmax, allocation peak, or process memory sample.
- No real model, checkpoint, network, SSD, GPU, Qwen, or saved-chat operation.

See `V2_0A_R_LAYER_AWARE_PROVIDER.md`, `V2_0A_R_NATIVE_16_LAYER_RUNNER.md`, `V2_0A_R_SYNTHETIC_LOGITS_PARITY.md`, `V2_0A_R_MEMORY_AND_LIFETIME.md`, and `V2_0A_R_REAL_TOKEN_APPROVAL_READINESS.md` for the precise boundary and next requirement.

## V2.0A-R continuation — approved source recovery and native vertical slice (2026-11-09)

**Outcome: PARTIAL — pinned CPU runtime built and a bounded native provider slice executed; no full OLMoE transformer runner or model inference.** The approved 266-file source-only batch completed and was checked against the exact pinned Git blob hashes. The isolated pinned llama.cpp CPU runtime compiled and linked into test-only executables. A synthetic fixture ran all 16 native MoE FFN subgraphs with layer-specific routes, cache-slot style gathering, residuals, and a small F32 output projection. No model weights were requested or read.

### Source transfer receipt

| Field | Result |
|---|---|
| Full commit | `a34de8618b25dfc32ee43749db47d767a9f0a25d` |
| Approved files / requests | 266 / 266 |
| HTTP responses | 266 × 200; 0 redirects; 0 retries |
| Response body | 6,816,604 bytes / 7,340,032-byte cap |
| Assembled source closure | 380 files, 10,616,166 bytes, all pinned Git blobs verified |
| Plan / journal SHA-256 | `708e3f1b077cd44329427f1947347027b0a45808dcf3d1e5e792a5543cfc65db` / `542de70667302d0eadc3470219530afaea76eab36f56c5135e11e6ac62bf3e52` |
| Model-weight requests | 0 |

Verification command: `python -B scripts/verify_v2_0a_r_source_receipt.py`.

### Native commands and results

| Command | Result |
|---|---|
| `cmake -S artifacts/v2_0a_r/native/runtime-harness -B artifacts/v2_0a_r/native/build-provider-fixed2 -DHORIZON_LLAMA_SOURCE="$PWD/artifacts/v2_0a_r/native/source-provider-fixed2" -G "Visual Studio 18 2026" -A x64` | Passed; pinned CPU-only runtime configuration. |
| `cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target llama horizon_provider_hook_smoke horizon_runtime_smoke --parallel 2` | Passed; static pinned `llama.lib` and test executables built. Existing pinned C4244 warning remained. |
| `artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_provider_hook_smoke.exe` | Passed: 16 sequential native MoE FFN stages; exact resident/provider outputs, IDs, gate-weight bits; 32 synthetic logits; deterministic argmax fixture index 6. Not full transformer layers. |
| `artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_runtime_smoke.exe` | Passed; pinned library CPU graph returned `17,39,23,53`. |

Provider executable: `artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_provider_hook_smoke.exe`. Runtime library: `artifacts/v2_0a_r/native/build-provider-fixed2/src/Release/llama.lib`. The provider test uses a small C++ mock gather/lease provider; the Horizon Rust cache is not attached to this llama runtime.

### Regression results

| Command | Result |
|---|---|
| `python -B scripts/test_v2_0a_manifest.py` | 4 passed |
| `python -B scripts/test_v2_0a_r_native_seam.py` | 4 passed; source structure only |
| V1.9.5D/E/F scripts | 14 + 20 + 26 passed |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | 120 unit + 14 cache integration passed |
| `cargo test --offline -p horizon-core` | 84 passed; 7 approval-gated tests ignored |
| `cargo fmt --all -- --check` | Passed |
| `npm test -- --run` | 6 passed |
| `npm run build` | Passed |
| `python -B scripts/test_code_verification_static.py` | 6 passed; no generated code executed |
| `python -B scripts/verify_v2_0a_r_protected.py` | 703 protected hashes checked; 0 missing, 0 mismatches |

### Timing and memory

| Activity | Wall time / sample |
|---|---:|
| Approved source batch | 195.65 s |
| Final incremental native build | 6.70 s |
| 16-stage native provider fixture | 0.15 s |
| Generic CPU runtime smoke | 0.020 s |
| Cache/core Rust commands | 33.06 s / 20.13 s |
| Frontend test/build | 2.08 s / 4.23 s |
| Static evaluator | 0.36 s |
| Rust format check | 1.33 s |
| Protected-file verification | 6.00 s |
| Fixture process peak working set | 10,649,600 bytes |
| Fixture process current private bytes at sample | 2,138,112 bytes |

The initial full-runtime build duration and peak private bytes were not recorded. Component allocation measurements are in `docs/V2_0A_R_RUNTIME_RECOVERY_RESULT.md`; the tiny fixture does not establish the 384 MiB full-model envelope or 4 GiB physical-memory target.

### Limitations and next boundary

The fixture invokes the pinned internal MoE graph builder directly. It does not instantiate `llama_model_olmoe`, execute attention/normalization/RoPE/KV, run a real-sized output matrix, test cancellation inside this newly linked runtime, or use actual Rust cache leases. Thus the source blocker is resolved, but the model-construction and full-layer runtime boundary remains. No additional source or weight retrieval is approved. See `docs/V2_0A_R_RUNTIME_RECOVERY_RESULT.md` and the updated V2.0A-R reports.

## V2.0A-R continuation — exact local source closure audit (2026-11-09)

**Outcome: SOURCE APPROVAL REQUIRED.** No network request or model-weight
request was made. The full pinned commit is
`a34de8618b25dfc32ee43749db47d767a9f0a25d`.

| Command | Result |
|---|---|
| `python -B scripts/audit_v2_0a_r_source_closure.py` | Passed the read-only local audit. 114/380 manifest files verified by Git blob SHA-1 and length (3,799,562 bytes); 266 files (6,816,604 bytes) absent; 0 hash mismatches. |

The audit checked only known project source/artifact roots and explicit paths
in the pinned source manifest. It corrected the previous inventory: the
model-loader, context, model, and OLMoE graph source files are present and
verified locally. The complete build is nevertheless impossible from current
local sources because required GGML/CMake and implementation files are absent;
there is no linkable pinned llama model-runtime executable. No native build or
model execution was attempted after this blocker was confirmed. Existing V1.9.3R
object compilation and seam tests are not evidence of a full runtime.

The exact local coverage and absent paths are recorded in
`artifacts/v2_0a_r/source-closure-local-audit.json`. The single consolidated,
source-only approval request is `V2_0A_R_SOURCE_CLOSURE_RECOVERY.md`. Regression
suites were not rerun because this continuation changed only documentation,
an offline audit script, and its JSON receipt; no runtime or cache code changed.

## V2.0A-R focused two-layer continuation (2026-11-09)

**Outcome: PARTIAL — no complete native OLMoE transformer layers executed.**
The pinned runtime still executes the previously built synthetic MoE FFN
fixture, while the Rust cache/native seam tests pass for the existing
layer-0-only bank. The exact missing integration boundaries and the smallest
repair are recorded in `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`.

| Command | Result |
|---|---|
| `cargo test --offline -p horizon-cache-prototype --features native-seam native_seam_ -- --nocapture` | 4 passed, 0 failed, 0 ignored; 4.65 s. Existing Rust-provider-to-native-FFN seam only. |
| `cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target llama horizon_provider_hook_smoke --parallel 2` | Passed; 5.135 s. |
| `artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_provider_hook_smoke.exe` | Exit 0; 16 direct synthetic native MoE FFN stages, not full layers; 71 ms. Peak working set 10,592,256 bytes, sampled private bytes 2,076,672 bytes. Uses a C++ mock provider. |
| `python -B scripts/verify_v2_0a_r_protected.py` | 703 checked, 0 missing, 0 mismatches. |

No new native build was attempted because the current full-model context path
does not carry the experimental provider pointer, and the Rust provider keys
all cache entries as layer 0. No source code changed; full Rust/core/frontend
regressions were not repeated. No network or model-weight requests occurred.

## V2.0A-R staged scheduler boundary check (2026-11-10)

The pinned source confirms that `llama_context::graph_reserve()` builds the
model graph before scheduler reservation, and `process_ubatch()` builds it
before scheduler allocation/evaluation. The experimental expert hook runs
inside graph construction; the normal context graph parameters do not pass
that hook. Its current callback also returns only a slot tensor and cannot
provide owned activation/route leaves for a staged continuation. Accordingly,
no unsafe router tensor read or graph-storage reset was attempted. The existing
FFN-only results above remain the deepest executed operation. The required
native stage boundary and Rust layer-identity gap are documented in
`docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`.
# V2.0A-R — Execution-time Rust cache resolver (2026-11-10)

**Verdict: PARTIAL.** A pinned native CPU MoE graph now resolves experts during
execution through a GGML custom-op dependency and Horizon's real Rust cache.
Resident and cache-backed synthetic FFN outputs are bit-exact. This is not a
complete decoder layer: attention, KV, normalization and layer residual were
not executed in this fixture. No network, checkpoint weights, model loading,
or production Qwen changes occurred.

| Command | Result |
|---|---|
| `cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target llama horizon_native_seam_exec horizon_provider_hook_smoke horizon_runtime_smoke --parallel 2` | Passed; actual elapsed 236.3 s. Builds the modified pinned llama CPU graph and isolated Rust-callback DLL. Existing upstream C4244 warnings remain. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam execution_time_resolver_runs_after_native_routing_with_real_rust_cache -- --nocapture` | **1 passed.** One native CPU graph; exact router IDs/weight bits; 6 stage tensors / 10,496 values bit-exact; 24 leases held to synchronization; cancellation and recovery passed. |
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | **122 unit + 14 cache integration tests passed**, 0 failed/ignored. |
| `cargo test --offline -p horizon-core` | **83 passed**, 0 failed; 7 approval-gated tests ignored. |
| `cargo fmt --all -- --check` | Passed. |
| `python -B scripts/verify_v2_0a_r_protected.py` | 703 checked; 0 missing; 701 match. The only mismatches are the intentionally edited test-only sources `crates/horizon-cache-prototype/native-seam/seam.cpp` and `crates/horizon-cache-prototype/src/ggml_parity/ffi/routing/seam.rs`; protected runtime DLLs/Qwen were untouched. Baseline was not altered. |

Native bridge: `artifacts/v2_0a_r/native/build-provider-fixed2/exec-time-bin/Release/horizon_native_seam_exec.dll`; Rust test executable: `target/debug/deps/horizon_cache_prototype-ec800e277d3dca93.exe`. Observed native graph evaluation: 6.52 ms; Rust binding/materialization: 4.08 ms; copied selected payload: 1,019,904 bytes; component plan: 44,896,256 bytes; sampled private bytes: 17,248,256; sampled working set: 23,588,864. These process samples are not peak or system-wide RAM evidence. The existing 48 MiB fixture envelope was not exceeded.

The former graph-construction hook was not used to read router memory. In the isolated pinned fork, `ggml_map_custom2` depends on native selected IDs and gate weights; three `ggml_custom_4d` quantized projection nodes depend on its slot result. CPU evaluation invokes the Rust resolver only after those route inputs are evaluated. The full layer still lacks a test-only `llama_context` provider injection path carrying the provider into the actual OLMoE attention/KV graph. The current native callback is layer-0-only; its ABI must carry the layer ID into the Rust `Route` before a nonzero layer can bind. See `docs/V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`. A standalone configure against the source root failed because the approved source closure omits the optional `vendor` directory; the existing `runtime-harness` wrapper, which builds only pinned GGML and llama `src`, succeeded without fetching files.

Features proven here: test-only pinned CPU routing/FFN graph, actual Rust cache binding, layer-aware cache identity tests, lease-held completion and cancellation cleanup. Still unsupported here: complete layer, two-layer/full-model inference, real model weights, 4 GiB compliance and production provider integration.

# V2.0A — CONDITIONAL: full-model runner remains unimplemented
