"""Render actual local evidence; no native execution or network operations."""
import json
import re
import time
from pathlib import Path
from prepare_v1_9_5d import ROOT, OUT, digest
from time_v1_9_5d import record


def read(name):return json.loads((OUT/name).read_text())


def timing_report():
    rows=[json.loads(x)for x in (OUT/'timings.jsonl').read_text().splitlines()];latest={r['phase']:r for r in rows}
    table='| Measured phase | Wall seconds | Interpretation |\n|---|---:|---|\n'
    names=[('inspection_implementation_total_inclusive','Elapsed milestone interval including idle/unobserved gaps','Not active inspection/coding time; includes the continuation pause and overlapping commands'),
           ('inspection_implementation_inclusive','Earlier partial inspection/implementation interval','607-second inclusive checkpoint, not exclusive active work'),
           ('native-compile','Initial native compile/link','Both isolated CPU targets'),
           ('native-wire-compile','Wire-extension failed compile/link','Missing existing Windows bcrypt import; no execution'),
           ('native-final-compile','Final native compile/link','Both final isolated CPU targets'),
           ('rust-worker-build','Rust release build','Existing dependencies, offline'),
           ('worker-tests-debug','Rust worker tests, debug','Includes first test compilation'),
           ('worker-tests-release','Rust worker tests, release','Same eight unique cases'),
           ('research-regression-final','Research regression','159 passing'),
           ('graph-regression','Graph regression','142 passing; overlapping configuration'),
           ('core-regression','Core regression','84 passing, 7 ignored'),
           ('reliability-regression','Reliability regression','86 passing, 8 ignored; observed sampling gap'),
           ('native-application-build','Native application build','Existing CPU workers/Tauri'),
           ('frontend-tests','Frontend tests','6 passing'),('frontend-build','Frontend build','TypeScript/Vite'),
           ('evaluator-tests','Static evaluator','6 passing; no generated Python executed'),
           ('source-journal-tests','Receipt tests','9 mocked tests, no network'),
           ('focused-tests-post-wire','New acceptance tests','14 passing'),
           ('prior-attention-regression','Prior attention regression','17 native synthetic groups'),
           ('synthetic-wire-final','Final complete synthetic run','Entire orchestration, quantization, safety and four suffix children'),
           ('protected_final','Protected-file verification','536 exact known files'),
           ('report-generation','Report file generation','Final narrative reasoning not separately attributable')]
    for key,label,note in names:
        r=latest.get(key);table+=f'| {label} | {r["seconds"]:.6f} | {note} |\n'if r else f'| {label} | unknown | {note} |\n'
    detail='| Token/path | Native prefix reference ms | Native staged prefix ms | Expert reference ms | Cache-backed expert ms |\n|---|---:|---:|---:|---:|\n'
    for t in range(2):
        p=read(f'prefix-token{t}.json');s=read(f'sequential-token{t}.json')
        detail+=f'| {t} sequential | {p["reference_ns"]/1e6:.6f} | {p["candidate_ns"]/1e6:.6f} | {s["reference_metrics"][7]/1e6:.6f} | {s["candidate_metrics"][7]/1e6:.6f} |\n'
    cpu=[]
    for phase in ('sequential-token0','sequential-token1','native_prefix_lifetime'):
        r=latest[phase];samples=r.get('process_samples',[])
        peak=max((x['peak_working_set']or 0 for x in samples),default=r.get('peak_working_set',0))
        private=max((x['private_bytes']or 0 for x in samples),default=r.get('private_sample',0))
        seconds=max((x['cpu_seconds']or 0 for x in samples),default=0)
        cpu.append(f'| {phase} | {peak} | {private} | {seconds:.6f} |')
    text=f'''# V1.9.5D — execution time diagnostics

9 November 2026, Asia/Calcutta. All timing is local and monotonic (`perf_counter` / native steady clock). No new network request, weight validation, learned CPU computation, SSD benchmark or monitor installation occurred. Those future learned stages are **not run**, not zero-duration successes.

{table}

The 28,514.996-second total interval contains a large **unobserved/idle continuation gap** and must not be reported as eight hours of active coding, native inference or storage I/O. Exclusive source inspection, implementation, Codex reasoning, tool orchestration and user/system idle durations are **unknown**. The earlier partial607.683-second checkpoint is inclusive too. The largest measured individual command was reliability ({latest['reliability-regression']['seconds']:.6f}s); its87 samples at approximately250ms do not cover the full162-second wall interval, indicating another scheduling/suspension gap. Do not attribute either gap to disk or native inference. Test logs contain no failing or stuck test. No cache flushing or new storage measurement was used to investigate it.

Final measured native durations (single observations, not a speed comparison):

{detail}

Prefix times include normalization/attention/KV, routing, graph setup and capture inside the pinned harness. Suffix metric7 is native FFN/reduction/final-residual evaluation, excluding materialization/binding. Inclusive suffix child times are {latest['sequential-token0']['seconds']:.6f}s / {latest['sequential-token1']['seconds']:.6f}s and also include quantization, integrity, warm replay, seven injected failure/recovery cases and JSON. These times must **not** be added to the whole synthetic-run time. Retained-prefix lifetime includes waiting for the parent/FFNs. Full tracing is not enabled.

| Owned process | Peak working set bytes | Maximum sampled private bytes | Maximum sampled CPU seconds |
|---|---:|---:|---:|
{chr(10).join(cpu)}

Samples cover the particular owned process only. `time_v1_9_5d.py` uses read-only GetProcessTimes/GetProcessMemoryInfo at 250ms during development; stdout timing rows include sampled one-core CPU percentages where possible. Cargo/cmd CPU measurements exclude compiler/test descendants and are **not** whole-build CPU totals. Native-child CPU seconds above are cumulative sampled process CPU, not a peak utilization percentage. Peak instantaneous utilization and descendant CPU totals are unavailable. Working sets include shared/file-backed pages and must not be summed as unique physical memory. No temperature or disk-latency reading is invented.

Timing journal: `artifacts/v1_9_5d/timings.jsonl`, fsynced bounded256records/256KiB. Command logs capped at16MiB, owned children have bounded deadlines; evidence history is preserved. Sampling overhead is included and not independently calibrated. Earlier inspection before timer setup and manual report reasoning are unmeasured. Activities ran concurrently, so summing all rows would overstate elapsed development time. Network/learned-weight verification was **not run**; a standalone synthetic validation phase was not isolated (included in the suffix children). No storage counters were sampled, so storage I/O attribution is **unknown**. These records show native arithmetic taking milliseconds while compile/test/orchestration takes seconds or longer, but cannot assign a percentage to active Codex versus idle/tool time.
'''
    (ROOT/'docs/V1_9_5D_EXECUTION_TIMINGS.md').write_text(text,encoding='utf-8')


def main():
    start=time.perf_counter();r=read('synthetic-result.json');p=read('real-weight-proposal.json');prefix=r['native_prefix']
    primary=0
    for t in range(2):
        s=read(f'prefix-token{t}.json')
        primary+=sum(sum(x is not None for x in c['values'])for c in list(s['reference'].values())+list(s['router'].values()))+61440
    newcpp=read('native/build.json');newprefix=read('prefix-native/build.json');worker=read('worker-build.json')
    common='''9 November 2026, Asia/Calcutta. **READY FOR APPROVAL — synthetic complete-layer continuity passed; no real two-token execution or new network request.** Source pin `a34de8618b25dfc32ee43749db47d767a9f0a25d`, existing b12015 CPU-only DLLs and dependencies unchanged. Previous learned-weight approvals are exhausted. The original Qwen backend, chats, protected runtimes, 16-evaluation guard, optional workspace and reconstruction fallback are preserved.
'''
    parity=f'''# V1.9.5D — two-token complete-layer parity

{common}
## What executed

New `two_token.cpp` uses the preserved native OLMoE attention/KV helper implementation, native model lifetimes and unmodified KV class, plus the exact earlier routing-prefix extraction. The existing private provider seam still calls actual pinned `llm_graph_context::build_moe_ffn`; quantized gate/up Q4_K and down Q6_K, native fused SwiGLU, original softmax/top8 (no selected renormalization), ordered weighting/reduction and final residual are unchanged. No independently written attention/router/FFN kernel is substituted.

Authentic geometry: D2048, FFN1024,64experts/top8,16 Q/KV heads, head128, F16 KV256, original16-layer hparams with only layer0 KV allocated, RMS epsilon1e-5, NEOX RoPE128/base10000/scale1. Native `get_rows` decodes two deterministic synthetic Q4_K rows into embeddings. They are **synthetic replacements**, not learned embeddings or tokenizer evidence for IDs50279/50280. Quantization formulas are preserved from A/C; the synthetic router's fixed F32 matrix formula is `(((i*11+expert*17+3)%89)-44)/8192`. No scores are forced to reproduce old C IDs.

Native reference and staged candidate each retain their own KV owner across positions0→1. After token0 prefix/routing is emitted, the prefix child blocks for `DONE 0`. The parent executes and validates token0's full resident/provider FFNs, reduction, native final residual and completion fence **before** sending that acknowledgement. Token1 attention then reads retained token0 KV. No historical hidden state is substituted. Separate prefix/provider processes pass owned checked F32 data and original IDs; private C++ layouts never cross the ABI boundary.

Two-token causal attention prefill is also evaluated with the same embeddings/weights/positions. Its per-token states then feed the same native single-token FFN/reduction path. This proves batched-attention prefill plus per-token native FFN equivalence, **not** an unmodified monolithic stock llama_context two-token graph or a separately tested batched MoE kernel. Full-model/scheduler integration remains future work.

## Numerical results

| Comparison | Actual result |
|---|---|
|Sequential resident/provider complete layers, two tokens|**52 stage comparisons /{primary:,} finite F32 values**, bit-exact.|
|Native prefix internal checks, including additional fresh recovery|{prefix['stage_comparisons']} comparisons /{prefix['finite_values']:,} finite values; overlaps the above.|
|Four suffix paths: sequential0/1 and prefill0/1|28 comparisons /245,760 values bit-exact, including final residual.|
|Attention prefill versus sequential observable values|{prefix['prefill_values']:,} bit-exact; masked future/padding raw QK is excluded as in A.|
|Full FFN intermediate/final arrays, prefill versus sequential|122,880 values bit-exact; final layer outputs4,096 values included.|
|Maximum absolute /relative error /RMSE|**0 /0 /0** for the reported same-order comparisons; no tolerance relaxed.|
|Final layer shapes|F32 `[2048,1]` for each token.|

The attention cross-scheduling diagnostic retains A's predeclared `2e-5+1e-5*abs(reference)` bound; observed results are bit-exact, so this bound was unused. Native IDs and gate bits require exact equality regardless of that diagnostic tolerance. Mask infinities are separate from finite counts. Raw standalone WO and unscaled RMS temporaries are not independently captured; their native consumers and residuals are compared. No independent checkpoint-correctness proof is claimed from shared-source/kernel parity.

Actual original routes:

- Token0: `{r['ordered_ids'][0]}`.
- Token1: `{r['ordered_ids'][1]}`.
- Different selections,15-expert synthetic union; real selections remain **unknown**.
- Gate bits token0: `{r['gate_bits'][0]}`.
- Gate bits token1: `{r['gate_bits'][1]}`.

All logits/probabilities/ordering/weights are cross-checked again inside the native FFN seam. Shared original expert29 has identical projection hashes across tokens. Each provider has1,024 cold fragment misses then1,024 hits on a checked warm replay, with32,636,928-byte peak, max2outstanding and1,024 leases through final CPU completion. Per-token providers reconstruct; **no cross-token expert-cache residency or reuse improvement is claimed**. KV continuity is separate and genuinely retained.

## Build, failures and evidence

Native compile command: `scripts/build-v1_9_5d.cmd`, existing MSVC x64, exact prior flags, copied pinned methods, existing import libraries and Windows psapi/bcrypt. Generated closure is verified before and after compile. Final prefix SHA256 `{newprefix['exe_sha256']}`; provider DLL `{newcpp['dll_sha256']}`; Rust release worker `{worker['exe_sha256']}`. Rust uses existing exact locked packages offline, opt-level2 with debug assertions/overflow checks and unwind retained. No dependency install or source retrieval.

One initial regression launcher used forward slashes in a cmd path and never started its suite; corrected invocation passed. Wire-extension linking initially omitted existing bcrypt.lib, producing LNK2019; adding the existing OS library resolved it. No numerical mismatch or native crash occurred. Initial and pre-wire successful synthetic outputs are preserved under `initial-run` and `pre-wire-run`; final evidence is the root D result/files. Native source remained unchanged during each successful execution.

Commands and full counts are in TEST_RESULTS and the timing report. New14 acceptance tests and eight Rust worker tests in each profile pass. Synthetic native abort/fence/recovery and seven provider failure injections run in each suffix; invalid route/projection/capacity, queued cancellation, stale generations, corruption, shutdown and active leases remain tested. Prior A native capacity/position/view/replay checks also pass.

Primary files: `artifacts/v1_9_5d/synthetic-result.json`, `prefix-token0/1.json`, `sequential-token0/1.json`, `prefill-token0/1.json`, build/adaptation receipts, bounded stderr and timings. These contain synthetic outputs/digests, not learned weights. No real weights from C remain available; raw-memory owners exited and only receipt/output files were retained.

Rollback: stop invoking D scripts/targets and use preserved C/Qwen binaries. No production configuration restoration is required. No real experiment or next milestone starts automatically.
'''
    (ROOT/'docs/V1_9_5D_TWO_TOKEN_LAYER_PARITY.md').write_text(parity,encoding='utf-8')
    continuity=f'''# V1.9.5D — KV and routing continuity

{common}
## KV ownership and positions

Each native reference/candidate owns one persistent layer0 F16 cache: K `[128,16,256,1]`, V `[256,16,128,1]`,1,048,576 bytes each, **2,097,152 bytes per owner /4,194,304 peak for the two owners**. Real native slot selection/apply, KV stores/views, causal masks, sequence0/cell positions0,1 and F16 conversion/readback are exercised. Token0's stored values remain bit-identical after token1. The new graph/session is reconstructed each evaluation, while the KV owner remains alive. Prefill/recovery use separate fresh KV owners after sequential-owner teardown.

Position0 RoPE is identity; position1 native rotation changed Q by up to **{prefix['position1_rotation_delta']:.9g}**. Minimum token1 probability for attending token0 across heads was **{prefix['minimum_prior_probability']:.9g}**, positive; current-token attention was also positive. The mask permits only keys0..position and masks future cells. Prefill and sequential stored K/V agree exactly. These two positions do not establish long-context correctness.

Native scheduler compute status plus explicit synchronize precede captures, reset and context destruction. Owned F32 first residual/postnorm states outlive all parent/child handoffs. View tickets require live+completed owners; old A stale-view/premature-release/invalid-capacity/position/replay tests are preserved and were rerun. The16-evaluation guard is unchanged; there is no indefinite graph replay or new guessed cplan ABI.

## Exact routing and weights

The native router independently consumes each token's current post-attention normalized state. All64F32 scores/probabilities and eight original selected IDs/gate bits are captured. A checked `[i32;8]` is supplied to the provider only after bounds/uniqueness checks. The native suffix recomputes the same router and rejects any route-bit discrepancy; an expected ID list is a guard, not a replacement routing algorithm. No synthetic cache prediction or old C expert ID changes the native result.

Each source bank contains the selected learned-shape **synthetic** Q4_K/Q6_K bytes with original expert/role/fragment identities and SHAchecks. Fragment identity is qualified by its immutable source bank and generation. Original IDs map explicitly to temporary local slots0..7. Same expert29 has matching hashes across token sources. Distinct token providers are rebuilt rather than aliasing a stale bank; cross-token cache retention has **not** been added.

1,024 leases are held until synchronous native FFN/reduction/final residual, byte and generation checks, backend/context destruction and return. Thereafter leases release. Every normal/recovered case ends with0native contexts/0pending work. Source corruption, wrong projection, insufficient capacity, queued cancellation, stale generation and postcompute failure tests reject without substitution. Cancellation during CPU evaluation checks1,024 leases remain held. The preserved mode-safe fallback is reconstruction.

## Two-row boundary and cancellation

`HZNTWOD1` wraps the preserved `HZNPFXB1` ten-region parser plus exact index10/1,152-byte Q4_Krow. Total source11,077,888 bytes; framed input11,078,344. The second row is original planned token50280/local slot1; token50279/local slot0 remains distinct. All sizes/roles/types and SHA digests are checked before native use; no arbitrary descriptor/pointer is accepted. Synthetic memory-wire tests cover exact roundtrip, initial wrong ID, corrupted row and truncation. The native prefix's future quarantine mode is compiled but **not executed with learned data**. Current FFN worker intentionally accepts only synthetic data; enabling learned dynamic-token FFNs requires the separate Gate B software/memory review.

Parent ACK is sent only after full suffix success; on exception/timeout/cancellation, both currently owned children are killed/reaped and late output is suppressed. Suffix deadline30seconds; retained-prefix lifetime90seconds including parent waiting. Before native launch require≥3GiB available RAM; sampled pressure below1.5GiB kills the owned child. These are research-process guards, not new UI/Qwen behavior or proof of arbitrary host-failure guarantees. Normal cancellation/abort/recovery paths use synthetic data, never real transfer retries.

See memory plan for conservative component bounds and timings for process samples. No file-backed KV, SSD traffic, OS configuration change, token sampling or full-model claim.
'''
    (ROOT/'docs/V1_9_5D_KV_AND_ROUTING_CONTINUITY.md').write_text(continuity,encoding='utf-8')
    table='| # | Tensor /token | Type | Inclusive range | Bytes |\n|---|---|---|---|---:|\n'
    for i,s in enumerate(p['ranges'],1):table+=f'| {i} | {s["tensor"]}'+(f' /{s["token_id"]}'if'token_id'in s else'')+f' | {s["type_name"]} | {s["start"]}–{s["end"]} | {s["bytes"]:,} |\n'
    comps='| Synthetic component | MiB |\n|---|---:|\n'+''.join(f'| {k} | {v} |\n'for k,v in r['components_mib'].items())
    memory=f'''# V1.9.5D — memory and separate approval plan

{common}
## Executed synthetic allocation plan

Calculated before execution: **335,544,320 bytes /320MiB**, below the unchanged384MiB maximum envelope. This is a new explicit smaller synthetic plan, not silent authorization for a larger learned union.

{comps}

Prefix allowance80MiB includes immutable source/backing, native router/embedding rows, two live2MiB KV owners, graph/scheduler/captures and memory-wire validation. Suffix source33,161,216 bytes fits32MiB; cache32,636,928 includes pending and resident/leased payload, max2loads,1,024leases. Native arena53,510,320 bytes /used38,763,952 in each **sequential** suffix path. Its quantized tensors are inside the arena, not an extra weight allocation. Prefix packed backing11,076,736; synthetic row backing2,304 extra, metadata capacity1MiB+64KiB, router arena1MiB. Scheduler peak{prefix['scheduler_peak']:,}; graph used peak{prefix['context_used_peak']:,}. Opaque workspace remains an8MiB allowance, not a measured exact size.

Native expert-copy volume32,636,928 bytes per resident/candidate/warm execution, source→cache32,636,928 per token provider. Eight selected expert payloads are temporary; the15-expert union is not simultaneously cached. Leases reference immutable cache bytes without copying by themselves. Copies across repeated evaluations are traffic counts, not peak allocation. No zero-copy claim.

Final prefix lifetime peak WS **{prefix['peak_working_set']:,}**, private sample **{prefix['private_sample']:,}** bytes. Suffix process samples/CPU are in the timing report; native post-evaluation private samples were122,589,184 bytes (about116.9MiB), not a global peak bound. Parent diagnostics and per-process maxima are separate; summing maxima cannot establish unique simultaneous physical residency. The **combined4GiB target remains unproven**, as do Windows file-cache attribution, whole desktop and opaque allocator peaks.

## Proposed Gate A — prefix discovery only, NOT authorized

No learned raw source bank remains available from C. The retained directories contain reports/receipts/output arrays, not weight payloads. No checkpoint file or retained SSD fixture was opened to search for or reconstruct weights.

Checkpoint revision **{p['revision']}**, TensorBlock OLMoE-1B-7B-0924-Instruct Q4_K_M, file4,213,512,736 bytes. Local metadata SHA256 `{p['metadata_sha256']}`. Exact source for all proposed GETs:

`{p['url']}`

{table}

**11 logical GETs /11,077,888 cumulative response-body bytes /44 maximum HTTP requests including up to3redirects each.** Proposed120-second transfer/10-second socket limits, no retry/HEAD/API/source request/extra range/full-file fallback. HTTPS hosts restricted to huggingface.co, cas-bridge.xethub.hf.co, cdn-lfs.huggingface.co, cdn-lfs-us-1.huggingface.co, cdn-lfs.hf.co and us.aws.cdn.hf.co. Require exact206, Content-Range including full-file size, identity encoding and Content-Length before consuming data; enforce exact streaming cumulative bytes and close unexpected/full responses without draining them.

Source geometry comes from the verified real manifest. All nine shared non-expert regions are unchanged from C. Planned numeric IDs50279 and50280 are within metadata vocabulary50304. Each2048-wide Q4_Krow is8×144-byte blocks,1,152bytes,32-byte aligned. The literal token strings were not retained by prior metadata inspection and remain **unknown**; adjacent numeric ID does not imply adjacent text/meaning.

Proposed Gate A named plan **{p['gate_a_component_plan']:,} bytes**, ceiling **134,217,728 /128MiB**, separately reviewable. Components in `real-weight-proposal.json` count parent quarantine, framing, child source, native backing, two KV owners,8MiB graph metadata/workspace/captures each, transport chunk, metadata and32MiBreserve. It does not include experts or authorize their retrieval. Native prefix admission checks and two-row descriptors are compiled/synthetic-tested. Before any read, a new approval-bound sender must freeze this exact scope, exercise mocked transport/cancellation tests, verify the native binary/receipts and record durable journal reservations. No live D sender or approval exists yet.

Journal proposed at `artifacts/v1_9_5d/gate-a-live/journal.jsonl`, not created. Persist/fsync exact per-request reservation before starting; fsync bounded progress/final receipts. Charge uncertain interrupted reads at the full reservation. No automatic recovery or budget reset. Require≥3GiB available before launch/read, stop below1.5GiB; owned CPU1 prefix≤30s excluding approved parent protocol waits. Cancel suppresses late results and closes/reaps children; socket cancellation may wait for the10s bounded read and does not promise immediate kernel-I/O interruption. No raw model cache; only bounded traces/hashes/receipts persist. Pinned HTTPS/local SHA establishes identity consistency, **not independent source-weight authenticity**.

Gate A discovers two real routes using the same retained KV, but does **not** execute experts or establish complete learned layer outputs. Prefix discovery may ACK between prefix tokens without FFN because layer0KV depends on input/attention, not its later FFN; that discovery must be labeled accordingly. The later complete experiment must use fresh actual full prefix and per-token final FFNs, not merely a historical saved activation.

## Gate B — exact routes and ceiling unknown

Do not use synthetic routes or assume token0 repeats C. Native learned routes must be captured and validated first. Their distinct union is between8and16experts; metadata sizes gate1,179,648 +up1,179,648 +down1,720,320 =4,079,616bytes per expert. Thus **32,636,928–65,273,856bytes /24–48 projection ranges** is only a bound, not a proposed exact transfer approval. If Gate A weights are discarded, Gate B must explicitly include another11,077,888 prefix bytes:43,714,816–76,351,744 total. No prior transfer allowance is reusable.

Exact original IDs, projection ranges, request count, source hashes and checked component ceiling cannot be finalized before real discovery. Current synthetic per-token cache remains32.6MB, but union source/reference/transport duplication may exceed the old384MiB envelope. **Gate B component ceiling is unknown and unapproved.** Stop if planning requires more; do not silently increase allocations. A separately reviewed learned-data mode for the dynamic FFN worker and frozen transport/native safety tests are required before expert reads. No learned mode was smuggled into the synthetic worker.

Next major goal after these gates is a separately budgeted16-layer native forward and token generation, not another cache algorithm. Minimum engineering: propagate authentic hidden states through all16native layer graphs, per-layer position-aware KV and routing/provider fences; account layer-specific tensor types/ranges and memory; preserve exact reduction/order; then native final norm/output head, tokenizer and sampling with a conventional trusted reference. Dynamic later routes and checkpoint/output-head reads require their own explicit authorization. No download, real attention call, expert request,16-layer execution or generation is authorized by this document.
'''
    (ROOT/'docs/V1_9_5D_MEMORY_AND_APPROVAL_PLAN.md').write_text(memory,encoding='utf-8')
    entry=f'''# V1.9.5D — READY FOR APPROVAL: synthetic complete two-token continuity

9 November 2026, Asia/Calcutta. **No network request /no new learned weight bytes /no real two-token run.** Native pinned attention/KV, independent top8routes, actual native expert FFNs and native final residual executed using synthetic weights. Token0 completes before parent ACK permits token1 attention. Two-token attention prefill plus per-token native FFNs matches sequential output bit-for-bit. Primary sequential result **52comparisons /{primary:,} finite values**, error0. Prefix recovery diagnostics54/104724 and four suffix paths28/245760 overlap; not unique totals. Original routes `{r['ordered_ids'][0]}` and `{r['ordered_ids'][1]}` differ; exact gate bits/bytes preserved. No forced routing or learned IDs claimed.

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

Specific synthetic plan335,544,320bytes/320MiB under384MiB; cache32,636,928,1,024leases,max2loads. Two active KVowners total4MiB. Prefix peakWS{prefix['peak_working_set']:,}; process/suffix/parent samples are separate, not unique combined residency or a physical cap. Expert provider is reconstructed per token; no cross-token expert-cache optimization claimed. Preserve16evalguard/opaque workspace fallback. Live child/reference/candidate contexts finish before release; no experiment processes remain after normal run.

Proposed Gate A11GET/11,077,888bodybytes under proposed128MiBceiling; no approval/sender execution exists. Real experts/routes and Gate Bceiling remainunknown until separately authorized native discovery. No Qwen/chat/Windows/GPU/SSD changes, models/downloads, complete model or generated token. Rollback: stop using Dtargets, retain evidence, use untouched prior builds. Next work is the separately gated real two-token layer test, then explicitly plan16-layer forward/token generation; no unrelated cache microbenchmark or automatic next milestone.

---

'''
    path=ROOT/'docs/TEST_RESULTS.md';old=path.read_text(encoding='utf-8-sig')
    if old.startswith('# V1.9.5D —'):
        old=old.split('\n---\n\n',1)[1]
    path.write_text(entry+old,encoding='utf-8')
    record({'phase':'report-generation','seconds':time.perf_counter()-start,'scope':'local evidence rendering and four reports/TEST_RESULTS; excludes reasoning and final timing-table write'})
    timing_report()


if __name__=='__main__':main()
