"""Final executed evidence only. No model/socket/native execution."""
import json,time
from pathlib import Path
from plan_v1_9_5e import ROOT,OUT,plan,scope,digest
from time_v1_9_5e import record

def load(name):return json.loads((OUT/name).read_text(encoding='utf-8'))

def main():
    start=time.perf_counter();p=plan();r=load('gate-a-live/result.json');b=load('gate-a-live/gate-b-proposal.json');v=load('actual-result-validation.json')
    trace=[json.loads(x)for x in(OUT/'gate-a-live/native.jsonl').read_text(encoding='utf-8').splitlines()]
    events=[json.loads(x)for x in(OUT/'timings.jsonl').read_text().splitlines()];last={x['phase']:x for x in events};s=r['native_summary']
    archive=OUT/'preapproval-docs';archive.mkdir(exist_ok=True)
    names=['V1_9_5E_REAL_TWO_TOKEN_PREFIX.md','V1_9_5E_GATE_A_APPROVAL.md','V1_9_5E_DYNAMIC_EXPERT_UNION.md','V1_9_5E_GATE_B_AND_MEMORY_PLAN.md','TEST_RESULTS.md']
    for name in names:
        target=archive/name
        if not target.exists():target.write_bytes((ROOT/'docs'/name).read_bytes())
    identity=f'''9 November 2026, Asia/Calcutta. **PASS — GATE A ONLY.** User explicitly approved question `call_734f849e1c444fbca798288170994fde`, answer **Approve Gate A only**. Scope SHA256 `{scope(p)}`. Checkpoint `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision `{p['revision']}`, file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`; native source `{p['source_pin']}`. Approval is **exhausted**. No Gate B, expert weight read, complete learned two-token layer, full-model inference or generated token.
'''
    table='| # | Tensor/token | Type; dimensions | Inclusive bytes | Bytes | Local SHA256 |\n|---|---|---|---|---:|---|\n'
    for i,(x,h)in enumerate(zip(p['ranges'],r['source_sha256']),1):
        table+=f'| {i} | {x["tensor"]}'+(f' /{x["token_id"]}'if'token_id'in x else'')+f' | {x["type_name"]}; `{x["dims"]}` | {x["start"]}–{x["end"]} | {x["bytes"]:,} | `{h}` |\n'
    approval=f'''# V1.9.5E — approved Gate A completed

{identity}
## Exact source and actual transfer

Every approved Range GET used:

`{p['url']}`

{table}

Actual **11,077,888 application response-body bytes**,11complete logical ranges,22HTTPrequests:11initial302redirects +11exact206responses. No retries, extra ranges, HEAD/API/source calls or full checkpoint fallback. Journal replay charges exactly11,077,888; cap was not exceeded. Redirect bodies were unconsumed; HTTP/TLS/wire overhead is unmeasured. Actual hosts were approved HTTPS Hugging Face/CDN hosts. Transfer **{last['approved_network']['seconds']:.7f}s** under120s/socket10s.

All11regions were independently derived from cached pinned GGUF metadata, then cross-checked against D. Alignment32, exact filebounds4,213,512,736bytes, checked relative→absolute offsets and block/stride arithmetic passed. Q/K/output Q4_K, V Q6_K, norms/router F32. Original numeric token IDs50279/50280 are within vocabulary50304; native get_rows consumed the actual approved Q4_Krows mapped to slots0/1. Each row is eight256-value/144-byte blocks,1,152bytes. Literal token strings remain unknown; no tokenization or textual-prompt claim.

Parent quarantine→framed pipe→child immutable source→shared native CPU backing/row/router buffers. All local transport hashes equal native before/after source hashes. Historical tenprefix hashes and token0Cinput/stages/routing bits reproduced exactly. The second embedding hash above is a new local consistency digest, not independent authentication. Pinned revision/HTTPS/Content-Range/ETag/local SHA cannot independently authenticate unseen checkpoint weights; full-file digest was not verified by partial retrieval.

## Approval, memory and failure behavior actually used

Fresh approval stored in `gate-a-approval.json`;141software/source/metadata/binary hashes frozen in `software-ready.json` and held deny-write/delete during the live run. Exclusive `gate-a-live` blocks reuse. Journal fsyncs reservation before each logical request and bounded progress/final records; uncertain in-flight reads charge their entire reservation. All11completed, no uncertain live transfer/recovery. Strict206/Content-Range/length/identity encoding and64KiBread cap applied; only the six approved HTTPShosts/≤3redirects accepted. No extra request was used for verification.

Named plan **113,855,048bytes /128MiBceiling(134,217,728)**; not a physical allocator cap or4GiBproof. Before retrieval, prelaunch RAM was2,982,428,672bytes and the3GiBguard stopped **before TLS, journal or any request**. Approval remained durable and budget unused. User freed memory and explicitly requested retry; recheck observed5,804,343,296bytes. The single actual transfer then ran. No app was closed automatically, no guard lowered, and no second retrieval attempt/retry occurred.

Fixed CPU1child30s deadline, RAMstop below1.5GiB, native status+synchronize before cleanup, cancellation suppression/owned kill-reap and bounded4MiBstdout/64KiBstderr remained. Native cancellation/recovery and parser corruption/length tests were synthetic preflight; learned execution included native abort/fresh-KV recovery without altering bytes. No fault required a new transfer. Sockets/journal/locks closed; raw source bank released, no persistent model cache or secure-erasure claim. Live reports **1,871,146bytes**, under8MiB.

## Receipts and rollback

Executed once: `python -B scripts/run_approved_v1_9_5e.py`. Live journal/result/native JSONL/stderr and metadata-only Gate Bproposal are retained. Native report SHA256 `{r['native_report_sha256']}`. `actual-result-validation.json` independently reconciles source ranges/hashes/bytes/journal/native receipt and636protected/141executed-software hashes after the run. Approval exhausted; **do not rerun**. Rollback is to stop invoking Etargets and use unchanged C/D/Qwen binaries. No chat/model/Windows restoration is needed. Preapproval drafts are archived, not current execution claims.
'''
    (ROOT/'docs/V1_9_5E_GATE_A_APPROVAL.md').write_text(approval,encoding='utf-8')
    times='| Phase | Seconds |\n|---|---:|\n'
    for name in('native-build','native-preflight','research-tests','core-tests','reliability-tests','application-build','frontend-tests','frontend-build','evaluator-tests','focused-tests-final','approved_network','real_native_prefix','protected-files','post-real-integrity','post-real-offline-tests'):
        e=last.get(name);times+=f'| {name} | {e["seconds"]:.6f} |\n'if e else f'| {name} | unknown |\n'
    nt='| Token | Reference prefix ms | Staged prefix ms |\n|---|---:|---:|\n'
    for i,x in enumerate(trace[:2]):nt+=f'| {i} | {x["reference_ns"]/1e6:.6f} | {x["candidate_ns"]/1e6:.6f} |\n'
    prefix=f'''# V1.9.5E — real two-token attention/KV/routing PASS

{identity}
## Actual native computation

Genuine learned token50279atposition0→native embedding/RMSnorm/QKV/QKnorm/NEOXRoPE/attention/F16KV/outputprojection/residual/postnorm/router. Token50280atposition1uses **the same retained native KV** for its path. Reference/candidate own separate persistent2MiBcaches, seq0/cells0,1. Token0KVvalues remain bit-identical after token1; native F16conversion/readback and cell positions pass. Prefill uses fresh KV with identical learned weights/positions. Token1minimum probability attending token0acrossheads **{s['minimum_prior_probability']:.9g}**; position1Qrotation delta **{s['position1_rotation_delta']:.9g}** is nonzero.

Native dimensions:2048hidden,16Q/16KVheads,128head/NEOXrotary,256KVcells, original16-layerhparams filtered tolayer0. Flattened Q/KRMSnorm/scale and causal attention use exact pinned model helpers, not generic replacement math. RMS epsilon1e-5/base10000/scale1; F16 K `[128,16,256,1]`, V `[256,16,128,1]`. The native helper extraction is genuine llama.cpp math/KV integration, but not an unmodified monolithic llama_context/full-model execution. No expert operation or final FFN residual runs in E.

## Numerical result

| Comparison | Observed result |
|---|---|
|Two sequential tokens, resident versus staged prefix/router|**38captured stages /69,907finite F32values bit-exact**.|
|Including additional fresh native recovery|**54comparisons /104,724values**, overlaps primary comparisons.|
|Observable two-token prefill versus sequential|**61,491finite values bit-exact**, same stored KV.|
|Maximum absolute /relative error /RMSE|**0 /0 /0**; no divergent stage or tolerance change.|
|Original router IDs/order/gate bits|Exact in reference, staged and prefill, independently selected pertoken.|
|Token0repeatability|AllCinput/19prefix stage and router bits match exactly.|
|Source bytes/types/strides|All11local hashes match transfer/native before-after.|

The54count includes extra recovery, not54independent experiments. Mask infinities are separate from finite values; primary captures contain509masked cells. Raw future/padding QK logits are excluded from the prefill/sequential comparison because prefill has already written future K, while the sequential cache has not; masked softmax/output states are compared. The original cross-scheduling diagnostic tolerance2e-5+1e-5×abs(ref)was unused: observed finite outputs are exact. Standalone raw WO/unscaled RMS intermediate tensors are not separately captured; native consumers/residuals are. Shared-kernel and historicalCrepeatability are integration evidence, **not independent checkpoint correctness**.

Reference/staged attention and norm graphs are completion-fenced, captured into owned F32vectors and reconstructed without stale KVviews. CPUabort/status/synchronize/reset order is preserved. No C++private object/view pointer crosses process boundaries. Header/API/runtime pin unchanged;16evaluation cap and optional workspace/reconstruction fallback preserved. Model weights stay immutable and alive through all native work. Cache-slot/lease mechanisms are unchanged and regression-tested, but **no learned expert leases or cache hits are measured by E**.

## Actual routes

- Token0: `{r['original_ids'][0]}`.
- Token1: `{r['original_ids'][1]}`.
- Gate bits token0: `{r['gate_bits'][0]}`.
- Gate bits token1: `{r['gate_bits'][1]}`.
- Sum of selected probabilities:0.3682860434and0.3466861619; native selected weights were **not renormalized**.

All64logits/probabilities, originalIDs/order/weights, router-ready states, positions, K/Vvalues and stage shapes persist in `gate-a-live/native.jsonl`. Both real embeddings were actually used. Token1was not forced to use priorC/Dexperts. No complete two-token learned layer,16layers, generated token or coding-quality claim.

## Actual timing

{times}

{nt}

Largest measured individual command:research regression53.699329seconds. The inclusive source-inspection/modification interval also contains reasoning/tool/idle time, which cannot be separated as active CPUorI/O. Initial untimed inspection is unknown. Waiting for user-freed RAM is a separate scheduling/resource delay, not weight retrieval or SSDlatency. Native child0.589754s includes hash validation, resident/staged/prefill, abort/recovery/captures; per-token times above include graph setup/routing/capture, not pure matmul. No expert compute occurred. Weight validation is included in network/native times and was not isolated; no estimated standalone duration. Sampling/commands overlap, so totals are not additive. No SSDthroughput or modeltok/sclaim.

An initial planner name-key error was fixed offline. OldAregression initially stopped for lowRAMduringparallelbuilds, then passed whenRAMrecovered. The approved Eprelaunch was separately stopped before requests for lowRAM; user then freedmemory. A prelaunch documentation-note helper used the wrong default text encoding and failed; final reports were regenerated asUTF8, without editing source/weights or retrying requests. No native parity failure, crash or relaxed safety guard occurred.

Tests/builds/source/protected evidence and exact commands in TEST_RESULTS. Allrequiredsoftwarechecks preceded the actualread; no executed native/math/sender code changed afterward.20offline acceptance tests and source/protected audits repeated after the live run. Approval exhausted; stop before Gate B.
'''
    (ROOT/'docs/V1_9_5E_REAL_TWO_TOKEN_PREFIX.md').write_text(prefix,encoding='utf-8')
    expert_table='| Expert | Projection | Type; dimensions | Inclusive bytes | Length |\n|---:|---|---|---|---:|\n'
    for x in b['ranges']:expert_table+=f'| {x["expert"]} | {x["projection"]} | {x["type_name"]}; `{x["dims"]}` | {x["start"]}–{x["end"]} | {x["bytes"]:,} |\n'
    union=f'''# V1.9.5E — verified real dynamic expert union

{identity}
Two native learned routes:

- Token0original orderedIDs: `{r['original_ids'][0]}`.
- Token1original orderedIDs: `{r['original_ids'][1]}`.
- **10distinct original experts:** `{b['union_ids']}`.
- **6common experts:** `{b['common_ids']}`. Newly selected by token1:32and63;39and47occur only in token0.

The set is used only to deduplicate **storage retrieval**. Both native ordered top8lists and exact gate-weight bits remain unchanged for execution, including repeated expert use across tokens. All64scores/probabilities and token-specific post-attention hidden states are captured in the native report. No prediction, substitution, selected-weight renormalization or top-kreduction.

## Exact future expert ranges — no reads authorized or performed

{expert_table}

Exactly**30unique projection regions /40,796,160bytes**. Gate/upQ4_K[2048,1024], downQ6_K[1024,2048], original expertaxis2in64stack. Each expert4,079,616bytes. Rows/block/strides checked from actual metadata; starts32-byte aligned, exact256-valueblocks144/210bytes, checked tensor/file bounds and original layer0identities. Projection scales/metadata stay with their quantization blocks. Metadata-derived ranges are not evidence of payload integrity; bytes have **not** been retrieved by E.

Potential common-expert payload24,477,696bytes across sixexperts. This is an opportunity, **not measured cache hits or speedup**. Current Dsource/provider reconstructs pertoken; cross-token preservation would need stable immutable union-source identity and fragment keys. After token0CPUcompletion, release its leases, evict only unused/unleased entries, retain exact common IDs if the reviewed provider supports it, then load token1exact misses. Even without cross-token retention, shared immutable union-source data can deduplicate the future network fetch while per-token caches remain bounded.

`gate-b-live`does not exist. Only `gate-a-live/gate-b-proposal.json` stores checked metadata. It preserves each token's order and sourcequantization, contains no weights and is not authorization. No new adaptive cache policy or unrelated optimization.
'''
    (ROOT/'docs/V1_9_5E_DYNAMIC_EXPERT_UNION.md').write_text(union,encoding='utf-8')
    comps='| Gate Acomponent | Bytes |\n|---|---:|\n'+''.join(f'| {k} | {n:,} |\n'for k,n in p['components'].items())
    future='| Proposed Gate Bcomponent | Bytes |\n|---|---:|\n'+''.join(f'| {k} | {n:,} |\n'for k,n in b['components'].items())
    mem=f'''# V1.9.5E — actual Gate Amemory and future Gate Bplan

{identity}
## Actual prefix-only allocation accounting

{comps}

Named plan **113,855,048 /134,217,728-byte128MiBceiling**, margin20,362,680. It separately counts parentsource/frame/childsource/native backing, extra router/embedding rows, **two native F16KVowners4MiBpeak**, graph/workspace/captures/metadata/transport and32MiBreserve. Reference/candidate share immutable native weight backing. The old320MiBsynthetic full-layer plan was not reused. Expert allocations/pending loads/leases were0inE.

Actual child: packed backing11,076,736bytes plus2,304rowbacking, routerarena1MiB, schedulerpeak280,640, graphused20,032. KVperowner2,097,152. Peak child working set **36,171,776bytes**; private sample **27,623,424bytes**. Parent live private/WSpeak was not separately captured; synthetic parent samples do not stand in for it. Opaque CPUworkspace exact size unavailable,8MiBallowance retained. Named allocations are not a total-process/physical cap. Do not sum per-process lifetime peaks as unique simultaneous residency; **4GiBcombinedphysicalcompliance remains unproven**. No Windows/pagefile/cache/SSDsettings changed.

Transport actual11,077,888bytes, no rawmodel file/cache. Allhashesagree before/after native execution. Erawweights were valid only within the approved experiment and were released after child completion; logs/digests/activation arrays cannot reconstruct the source bank. No secure-erasure claim. Gate Btherefore needs explicit **fresh prefix retrieval**, not reuse of Eapproval or historical buffers.

## Future first complete real two-token layer — proposal only

10experts/30projectionranges**40,796,160bytes** +11freshprefixranges**11,077,888bytes** = **51,874,048new response-body bytes /41logical ranges**. Same pinned source/revision; exact elevenprefix ranges are in the Gate Areport and exact30expert ranges in the unionreport/JSON. Future redirect cap would be≤164HTTPrequests with≤3approved redirects each; no retry/extra/full-checkpoint allowance is implied. A new complete exact scope/approval is mandatory.

{future}

Computed proposal **378,545,152bytes**, proposed ceiling **402,653,184 /384MiB**, margin24,108,032. This is a **new unapproved proposal**, not reuse of C's384MiBauthorization and not an observed allocation. It assumes sequential reference/candidate/suffix contexts, one8-expert cache32,636,928 at a time, shared/deduplicated source union, and streaming/capped captures rather than retaining unlimited full graphs/reports. Source/handoff copies include the freshprefix bank; expert tensors inside the native arena are not added again. Exact executable allocator demands and opaque scratch must pass a software preflight before any future read; otherwise stop/propose a revised explicit ceiling.

Required Gate Bsoftware: learned dynamic expert mode with checked source union→originalID→local slot mapping; current synthetic worker remains synthetic-only. Complete token0prefix→FFNs/reduction/finalresidual must finish before token1prefix proceeds using retained KV. Fresh prefix sourcehashes and **both** learned route/input/stage/gatebits must reproduce Ebefore experts are used; no old route is forced and no alternative unapproved expert is fetched. Allselected leases remain through CPUcompletion/fences/context teardown. Safely release previous leases before eviction/reuse and reject stale generations/missing/corrupt projections. Predicted cache hits must not replace native choices.

Future parity must include real FFNgate/up/nativeSwiGLU/Q6_Kdown/weights/reduction/finalresiduals and complete outputs for both tokens. Today's real result proves **attention/KV/routing only**, not that full two-token learned layer or16-layerforward/token generation. No Gate Brequest/implementation/test started automatically. After the complete two-token gate, the next major goal remains native16-layer state/KV/provider propagation plus finalnorm/outputhead/tokenizer/sampling/reference and an explicit totalmemory/transfer plan—not unrelated cache microbenchmarks.

Rollback: retain receipts/binaries, stop using Ecommands, use unchanged prior application. No Qwen/chat/runtimeDLL/OSchange to restore.636protected hashes and141frozen software hashes match after execution; no owned worker remains. See TEST_RESULTS for actual successful, failed-guard and skipped checks.
'''
    (ROOT/'docs/V1_9_5E_GATE_B_AND_MEMORY_PLAN.md').write_text(mem,encoding='utf-8')
    entry=f'''# V1.9.5E — PASS: real two-token attention/KV and dynamic routing (Gate Aonly)

9 November 2026, Asia/Calcutta. User approved **call_734f849e1c444fbca798288170994fde /Approve Gate A only**, scope**{scope(p)}**. The oneapproved actualread completed: **11,077,888bodybytes /11ranges /22HTTPrequests(11redirects+11exact206) /zero retries or extras**. No experts, fullcheckpoint, complete learned two-token layer, fullmodel or generated token. RawweightsRAM-only/discarded; approvalexhausted.

Real primary resident/staged prefix/router: **38comparisons /69,907finite values bit-exact**. Including fresh native recovery:54/104724(overlapping). Prefill/sequence61491finite values exact with identical KV. Absolute/relative/RMSE0; no tolerancechanged or divergent stage. Both actual Q4_Kembedding rows50279/50280 used. Real native normalization/QKV/QKnorm/NEOXRoPE/causalattention/KV/residual/postnorm/router; token0Cstage/input/router bits repeat. Original ordered routes `{r['original_ids'][0]}` and `{r['original_ids'][1]}`;10-expertunion `{b['union_ids']}`. Allgatebits/sourcehashes preserved, no selectedrenormalization. Token1minimum previous-token probability0.4998197854, position1rotationdelta0.05024350814. All64scores/probs/hiddenstates/KV/positions retained.

Final reports: [real prefix](V1_9_5E_REAL_TWO_TOKEN_PREFIX.md), [approval/transfer](V1_9_5E_GATE_A_APPROVAL.md), [exact expert union/ranges](V1_9_5E_DYNAMIC_EXPERT_UNION.md), [actual/future memory](V1_9_5E_GATE_B_AND_MEMORY_PLAN.md). Preapprovaldrafts archived. Native reportSHA256**{r['native_report_sha256']}**; actual-result-validation.json reconciles journal/source/native/protected/software evidence offline. Live reportbytes1,871,146under8MiB; no rawweightfiles. Shared-kernel parity/temporalrepeatability are not independent checkpoint correctness; authenticity remains pinnedHTTPS/localconsistency only.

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

'''
    tests=ROOT/'docs/TEST_RESULTS.md';old=tests.read_text(encoding='utf-8-sig')
    if old.startswith('# V1.9.5E —'):old=old.split('\n---\n\n',1)[1]
    tests.write_text(entry+old,encoding='utf-8')
    record({'phase':'final-documentation','seconds':time.perf_counter()-start,'scope':'post-run UTF8reports/filegeneration; reasoning excluded'})

if __name__=='__main__':main()
