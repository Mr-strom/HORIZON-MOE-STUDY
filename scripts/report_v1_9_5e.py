"""Publish Gate A evidence/approval documents without making a network request."""
import json,time,re
from plan_v1_9_5e import ROOT,OUT,plan,scope
from time_v1_9_5e import record

def main():
    start=time.perf_counter();p=plan();ready=json.loads((OUT/'synthetic-ready.json').read_text());s=ready['native_summary']
    rows=[json.loads(x)for x in(OUT/'timings.jsonl').read_text().splitlines()];last={r['phase']:r for r in rows}
    status='READY FOR APPROVAL — no learned E weights or network requests'
    shared=f'''9 November 2026, Asia/Calcutta. **{status}.** Source pin `{p['source_pin']}`; checkpoint revision `{p['revision']}`. Previous approvals are exhausted. Qwen, saved chats, runtime DLLs and earlier binaries remain unchanged. No Gate B, expert read, whole-model execution or token generation.
'''
    ranges='| # | Exact tensor /token | Type; dimensions | Inclusive bytes | Length |\n|---|---|---|---|---:|\n'
    for i,r in enumerate(p['ranges'],1):
        ranges+=f'| {i} | {r["tensor"]}'+(f' /{r["token_id"]}'if'token_id'in r else'')+f' | {r["type_name"]}; `{r["dims"]}` | {r["start"]}–{r["end"]} | {r["bytes"]:,} |\n'
    approval=f'''# V1.9.5E — exact Gate A approval request

{shared}
## Pinned source and exact transfer

Every request is a Range GET against this exact pinned URL:

`{p['url']}`

Full model-file size4,213,512,736bytes; metadata SHA256 `{p['metadata_sha256']}`. The first nine descriptors were recalculated from verified GGUF metadata using checked offset/shape/stride arithmetic, then compared with D; they were not accepted solely from the old table. Embedding offsets were separately recomputed as tensor absolute start +tokenID×1,152. Exactly11nonoverlapping source regions belowfilebounds, each start32-byte aligned. Relative tensor-data offsets, native block strides and provenance remain in the JSON. The Q4_K_M filename was not used to infer individual tensor formats.

{ranges}

**Fresh shared response-body cap:11,077,888bytes. Eleven logical GETs,44maximum HTTPrequests including≤3redirects each. No retries, extra ranges, HEAD/API/source requests or whole-checkpoint fallback.** All requests share this URL/revision. Each region goes to a bounded parent quarantine, then fixed framed pipe, immutable child-owned source, shared resident/staged native CPU backing. Original token50279/50280 map to local embedding rows0/1 without changing model identity.

Only HTTPS port443, no credentials/fragments, on: {', '.join(p['redirect_hosts'])}. Redirect destinations checked before request; redirect bodies not consumed. Require206/exact Content-Range `bytes start-end/4213512736`, exact Content-Length and identity encoding before body consumption. Reject Transfer-Encoding, ignored ranges, unexpected/full/oversized/short responses and unsafe redirects; close without draining rejected bodies. Read≤64KiBchunks, enforce shared cap while streaming. Transfer120s/socket10s. HTTP/TLS wire overhead is unmeasured and is not called body bytes.

## Ownership, integrity and allocation gate

Plan **{p['component_plan']:,}bytes**, hard named-component ceiling **134,217,728 /128MiB**, margin{p['component_ceiling']-p['component_plan']:,}. Independent prefix-only plan replaces D's320MiBfull-layer plan. Parent source/framing, child quarantine/native weights, extra router/row metadata/backing, **two2MiBKVowners**, scheduler/workspace/capture allowances, transport and32MiBreserve are included. Reference/candidate share immutable native weights; they do not duplicate the full weight bank. No expert allocations. Full component table is in the Gate B/memory report. This is not a whole-process/physical allocator cap or4GiBcompliance proof.

Native prefix clone compiled at the matching pinned source; synthetic source generation **and exact eleven-region quarantine input** both passed. Native two-token resident/staged, causal masks, F16read/write/positions, nonzero NEOXRoPE, prefix/recovery/cancellation and prefill checks pass under128MiBplan. Current model cache/provider code is unchanged; E does not execute expert FFNs. The16-evaluation guard and reconstruction fallback remain.

Expected ten historical prefix hashes checked during retrieval; token50280row has no independently trusted slice digest. All eleven locally computed hashes checked against child before/after immutable source checks. Token0 input/all19attention/router stage bits and native route must reproduce C; token1 is independently routed, never forced to old IDs. A mismatch stops without any expert request. Pinned HTTPS/local SHA proves consistency, **not independently authenticated checkpoint weights**; full-file digest cannot be verified by partial reads.

## Approval, journal and cleanup

Exact plan: `artifacts/v1_9_5e/gate-a-plan.json`, scope SHA256 **{scope(p)}**. No `gate-a-approval.json` exists yet. The live runner rejects missing/fresh-scope approval before TLS or journal creation. `software-ready.json` freezes the native source/compiled executable/CPUlibs, sender, validators, metadata and synthetic evidence; deny-write/delete handles remain held through retrieval and computation.

One exclusive output directory `artifacts/v1_9_5e/gate-a-live`; journal `journal.jsonl`. Fsync reservation before every logical request; fsync response/progress/final records. Charge uncertain interrupted requests at their entire reservation; never silently reset budgets or recover/retry. A completed/interrupted directory blocks reuse; a new attempt needs fresh approval. Reports≤8MiB, no raw weights saved. Data is RAM-only and released after E; no secure-erasure claim.

Require≥3GiBavailable RAM before launch/read and stop below1.5GiB. Fixed owned CPU1child≤30s; bounded stdout/stderr, monitor, native abort/status+synchronize before teardown; cancellation suppresses late publication and stops further requests. An active socket read may finish within its10s timeout; no claim of immediate kernel-I/O interruption. On failure close sockets/journal, kill/reap only owned child, release quarantine/locks and preserve charged failure receipts. Production processes/Windows settings unchanged.

Proposed execution after explicit approval: `python -B scripts/run_approved_v1_9_5e.py`, **once**. Only attention/KV/routing discovery, including sequential/pre-fill comparison. On success preserve logits, exact IDs/weight bits, hidden states/KV and future metadata-only expert union. Discard raw source bank, then stop before Gate B. Rollback: do not invoke Etargets/runner; use untouched prior application and C/D builds. No model/chat restoration required.
'''
    (ROOT/'docs/V1_9_5E_GATE_A_APPROVAL.md').write_text(approval,encoding='utf-8')
    times='| Measured phase | Seconds |\n|---|---:|\n'
    for name in('source-inspection-and-modifications','plan-final','prepare-native','native-build','native-preflight','native-synthetic','native-quarantine-synthetic','focused-tests-final','research-tests','core-tests','reliability-tests','application-build','frontend-tests','frontend-build','evaluator-tests','journal-tests','format','prior-native-tests','prior-native-tests-recheck','protected-files','documentation'):
        r=last.get(name);times+=f'| {name} | {r["seconds"]:.6f} |\n'if r else f'| {name} | not yet recorded |\n'
    prefix=f'''# V1.9.5E — real two-token prefix preparation

{shared}
## Executed versus approval-gated

Token0is50279; deterministic token1is50280, as Dplanned. Both are within verified vocabulary50304. Exact rows:144222624–144223775 and144223776–144224927,1,152bytes each, Q4_K256values/144bytes, shape[2048,1], eight blocks. Token strings were not retained in the metadata and remain unknown; numerical adjacency has no claimed linguistic meaning. No real embedding was invented or retrieved.

The native clone differs from D only in its prefix-only allocation constants and additional error/hash reporting. Native model/graph/attention/KV/routing math is unchanged. Existing pinned source/helpers and CPU DLLs, no source download/dependency change. Exact private class layouts remain within their own target. This is genuine native helper/KV execution, not an independent attention implementation or an unmodified monolithic llama_context/full model.

Actual synthetic evidence: **{s['stage_comparisons']}stage comparisons/{s['finite_values']:,}finite values** including fresh recovery; all same-order resident/staged values bit-exact, maxabsolute/relative/RMSE0. Prefill/sequence **{s['prefill_values']:,}observable values bit-exact**. Synthetic-only independent routes were found; they are intentionally **not** copied into any learned expert plan. Exact quarantined eleven-region input also matched native-generated synthetic input/stages/routebits. This includes native Q4_Kembedding decode, Q/K/V(Q4_K/Q4_K/Q6_K), scaled RMSnorm/QKnorm, NEOXRoPE, F16KV, causal attention/output projection/residual/postnorm and native64-waysoftmax/top8(no selected-weight renormalization).

Native F16K `[128,16,256,1]` andV `[256,16,128,1]`, each1MiB,2MiBperowner; reference/candidate hold separate caches across positions0/1,4MiBpeak. Cellseq0positions correct; earlier values survive graph reconstruction; prefill agrees with sequential. Native abort/fence/recovery and source corruption/truncation/wrong-ID wire checks pass. Position1Qrotation delta{s['position1_rotation_delta']:.9g}; minimum previous-token probability{s['minimum_prior_probability']:.9g}. These are synthetic observations only.

Eprefix discovery intentionally runs **no FFNs**. Parent ACKs allow the second prefix to proceed with retained KV; that is valid for layer0because its KV depends on input/attention, not its later FFN. It does not establish complete two-token learned layer output. D's synthetic complete-layer ACK barrier remains unchanged. Gate B must freshly execute complete prefixes and original FFNs/final residuals after separate authorization.

In a future approved real run, all64scores/probabilities, original8IDs/order/gatebits, postnorm hidden states, K/Vreadback/positions and same-order parity are captured. Historical token0sourcehashes and allCstage/input/router bits must match. Token1IDs are unknown until actual execution. Prefill routing discrepancy stops without preparing expert requests; numerical error is not hidden by changing tolerances. Attention's predeclared cross-scheduling bound remains2e-5+1e-5×abs(ref); observed synthetic results are exact. Shared-kernel parity is not independent checkpoint correctness. RawWO/unscaledRMSoperations have compared consumers but are not standalone captured tensors.

## Timing and commands

{times}

All command phases use `scripts/time_v1_9_5e.py` (monotonic wall clock and read-only owned-process diagnostics); samples exclude compiler/cargo descendants. Native per-token reference/candidate times are in captured messages, alongside private/peakWSsamples. Source-inspection/modification elapsed interval is inclusive and overlaps commands, reasoning/tool/idle time; those active portions are not separately attributable. Initial inspection before timer setup is unknown. Concurrent phase durations are not additive. Largest measured individual command: research regression53.699329s. Native synthetic generation1.893010s/quarantined computation0.336237s include captures/validation. No network/learned validation/computation time exists; those checks are **not run**, not zero-time passes. No scheduling gap is attributed to storage or CPUarithmetic; no SSDcounter/throughput inference is made.

Commands: `plan_v1_9_5e.py`, `prepare_v1_9_5e.py`, `build-v1_9_5e.cmd`, `native_v1_9_5e.py`, `test_v1_9_5e.py`, existing research/core/reliability/application scripts, npmtests/build, static evaluator, source-journal tests, rootformat and prior native attention regression. Logs/actual counts are in TEST_RESULTS. One initial planner KeyError used the wrong descriptor name key; corrected before native execution/network. An old A regression attempt stopped at its3GiB RAM guard during concurrent builds, before native computation; available RAM later recovered and the isolated rerun passed. Guard was not lowered. No numerical/parity failure or relaxed tolerance.

Raw synthetic evidence: `artifacts/v1_9_5e/synthetic-native.jsonl`, `synthetic-quarantine.jsonl`, `synthetic-ready.json`, native-build/source receipts and timing journal. Approval plan/protected manifests preserved. Current verdictREADY; no realEresultdirectory or expert proposal exists.
'''
    (ROOT/'docs/V1_9_5E_REAL_TWO_TOKEN_PREFIX.md').write_text(prefix,encoding='utf-8')
    union=f'''# V1.9.5E — dynamic expert union

{shared}
**Both learned top8routes, their gate bits, distinct union and exact expert ranges remain UNKNOWN.** PriorCIDs and Dsynthetic IDs are not evidence of E's second learned route. No fake real result is published. No Gate Brequest has occurred.

After separately approved Eattention/routing, `union_v1_9_5e.build` accepts only a validated report explicitly marked learned. It preserves two ordered route lists/weights, uses a set only for source-range deduplication, and derives gate/up/down ranges for each original ID from the verified layer0stacked tensors. Expertaxis2, gate/upQ4_K[2048,1024,64], downQ6_K[1024,2048,64], checked32-byte starts,256-valueblocks/144or210bytes, verified row/expert strides and filebounds. Multiple token occurrences are retained in execution, never deduplicated out of arithmetic.

One expert:gate1,179,648 +up1,179,648 +down1,720,320 =4,079,616bytes. Union8–16experts means24–48unique projection regions,32,636,928–65,273,856bytes. These are metadata-derived bounds, **not selected experts or an approval request**. Token0is also re-evaluated, never forced to match priorIDs.

Common experts create a possible locality opportunity of common_count×4,079,616bytes, but no cross-token learned cache-hit performance is measured. Current Dprovider reconstructs pertoken. Preserving cache entries across tokens needs stable union-source identity and checked per-original-ID fragment keys; local slot ordinals cannot identify weights. Completion-fence prior native computation, release prior leases, then evict only unleased entries and load exact missing experts. Predictions must never replace selected experts. No adaptive policy or new cache algorithm was added.

The offline tests use a plainly fictional route only to validate arithmetic/deduplication; they never persist it as a discovered learned union. Erefuses synthetic reports for actual union publication. All real expert descriptors/union sizes and future approval scope are deferred until Gate Ahas succeeded.
'''
    (ROOT/'docs/V1_9_5E_DYNAMIC_EXPERT_UNION.md').write_text(union,encoding='utf-8')
    component='| Component | Bytes |\n|---|---:|\n'+''.join(f'| {k} | {v:,} |\n'for k,v in p['components'].items())
    memory=f'''# V1.9.5E — Gate B and memory planning

{shared}
## Gate A prefix allocation, before execution

{component}

Sum **{p['component_plan']:,}**, ceiling**134,217,728bytes**, margin{p['component_ceiling']-p['component_plan']:,}. It explicitly counts source/frame/child/native duplication, shared immutable reference/candidate native weights, row/router metadata, twoKVowners, scratch/workspace allowances, captures and safety. Captured tensor memory/packed weights inside backend buffers are not added twice as separate identical allocations. Pending expert reservations/leases are zero in E; no expert payload is loaded. Native block/type/shape checks and scheduler reserve-size bounds precede execution; contexts enforce fixed shapes/nodecapacity. Opaque workspace remains an allowance, not a measured public exact size.32MiBreserve covers stacks/runtime/transients; this is named-component accounting, not a whole-process hard allocator or4GiBphysical proof.

Synthetic Gate Aallocation was executed under this new128MiBplan. Observed prefix peakWS{s['peak_working_set']:,}, private sample{s['private_sample']:,}; packed backing{s['weight_backing']:,}, schedulerpeak{s['scheduler_peak']:,}, contextused{s['context_used_peak']:,}, routerarena1MiBplusrowbacking2,304bytes. These are synthetic/API measurements, not learned memory results. Parent samples exclude child; shared pages and different lifetime peaks cannot be added as unique simultaneous RAM. No physical SSDtraffic or pagefile adjustment.

## Gate B, not authorized

Exact union and memory cannot be known yet. The prepared metadata-only planner will include all unique original expert ranges plus **fresh11,077,888prefix bytes** if Gate A's RAM-only bank has been released, as required by Ecleanup. Gate A's surviving digest/activation JSON cannot reconstruct weights or authorize another read. During Gate Aweights stay immutable/verified until computation ends; they are not retained beyond that experiment for Gate B.

The future planner separately counts four source/handoff envelopes, one active eight-expert cache32,636,928, sequential native suffix arena64MiB, graphmetadata8MiB, twoKV4MiB, workspace8MiB,captures12MiB, provider4MiB,reserve32MiB. Exact union determines whether the component proposal fits384MiBor needs a separately approved larger ceiling. A computed rounded ceiling is a **proposal only**, never an allocation authorization. The smaller128MiBprefix approval would not cover expert execution.

Gate Bsoftware work remains: learned dynamic-expert mode, immutable shared union/range mapping or explicitly per-token reconstruction, complete fresh prefix→nativeFFN→residual sequence, reference/candidate numerical checks, lease/generation cancellation/teardown and new allocation preflight. No expert is substituted when missing, and no top-kreduction is permitted to make memory fit. Current synthetic worker remains deliberately synthetic-only. Native/CPUcompletion fences and16evaluation cap preserved.

If Gate Asucceeds, publish exact actual IDs/weights and Gate Bproposal, then **STOP**. Complete two-token learned layer and16-layer forward/token generation require additional explicit transfer/resource plans, native scheduler/state propagation, finalnorm/outputhead/tokenizer/sampling/reference work. No fullcheckpoint/16-layer/model token test is authorized here. Preserve oldbuilds/Qwen/chats; rollback by ceasing Ecommands, without destructive deletion or system changes.
'''
    (ROOT/'docs/V1_9_5E_GATE_B_AND_MEMORY_PLAN.md').write_text(memory,encoding='utf-8')
    counts={}
    for label in('research-tests','core-tests','reliability-tests'):
        f=OUT/(label+'.log')
        if f.exists():
            found=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',f.read_text(errors='replace'))
            counts[label]=tuple(sum(int(x[i])for x in found)for i in range(3))
    entry=f'''# V1.9.5E — READY FOR APPROVAL: exact real two-token prefix Gate A

9 November 2026, Asia/Calcutta. **No network/learned weight request or Gate B.** Native prefix-only128MiBtarget compiled from pinned source; native-generated synthetic and exact eleven-region quarantined synthetic paths passed. Each reports54stagecomparisons/104724finite values including recovery,61491prefillvalues bit-exact,0absolute/relative/RMSEerror, retained F16KV/cancellation/teardown passed. These counts overlap; no realEprefix or complete-layer success claimed.

Reports: [prefix](V1_9_5E_REAL_TWO_TOKEN_PREFIX.md), [exact approval](V1_9_5E_GATE_A_APPROVAL.md), [union](V1_9_5E_DYNAMIC_EXPERT_UNION.md), [memory](V1_9_5E_GATE_B_AND_MEMORY_PLAN.md).

New files:scripts time_v1_9_5e.py, plan_v1_9_5e.py, prepare_v1_9_5e.py, build-v1_9_5e.cmd, native_v1_9_5e.py, transfer_v1_9_5e.py, run_approved_v1_9_5e.py, union_v1_9_5e.py, test_v1_9_5e.py, record_v1_9_5e.py, report_v1_9_5e.py; fourreports/this entry and isolated artifacts/v1_9_5e. Generated native code copies preserved Dprefix with only accounting/reporting changes. No existing cache, productionRust/frontend, dependencies, Qwen or chat changes.

Exact request proposal11ranges/11,077,888new bodybytes,44maxHTTP including≤3safeHTTPSredirects each, no retries/extra/full. Tokens50279/50280 verified vocab50304; real secondrow not available. Named plan113,855,048 under134,217,728(128MiB); source/native/capture/KV/workspace/reserve explicitly counted. Source identity pinned metadatae0b1c9...andcheckpointrevision e26cdcd7368f20a8d5eb5926e07242ac69844819. Scope**{scope(p)}**. Approval/livejournal absent; no senderinvocation. No real expert IDs/union invented; futureGateBderivation refuses synthetic reports. Oldrawweightbanksdiscarded; localSHAconsistency≠independent checkpoint authentication.

Commands: `python -B scripts/plan_v1_9_5e.py`; `prepare_v1_9_5e.py`; `scripts/build-v1_9_5e.cmd` (nativeCPUcompile/link passed); `python -B scripts/native_v1_9_5e.py` (two bounded synthetic paths passed); `python -B scripts/test_v1_9_5e.py` (**20passed**, injectedHTTPno network); existing sourcejournaltests(**9passed**), nativeAregression(**17groups**,48/104452and61491prefill exact; initial RAM-guard rejection then successful isolated rerun), evaluator(**6passed**), frontend(**6passed**), rootformat/frontend/nativebuilds. Research/core/reliability actual parsed counts(passed,failed,ignored): **{counts}**. No ignoredcase called passing. Final logs/timingjournal and protectedchecks retained. All command wrappers record monotonic walltime and immediate-process diagnostics, not whole-buildCPU or storage throughput.

Initial planner KeyErrorforwrong descriptor-name key corrected before native/network. Prior A regression initially rejected RAM below3GiB during builds; available RAM recovered and bounded isolated retry passed without lowering the guard. No native parity discrepancy, ABI guess, model read or weakened tolerance. Source/binary/hash/cap checks and previous16cap/fallback remain. New20tests coverexactscope/newapproval, partialresponses/redirect/oversize/header/hash/cancellation/accounting/bounds, no-livefactorydefault, nativequarantine proof and metadata-onlyunion. Actualbuffers/childclaims remain synthetic until separate approval.

All636protected hashes remain unchanged, including all priorD536plusDnewartifacts/scripts/reports/binaries; protected-final.json records the actual check. No checkpoint/retainedSSDread, generatedPythonexecution, GPU, Windowschange or dependencyupgrade. Next action is explicit Gate Aapproval, execute prefixdiscovery only if granted, publish actual union and stopbeforeGateB. No full-model/16-layerstep automatic.

---

'''
    path=ROOT/'docs/TEST_RESULTS.md';old=path.read_text(encoding='utf-8-sig')
    if old.startswith('# V1.9.5E —'):old=old.split('\n---\n\n',1)[1]
    path.write_text(entry+old,encoding='utf-8')
    record({'phase':'documentation','seconds':time.perf_counter()-start,'scope':'evidence file generation; manual reasoning not separately measured'})

if __name__=='__main__':main()
