# V2.0A-R — Execution-Time Expert Provider Repair

## Eight authentic autoregressive tokens — PASS (2026-11-10)

Exactly one candidate sequence and one sequential standard pinned llama_decode
reference sequence ran. Predictions: **47111, 570, 13, 500, 15, 313, 7798, 481**.
Initial input50279 (verified BOS), explicit positions0–7; each later input is the
previous computed argmax. No text tokenization/template insertion, sampling noise,
EOS early stop or ninth decode. Argmax rejects nonfinite logits and retains the
lowest vocabulary ID for exact ties. Same native model/session1 and16 distinct
256-cell F16 KV owners throughout; all earlier cell integrity hashes checked
before/after each new write. Native sequence/position metadata, causal masks,
nonzero-position RoPE and retained-token0 attention probabilities passed.

**402,432 logits**,262,144 layer-output values,1,024 gate values and2,048 prior
attention probabilities matched bit-exact: **667,648 F32 values**, plus1,024
ordered expert IDs. Every position has max absolute error0, max relative error0,
RMSE0 and no first divergence. All128 complete layer evaluations used the actual
Rust cache.1,024 leases per layer held until synchronous CPU completion;
per-layer graph reconstruction preserved live KV/model backing. The API rejected
position8 before graph/data access; session destruction and stale-handle checks
passed. No workers remain. Cancellation was exercised by synthetic native/KV and
Rust fault tests; the single learned sequence completed normally, without injected
cancellation or retries. This is the Horizon-controlled staged graph, compared
with the separate standard full-model controller; kernels are shared, so this is
not independent implementation-level proof of every mathematical kernel.

### Measurements
| Position | Input → predicted | Token wall s | Prefix phase s | Expert graph s | Resolver s | Lease verification s | Head phase/native s | Logical file API s |
|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 0 | 50279 → **47111** | 8.541254 | 0.577672 | 3.320506 | 1.976071 | 1.722831 | 0.254291/0.006946 | 1.101817 |
| 1 | 47111 → **570** | 6.942032 | 0.272019 | 3.117968 | 1.874681 | 1.594466 | 0.279836/0.006914 | 0.511488 |
| 2 | 570 → **13** | 7.106783 | 0.290008 | 3.191724 | 1.905542 | 1.647109 | 0.277671/0.007619 | 0.499014 |
| 3 | 13 → **500** | 7.025351 | 0.289205 | 3.206058 | 1.906024 | 1.663721 | 0.275140/0.007411 | 0.488239 |
| 4 | 500 → **15** | 7.016142 | 0.286520 | 3.154431 | 1.875781 | 1.645672 | 0.287494/0.007168 | 0.464246 |
| 5 | 15 → **313** | 6.944460 | 0.291495 | 3.184892 | 1.908670 | 1.659984 | 0.248195/0.006124 | 0.466846 |
| 6 | 313 → **7798** | 6.911133 | 0.287414 | 3.119817 | 1.866796 | 1.608345 | 0.284907/0.008111 | 0.439992 |
| 7 | 7798 → **481** | 6.992848 | 0.290361 | 3.192982 | 1.907482 | 1.646145 | 0.281392/0.008028 | 0.470039 |

| Position | Process CPU s | Largest private/WS samples, bytes | Cumulative job/WS peaks, bytes | Reference decode s |
|---:|---:|---:|---:|---:|
| 0 | 6.921875 | 398127104/385380352 | 403210240/385785856 | 0.077630 |
| 1 | 5.750000 | 401424384/388534272 | 406384640/388919296 | 0.076058 |
| 2 | 5.906250 | 404504576/391618560 | 409329664/392003584 | 0.074120 |
| 3 | 5.796875 | 407400448/394510336 | 412397568/394899456 | 0.070623 |
| 4 | 5.781250 | 410370048/397512704 | 415260672/397971456 | 0.071223 |
| 5 | 5.937500 | 414253056/400756736 | 418058240/400760832 | 0.076779 |
| 6 | 5.796875 | 417443840/404434944 | 421253120/404439040 | 0.070877 |
| 7 | 5.953125 | 420716544/407515136 | 424525824/407519232 | 0.073141 |

Timings are nested. Prefix phase includes native attention/router graph setup,
execution, readback and KV proof; its pure compute time is not separately exposed.
Expert graph includes the resolver and three projection-verification callbacks.
Lease verification column sums those three checks plus the post-sync check.
Head phase includes allocation, full-weight integrity scans and evaluation;
head/native is the measured norm/projection evaluation subinterval. Do not sum
these nested columns or interpret graph wall time as CPU time. Process CPU uses
GetProcessTimes across all threads, with Windows timer resolution; subtracting it
from wall time does not establish I/O wait. Raw per-layer preparation, construction,
cache-acquire, resolver, verification and graph timings are retained in
`artifacts/v2_0a_r/real-token/eight-token-measurements.json` and candidate traces.

Each position: **0 hits /16,384 fragment misses /0 evictions**; the existing
per-layer cache scope is unchanged. Cache payload peak32,636,928 bytes;1024 leases.
Expert source validation reads487,587,840 bytes/token and the Rust cache separately
reads the same bytes; both are counted. Position0 payload1,228,254,336 bytes;
positions1–7 each1,059,695,744. Total payload8,646,124,544 plus metadata1,782,304 =
**8,647,906,848 /12,884,901,888 bytes**. Cumulative counter never resets. Native
non-expert weights and KV are retained; new embedding rows and each output head
are read with checked descriptors. File API time4.444247s includes metadata;
per-token API times total4.441680s. Physical SSD traffic, device wait and OS-cache
hit ratio are **unknown**, with no reliable model-attributed physical counter used.
No OS-cache clearing or storage benchmark. Prior runs may have warmed Windows'
file cache. Position0 additionally loads retained layer weights, so this is not a
controlled cold-versus-warm comparison.

Candidate process wall **58.450818s**; token walls total57.480004s; median tokens
**2–8 =6.992848s**. Separate reference process6.878773s including full model load;
its eight decode/synchronize calls total0.590451s. Reference: verified unmodified
pinned runtime `a34de8618b25dfc32ee43749db47d767a9f0a25d`, one CPU thread,
explicit batch/ubatch1, context256, sequence0, F16 K/V, flash attention disabled,
no GPU/op offload, no mmap, no extra tensor repacking, check_tensors enabled.
Same read-only verified GGUF/revision and tokens; model loaded once before decode.
Reference decode excludes loading; candidate token walls include selective loading,
integrity and trace checks. These figures do not establish sustained production
throughput or physical SSD performance.

**Largest measured candidate phase: expert execution/delivery,30.052706s.**
Within it, resolver15.221046s and in/post-graph lease verification13.188274s
consume most time. Expert graph remainder after resolver/in-graph verification
is0.387041s (includes native graph housekeeping; not a pure arithmetic timer).
Initial selected-expert preparation adds9.010505s outside that phase. Overall
process CPU47.843750s; logical read-call wall4.444247s. This evidence identifies
cache delivery/integrity/validation overhead as the dominant measured cost;
it cannot attribute remaining latency to physical disk. No optimization was made.

### Bounds, ownership and preservation

Checked named plan **1,042,900,864 /1,610,612,736 bytes**: previous992,569,216
bounded model/cache/native plan +50,331,648 bytes for retained eight-step results,
logit/continuity validation, serialization and reserve. All16 KV backings are
already included (33,554,432 bytes); positions1–7 allocate no new KV owner.
Native graph, expert-cache, tensor and workspace limits remain unchanged. CPU/job
hard cap1.5GiB is verified before reads; the larger12GiB read cap is separate.
Reference calculated bound6,711,535,616 under the7,516,192,768 job/process cap.
Candidate peak job commit **424,525,824**; OS lifetime peak-WS counter
**407,519,232**; largest sampled private bytes **420,716,544**. Reference peak job
commit **4,311,150,592**, peak-WS **4,274,921,472**. Minimum sampled system available
RAM6,503,038,976 candidate /3,028,090,880 reference. Peak counters are cumulative;
private/WS samples are observations. These are not whole-system4GiB compliance.

Existing acquisition receipt plus exact file size, unchanged LastWrite timestamp
and bounded metadata digest validated source identity; no repeated full-file hash.
GGUF remains read-only with write/delete sharing denied. No network/dependencies,
model writes, production Qwen/DLL changes, saved-state access or Windows changes.
14 old software/source rollback copies and8 old JSON receipts independently hashed
unchanged. Protected check702files:700match, only the same2 documented test-source
exceptions (full original/current hashes in `eight-protected-check.json`); no new
mismatch/missing file or rebaseline. Saved state remains excluded **without any
access**, with its historic unresolved discrepancy preserved.

### Exact executed commands and acceptance checks

Executable: `C:\Users\pkuma\projects\HORIZON\artifacts\v2_0a_r\real-token\worker\target\release\horizon-full-layer-provider.exe`.

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_learned_output horizon_learned_exec horizon_once_launcher --parallel 2
cmake --build artifacts/v2_0a_r/native/build-clean-reference --config Release --target horizon_real_reference --parallel 2
cargo test --offline --manifest-path artifacts/v2_0a_r/real-token/worker/Cargo.toml
cargo build --offline --release --manifest-path artifacts/v2_0a_r/real-token/worker/Cargo.toml
& artifacts/v2_0a_r/real-token/worker/target/release/horizon-full-layer-provider.exe --plan-real
& artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_once_launcher.exe self-test
& artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_once_launcher.exe candidate-eight
& artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_once_launcher.exe reference-eight
& scripts/compare-first-real-token.ps1 -EightToken
cargo test --offline -p horizon-cache-prototype --features native-seam
cargo test --offline -p horizon-core --features reliability-tests
npm test
npm run build
cargo fmt --all -- --check
cargo fmt --manifest-path artifacts/v2_0a_r/real-token/worker/Cargo.toml -- --check
python -B scripts/test_code_verification_static.py
```

17 worker tests pass (eight-position native synthetic KV, abort/sync, budget,
identity, quantization and cache faults);137 cache/native-seam tests pass;
86 core/reliability tests pass,8 approval-gated ignored;6 frontend +6 trusted
static-evaluator tests pass. Native/release/frontend builds and formatting pass.
No desktop UI launch, production inference, approval-gated Qwen/evaluator model
run, physical disk test, full checkpoint rehash, extra learned sequence or ninth
prediction. Early offline comparator parsing error was fixed before launching any
candidate; no learned retry. Retained unused legacy-helper warnings only.

Measured development phases: native build19.941683s; clean-reference wrapper
build7.157388s; worker tests5.201244s,
worker release7.165652s; cache regressions30.831592s; core/reliability
14.202168s; frontend tests1.676811s/build5.311729s; numerical comparison30.527105s;
protected hashing1.266041s. Source inspection/implementation and scheduling gaps
were not clocked and remain unknown. These intervals may overlap and are not a
sum of total development duration. Structured build/test receipts retain exact
measurements. The candidate sequence is the largest measured individual phase.

Evidence remains in the existing `real-token` directory: `build-eight.json`,
`eight-preflight.json`, `candidate-eight{,-step-0..7}.json`, reference step files,
`comparison-eight.json`, `eight-token-measurements.json`, resource/test/protected
receipts and `eight-closeout.json`. Stop after these eight predictions; no further
experiment, acquisition,30B preparation or optimization is started.

## Two real autoregressive steps, one retained session (2026-11-10)

**PASS — TWO REAL AUTOREGRESSIVE TOKENS.** The existing executable processed
`50279@position0 → 47111`, then `47111@position1 → 570` through the **same
opaque native session**, model backing and 16 F16 KV owners. A single separate
standard pinned `llama_decode` context processed the identical two batches.
No third token was evaluated. These are authentic learned-weight results from
the same verified local checkpoint/pins documented below, with explicit token
IDs and positions; no automatic BOS/EOS or chat-template insertion.

All **100,608 logits** (50,304 per step), 65,536 layer-output values, 256 gate
values and 512 retained-prefix attention probabilities were **bit-exact**:
**166,912 F32 values**, plus 256 original expert IDs/orderings. Maximum
absolute/relative error and RMSE are **0** at both steps. Position0 also
matched every logit in the earlier validated one-token receipt. No tolerance
relaxation or learned retry. Full per-position/per-layer comparisons, routes,
KV identities and logits: `real-token/comparison-two.json`,
`candidate-two{,-step-0,-step-1}.json`, `reference-two-step-{0,1}.json`.

### Persistent ownership and native execution

`OwnedSession` now records position, per-layer token counts and head completion.
`hzn_real_begin_token` accepts only the checked transition0→1, after all layers
and the first head completed and the actual previous argmax equals47111.
It retains the model, immutable layer weights and all existing KV allocations;
only the inactive layer-0 input-row backing is updated with the learned47111
embedding. No KV owner or model is recreated. Source byte identity and native
quantization remain unchanged. The learned-only runner still uses the same
staged native attention/router/FFN/head operations and actual Rust cache.

The prefix now receives the **existing** KV object and `Batch(position,1)`.
It applies the native slot and causal-mask inputs, writes only the current
cell, checks F16 write/read conversion, cells0/1 and their sequence/position,
and verifies nonzero position-1 NEOX rotation. Token0's first-cell integrity
hash remains unchanged at every layer. Opaque KV/model owner identities match
between steps and all16 layer KV owners are distinct. Native completion occurs
before every temporary graph or Rust lease is released. Actual prefix
attention probabilities match the independent reference exactly; all256
position-1 head probabilities on token0 are positive (minimum5.1856028e-7,
maximum0.99949038). Thus this is retained-prefix attention, not a position0
restart. The reference's same context/memory identities were checked and its
public sequence-position maximum advanced -1→0→1.

1,024 cache leases per layer remained protected to CPU completion. Context
reconstruction and the16-evaluation guard remain enabled. A focused synthetic
native retained-KV test exercised positions0/1 and abort/synchronized cleanup;
Rust cancellation/generation/lease regressions passed. No cancellation was
injected into the one learned sequence. After step1 the API rejected position2
before any graph/data access, then session destruction and stale-ID rejection
passed. No experiment process remains.

### Per-position measurements

| Measurement | Position0 | Position1 |
|---|---:|---:|
| Input / predicted ID | 50279 / **47111** | 47111 / **570** |
| Logits exact / compared | 50,304 / 50,304 | 50,304 / 50,304 |
| Payload bytes read | 1,228,254,336 | 1,059,695,744 |
| Cache hits / fragment misses | 0 / 16,384 | 0 / 16,384 |
| Expert bytes verified, and separately loaded by cache | 487,587,840 each | 487,587,840 each |
| Logical file API seconds | 2.199760 | 0.758383 |
| Candidate token wall seconds | 9.416056 | 7.378379 |
| Prefix phase wall seconds | 0.554990 | 0.283262 |
| Expert native graph interval seconds | 3.281448 | 3.220538 |
| Included Rust binding seconds | 1.510825 | 1.489727 |
| Head phase wall seconds | 0.293942 | 0.289349 |
| Head native evaluation seconds | 0.007177 | 0.007159 |
| Reference decode/synchronize seconds | 0.082247 | 0.074322 |
| Reference token wall seconds, excluding model load | 0.122145 | 0.117703 |
| Candidate cumulative job peak commit through step | 403,124,224 | 406,700,032 |
| Candidate lifetime peak-WS counter through step | 385,789,952 | 388,804,608 |
| Largest candidate private sample within step | 398,102,528 | 401,276,928 |
| Largest candidate WS sample within step | 385,388,544 | 388,407,296 |
| Reference cumulative peak job commit through step | 4,311,117,824 | 4,311,117,824 |
| Reference lifetime peak-WS counter through step | 4,274,700,288 | 4,274,941,952 |

Peak counters accumulate across the same process; they are not reset per token.
Graph intervals include binding and logical reads, so these timings are nested,
not additive pure CPU times. Candidate token wall includes bounded loading,
integrity and validation; reference decode excludes its model-load cost.
The candidate process took17.178825s (engine sequence16.943121s); the separately
launched reference took6.180119s **including** load and both steps. No sustained
token rate or physical SSD throughput is inferred. Cache objects retain their
existing per-layer scope, hence zero hits; no new cache-policy optimization.

The byte counter was **not reset** between positions. Total payload:
**2,287,950,080**, plus one1,782,304-byte metadata read = **2,289,732,384**
accounted local bytes, below **3,221,225,472**. Position1 reuses native
non-expert weights, reads its new embedding row, independently selected
experts and another output head. Expert verification and actual direct-file
Rust-cache loads are both counted. Total logical file API time2.960723s;
physical SSD bytes, OS-cache warmth and reference checkpoint-specific read
count remain unmeasured. No full-file hash was repeated.

Named allocation plan: prior992,569,216 +16,777,216 for the retained second
result, historical-logit validation and continuity/report buffers =
**1,009,346,432**, under the unchanged **1,610,612,736** ceiling. Position1
allocates **zero new KV owners**; all16 retain their existing256-cell/2MiB
backings (32MiB total). Reference cap remains7,516,192,768 bytes. Both owned
children checked their exact process/job commit limits before source reads;
the3GiB **read** cap did not increase the1.5GiB **memory** cap. Whole-sequence
job peaks were406,700,032 candidate /4,311,117,824 reference. Minimum sampled
system available bytes were6,367,858,688 /2,846,318,592. These are not a
whole-system4GiB guarantee. Reference and candidate ran sequentially.

### Executed software, commands and preservation

Same candidate executable path:
`artifacts/v2_0a_r/real-token/worker/target/release/horizon-full-layer-provider.exe`.
Same native targets and clean reference path as the one-token section below.
The previous11 software/source files were copied and hash-verified under
`real-token/one-token-rollback/` before rebuilding; old one-token output,
reference and comparison hashes remain unchanged. Current software pins are
in `build-two.json`, bounds in `two-preflight.json`, measurements in
`two-token-measurements.json`, process receipts in `*-two-resources.json`.

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_learned_output horizon_once_launcher --parallel 2
cmake --build artifacts/v2_0a_r/native/build-clean-reference --config Release --target horizon_real_reference --parallel 2
cargo test --offline --manifest-path artifacts/v2_0a_r/real-token/worker/Cargo.toml
cargo build --offline --release --manifest-path artifacts/v2_0a_r/real-token/worker/Cargo.toml
& artifacts/v2_0a_r/real-token/worker/target/release/horizon-full-layer-provider.exe --plan-real
& artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_once_launcher.exe self-test
& artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_once_launcher.exe candidate-two
& artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_once_launcher.exe reference-two
& scripts/compare-first-real-token.ps1 -TwoToken
```

Acceptance:17 focused worker tests,137 cache tests,86 core/reliability tests
(8 approval-gated ignored), six frontend and six trusted static evaluator tests,
formatting and both native/Rust builds passed. The native KV self-test uses
synthetic weights solely for cancellation/continuity fault checks; acceptance
above is learned-weight execution. 702 protected files checked,700 match and
only the same two documented test-source exceptions; no missing/new mismatch.
Production saved state remains excluded/unresolved and was not accessed.
No Qwen/runtime, checkpoint, protected-baseline, Windows or dependency changes,
no network retrieval. This validates against standard pinned full-model
orchestration with shared native kernels, not an independent-kernel oracle.
**Stop after the two predictions; token570 was not fed into another decode.**

## First authentic learned-weight next-token prediction (2026-11-10)

**PASS — VALIDATED REAL TOKEN.** One authorized candidate forward pass used
the local learned GGUF through all 16 complete staged native decoder layers,
Horizon's actual Rust cache, native final RMS normalization, and the distinct
Q6_K `[2048,50304]` output matrix. Input was explicit token **50279**, position
**0**; next-token argmax was **47111**. No text prompt or chat template was
implied: 50279 is the checkpoint's verified BOS/EOS ID, supplied explicitly;
automatic BOS/EOS insertion is disabled. Equal finite maxima select the lowest
vocabulary ID. This is one genuine learned-weight prediction, not a synthetic
fixture, conversation-quality evaluation, or sustained decoding measurement.

Source: `C:\Users\pkuma\projects\HORIZON\models\OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`,
4,213,512,736 bytes, repository revision
`e26cdcd7368f20a8d5eb5926e07242ac69844819`. The acquisition receipt's published
SHA-256 is `52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`.
This task verified that receipt, exact path/size and the actual bounded GGUF
metadata hash against the 195-descriptor manifest; **no full-file rehash** was
performed. Last-write time remained 2026-11-10T10:17:20.8341435Z, before this
experiment. Candidate file handles deny writing/deletion; no GGUF was modified.

### Independent standard-runtime validation

The reference was compiled separately against the verified, unmodified pinned
`native/source-pinned` core, commit
`a34de8618b25dfc32ee43749db47d767a9f0a25d`, and used standard
`llama_model_load_from_file` / `llama_init_from_model` / `llama_decode` /
`llama_synchronize` / `llama_get_logits_ith`. The supported evaluation callback
captured layer outputs, selected IDs and gate weights without changing the
upstream graph. CPU only, one thread, F16 K/V, context256, no Flash Attention,
no GPU offload or extra weight-repacking buffers, no mmap, identical one-token
input/position. Candidate and reference ran **sequentially**, exactly once each.

All **50,304 logits** are bit-exact, maximum absolute/relative error and RMSE
**0**. All 16 final layer hidden states (32,768 F32 values), 128 original expert
IDs/orderings and 128 gate-weight bit patterns also match exactly: **83,200
F32 comparison values**, plus integer expert IDs. No differing stage, no
tolerance relaxation. Full logits and intermediate traces are retained in
`artifacts/v2_0a_r/real-token/{candidate,reference,comparison}.json`.
This validates against an independent standard full-model graph/controller;
native quantized kernels are shared. It is not a PyTorch/independent-kernel
oracle. Independent per-operation attention/FFN and KV snapshots were not
captured in this run; independent layer boundaries and full logits were.

### Source reads, cache and ownership

`real-token/worker` reuses the passing model-output worker and its cache/FFI
code. The learned-only entry rejects synthetic execution flags. New narrow
native adapters reuse the same prefix, FFN and head kernels with supplied
learned buffers; no synthetic quantization is called in learned mode. An
immutable local descriptor reader checks physical ranges/types/shapes and
reserves its byte count **before** every seek/read. Only one embedding row is
read. Each selected projection is first read/hash-verified into the bounded
reference bank; actual Rust `ExpertSource::load` then reads its fragments
**directly from the local GGUF**, checked against those hashes. This deliberate
verification duplication is counted, not hidden as a cache hit.

| Candidate local reads | Bytes |
|---|---:|
| Required non-expert tensors, output head and one embedding row | 253,078,656 |
| Selected expert source verification | 487,587,840 |
| Actual Rust-cache fragment loads | 487,587,840 |
| **Checkpoint payload** | **1,228,254,336** |
| Bounded metadata inspection | 1,782,304 |
| **All accounted local reads** | **1,230,036,640** |
| Authorized read ceiling | 1,610,612,736 |

16,384 fragment misses, zero hits; maximum cache payload32,636,928 bytes.
Each layer held **1,024 generation-checked leases** through native CPU
completion, checked original model/layer/expert/projection identities and
immutable quantized bytes, then released its cache/temporary graph before
the next layer. All 16 owned KV states survived through the head and passed
integrity/identity checks. Every hidden-state handoff was compared. Session
destruction and stale-handle rejection passed; no experiment processes remain.
Synthetic fault regressions cover cancellation, stale generations, corruption
and teardown. No cancellation was injected into the single learned attempt;
its existing abort callbacks and completion fences remained enabled.

### Allocation and timing evidence

Checked candidate named plan: existing sequential606,068,608 + learned head
source84,510,720 + reader/staging/ownership33,554,432 + runtime/safety reserve
268,435,456 = **992,569,216 bytes**, under **1,610,612,736**. No complete GGUF
mapping or full expert stack allocation. The conservative reference worksheet
is6,711,535,616 bytes: encoded weights4,211,730,432, KV33,554,432,
model/tokenizer33,554,432, graph134,217,728, workspace1,073,741,824,
loader134,217,728, outputs16,777,216 and reserve1,073,741,824.

Both children were created suspended and assigned to kill-on-close,
single-process Windows jobs **before** resuming. Exact hard process/job
commit ceilings: candidate1.5GiB; reference7GiB. Each child independently
checked its job before checkpoint access. Working set was monitored at100ms;
timeout300s. Durable one-launch/one-attempt markers prevent a silent retry.
The job ceilings enforce commit, not whole-system physical RAM.

| Measurement | Horizon | Standard reference |
|---|---:|---:|
| Job peak committed bytes | 402,927,616 | 4,311,093,248 |
| Observed process peak-working-set counter | 385,900,544 | 4,275,195,904 |
| Largest sampled private bytes | 398,311,424 | 4,309,819,392 |
| Minimum sampled system available bytes | 5,624,483,840 | 2,145,185,792 |
| Owned process wall seconds | 8.832470 | 6.553709 |
| Engine/model run wall seconds | 8.608992 | 5.954297 |

Candidate logical file API read time1.613977s; prefix phase wall0.377175s;
expert native graph interval3.309977s, **including** Rust binding1.560271s;
head phase wall0.258185s, with native head evaluation6.183ms. These nested
intervals are not additive pure CPU times. Physical SSD traffic, cache warmth,
reference checkpoint-specific read count and sustained tokens/sec are
unmeasured. The reference accessed the whole local checkpoint as authorized.
No network requests. The largest measured development interval was the clean
reference build-log lifetime, approximately368.35s (wall proxy, not CPU time);
source-inspection/orchestration time was not measured. Final incremental Rust
build5.79s; final native adaptation build-log window11.34s. Initial launcher
C2664 was corrected by compiling that target as C++17 before any learned run.

### Actual binaries and commands

Candidate: `artifacts/v2_0a_r/real-token/worker/target/release/horizon-full-layer-provider.exe`.
Reference: `artifacts/v2_0a_r/native/build-clean-reference/Release/horizon_real_reference.exe`.
Owned launcher: `artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_once_launcher.exe`.
New DLLs: `native/build-provider-fixed2/learned-bin/Release/horizon_learned_{output,exec}.dll`.
Exact software hashes are in `real-token/build.json`; source/limits in
`real-token/preflight.json`; independent resource receipts and logs alongside.

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_learned_output horizon_learned_exec horizon_once_launcher --parallel 2
cmake -S artifacts/v2_0a_r/native/runtime-harness -B artifacts/v2_0a_r/native/build-clean-reference -DHORIZON_LLAMA_SOURCE=C:/Users/pkuma/projects/HORIZON/artifacts/v2_0a_r/native/source-pinned
cmake --build artifacts/v2_0a_r/native/build-clean-reference --config Release --target horizon_real_reference --parallel 2
cargo test --offline --manifest-path artifacts/v2_0a_r/real-token/worker/Cargo.toml
cargo build --offline --release --manifest-path artifacts/v2_0a_r/real-token/worker/Cargo.toml
& artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_once_launcher.exe self-test
& artifacts/v2_0a_r/real-token/worker/target/release/horizon-full-layer-provider.exe --plan-real
& artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_once_launcher.exe candidate
& artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_once_launcher.exe reference
& scripts/compare-first-real-token.ps1
```

17 worker tests, 137 cache tests, 84 core tests (7 ignored), 86 reliability
tests (8 ignored), six frontend tests, six trusted static evaluator tests,
frontend build and Rust formatting passed. Protected checks excluded saved
state:702 files, no missing files, only the two previously documented test-only
source differences. No baseline rewrite, Qwen/runtime replacement, saved-chat
access, Windows setting change or dependency/network operation. This does
**not** establish whole-runtime4GiB compliance, coding quality or continued
generation. Stop after this single validated prediction.

## Checkpoint range-resume acquisition: PASS (2026-11-10)

The separately authorized resume completed the exact pinned GGUF: 4,213,512,736
bytes, published SHA-256 verified before and after promotion, all 195 metadata
descriptors matched within the approved 1,782,304-byte inspection. Original
partial and prior journal remain unchanged. New confirmed range-body bytes:
4,112,152,879 (including 65,536 overlap); 247 range GETs, 494 HTTP messages,
zero application retries; elapsed 3,674.904 s. See
`V2_0A_R_REAL_TOKEN_APPROVAL_READINESS.md` and the resume run's `final-audit.json`
for separate historical reservations and transport-accounting limits. No native
engine, Qwen, saved state or protected baseline was changed; no inference ran.

## Checkpoint recovery transfer: incomplete (2026-11-10)

**PARTIAL.** The explicitly authorized new attempt consumed and wrote
101,425,393 bytes, then the HTTP response ended prematurely with
4,112,087,343 bytes still expected. A new partial and independent durable
journal are preserved; no retry, final-file promotion, complete checkpoint
hash verification, GGUF inspection or inference was performed. The earlier
zero-byte partial and conservative reservation remain unchanged. The final
destination is absent. Exact counts, partial digest and commands are recorded
in `V2_0A_R_REAL_TOKEN_APPROVAL_READINESS.md` and
`artifacts/olmoe-acquisition/recovery-7ab59c509b954642938fd8dfbaa460d7/acquisition-result.json`.

## Approved checkpoint acquisition: failed before first body read (2026-11-10)

**BLOCKED, no retry.** Pinned API identity, exact 4,213,512,736-byte size and
published LFS digest were verified; sufficient disk space and absent destination
were confirmed. The download reached the approved CDN with 200/exact length,
but a local 32-bit `Math.Min` conversion failed before the first body read.
The destination is absent; the new partial file has zero bytes. Transport
prefetch is unknown and the full in-flight byte reservation remains charged.
The calculation was corrected and tested offline; no recovery request,
checkpoint hash validation, local GGUF inspection or inference was run.
See `V2_0A_R_REAL_TOKEN_APPROVAL_READINESS.md` and
`artifacts/olmoe-acquisition/run-1da5f494fe5f46d8b72327380c291180/acquisition-result.json`
for exact receipts and failure details. The no-retry approval boundary remains
closed until a fresh recovery authorization.

## First authentic token source gate (2026-11-10)

**BLOCKED — authorized local checkpoint unavailable in known project sources.**
`Get-ChildItem -LiteralPath models -File` found only the approved Qwen GGUF;
`Test-Path -LiteralPath models/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf` returned
false. Existing OLMoE approval/provenance records retain metadata and receipts,
not reusable raw weights or a checkpoint. No GGUF contents, saved state,
arbitrary personal directories or network endpoints were accessed. No native
inference, tokenization, build or tests were run. The user must supply an
exact local source path and explicit read authorization before source
verification or tensor loading; the learned execution/reference memory plan
will require separate approval. Details are in
`V2_0A_R_REAL_TOKEN_APPROVAL_READINESS.md`. Prior synthetic token 13397 remains
synthetic evidence only. No checkpoint acquisition was attempted.

## Complete synthetic model output (2026-11-10)

**PASS — COMPLETE SYNTHETIC FORWARD PASS.** The existing 16-layer owned
session/Rust-cache path ran unchanged, then consumed its actual layer-15
hidden vector in native final normalization and full vocabulary projection.
All 416 layer groups / 1,542,288 values remained bit-exact. Final normalization
(2,048 values) and all 50,304 logits also matched bit-exactly, maximum absolute
and relative error and RMSE zero: 418 groups / 1,594,640 values in total.
This remains synthetic shared-native-kernel validation; no learned model token
or independent model-correctness claim is made.

The pinned manifest specifies `output_norm.weight`: F32 `[2048]`, 8,192 bytes;
and distinct `output.weight`: Q6_K `[2048,50304]`, 84,510,720 bytes. Dimension 0
is the input width, dimension 1 is vocabulary output. Q6_K packs 256 values
in 210 bytes, giving eight blocks / 1,680 bytes per row. Synthetic rows are
quantized directly into one CPU backing buffer by `ggml_quantize_chunk`;
embedding weights are not substituted. The native head uses the pinned
`llm_graph_context::build_norm(...LLM_NORM_RMS...)` with the model's F32
epsilon 1e-5 and `build_lora_mm` (empty adapters), executing native Q6_K CPU
matrix multiplication. Norm and logits are F32; logits shape is `[50304,1]`.
The resident head uses one graph, while the staged head preserves the F32 norm
through owned storage before projection. Matrix bytes are shared immutable
and checked unchanged before/after execution.

The head input SHA-256 equals layer 15's actual result:
`ad73cd2428ff3dd5e57392034c74eb2513da8450470f707cde7a4003f6842831`.
Resident/candidate complete-logit SHA-256:
`6e9aba342ed18ecf7b4e8927c20fb2d9a9171b5397e99ad59397548ae8e5e916`.
Both selected **synthetic-fixture token ID 13397** from the computed finite
logits. Argmax rejects empty/nonfinite arrays and chooses the lowest vocabulary
ID on equal maxima; the observed maximum was unique. A nonuniform perturbation
of the layer-15 vector changed both the native final norm and logits. A native
head evaluation was aborted and synchronized before graph cleanup; head
activity counters returned to zero. All 16 KV backings were rechecked after
the head, and session cancellation/stale-handle teardown still passed.

### Allocation and time evidence

The previous expert cache and suffix arena are scoped to `run_layer`; Rust
drops the cache/provider and native `llm_graph_result`/CPU backend retire before
that function returns. The head starts after all layer calls and after the
suffix live counter is checked zero. Thus their logical allocation allowances
can be reused; allocator-retained process memory is not assumed to disappear.

| Component accounting | Bytes |
|---|---:|
| Existing 16-layer maximum | 595,089,280 |
| Retired suffix arena allowance | -67,108,864 |
| Retired expert cache payload allowance | -32,636,928 |
| Output matrix | 84,510,720 |
| Head weight metadata, norm backing, graph and workspace allowance | 16,777,216 |
| Head input/output/candidate/perturbation buffers | 1,048,576 |
| Additional report/allocator/safety reserve | 8,388,608 |
| **Maximum checked sequential plan** | **606,068,608** |
| **Retained 640 MiB ceiling** | **671,088,640** |

The previously authorized 768 MiB ceiling was not needed. Native weight
backing measured 84,518,912 bytes, including the F32 norm. Largest process
private/working-set samples during layers were 347,877,376 / 335,548,416 bytes;
head samples while the output matrix was still live were 312,782,848 /
300,322,816 bytes. These are samples, not process peaks or a whole-system
physical-memory guarantee. Final wall time was 30.96 s; the head took 5.389 s,
including synthetic quantization/checksum generation (5.212 s), resident head
evaluation (6.411 ms), staged evaluation (6.381 ms), perturbation and abort
checks. No model throughput or 4 GiB compliance is inferred.

Executable:
`artifacts/v2_0a_r/model-output/worker/target/release/horizon-full-layer-provider.exe`.
Receipt: `artifacts/v2_0a_r/model-output/result.json`, including all 50,304
candidate logits, per-layer evidence, norm/logit comparisons, synthetic token,
head times, and preservation checks. Pinned DLL digests are in sibling
`build.json`. Exact commands from the repository root:

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_model_output --parallel 2
cargo test --offline --manifest-path artifacts/v2_0a_r/model-output/worker/Cargo.toml
cargo build --offline --release --manifest-path artifacts/v2_0a_r/model-output/worker/Cargo.toml
artifacts/v2_0a_r/model-output/worker/target/release/horizon-full-layer-provider.exe --plan
artifacts/v2_0a_r/model-output/worker/target/release/horizon-full-layer-provider.exe --synthetic-full-layer
```

Worker tests passed 13, cache tests 137, core tests 84 (seven approval-gated
ignored), frontend tests six, frontend build, Rust formatting and six static
evaluator tests. Protected verification excluded saved state: 702 checked,
none missing; only the two previously documented test-only seam sources
differed. The saved-state discrepancy remains excluded/unresolved. No network,
checkpoint weights, production Qwen/runtime or Windows settings were changed.
The previous mixed-layer binaries and receipts remain preserved. Stop here.

## Checkpoint-format mixed-quantization 16-layer run (2026-11-10)

**PASS — CHECKPOINT-FORMAT-VALID 16 SYNTHETIC LAYERS.** One owned native
session executed layers 0–15 through Horizon's staged pinned CPU graphs and
real Rust expert cache. A resident native reference received the same inputs
and weights at each layer. The 416 stage groups / 1,542,288 finite values
matched bit-exactly; maximum absolute and relative error and RMSE were zero.
This is shared-native-kernel parity, not independent implementation or real
checkpoint-weight validation. It does not execute the output head or generate
a model token.

The format guard remains active. Before loading the test DLLs the worker
checks the SHA-256-pinned 195-tensor metadata manifest
(`e0b1964e644c29ece99dad259f917cc670c1dbfc635be8724dc42d59f96b5c73`),
checkpoint revision, names, dimensions, types, block sizes, strides and file
bounds for all 192 layer tensors and the three global tensors. Native prefix
and suffix boundaries independently check the actual tensor types and sizes.
All layers use Q4_K for attention Q/K/output and expert gate/up, and F32 for
normalization and router tensors. V and expert down use the types below.
Embedding metadata is Q4_K; the fixture decodes a synthetic Q4_K row, not a
checkpoint token embedding. The Q6_K output projection is audited but not run.
Synthetic Q4_K/Q6_K blocks are produced by installed native ggml quantizers.
The Q4_K expert-down copy uses 1,179,648 bytes per expert and 64 aligned
18,432-byte fragments; Q6_K uses 1,720,320 bytes and 64 aligned 26,880-byte
fragments. The maximum-sized raw source envelope remains padded for Q4_K;
only actual verified fragments are cached and bound.

The Rust cache namespace is `synthetic-olmoe-mixed-sixteen-v1`. For every row,
26 groups / 96,393 values were compared, expected and actual V/down types match, each nonzero layer's
input hash was checked against the preceding layer's output hash, its KV
owner carried the same original layer ID, and all comparisons were bit-exact.
KV hashes below fingerprint the captured position-0 K/V values; full backing
fingerprints for all 16 KV owners were rechecked before session destruction.
The full input/output hashes and gate-weight bits are in the result receipt.

| Layer | V expected=actual | Down expected=actual | Original selected experts in order | KV cell hash | Native ms |
|---:|---|---|---|---|---:|
| 0 | Q6_K=Q6_K | Q6_K=Q6_K | 57,31,5,10,41,11,15,29 | `75767c691ed00a61` | 1476.7 |
| 1 | Q6_K=Q6_K | Q6_K=Q6_K | 14,45,30,40,56,61,51,29 | `914443c8bd7ba2c4` | 1461.8 |
| 2 | Q4_K=Q4_K | Q4_K=Q4_K | 60,2,32,34,13,44,8,6 | `f4b7aecf788d0814` | 1546.7 |
| 3 | Q4_K=Q4_K | Q4_K=Q4_K | 33,17,54,59,48,60,43,1 | `b61da3d55079c505` | 1547.1 |
| 4 | Q6_K=Q6_K | Q6_K=Q6_K | 63,5,37,47,16,0,11,21 | `06dc63dadc726b7e` | 1464.3 |
| 5 | Q4_K=Q4_K | Q4_K=Q4_K | 36,20,51,62,4,57,35,61 | `225e5cc52f9f4003` | 1557.3 |
| 6 | Q4_K=Q4_K | Q4_K=Q4_K | 14,19,40,3,24,8,50,20 | `77efc6737a397f12` | 1543.1 |
| 7 | Q6_K=Q6_K | Q6_K=Q6_K | 39,54,38,7,23,12,49,60 | `521c4a6ca583c7fe` | 1497.8 |
| 8 | Q4_K=Q4_K | Q4_K=Q4_K | 22,43,53,23,11,25,27,41 | `2151161ea33d41a8` | 1551.9 |
| 9 | Q4_K=Q4_K | Q4_K=Q4_K | 42,26,0,63,52,57,10,5 | `6276f6fe7fd702f7` | 1547.5 |
| 10 | Q6_K=Q6_K | Q6_K=Q6_K | 14,44,9,20,56,61,30,46 | `aacd08e5858ec232` | 1464.6 |
| 11 | Q4_K=Q4_K | Q4_K=Q4_K | 45,29,3,60,55,13,1,44 | `e6c809cc7a0f2383` | 1548.1 |
| 12 | Q4_K=Q4_K | Q4_K=Q4_K | 2,17,49,12,28,23,33,59 | `39aa07dc001aacac` | 1546.8 |
| 13 | Q6_K=Q6_K | Q6_K=Q6_K | 32,48,63,4,6,58,30,47 | `dd9eb5f4627f9a28` | 1470.5 |
| 14 | Q6_K=Q6_K | Q6_K=Q6_K | 5,26,52,20,32,31,15,62 | `fa393e44451828ba` | 1466.5 |
| 15 | Q6_K=Q6_K | Q6_K=Q6_K | 51,35,9,19,61,50,14,24 | `b9385d4cde50b53e` | 1461.9 |

Layer 15's input matches layer 14's output; its final hidden-state SHA-256 is
`ad73cd2428ff3dd5e57392034c74eb2513da8450470f707cde7a4003f6842831`.
Each candidate held 1,024 fragment leases through synchronized native CPU
completion, with zero outstanding after release. Maximum pending reservation
was 73,728 bytes and maximum outstanding loads two. Peak cache payload was
32,636,928 bytes for Q6_K layers and 28,311,552 for Q4_K layers; cumulative
source-to-cache copying was 487,587,840 bytes. The focused three-layer run
tested the Q6_K-to-Q4_K transition and cancellation during the Q4_K suffix:
1,024 leases remained held until completion, followed by successful recovery.
The full run also tested native prefix cancellation in a separate owned session
and rejected the stale handle after teardown. Zero native suffix runs remained.

The checked worst-case component plan remained 595,089,280 bytes under the
671,088,640-byte ceiling, leaving 75,999,360 bytes. It covers the existing
two-layer plan plus fourteen additional upper-bound weight backings, 1 MiB
weight contexts, and 2 MiB KV owners. All-Q6 sizing is conservative for this
mixed fixture; reference/candidate graphs run sequentially. The plan is not a
process-wide memory cap. Largest **sampled** candidate private bytes and
working set were 347,729,920 and 335,441,920 bytes; actual process peaks and
whole-system physical memory were not measured. Final worker wall time was
25.81 s including cancellation test; its main 16-layer interval was 24.32 s.

Executable:
`artifacts/v2_0a_r/mixed-layer/worker/target/release/horizon-full-layer-provider.exe`.
Result, all routes/hashes and per-layer timing:
`artifacts/v2_0a_r/mixed-layer/result.json`. Focused Q4_K cancellation result:
`artifacts/v2_0a_r/mixed-layer/focused.json`. Native DLL hashes and lengths:
`artifacts/v2_0a_r/mixed-layer/build.json`.

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_mixed_layer_prefix horizon_mixed_layer_exec --parallel 2
cargo test --offline --manifest-path artifacts/v2_0a_r/mixed-layer/worker/Cargo.toml
cargo build --offline --release --manifest-path artifacts/v2_0a_r/mixed-layer/worker/Cargo.toml
artifacts/v2_0a_r/mixed-layer/worker/target/release/horizon-full-layer-provider.exe --plan
artifacts/v2_0a_r/mixed-layer/worker/target/release/horizon-full-layer-provider.exe --mixed-focused
artifacts/v2_0a_r/mixed-layer/worker/target/release/horizon-full-layer-provider.exe --synthetic-full-layer
```

Worker tests passed 12, cache tests 137, core tests 84 (seven approval-gated
ignored), frontend tests six, frontend build, formatting and six static
evaluator tests. Protected verification excluded the saved-state path: 702
entries checked, none missing; only the two previously documented test-only
seam source differences remain. The saved-state discrepancy was not rechecked.
No network, checkpoint weights, output-head execution or production inference
was used. Stop after this result.

## Sixteen-layer owned-session execution attempt (2026-11-10)

**PARTIAL — highest checkpoint-format-compatible layer: 1.** A new test-only
16-layer session and Rust loop were built and executed. Each layer used the
previous computed hidden vector, the pinned staged CPU operations, an
independent native router, and the real Rust cache. The session retained all
16 per-layer KV and weight owners; all K/V backing fingerprints were checked
before teardown. The checked allocation plan was 595,089,280 bytes under the
authorized 671,088,640-byte ceiling, leaving 75,999,360 bytes.

The first exploratory run reached indices 0–15 and compared 1,542,288 values
bit-exactly with its resident reference, but it reused the old fixture's
**Q6_K attention V and Q6_K expert down for every layer**. The verified
checkpoint manifest instead specifies Q4_K for both of those tensors on layers
2, 3, 5, 6, 8, 9, 11 and 12. Thus the exploratory run is not the requested
checkpoint-format 16-layer result. Its receipt is preserved as
`artifacts/v2_0a_r/sixteen-layer/uniform-q6-exploratory.json`; it must not be
treated as a valid full-layout PASS. Layers 0 and 1 have Q6_K V/down and are
compatible with the fixture. The exploratory run's largest sampled private /
working-set readings were 356,667,392 / 344,174,592 bytes; its wall time was
26.97 s. These are samples and synthetic timings, not whole-process peaks,
physical-memory compliance or model throughput.

Both the Rust runner and native prefix now reject a layer requiring the
unsupported Q4_K V/down layout before executing that layer. The guarded run
completed layers 0 and 1 and stopped at layer 2 with:

```text
layer 2: checkpoint attention V and expert down are Q4_K; this fixture supports Q6_K only
```

Its error path rechecked both retained KV owners, confirmed zero live native
suffix work, destroyed the session and rejected the stale handle. Wall time
was 3.62 s. Layer 0 selected `[57,31,5,10,41,11,15,29]`; layer 1 selected
`[14,45,30,40,56,61,51,29]`. Their reference/provider stages and gate bits
were exact, and layer 1 consumed layer 0's computed output. The guarded run
does not emit a complete 16-layer result. The earlier two-layer owned-session
run separately tested cancellation during prefix and suffix evaluation.

The precise repair is to carry the verified per-layer V/down tensor types
through synthetic quantization, prefix tensor descriptors, expert-fragment
lengths and validation, native selected-tensor allocation and Rust FFI buffer
lengths. It must retain the 640 MiB bound, block alignment, exact identity,
lease fencing and native Q4_K arithmetic. Those changes were not implemented
or tested here; relaxing the format guard would conceal the mismatch.

Executable:
`artifacts/v2_0a_r/sixteen-layer/worker/target/release/horizon-full-layer-provider.exe`.
Final guarded diagnostics:
`artifacts/v2_0a_r/sixteen-layer/guarded-stderr.log`. Commands:

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_sixteen_layer_prefix --parallel 2
cargo test --offline --manifest-path artifacts/v2_0a_r/sixteen-layer/worker/Cargo.toml
cargo build --offline --release --manifest-path artifacts/v2_0a_r/sixteen-layer/worker/Cargo.toml
artifacts/v2_0a_r/sixteen-layer/worker/target/release/horizon-full-layer-provider.exe --plan
artifacts/v2_0a_r/sixteen-layer/worker/target/release/horizon-full-layer-provider.exe --synthetic-full-layer
```

The final guarded command returned 1 as designed. The initial Rust build
failed with E0631 for an array-to-slice function pointer; wrapping the call in
a closure fixed it. Worker tests passed 10, cache tests 137, core tests 84
(seven approval-gated ignored), frontend tests six, frontend build, Rust
format checks and six static evaluator tests passed. Protected verification
excluded the saved-state path entirely: 702 entries checked, none missing,
and only the two documented test-only seam sources differed. The saved-state
discrepancy was not rechecked. No model weights, network, saved-state content,
production runtime or Windows settings were accessed for modification.

## Sixteen-layer owned-session preflight (2026-11-10)

**BLOCKED before execution:** extending the current retained-weight ownership
unchanged exceeds the authorized 416 MiB named-component ceiling. No new
layers were run, no implementation or native binary was changed, and no
model, network, GPU, or saved-state access occurred.

The verified two-layer plan is 395,917,440 bytes. Each completed layer in the
current session retains its 2,097,152-byte F16 KV allocation **and** an
`AcceptedWeights` owner: up to 11,080,832 bytes of backing plus a 1,048,576-byte
GGML metadata context. Fourteen additional owners therefore add:

| Component | Bytes |
|---|---:|
| 14 additional KV states | 29,360,128 |
| 14 additional weight backings, including allowed padding | 155,131,648 |
| 14 additional weight metadata contexts | 14,680,064 |
| Existing two-layer plan | 395,917,440 |
| **Conservative unchanged-ownership plan** | **595,089,280** |
| Authorized ceiling | 436,207,616 |
| **Over ceiling** | **158,881,664** |

The proposed 425,277,568-byte figure accounts for the additional KV states
but omits the retained weight owners and their contexts. The smallest
justified ceiling using this existing conservative allocation accounting is
595,089,280 bytes (567.52 MiB); it is not a demonstrated lower bound for a
redesigned fixture. Native `hzn_owned_status` currently requires both the KV
and corresponding `AcceptedWeights` to remain present, and the model retains
the layer tensor pointers. There is no implemented release operation or test
showing that those weights can be detached safely after completion while KV
remains valid. The pinned KV object also holds model/hparams references and
has model-dependent operations. Consequently this preflight did not assume
weight-buffer reuse or reduce the safety reserve. The existing session also
explicitly caps completed layers at two; that bound was not changed.

Read-only protected verification deliberately excluded
`%APPDATA%/local.horizon.desktop/state.json`, as requested: of the other 702
entries none were missing and only the two previously documented test-only
seam sources differed. The previously recorded state-file discrepancy remains
unverified in this task. No protected baseline was rewritten. No new test,
build, process-memory sample, timing or 16-layer numerical result exists.
The previous two-layer executable and evidence remain historical.

## Persistent model/KV session implementation (2026-11-10)

**PASS — PERSISTENT MODEL/KV OWNERSHIP**, for two complete synthetic layers.
The test-only Rust worker executed layer 0 and layer 1 through one owned native
session and Horizon's real expert cache. The native prefix and MoE suffix use
the existing Horizon-controlled staged CPU graphs and the pinned
llama.cpp/ggml operations; this is not normal `llama_context` execution or
independent model validation.

`full_layer_owned.cpp` implements a checked opaque generation token for one
active session. Its `OwnedSession` constructs `SyntheticModel` first and owns
the accepted per-layer weight backing and layer-specific `llama_kv_cache`
objects. C++ member destruction is ordered KV caches, weights, then model and
its hparams. Prefix graph/scheduler/backend objects are scoped to each call;
they synchronize and retire before its KV is published or the call returns.
The suffix is synchronized before Rust releases its fragment leases. Destroy
serializes with prefix execution, checks native prefix activity, and rejects
stale tokens; Rust destroys the session after suffix completion. Cancellation
uses generation-tagged atomic state and cannot unwind across FFI. This fixture
accepts IDs 0–15 at its native boundaries but caps retained layers at two.

The layer-0 output SHA-256 and layer-1 input SHA-256 both equal
`4f37b606f0d2ee41b97c0ba41cb0a8e652742c0e862db02a89bc986c3fa5960c`.
The layer-1 output SHA-256 is
`6220e1ca0adeaeb47b04f77b8e483e506c296a034cffd5f7bf71c4492f31ae80`.
Native routing selected `[57,31,5,10,41,11,15,29]` and
`[14,45,30,40,56,61,51,29]` for layers 0 and 1. IDs, gate-weight bits and
resident/provider outputs agreed: 52 stage groups and 192,786 values were
bit-exact, maximum absolute/relative error and RMSE zero. Layer-specific KV
IDs were 0 and 1; both complete K/V backing fingerprints were checked again
after layer 1, before session destruction. Captured KV content hashes were
`75767c691ed00a61` and `914443c8bd7ba2c4`.

The worker retained 1,024 cache-fragment leases per layer through native CPU
completion. Layer-0's nine fault cases and layer-1's active suffix-cancellation
case rejected safely and recovered with zero live suffix work or outstanding
leases; active suffix cancellation observed 1,024 leases. A separate owned
session was cancelled while its prefix CPU graph was evaluating: no KV was
published, the session destroyed successfully, and its stale token was
rejected. The native handle smoke test also passed create, capacity, cancel,
destroy and stale-token checks. No destroyed pointer was dereferenced.

The checked named-component plan is **395,917,440 bytes** under the authorized
**436,207,616-byte** ceiling, leaving 40,290,176 bytes. It retains the prior
378,545,152-byte plan and adds 11,080,832 bytes for the extra retained native
weight backing, 2,097,152 bytes for the extra retained KV owner, and 4,194,304
bytes for session/model/metadata. Native model metadata and per-layer KV and
weight sizes are checked against fixed bounds. This is a component plan, not a
whole-process cap. Largest sampled candidate process readings were 155,365,376
private bytes and 158,527,488 working-set bytes; they are samples, not peaks.
Per-suffix native arena/context use was 53,510,320 / 38,763,152 bytes. Final
worker wall time was 6.61 s, including cancellation testing; the two-layer
internal interval was 5.00 s. No whole-system memory measurement was made.

Executable:
`artifacts/v2_0a_r/owned-layer/worker/target/release/horizon-full-layer-provider.exe`.
Receipt: `artifacts/v2_0a_r/owned-layer/result.json`. Test-only native DLLs
and handle smoke executable are in
`artifacts/v2_0a_r/native/build-provider-fixed2/owned-layer-bin/Release/`.
The pinned DLL lengths and hashes are in `artifacts/v2_0a_r/owned-layer/owned-build.json`.

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_owned_layer_prefix horizon_owned_layer_exec horizon_owned_session_smoke --parallel 2
$env:PATH=(Resolve-Path 'runtimes/llama-b12015').Path+';'+$env:PATH
$exe=(Resolve-Path 'artifacts/v2_0a_r/native/build-provider-fixed2/owned-layer-bin/Release/horizon_owned_session_smoke.exe').Path
$dll=(Resolve-Path 'artifacts/v2_0a_r/native/build-provider-fixed2/owned-layer-bin/Release/horizon_owned_layer_prefix.dll').Path
& $exe $dll
cargo test --offline --manifest-path artifacts/v2_0a_r/owned-layer/worker/Cargo.toml
cargo build --offline --release --manifest-path artifacts/v2_0a_r/owned-layer/worker/Cargo.toml
artifacts/v2_0a_r/owned-layer/worker/target/release/horizon-full-layer-provider.exe --plan
artifacts/v2_0a_r/owned-layer/worker/target/release/horizon-full-layer-provider.exe --synthetic-full-layer
```

The worker's 10 tests passed; cache tests passed 123 unit plus 14 integration;
core tests passed 84 with seven approval-gated tests ignored. Frontend tests
(6), frontend build, both Rust formatting checks, and six static evaluator
tests passed. The first new status-digest build failed with MSVC C2039 because
this pinned API has no `get_v_storage`; the final implementation uses the
verified `get_v` view and rebuilt successfully. The protected checker reported
703 checked, none missing and the same three recorded mismatches: two
test-only seam sources and the saved-state hash. No baseline was rewritten.
No network, learned weights, production Qwen, saved-state or Windows setting
was accessed for modification. Stop at this two-layer result.

## Owned model/KV repair inspection (2026-11-10)

**BLOCKED — requested persistent-session implementation and executable were
not completed.** The current prefix still creates `SyntheticModel` and
`llama_kv_cache` locally for each call. The cache stores references to the
model and its hparams; retaining the cache after returning without retaining
its model would be unsafe. The existing CPU scheduler synchronizes before
teardown, but no checked session handle currently owns that model, both
layer-specific KV caches, and the dependent graph lifecycle across calls.
The prefix and suffix continue to reject layer IDs above 1. No source or
runtime binary was modified in this inspection, and no new native execution,
compilation, cancellation test, or numerical parity result was produced.

The two-layer plan's 378,545,152 bytes includes two 2 MiB KV owners. Retaining
layer 0 while layer 1's reference and candidate KV owners are live adds at
least 2,097,152 bytes, giving a preliminary 380,642,304 bytes before any new
session/model/metadata allocations. This is not a verified complete bound or
an enforced 416 MiB session plan. The smallest repair is a test-only checked
opaque session that owns a stable model and KV objects, closes graph work
before cache/model destruction, and accounts for all new live allocations;
the Rust cache integration then needs to invoke it and prove full-layer
parity and cancellation. This is unfinished engineering work, not evidence
that the pinned API makes such a session impossible.

`python -B scripts/verify_v2_0a_r_protected.py` checked 703 files with no
missing files and the same three recorded mismatches: two intentional
test-only seam-source changes and the saved-state hash. The saved-state file
remains 3,857 bytes, last written 2026-11-02T11:12:07.7707209Z, with SHA-256
`9464ed76f6f0097e95253eb32d84aa407052e2291617c37d01bdd60b050ca259`.
Its contents and baseline were not changed. No network or weight reads were
made. The prior two-layer executable and results remain historical.

## 416 MiB authorization follow-up (2026-11-10)

**BLOCKED: persistent native KV ownership is not implemented.** The user
authorized a 436,207,616-byte component ceiling for this synthetic experiment.
The previous 410,002,432-byte estimate leaves 26,205,184 bytes, but it counts
KV payloads only and does not verify the additional owner, model, metadata and
FFI lifetime allocations needed to retain the caches. It is not an enforced
16-layer allocation plan.

The existing `prefix_run` in
`artifacts/v2_0a_r/native/runtime-harness/prefix_adapter_layered.cpp` creates a
local `unique_ptr<llama_kv_cache>` and destroys it on return. Its caller in
`full_layer_prefix.cpp` also creates a local `SyntheticModel`. The pinned
`llama-kv-cache.h` stores references to both `llama_model` and `llama_hparams`,
so keeping the cache after that model dies would leave dangling references.
The native prefix and suffix also explicitly reject layer IDs above 1, and
the Rust worker invokes only layers 0 and 1. A checked, owned persistent
model/KV handle with completion-fenced teardown and bounded allocations is
needed before those layer limits can safely be extended. No such handle was
implemented or tested in this follow-up; the limit is an implementation
blocker, not proof that the pinned API cannot support one.

No native build, 16-layer run or new parity test was performed. The prior
two-layer result remains historical. Read-only hashing found the same three
protected mismatches: the two documented test-only source edits and the
saved-state file, whose current SHA-256 remains
`9464ed76f6f0097e95253eb32d84aa407052e2291617c37d01bdd60b050ca259`.
The saved-state file and its baseline were not changed. No network or weight
access occurred.

## 16-layer synthetic forward-pass preflight (2026-11-10)

**BLOCKED before execution by the existing component ceiling.** No layer beyond
the prior two-layer result was run, no runtime source was changed, and no
network or model-weight access occurred.

### Saved-state reconciliation

The protected manifest entry is
`C:\Users\pkuma\AppData\Roaming\local.horizon.desktop\state.json`.
Read-only metadata/hash inspection found:

| Property | Value |
|---|---|
| Size | 3,857 bytes |
| Created (UTC) | 2026-11-02T11:11:53.4012442Z |
| Last written (UTC) | 2026-11-02T11:12:07.7707209Z |
| Expected SHA-256 | `09b83cd43f4121bb80e50eb4ea18ed16dcce790f16549f5b9d389ea7b2995250` |
| Current SHA-256 | `9464ed76f6f0097e95253eb32d84aa407052e2291617c37d01bdd60b050ca259` |

The file differs from the V1.9.5F baseline and its timestamp predates this
task. Its contents were not read, printed, changed, restored or rebaselined.
The two test-only native/Rust seam source changes remain the already documented
exceptions. No task command launched the desktop app or wrote application
state; future test commands must continue to avoid that state path.

### Checked KV requirement

The existing component plan is `378,545,152` bytes and includes a
`two_KV_owners` allocation of `4,194,304` bytes. The native fixture measures
one layer-specific F16 K/V owner at `2,097,152` bytes for 256 cells. A
16-layer forward pass that retains one candidate KV state per layer requires
`33,554,432` bytes. During sequential resident-reference comparison, one
additional current-layer reference KV owner requires `2,097,152` bytes, so
the simultaneous KV peak is `35,651,584` bytes (17 owners). Replacing the
existing 4 MiB KV term gives:

```text
378,545,152 - 4,194,304 + 35,651,584 = 410,002,432 bytes
```

That minimum unchanged-components plan is `391.01 MiB`, exceeding the fixed
`402,653,184`-byte / 384 MiB envelope by `7,349,248` bytes (7 MiB). It retains
the previous plan's one-layer expert/cache, graph/workspace, captures and
safety reserve. The layer KV states cannot be reused for one another without
losing layer identity/state. No allocation was made and no memory-ceiling
increase is assumed. The experiment therefore stopped at preflight.

The existing executable is also explicitly a two-layer harness: the native
prefix validates `layer_id < 2`, and the worker invokes layers 0 then 1 before
its layer-1 perturbation check. Neither bound was changed. A later attempt
would need an explicitly permitted memory plan and a narrow loop/identity
extension that retains all 16 candidate KV owners while preserving sequential
resident comparison; it must re-run the same safety checks before execution.

### Preflight commands and outcome

Read-only checks run:

```powershell
$p='C:\Users\pkuma\AppData\Roaming\local.horizon.desktop\state.json'
Get-Item -LiteralPath $p | Select-Object FullName,Length,CreationTimeUtc,LastWriteTimeUtc
(Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash
python -B scripts/verify_v2_0a_r_protected.py
```

The verifier checked 703 entries, found none missing, and reported three
mismatches: the state-file discrepancy above plus the two previously
documented test-only source edits. No native build, Rust suite, frontend test,
or 16-layer evaluation was run for this preflight-only task because no code
changed and the checked memory plan already fails the required ceiling. The
previous two-layer executable and evidence remain unchanged.

## Follow-up: two connected complete synthetic layers (2026-11-10)

**PASS — TWO COMPLETE CONNECTED LAYERS, synthetic weights only.** The same
Horizon-controlled staged CPU path used for the layer-0 result now executes two
distinct layer-indexed computations. It does not instantiate a normal
`llama_context`; native layer prefix and MoE operations use the pinned
llama.cpp/ggml CPU implementation, and the Rust worker uses Horizon's actual
bounded cache. No model weights or network requests were used.

### Execution and parity

The executable is
`artifacts/v2_0a_r/full-layer/worker/target/release/horizon-full-layer-provider.exe`.
Its per-run evidence is
`artifacts/v2_0a_r/full-layer/two_layer_result.json`; expected cancellation
diagnostics from fault injection are in the sibling `two_layer_stderr.log`.
The pinned CPU libraries are in
`artifacts/v2_0a_r/native/build-provider-fixed2/full-layer-bin/Release/`.

For each layer, the staged prefix ran 19 attention/normalization/router stages
over 34,953 values, and the native MoE suffix ran seven projection/fusion/
reduction/residual groups over 61,440 values. Resident and Rust-cache-backed
results were bit-exact in both parts: 26 groups and 96,393 values per layer;
52 groups and 192,786 values overall. Maximum absolute and relative error and
RMSE were zero. Reference and candidate retained the exact routing order and
gate-weight bit patterns.

- Layer 0 selected `[57, 31, 5, 10, 41, 11, 15, 29]` and produced hidden-state
  SHA-256 `4f37b606f0d2ee41b97c0ba41cb0a8e652742c0e862db02a89bc986c3fa5960c`.
- Layer 1 selected `[14, 45, 30, 40, 56, 61, 51, 29]`. Its recorded input
  SHA-256 is the layer-0 final-hidden SHA above; it did not receive the original
  embedding input. Its resident and provider output SHA-256 is
  `6220e1ca0adeaeb47b04f77b8e483e506c296a034cffd5f7bf71c4492f31ae80`.

Layer 0 and layer 1 KV computations reported separate native cache layer IDs
(`0` and `1`) and different content hashes (`75767c691ed00a61` and
`914443c8bd7ba2c4`). Each per-layer KV/context allocation was released after
its dependent CPU graph completed. This is one synthetic position through two
layers, not multi-token KV continuity. The perturbation check changed the
layer-1 weights, changed layer 1's output, and preserved the previously
computed layer-0 output. A Rust provider identity test also binds expert 41 at
layers 0 and 1 and verifies different cache identities.

### Cache lifetime and resources

Both layers used the same bounded source payload size, 32,636,928 bytes,
copied into their selected cache fragments. Peak active leases were 1,024 per
layer and outstanding leases returned to zero only after synchronous native
completion. Cancellation during layer-0 and layer-1 native evaluation observed
all 1,024 leases still held; recovery completed with zero outstanding leases
and zero live native workers. The layer-0 fault matrix ran nine rejection /
recovery cases; layer 1 ran the active-evaluation cancellation and recovery
case. The same expert ID is part of a key that also includes model identity,
layer, projection and generation.

The checked component plan remained 378,545,152 bytes against the existing
402,653,184-byte ceiling, leaving 24,108,032 bytes. Per-layer component
allocation is sequential; the cross-layer value retained is the computed
2,048-value hidden vector. Largest sampled candidate process values were
126,763,008 private bytes and 132,083,712 working-set bytes. They are
time-of-sample readings, not a measured process peak or whole-system physical
memory bound. The plan is not evidence of 4 GiB compliance.

In the final run, the worker took 7.175 s wall-clock (6.825 s timed inside the
worker, including bounded fault/recovery checks). Layer prefix times were
1.450 s and 1.251 s; complete native reference/candidate path times were
1.911 s and 1.684 s. Cache-backed suffix evaluation took 221.84 ms and
209.27 ms, including binding/materialization (11.28 ms and 5.46 ms reported
for binding). These are synthetic fixture timings, not model throughput.

### Build and verification

Final commands:

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_full_layer_prefix horizon_full_layer_exec --parallel 2
cargo build --offline --release --manifest-path artifacts/v2_0a_r/full-layer/worker/Cargo.toml
cargo test --offline --manifest-path artifacts/v2_0a_r/full-layer/worker/Cargo.toml
artifacts/v2_0a_r/full-layer/worker/target/release/horizon-full-layer-provider.exe --plan
artifacts/v2_0a_r/full-layer/worker/target/release/horizon-full-layer-provider.exe --synthetic-full-layer
```

The final incremental native build took 5.78 s; the Rust release build took
0.14 s. The worker's ten provider identity, metadata, budget, cancellation,
lease and recovery tests passed. The separate `cargo test --offline
-p horizon-cache-prototype --features native-seam` run passed 123 unit and 14
cache integration tests; `cargo test --offline -p horizon-core`, `npm test`,
`npm run build`, `cargo fmt --all -- --check`, and
`python -B scripts/test_code_verification_static.py` also passed.

The protected check examined 703 entries and found no missing files. It
reported three mismatches: the two previously documented, intentional
test-only native/Rust seam edits above and the AppData `state.json`. That
state file's last-write time is 2026-11-02, before this run; this task did not
write it. Its baseline SHA-256 is
`09b83cd43f4121bb80e50eb4ea18ed16dcce790f16549f5b9d389ea7b2995250`, and it
differs from the current SHA-256
`9464ed76f6f0097e95253eb32d84aa407052e2291617c37d01bdd60b050ca259`; it
remains a preservation discrepancy rather than a verified match. No baseline
hash was rewritten. No production Qwen/runtime or saved conversation was
intentionally modified.

This PASS covers two connected synthetic native layers only. It does not use
learned weights, execute layer 2–15, instantiate normal `llama_context`,
validate an independent model implementation, or establish whole-process or
4 GiB memory compliance. Stop here; do not begin the 16-layer run or retrieve
weights automatically.

## Follow-up: complete layer-0 path with the Rust cache (2026-11-10)

**PASS — COMPLETE HORIZON LAYER (synthetic weights only).** This follow-up
reused the V1.9.5F native attention/KV prefix and connected its current-run
post-attention activation, residual and router trace to the pinned native MoE
graph with Horizon's real Rust cache. One complete OLMoE-shaped layer 0 ran
from input normalization through final residual. It did **not** use a normal
`llama_context` graph: this is Horizon's bounded staged native graph using
pinned llama.cpp/ggml CPU operations. No model weights or network requests
were used.

### Execution and parity

`full_layer_prefix.cpp` wraps the existing V1.9.5F prefix adapter. It executes
the synthetic embedding row, input normalization, Q/K/V, Q/K normalization,
NEOX RoPE, causal attention, F16 KV write, attention output/residual,
post-attention normalization and a native router trace. Prefix reference and
staged paths matched across 19 stages / 34,953 values (max absolute error 0,
RMSE 0); the KV allocation was 2,097,152 bytes. The suffix receives the
current run's postnorm activation and router bytes.

`full_layer_exec.cpp` builds the pinned
`llm_graph_context::build_moe_ffn` graph with that activation, residual and
router. Native routing is evaluated in the graph. Its `ggml_map_custom2`
resolver depends on evaluated selected IDs and gate weights; the three
Q4_K/Q6_K projection views depend on the resolver result, and native
`ggml_mul_mat_id` operations consume those views. The Rust callback checks
route identity and gate bits, fills 1,024 fragments through four bounded
Horizon cache shards, and holds leases through CPU graph synchronization.
The graph then executes gate, up, SwiGLU, down, weighted mixture and final
residual. The resident reference uses the same synthetic quantized bank and
the same pinned native operations.

The router selected original IDs `[57, 31, 5, 10, 41, 11, 15, 29]`. Reference
and provider router logits/probabilities, selected order and gate-weight bits
matched. The seven suffix groups (gate, up, SwiGLU, down, weighted
contributions, mixture, final output) covered 61,440 values. All were
bit-exact: max absolute/relative error 0, RMSE 0. Combined with prefix this is
26 stage groups / 96,393 values. This is shared-native-kernel parity, not an
independent model-correctness validation.

### Identity, lifetime and resources

The Rust worker uses the explicit synthetic namespace
`synthetic-olmoe-layer0-fixture-v1`. A cache bundle is tied to that source-bank
identity, layer, original expert, projection/fragment identity, digest and
generation. The native callback passes layer 0 and original IDs. Existing
provider tests bind the same expert numbers in layers 0 and 1 and verify
distinct identities; layer 1 was **not** executed here.

The checked component plan was 378,545,152 bytes versus the unchanged
402,653,184-byte ceiling (24,108,032 bytes headroom). Cache payload peaked at
32,636,928 bytes; the same amount was copied into cache. Peak lease count was
1,024. Cancellation during native evaluation observed all 1,024 leases still
held; after CPU synchronization and teardown, native-live and outstanding
lease counts were both zero. Nine bounded synthetic fault/recovery cases
passed, including cancellation, stale generation, invalid projection/order,
bind failure, corruption/shutdown, post-evaluation failure and route/gate
mismatch.

At the native candidate sample, GGML arena usage was 53,510,320 bytes and
context usage 38,763,152 bytes. Read-only process samples were 126,181,376
private bytes and 131,440,640 working-set bytes. These are samples, not a
measured process peak or system-memory bound. Suffix reference/candidate and
warm replay took 377.95 ms in the timed worker interval; candidate graph
evaluation was 173.22 ms and Rust binding/materialization 21.68 ms. The full
shell command took about 4.1 s; the worker's timed safety/fault trace ended at
about 1.42 s after its diagnostic timer began. Prefix-only wall time was not
separately captured.

### Build and acceptance commands

Native libraries:
`artifacts/v2_0a_r/native/build-provider-fixed2/full-layer-bin/Release/horizon_full_layer_prefix.dll`
and `.../horizon_full_layer_exec.dll`. Rust executable:
`artifacts/v2_0a_r/full-layer/worker/target/release/horizon-full-layer-provider.exe`.
Captured run: `artifacts/v2_0a_r/full-layer/result.json`.

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_full_layer_prefix horizon_full_layer_exec --parallel 2
cargo test --offline --manifest-path artifacts/v2_0a_r/full-layer/worker/Cargo.toml
cargo build --offline --release --manifest-path artifacts/v2_0a_r/full-layer/worker/Cargo.toml
artifacts/v2_0a_r/full-layer/worker/target/release/horizon-full-layer-provider.exe --synthetic-full-layer
cargo test --offline -p horizon-cache-prototype --features native-seam
cargo test --offline -p horizon-core
cargo fmt --all -- --check
cargo fmt --manifest-path artifacts/v2_0a_r/full-layer/worker/Cargo.toml -- --check
python -B scripts/verify_v2_0a_r_protected.py
```

Results: native targets passed (final incremental build 7.47 s); worker tests
**10 passed**; release build and executable passed; cache crate **123 unit +
14 integration tests passed**; core **84 passed, 7 approval-gated tests
ignored**; both format checks passed. The protected check covered 703 entries:
701 matched and the same two intentionally changed test-only sources remained
mismatched. The baseline was not rewritten. The baseline contains hashes but
not original source bodies, and this workspace has no Git metadata, so an
exact textual before/after diff was unavailable. The scoped changes are the
test-only layer-aware native callback fields in `native-seam/seam.cpp` and
Rust callback/cache identity handling and tests in `routing/seam.rs`; the
production Qwen backend and runtime DLLs were untouched.

| Protected test-only source | Original SHA-256 | Current SHA-256 |
|---|---|---|
| `crates/horizon-cache-prototype/native-seam/seam.cpp` | `50b1d17c169a5aa14d39ac75b4426a911164866feaafe49fcf402ea1576a79a9` | `28fea5079104d986365d7604ea75973ad7b2f7456c1579fe8737aaa86ff0afd8` |
| `crates/horizon-cache-prototype/src/ggml_parity/ffi/routing/seam.rs` | `51c5d1d34da9153f8e3bb9d9bba79dd94a387d42371cdf93d1a654e18aee649f` | `2db307753699c21bcd35961199401b0ac5508b2a805fb187bf0d4ec18afbf499` |

This closes the one-layer synthetic acceptance task only. It does not execute
layer 1, use learned weights, run normal `llama_context`, generate a
pretrained token or establish 4 GiB physical-memory compliance. Stop here;
do not start layer 1 or the 16-layer run automatically.

---

Date: 2026-11-10

## Verdict: PARTIAL — execution-time Rust provider works inside the native MoE graph

The failed construction-time selection was replaced in the isolated pinned
runtime fork by graph nodes with explicit dependencies. A compiled native CPU
graph now evaluates its router, invokes Horizon's actual Rust cache from a CPU
custom-op callback, materializes the selected quantized projections, and then
executes the dependent expert FFN operations. This is not a complete decoder
layer: attention, KV, normalization and the layer residual are not part of this
fixture. No model weights or network requests were used.

## Verified execution boundary

Pinned GGML 0.28.0 source at llama.cpp commit
`a34de8618b25dfc32ee43749db47d767a9f0a25d` provides the required dependency
chain:

1. `llm_graph_context::build_moe_ffn()` constructs the router, selected IDs and
   gate weights, then inserts the provider node. The provider's construction
   method reads no tensor payload.
2. `ggml_map_custom2()` creates a node whose `src[0]` and `src[1]` are the
   selected-ID and gate-weight tensors. The pinned CPU dispatcher executes
   `GGML_OP_MAP_CUSTOM2` only after these source nodes in the graph dependency
   order.
3. That callback calls the Rust `Provider::bind`, which validates the native
   IDs/weight bits, acquires cache leases and copies their Q4_K/Q6_K payloads
   into the three bounded custom projection tensors.
4. `ggml_custom_4d()` creates each projection tensor with the slot node as a
   source. The three `ggml_mul_mat_id()` operations consume those projections
   and the local slot IDs, so the router-resolution node is an explicit
   prerequisite to expert arithmetic.
5. CPU graph computation is synchronized before the C ABI call returns. Rust
   retains the binding until that return, then drops leases. The callbacks are
   `noexcept` on the C++ side; the Rust callback contains panics and returns an
   error code instead of unwinding over FFI.

The source seam is in the isolated copy at
`artifacts/v2_0a_r/native/source-provider-fixed2/src/llama-graph.cpp`
(`build_moe_ffn`, `build_moe_cache_slots`, `build_lora_mm_id`) and
`src/horizon-provider.h`. The custom-op contracts are in the same pinned copy's
`ggml/include/ggml.h`, `ggml/src/ggml.c`, `ggml/src/ggml-cpu/ggml-cpu.c` and
`ggml/src/ggml-cpu/ops.cpp`. The test uses one native graph evaluation; it does
not evaluate router memory early, clear the graph, or replay an expert suffix.

## Rust identity and fixture evidence

The experimental bank/cache key includes model, layer, expert and projection
identity. The binding checks model identity, layer, route order and gate bits,
projection metadata, cache generation and leases. The execution-time C ABI now
passes the native graph's `il` through the resolver and verification callbacks;
Rust validates `0..16` and constructs the `Route` with that value. A dedicated
FFI-to-provider test binds the same selected IDs at layers 0 and 1 and observes
24 distinct layer-specific cache identities for each binding. The broader
`layer_and_model_identity_prevent_same_expert_projection_aliasing` test also
confirms different source bytes for a same-numbered expert across layers.
This proves identity separation through the Rust callback, not a layer-1
native OLMoE graph execution.

The deterministic native router selected IDs
`[52, 3, 18, 33, 48, 63, 14, 29]`. The resident reference and Rust-cache
candidate preserved all eight IDs and gate-weight bit patterns. Six captured
FFN stage arrays (10,496 F32 values total) were bit-exact, including the final
expert-mixture output. The selected payload copy was 1,019,904 bytes; the Rust
cache recorded 24 misses and a 24-lease peak (eight experts times three
projections). Cancellation during CPU evaluation was observed with all 24
leases active; synchronization/teardown completed and the cache returned to
zero outstanding leases. The native function reported the expected cancelled
status, and the test passed its cleanup and recovery assertions.

## Build, test and resource results

The pinned test-only native runtime and bridge were built with:

```powershell
cmake -S artifacts/v2_0a_r/native/runtime-harness -B artifacts/v2_0a_r/native/build-provider-fixed2 -DHORIZON_LLAMA_SOURCE="$PWD/artifacts/v2_0a_r/native/source-provider-fixed2" -G "Visual Studio 18 2026" -A x64
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target llama horizon_native_seam_exec horizon_provider_hook_smoke horizon_runtime_smoke --parallel 2
```

The build exited 0; measured elapsed time for the final rebuild was 236.3 s.
It retained upstream C4244 warnings and did not replace a production DLL.
The native bridge is
`artifacts/v2_0a_r/native/build-provider-fixed2/exec-time-bin/Release/horizon_native_seam_exec.dll`.
Rust invoked it from
`target/debug/deps/horizon_cache_prototype-ec800e277d3dca93.exe` with the
actual cache callbacks. The DLL is pinned to the documented source revision
by `artifacts/v2_0a_r/native/execution-time-build.json`.

Focused command:

```powershell
cargo test --offline -p horizon-cache-prototype --features native-seam execution_time_resolver_runs_after_native_routing_with_real_rust_cache -- --nocapture
```

Result: **1 passed**. The native run measured a 44,896,256-byte conservative
component plan, 3,344,848-byte planned arena, 1,478,864 bytes used in the GGML
context, 6.52 ms graph evaluation, 4.08 ms Rust binding/materialization,
1,019,904 copied bytes, 17,248,256 sampled process private bytes and
23,588,864 sampled working-set bytes. These are fixture/process samples, not
whole-system RAM bounds. No 4 GiB claim is made.

Acceptance regressions:

| Command | Result |
|---|---|
| `cargo test --offline -p horizon-cache-prototype --features native-seam` | **122 unit + 14 cache integration passed**, 0 failed/ignored. Includes the new execution-time callback, Rust identity isolation, native FFN parity and existing cancellation/lease tests. |
| `cargo test --offline -p horizon-core` | **83 passed, 0 failed; 7 approval-gated tests ignored.** |
| `cargo fmt --all -- --check` | Passed. |
| `python -B scripts/verify_v2_0a_r_protected.py` | 703 checked; 701 match, 0 missing; two expected source-hash mismatches listed below. |

The protection check flags only the two research seam source files modified
for this experiment: `crates/horizon-cache-prototype/native-seam/seam.cpp` and
`crates/horizon-cache-prototype/src/ggml_parity/ffi/routing/seam.rs`. The
protected native runtime DLLs and Qwen backend were not changed. The prior
hash baseline was not rewritten to conceal these source changes.

## Remaining defect and smallest repair

The execution-time resolution boundary is now proven for the native MoE
subgraph, but **one complete OLMoE decoder layer has not been executed through
the Rust cache**. The remaining integration defect is the absence of a
full-model-context test path that carries this provider into the genuine
`llama_model_olmoe` graph together with its attention/KV state. In the pinned
overlay, `llama_context::graph_params()` still does not expose the experimental
provider; the passing fixture constructs `llm_graph_context` directly. The
provider FFI must also carry the native layer ID into the Rust `Route` before
any nonzero layer can bind safely.

The provider ABI now carries layer ID into `Route`. The remaining smallest
repair is a test-only provider setter in the pinned `llama_context`
graph-parameter path, followed by construction of the actual OLMoE architecture
graph with a valid synthetic CPU KV context and bounded tensors. Then execute
one complete layer and compare resident/provider outputs. Do not extend to two
layers until that complete-layer result passes.

No network, model weights, dependencies, production Qwen path or saved chats
were accessed. The legacy C++ mock smoke target remains only as a compatibility
build target and is not acceptance evidence for this result.

---

# V2.0A-R — Two-Layer Native Integration Attempt

Date: 2026-11-09

## Verdict: PARTIAL — complete transformer layers not executed

The pinned CPU runtime and two existing test executables are available, and
the current Rust cache-provider/native-seam tests pass. The requested
two-layer complete OLMoE execution did **not** run. The deepest current native
computation exercised by the provider smoke is `llm_graph_context::build_moe_ffn`
followed by CPU graph evaluation. It is a routed expert FFN fragment, not the
model's attention, KV, normalization, residual-complete layer graph.

## Executed evidence

Focused Rust cache/provider regression:

```powershell
cargo test --offline -p horizon-cache-prototype --features native-seam native_seam_ -- --nocapture
```

Result: **4 passed, 0 failed, 0 ignored** (4.65 s). These tests run the
existing native C++ staged-MoE seam and Rust `Provider` callbacks. They cover
the current fixed layer-0 synthetic bank, cancellation, leases, stale binding,
provider failure and shutdown behavior. They do not construct `llama_model_olmoe`
or run its full graph.

Existing pinned native executable:

```powershell
artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_provider_hook_smoke.exe
```

Result: exit 0, **67 ms** wall time in this run. It executed 16 sequential
synthetic native MoE FFN graph stages, compared resident and C++ mock-provider
outputs exactly, and emitted the fixture-only 32-logit argmax index 6. Its
provider is C++ mock storage/lease accounting, not the Horizon Rust cache.
The executable explicitly labels the result as not full transformer layers.
Peak process working set reported by the executable: **10,608,640 bytes**;
current private bytes at its sample: **2,093,056 bytes**. These measurements
belong to that small FFN fixture and do not estimate full-layer memory.

Final focused rebuild and rerun after this continuation:

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target llama horizon_provider_hook_smoke --parallel 2
artifacts/v2_0a_r/native/build-provider-fixed2/Release/horizon_provider_hook_smoke.exe
```

The incremental native build exited 0 in **5.135 s**. The rerun exited 0 in
**71 ms**, again showing 16 direct MoE FFN stages only. This run reported peak
working set **10,592,256 bytes** and sampled private bytes **2,076,672 bytes**;
these replace the earlier sample above as the final run's process readings.

Protected-file check:

```powershell
python -B scripts/verify_v2_0a_r_protected.py
```

Result: **703 checked, 0 missing, 0 mismatches**.

## Exact integration boundary still missing

The pinned model-specific implementation does contain a full OLMoE graph
builder (`llama_model_olmoe::graph::graph`) with attention, per-layer KV,
normalization, routing, FFNs and residuals. However, the isolated provider
overlay's `horizon_provider` field is only read by direct `llm_graph_context`
construction. The normal full-model path creates graph parameters in
`llama_context::graph_params()` (`artifacts/v2_0a_r/native/source-provider-fixed2/src/llama-context.cpp`,
around line 2708) and supplies the standard `moe_cache`, but does not supply
or expose a Horizon provider pointer. The graph parameter therefore retains
its default null provider on normal model execution. There is no current
test-only setter/constructor boundary for attaching the Rust provider to that
model context.

There is a second, independently verified Rust identity gap: in
`crates/horizon-cache-prototype/src/exact_routing.rs`, `key(expert, role)`
constructs every `ExpertId` with `layer: 0` (line 33), and `Bank::load`
rejects every ID whose layer is not zero (line 89). Thus the actual Rust cache
provider cannot distinguish layer 0 / expert N from layer 1 / expert N.

The current model graph's KV builder also requires a valid
`llama_memory_context_i` backed by the pinned KV-cache implementation; the
direct FFN harness does not create a `llama_context`, a model loader instance,
or KV memory. No `llama_model_olmoe` object or full graph was constructed in
this attempt, so no unsupported low-level object layout was guessed.

The pinned call order confirms why simply assigning the pointer is not yet a
safe complete-layer fix: `llama_context::graph_reserve()` calls
`model.build_graph(gparams)` before `ggml_backend_sched_reserve()` allocates
and assigns the graph, while the experimental provider hook is invoked from
`build_moe_ffn()` during that graph construction. Its current direct harness
can allocate and synchronously evaluate a router prefix itself; the normal
context scheduler has not yet reserved that full graph. The required boundary
is therefore a staged context execution point (router-prefix scheduling and
completion, provider bind, then expert-suffix scheduling), not just a pointer
setter.

The 2026-11-10 repair check confirms an additional constraint on that stage:
the current `horizon_cpu_provider_i::stage()` signature returns only the slot
tensor. It receives the selected-ID tensor by value and has no return channel
for owned activation, selected-ID, or gate-weight leaves. Even after the
context passes a provider pointer, it cannot safely resume from a newly
scheduled graph using the current interface. The correct native seam must
freeze the evaluated hidden state and exact routing outputs into owned inputs
before the prefix graph storage is reset or reused.

## V2.0A-R execution-time layer-identity continuation (2026-11-10)

The native callback ABI was extended with a separate layered entry point,
`hzn_seam_run_layered`, leaving the older V1.9.3R C ABI and DLL untouched.
The native resolver forwards its graph layer ID for both bind and post-compute
verification. Rust rejects out-of-range layer values and stores the supplied
layer in `Route`; the legacy route callback continues to use layer 0 only for
the separate legacy DLL. The layered ABI is exercised by the execution-time
native test, and the FFI identity test uses a two-layer synthetic manifest with
shared immutable backing bytes to isolate the identity behavior.

Native build command:

```powershell
cmake --build artifacts/v2_0a_r/native/build-provider-fixed2 --config Release --target horizon_native_seam_exec --parallel 2
```

It completed successfully in 7.87 s. The test-only DLL is
`artifacts/v2_0a_r/native/build-provider-fixed2/exec-time-bin/Release/horizon_native_seam_exec.dll`
(2,059,776 bytes, SHA-256
`0a86785c981234b7c8bf1f5d8c87e2420557b7300f50850fa83ade65288f4951`). The
execution-time build receipt was updated for this DLL only. Focused tests:

```powershell
cargo test --offline -p horizon-cache-prototype --features native-seam layered_ffi_uses_distinct_cache_identities_for_same_experts -- --nocapture
cargo test --offline -p horizon-cache-prototype --features native-seam execution_time_resolver_runs_after_native_routing_with_real_rust_cache -- --nocapture
```

Both passed. The first test materializes the same eight expert IDs at layers 0
and 1 through the Rust callback and checks that all 24 lease IDs carry the
requested layer. The second executes the native CPU router/MoE graph and
continues to prove bit-exact route/FFN parity, completion-protected leases and
cancellation cleanup. It remains an FFN-only fixture: D=256, F=256, one
synthetic layer index, 64 experts and top-8; it does not execute attention or
KV. Its prior measured 44,896,256-byte plan applies only to that fixture.

### Full-layer boundary and concrete blocker

The pinned full architecture is `llama_model_olmoe::graph` in
`src/models/olmoe.cpp`. It builds embedding input, attention normalization,
Q/K/V, Q/K normalization, RoPE, `build_attn` using
`build_attn_inp_kv()`, attention residual, FFN normalization, native MoE and
the final residual. In this revision, `build_attn_inp_kv()` requires a valid
`llama_kv_cache_context` through `llm_graph_params::mctx`; its K/V views and
input indices come from an initialized `llama_kv_cache`. The production
`llama_context` constructs that memory and its CPU scheduler before actual
evaluation. The current isolated executable constructs neither a
`llama_model_olmoe` graph nor `llama_context`; it manually invokes
`llm_graph_context::build_moe_ffn()` with a fabricated 256-wide fixture and a
prebuilt F32 router tensor. Therefore it has no native attention/KV output to
connect to that resolver.

Additionally, this fixture's Rust source bank and native projections use
D=F=256, with 36,864-byte Q4_K and 53,760-byte Q6_K projections. The actual
manifest geometry is D=2048/F=1024, making selected projection payloads
32,636,928 bytes for eight experts and requiring fragmented cache identities.
The current FFN fixture's 48 MiB plan cannot be reused as an actual-dimension
layer bound. No actual-dimension full-layer allocation was attempted.

### Protected test-only source changes

These two files were in the existing V1.9.5F protected snapshot and were
intentionally changed for the test-only resolver integration explicitly
requested in this task. Their prior hashes remain unchanged in the baseline;
the baseline was not rewritten.

| Path | Original SHA-256 | Current SHA-256 | Focused change |
|---|---|---|---|
| `crates/horizon-cache-prototype/native-seam/seam.cpp` | `50b1d17c169a5aa14d39ac75b4426a911164866feaafe49fcf402ea1576a79a9` | `28fea5079104d986365d7604ea75973ad7b2f7456c1579fe8737aaa86ff0afd8` | Layered callback typedef carries `layer`; resolver, projection verification and final verification pass the graph's `il`; exported run symbol is `hzn_seam_run_layered`. The target remains test-only and does not load or replace Qwen/runtime DLLs. |
| `crates/horizon-cache-prototype/src/ggml_parity/ffi/routing/seam.rs` | `51c5d1d34da9153f8e3bb9d9bba79dd94a387d42371cdf93d1a654e18aee649f` | `2db307753699c21bcd35961199401b0ac5508b2a805fb187bf0d4ec18afbf499` | Adds layered Rust ABI types/loader and `bind_layered`; the actual native layer argument populates `Route.layer`; preserves the legacy layer-0 callback for the old DLL; adds two-layer cache-identity FFI test. |

The original file bodies are not retained as source copies in the local
evidence bundle, so a byte-for-byte unified diff could not be regenerated.
The table records the exact reviewed semantic changes; the original and new
file hashes provide an auditable integrity comparison. Production Qwen,
installed runtime binaries, saved chats and pinned llama.cpp source files were
not modified by these two changes.

### Decision

**PARTIAL — layered Rust provider identity is now carried over the execution-
time native callback, but no complete OLMoE layer executed.** The deepest
executed operation remains the pinned native CPU router plus quantized expert
FFN and reduction graph, now with a layer-aware callback ABI. Attention,
KV-cache writes/reads, attention and FFN residuals, and complete hidden-state
parity remain unexecuted.

The smallest next repair is one test-only synthetic `llama_model_olmoe` setup
that supplies authentic-sized layer tensors and a valid CPU
`llama_kv_cache_context` to the pinned architecture graph, then routes its
native layer index through the already working layered Rust callback. This
must replace—not supplement with a parallel math implementation—the direct
`build_moe_ffn()`-only harness before a complete-layer result can be claimed.

## Scope and non-results

- No network, model-weight, or checkpoint access occurred.
- No dependency, production DLL, Qwen inference, or chat data changed.
- No complete OLMoE layer or distinct-layer KV state was executed.
- A Rust-provider layer-1 identity binding was executed, but not through a
  layer-1 model graph.
- The 384 MiB component ceiling was not exercised by a full-layer process.

