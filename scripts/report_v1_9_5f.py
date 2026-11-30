"""Publish actual Fpreflight evidence and the complete proposed Gate B table; no retrieval."""
import json,re,time
from plan_v1_9_5f import ROOT,OUT,plan,scope,digest
from time_v1_9_5f import record

def read(name):return json.loads((OUT/name).read_text(encoding='utf-8'))

def main():
    start=time.perf_counter();p=plan();s=read('synthetic-ready.json');nb=read('native/build.json');wb=read('worker-build.json')
    rows=[json.loads(x)for x in(OUT/'timings.jsonl').read_text().splitlines()];latest={r['phase']:r for r in rows}
    state='''9 November 2026, Asia/Calcutta. **READY FOR APPROVAL — V1.9.5F preflight only. No new network request, learned weight retrieval, or real Fcomplete-layer execution.** Existing E/Clearned evidence remains historical. Native source `a34de8618b25dfc32ee43749db47d767a9f0a25d`, unchanged installed b12015CPU/baseDLLs and locked dependencies. Qwen/chats/runtimeDLLs/Windows,16-evaluation cap and optional workspace/reconstruction fallback preserved.
'''
    table='| # | Tensor /identity | Format; dimensions | Inclusive byte range | Bytes |\n|---|---|---|---|---:|\n'
    compact='| # | Identity | Inclusive byte range | Bytes |\n|---|---|---|---:|\n'
    for i,x in enumerate(p['ranges'],1):
        identity=x['tensor']+(f' /token{x["token_id"]}'if'token_id'in x else f' /L0E{x["expert"]}'if x['kind']=='expert'else'')
        label=f'E{x["expert"]} {x["projection"]}'if x['kind']=='expert'else identity
        table+=f'| {i} | {identity} | {x["type_name"]}; `{x["dims"]}` | {x["start"]}–{x["end"]} | {x["bytes"]:,} |\n'
        compact+=f'| {i} | {label} | {x["start"]}–{x["end"]} | {x["bytes"]:,} |\n'
    (OUT/'approval-table.md').write_text(compact,encoding='utf-8')
    transfer=f'''# V1.9.5F — Gate B transfer preflight and approval table

{state}
## Exact checkpoint and all41ranges

Repository `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`; full revision **{p['revision']}**; file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`,4,213,512,736bytes. Every proposed Range GET uses exactly:

`{p['url']}`

{table}

Totals independently rederived from pinned local GGUFmetadata: **11prefix/embedding regions11,077,888bytes +30unique expert projections40,796,160bytes =41ranges /51,874,048new response-body bytes**. Scope SHA256 **{scope(p)}**. Machine-readable `artifacts/v1_9_5f/gate-b-plan.json` includes original layer/expert/projection identity, type/shape, stack/expert strides, relative/absolute offsets and block/alignment descriptors. Actual metadata SHA256 `{p['metadata_sha256']}`. Earlier Eproposal was cross-checked, not used as the sole source of offsets. No missing/duplicated/overlapping region; all checked within original tensor/file bounds. Gate/upQ4_K row1152/expert1179648; downQ6_K row840/expert1720320. Each projection8192blocks of256values,144/210bytes respectively; source region starts32-byte aligned. Tensor types were not inferred from Q4_K_Mfilename.

Original routed lists must remain `[41,13,6,53,31,18,39,47]` and `[13,18,41,53,32,63,6,31]` **only because identical fresh native inputs must reproduce E**. These are guards, never replacement routing. Distinct source IDs `[6,13,18,31,32,39,41,47,53,63]`; sixshared source sets fetched once, but each selected expert is executed independently for its token/input/weight. No mathematical output deduplication.

## Request-count clarification requiring explicit approval

The41limit refers to41fixed **range requests**. Prior EresolveURLretrievals used11initial302responses+11partial responses. For this pinned URL, the proposal therefore requires explicit permission for **at most82total HTTPrequests**, at mostone validated redirect per range. This is smaller than E's earlier proposed164maximum but is **not silently treated as41HTTPmessages**. If the user means41HTTPmessages including redirects, this plan is insufficient and must remain unexecuted. No extra weight range or retry is permitted. Two-hop redirects are rejected without another request; no HEAD/API/source lookup to obtain differentURLs.

Only HTTPS port443; no embedded credentials/fragments; allowed hosts `{', '.join(p['redirect_hosts'])}`. Require206with exact Content-Range `bytes start-end/4213512736`, exact Content-Length, identity encoding; reject Transfer-Encoding/ignored Range/full response/short or oversized response and close without draining. Stream≤64KiBreads into the fixed shared51,874,048-byte quarantine. All consumed response-body bytes count; redirect bodies are unconsumed. HTTPS/TLS/header overhead is unmeasured, not called weight bytes. Transfer300seconds/socket10seconds; no retries or automatic recovery.

## Durable gate and integrity

Fresh **V1.9.5F Gate B** approval with exactscope required; prior Gate A/Capprovals are exhausted. No gate-b-approval.json/live directory exists. A fixed runner checks approval before TLS, then frozen software/metadata/native binaries and RAM≥3GiB. Exclusive `artifacts/v1_9_5f/gate-b-live`; journal `journal.jsonl`. Fsync full byte reservation before each logical request; fsync bounded response/progress/completion receipts. Uncertain interrupted requests remain charged at the full reservation. An attempt cannot restart or reset its budget; new recovery would require new approval.

Retrieve first11prefix ranges, validate historical Esource hashes, execute fresh native prefix guard and compare **both** tokens' current input/stage/router/KVbits against E **before any expert request**. Prefix guard failure stops; no alternative experts fetched. Then only approved30regions. The final complete run recomputes prefix from freshweights/KV, not historical activations. TransportSHA→parent selectionSHA→child25source hashes→cache fragments→native before/after bytes are checked. Independent checkpoint authenticity remains **unproven**: pinnedHTTPS/localhashes/Content-Range are not signed per-range proof or a full-file digest check.

No Eweight bank remains; reports/digests cannot reconstruct it. All11prefix reads are newly proposed. Rawweights RAM-only and released after this oneexperiment, no persistent model cache or secure-erasure claim. Combined live/compute reports≤8MiB; only hashes, bounded stage traces/outputs and receipts persist. No model/chat/Windowsfile is overwritten.

## Memory, children and rollback

Checked component plan **378,545,152bytes**, maximum **402,653,184 /384MiB**, headroom24,108,032. See memory report for every source/copy/cache/native/KV/workspace/reserve component; not a whole-process/physical bound. Prefix and suffixCPU1children, fixed verified executables,≤30s each, no shell/modelgenerated command. Parent keeps prefix KV alive, completes token0FFNs/final residual and native completion before ACKallowing token1. Reference/candidate native arenas sequential; leases held through CPUstatus+synchronize/context retirement. Sampled RAMstop below1.5GiB/cancel kills/reaps only owned child, suppresses late output and halts further requests; active socket reads may finish within10s, not immediate kernel-I/O cancellation.16-evalguard/fallback unchanged.

Proposed one live command **after explicit approval only**: `python -B scripts/run_approved_v1_9_5f.py`. No command has been run and no authorization is implied by these docs. On failure preserve charged receipts, close sockets/handles/contexts, release raw bank and stop without substitutions/retries. On success compare sequential and prefillcomplete outputs, record real evidence, then stop before full-model work. Rollback is to stop Fcommands and use unchanged prior C/D/E/Qwen builds. No destructive cleanup needed.
'''
    (ROOT/'docs/V1_9_5F_GATE_B_TRANSFER_EVIDENCE.md').write_text(transfer,encoding='utf-8')
    copied=[]
    for token in range(2):
        r=read(f'synthetic-live/token{token}.json');copied.append((r['reference_metrics'][7],r['candidate_metrics'][7]))
    timing='| Phase | Seconds |\n|---|---:|\n'
    for name in('native-build-guard-final','worker-build-guard-final','focused-native-preflight','worker-tests-debug','worker-tests-release','focused-tests-final','research-tests','core-tests','reliability-tests','application-build','frontend-tests','frontend-build','evaluator-tests','journal-tests','root-format','worker-format','protected-files'):
        v=latest.get(name);timing+=f'| {name} | {v["seconds"]:.6f} |\n'if v else f'| {name} | unknown |\n'
    parity=f'''# V1.9.5F — focused native two-token layer preflight

{state}
## Executable path and scope

Prepared native provider now accepts **current** originalIDs, eightgate-bit guards and128logit/probability-bit guards as checked primitive C ABI inputs. It still computes native routing itself; supplied bits are validation, not substituted scores/weights. Actual pinned `llm_graph_context::build_moe_ffn`, indexed Q4_Kgate/up,Q6_Kdown,nativeSwiGLU,weighting/orderedreduction and native final residual are unchanged. Source expectedSHAinventory for router+24selected projections is verified before learned bytes can enter computation. Cache policy/globalbudgets unchanged.

The prefix is the unchanged compiled ECPUtarget, genuine pinned native attention/KVhelpers. First token's complete resident/provider FFNs and final residual must finish before parentACKpermits token1prefix using the retained K/V. Both reference/candidate prefix caches stay owned. Native expert banks are compact selected-resident8-expert stacks with exact checked original→local slots; no64expert real weight bank is fabricated. This is an isolated staged native-method composition, **not** an unmodified full llama_context run or independent checkpoint-correctness reference.

One focused deterministic validation executed, using existing synthetic attention/router/quantized FFN formulas and authentic2048/1024shapes. Primarytoken0/1used the real-format binary quarantine path with synthetic quantized bytes, expected25SHAinventory and mandatory native routeguards. Additionalprefill cases used the existing native syntheticgenerator and matched the first path. The synthetic flag only bypasses the checkpoint-specific known routerdigest, not shape/block/fragment/expectedroute checks or native arithmetic. **Passing actual learned checkpoint admission remains approval-gated**, not falsely called tested.

## Actual synthetic results

- **52primary comparisons /192,787finite values bit-exact**, both complete final layer outputs `[2048,1]`, maxabsolute/relative/RMSE0.
- Two-token native prefix/KV54comparisons/104724values includes recovery and overlaps primary;61491observableprefill values exact. Raw future masked QKexcluded from cross-scheduling diagnostics as before; no tolerance relaxed.
- Complete per-token FFN/reduction/residual arrays from prefill input matched sequential **122880values** exactly. Four suffix paths each7captures/61440values; not fourindependent models.
- Original native syntheticroutes/weights preserved, independently changing across positions; synthetic union15is **not** substituted for E's learned10expertunion. Shared source IDs have immutable quantized identities. Expectedreal routes are revalidated at livepreflight.
- **Nine injected rejection/recovery cases per suffix**: cancellation before compute and during evaluation with1024leases retained; stalegeneration,wrongprojection,providerfailure,shutdown/replacement,post-computeerror,wrongexpectedgatebits and wrongexpectedrouterbits. No unchecked malformed native descriptor, substituted expert or earlyrelease.
- Cold/warm fragment counts **1024misses /1024hits** per syntheticprovider;1024leases through final computation, max2outstanding. Future actuallearned paths intentionally skip extra warm replay, so expected coldper-token counts1024misses/0hits; no cross-token reuse claimed. Each token still computes all eight selected experts, including shared experts.

Source selectors have additional offline marker-byte tests proving each approved union range maps to originalexpert/role/slot and SHA, without passing marker data to native code. Prefill validation compares against E's **prefill** snapshots (rather than unobservable sequential future QKentries); a unit test guards this distinction. Metadata addressing does not establish real payload integrity before retrieval.

Compiled private DLLSHA256 `{nb['dll_sha256']}`; workerSHA256 `{wb['exe_sha256']}`. Compile input/header/source pins checked before/after; release workeropt2 with debug assertions/overflowchecks/unwind retained, existing locked packages only. No ggmlupgrade, productionDLLreplacement or guessed native struct layout. Existing reconstructed contexts/opaque backend workspace and16evalguard remain.

## Verification and observed times

{timing}

Primary token0native expert reference/candidate computation **{copied[0][0]/1e6:.6f}/{copied[0][1]/1e6:.6f}ms**, token1 **{copied[1][0]/1e6:.6f}/{copied[1][1]/1e6:.6f}ms**; synthetic one-run observations, not modeltok/s,speedup or SSDlatency. These omit source/wire materialization and binding; construction, routing and binding durations overlap inclusively. Exact per-child/source-materialization metrics are in timings.jsonl. Largest measured command was researchregression47.037435s. The old startinterval includes intentional interruption/idle; exclusive sourceinspection/implementation/orchestration time is unknown. No network or learned validation/computation phase ran; those durations are unavailable, not zero-time successes. Read-only process samples exclude compiler/cargo descendants.

26focused offline tests,9worker tests in each profile and existing suites/builds passed; fullcounts and exactcommands in TEST_RESULTS. Initial copied acceptance tests had a missing vocabularycount field and used the prefix cap where fullGateBcap was needed; corrected offline, no native/weight failure. Parent prefill-reference guard was corrected and explicitly tested on saved Eactivation metadata, without fetching or executing realweights. Native/math output parity did not fail. One relevant fixture is used; no parameter sweep or new syntheticresearchcampaign.

Evidence: synthetic-ready.json, synthetic-live/{{prefix.jsonl,token0.json,token1.json,prefill0.json,prefill1.json,result.json}}, source/build/adaptation/worker receipts, logs and bounded timingjournal. Preflightweights generated inRAM only. A realFresult/full-layerPASS requires the separate approval in the transferreport; none exists yet.
'''
    (ROOT/'docs/V1_9_5F_REAL_TWO_TOKEN_LAYER_PARITY.md').write_text(parity,encoding='utf-8')
    comps='| Planned component | Bytes |\n|---|---:|\n'+''.join(f'| {key} | {n:,} |\n'for key,n in p['components'].items())
    memory=f'''# V1.9.5F — checked memory/KV/lease ownership preflight

{state}
{comps}

**378,545,152 planned /402,653,184 ceiling /24,108,032headroom.** This is named-component planning with fixed shape/buffer ceilings, not a globalallocator/physical RAM guarantee. Four source/handoff envelopes total207,496,192; distinct maximum payloads include parentunion51,874,048,prefixframe11,078,344,childprefix11,077,888/sharednativebacking11,076,736,and selectedsuffixwire33,178,984/childsource33,161,216. Their encoded payload sum leaves slack for framing/runtime transients;32MiBsafetyreserve covers stacks/allocator/serialization overhead. No unbounded logs/queues. Erawweights were discarded, so fresh11prefixranges are required; no model/file cache is opened.

## Actual fixed-size native observations, synthetic only

| Component | Observed/accounted |
|---|---:|
|Cache payload/reservations per active token|32,636,928bytes peak, pending included.|
|Concurrent selected experts /leases|8 /1024. Distinct syntheticIDsacross tokens15, learnedexpectedunion10not fetched.|
|Maximum outstanding loads|2global, end0. Four unchanged shards≤8MiB/256fragments each.|
|Native suffix arena /used context|53,510,320 /38,763,952bytes, reference/candidate sequential.|
|Native prefix packed backing|11,076,736bytes plus2304embeddingrowbacking and1MiBrouterarena.|
|F16KV per reference/candidate owner|2,097,152bytes each;4,194,304peak,256cells/layer0.|
|Prefix scheduler peak /graph used|280,640 /20,032bytes.|
|Opaque CPUworkspace|Exact separate public counter unavailable;8MiBconservative allowance, identical fixed tensor geometry tested.|
|Native expert copying per evaluation|32,636,928bytes; inside nativearena, not extra peak weights.|
|Primary two-token ref/candidate copy volume|130,547,712bytes; not simultaneous allocation.|
|Extra prefill/warm/fault/recovery copies|Per-success metrics retained; complete aggregate across failed/recovery calls uninstrumented, not invented.|

Quantization source→cache integrity and native before/after bytes are mandatory. Buffers/metadata/leases live until CPUstatus+synchronize, capture and native backend/context destruction, then Rust drops heldleases. Cancellation drains/isolates late source completions; stalegenerations/wrongroles/slotmaps reject instead of reusing a different expert. Candidatebuffers are bounded copies; nozero-copy claim. Whole sourceunion10is held in parentquarantine only in futurelive; it is **not** registered wholesale into fourper-token cache shards. Shared weights are fetched once, selected8are materialized anew per token, and no cross-token cache-hit benefit is claimed.

Native reference and candidate reuse the same immutable source bytes but have sequential native banks/arenas. Token0finalresidual and completion precede token1ACK. Prefix KV persists across graph reconstruction and nativeowner references, then is released after both tokens. Prefill uses separate freshKV; actual prefixprocess retires before extra prefillFFNchildren, keeping at most one suffixchild active. No raw tensor pointer crosses the stock-prefix/provider-private-class boundary. Owned F32hand-offs and originalIDs/weightbits are checked.

Measured primary suffixprocess peakWS **132,792,320bytes**, maximumsampledprivate **127,152,128bytes**; prefix peakWS50,421,760/private maxsample37,490,688. Parent syntheticdriver peakWS96,718,848/private samplemax57,819,136. Offline marker-range extraction test separately peakedWS189,411,328/private90,607,616, not an inferenceworker. These are separate process/lifetime samples, not summed unique residency or combined simultaneous peaks. Whole-process/desktop/sharedpages/filecache and4GiBphysicaltarget remain **unproven**. No real learnedFmemory observation exists.

FixedCPU1children,30sdeadlines,≥3GiBavailable before native launch, sampledstop<1.5GiB, cancellation suppresses late publication and kills/reaps onlyownedchildren. Source/network buffers in futurelivechecked before allocation/read; no SSDstress/cacheflush/pagefile/Windowschange.16-evalcap/workspaceopt-in/reconstructionfallback unchanged.703protected hashes must match; no model/chat/runtime modifications. Rollback is using untouched prior builds and not invoking Ftargets.
'''
    (ROOT/'docs/V1_9_5F_MEMORY_AND_KV_OWNERSHIP.md').write_text(memory,encoding='utf-8')
    model=read('full-model-metadata-planning.json')
    readiness=f'''# V1.9.5F — full-model readiness decision

{state}
Current result supports only readiness to request Gate B. It does **not** answer the real Fsuccess criteria yet:

| Required real result | Current status |
|---|---|
|Both complete real layer0outputs match|Approval-gated; synthetic fullstaged path passed.|
|Real token1KVcontinuity and exact route|Epassed; fresh Fprefix must reproduce allEbits before experts.|
|Execute both original learned top8lists /all10source sets|Not run inF;41ranges/51,874,048bytes checked and proposed.|
|Real miss/lease/generation/fence correctness|Not run inF; nine targeted synthetic native failure cases+worker/regression tests passed.|
|Actual realFcomponent/process footprint|Not measured; componentplan378,545,152under384MiB and synthetic observations documented.|
|Factual transferred/local model-file bytes|**0 /0**; ordinary source/build/report I/O is not a weight/SSDbenchmark.|
|Largest native stage under learned data|Unknownuntilapprovedrun; synthetic per-stage times not extrapolated.|

## Single next experiment

Request explicit approval for the fixed Gate Bscope after reviewing the complete transfertable, including **41logicalrangeGETchains but up to82HTTPmessages** due to pinnedURLredirects. No Gate Bapprovalfile or live directory exists. Oneapprovedrun must fetchonly51,874,048bytes, recompute currenttwo-tokenprefix, retainKVthrough token0complete FFNs/finalresidual and token1, match exactErouterdecisions, allFFNstages and bothfull outputs. Stream boundedtraces/copy source toper-token slots; fail rather than replace an expert. Onsuccess **stop further layer0research unless a genuine defect remains**. No repeated realnegative-case downloads, cache-policy experiment or automaticnextmilestone.

## After successful Gate B: all16layers and first validated token

Minimum backend work: lift the existing checked staged provider boundary to actual layerIDs0..15; propagate each authentic final hiddenstate into the next native layer's attention/norm/router/FFN/residual graph, retain per-layer F16KVand positions/sequence identity across tokens, honor each layer's actual quantization/shape/stride and routing semantics, keep source/model/generation-qualified expert identity, completion-fenced leases and16evaluation/reconstruction control. Current singlelayerhardcoded interface is not production llama_context/scheduler integration. Existing GPU/IGPUexpert-slot cache is not a CPUsolution to integrate unchanged.

Need native finalnorm/outputhead, full50304logits, same tokenizer/vocabulary/tokenIDs and positions, fixedgreedy/sampling configuration and a separately trusted conventional native reference. Current selected-resident/sharedkernelparity is not independent checkpoint correctness; a whole-model reference may need a separately approved larger-memory/reference setup. Tokenizer strings were not retained by earliermetadata inspection, so text decoding cannot be invented. No new source/dependency/model acquisition occurs in this milestone.

Cached realmetadata provides these planning facts only, **no weights loaded**:

-147non-expert tensors total **{model['nonexpert_encoded_bytes']:,}encoded bytes** (includes complete embedding/outputhead/norm/router/attention tensors).
-`token_embd.weight` Q4_K `[2048,50304]`:57,950,208bytes; current2rowretrievalis2304bytes, not fulltable residency.
-`output_norm.weight` F32 `[2048]`:8192bytes.
-`output.weight` Q6_K `[2048,50304]`:84,510,720bytes, allvocabulary logits required for trusted first-token selection.
-48expert stacks total **{model['expert_encoded_bytes']:,}encoded bytes**; selected8/64perlayer zero-hit traffic metadata-derived sum487,587,840bytes pertoken. This is logical analytical traffic, not physicalSSD/NANDbytes or a tokens/sec prediction.
-F16KV256cells×16layers:33,554,432bytes; at2048cells:268,435,456bytes under the same geometry, plus cellmetadata. Need actual fullnative allocator validation.

These encoded byte counts are not minimum totalresident RAM or authorization to retrieve them. All4,211,730,432encoded tensor bytes plusapp/KV/scratch cannot be declared within4GiBphysicaltarget simply from privatecommit. A boundedactive-expert strategy may fit a componentplan but must account source/staging/reference duplication, nonexpert residency, nativeworkbuffers, desktopprocesses and Windowsfilesystemcache separately. Future layers' exact selectedexperts are unknown until earlier authenticated hiddenstates execute; separate explicit retrieval/resource plans are required. No fullcheckpoint/all16layer/first-token run begins automatically.
'''
    (ROOT/'docs/V1_9_5F_FULL_MODEL_READINESS.md').write_text(readiness,encoding='utf-8')
    counts={}
    for name in('research-tests','core-tests','reliability-tests','worker-tests-debug','worker-tests-release'):
        data=(OUT/(name+'.log')).read_text(errors='replace');items=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',data)
        counts[name]=tuple(sum(int(x[i])for x in items)for i in range(3))
    entry=f'''# V1.9.5F — READY FOR APPROVAL: resumed native two-token complete-layer preflight

9 November 2026, Asia/Calcutta. Continued the sameFmilestone after intentional interruption; no active compiler/nativechild remained at resume. **No networkrequest/newweightbyte/realFexecution.** Exact41regions independently revalidated:11freshprefix11,077,888 +30uniqueexpert40,796,160 =51,874,048bodybytes. OldErawbanksdiscarded; fullsourceURL/revision/types/dims/relative+absoluteoffsets/strides/blocks/bounds and703filebaseline preserved. Plan378,545,152under402,653,184(384MiB),24,108,032headroom. Scope**{scope(p)}**.

Actual compiled pinned llama.cppCPUprovider adaptation and Rustbridge passed one focused native two-token synthetic pipeline: **52primarycomparisons /192787finite values bit-exact**, bothfinalresiduals0abs/relative/RMSE, retainedKVand independently changednative routes.54prefix/recoverycomparisons104724and61491prefillvalues overlap. Quarantinedsyntheticbyteadmission+nativegeneratorprefill matched122880FFNintermediate/finalvalues. Nineinjectednativefailure/recoverycases include newexpectedgate/routerbitguards;1024leases remain through completion,max2loads,32,636,928cachepeak. Synthetic cold/warm1024misses/1024hits. Learnedmodeadmission/realparity remainsunexecuted; no inferenceclaim.

Reports: [parity](V1_9_5F_REAL_TWO_TOKEN_LAYER_PARITY.md), [complete41rangeapprovaltable](V1_9_5F_GATE_B_TRANSFER_EVIDENCE.md), [memory/KV](V1_9_5F_MEMORY_AND_KV_OWNERSHIP.md), [fullmodelgate](V1_9_5F_FULL_MODEL_READINESS.md).41logicalranges require clarification: pinnedresolveURLs previouslyredirect; proposedmax**82HTTPrequests /≤1redirect each**, which requires explicitpermission, not silently interpreted as41HTTPmessages. No extra ranges/retries/HEAD/API/fullfilefallback. Durable fullreservations/fsync/uncertaincharge/sharedbodycap/preexpertfreshboth-tokenEguard prepared; noapprovalfile/liveattempt.

NewisolatedFscripts:time,plan,prepare,buildcmd,record_worker,native,transfer,run_approved,test,record,report_v1_9_5f(names includev1_9_5f); generatedC++/Rust/nativeDLL/privatecrate+receipts underartifacts/v1_9_5f; fourdocs/TEST_RESULTS. No rootcachepolicy/feature/dependencylock/Qwen/chat/runtimeDLL/Windowschange. NewnativeC ABI addsownedexpectedbitguards, notnative math, keeps originalexpertids/order/weights andquantizedtypes. ExpectedsourceSHA25checkedbefore publication; fixedselected8bank/sourcefragments align with exactrole/IDranges. NativeprefixEtarget unchanged. Sharedexpertsfetchdedup only, nevermathematicaldedup.

| Actual command | Result |
|---|---|
|`python -B scripts/plan_v1_9_5f.py`|41checkedrangeplan/body+component sums, exactpinnedmetadata andrealEroutes; no checkpoint access.|
|`python -B scripts/prepare_v1_9_5f.py`; `scripts/build-v1_9_5f.cmd`|PrivatepinnednativeDLLcompile/link passed, source/headerinputschecked; latest11.345393s.|
|`cargo build --offline --release -j2 --manifest-path artifacts/v1_9_5f/worker/Cargo.toml`|Passed; opt2+debugassertions/overflowchecks/unwind, existinglockedpackages.|
|`python -B scripts/record_v1_9_5f_worker.py`|Source/dependency/profile/binaryreceipts verified.|
|`python -B scripts/native_v1_9_5f.py`|Onefocusednativequarantine/prefilltwo-tokensoftwaregate passed in9.377159s; no learnedbytes.|
|`python -B scripts/test_v1_9_5f.py`|**26passed**,0failed; offlinefakeHTTP/approval/marker-range/route/kv/sourceidentity/bounds/receipt tests. Earlier25testcopiedexpectations failed2, corrected below.|
|`cargo test --offline -j2 --manifest-path artifacts/v1_9_5f/worker/Cargo.toml`; same `--release`|**9passed eachprofile**,0failed/ignored; same9unique cases.|
|`scripts/check-v1_9_4-moe.cmd`|**159passed**,0failed/ignored; cache/F32/Q4K/nativeprovider/workspace regressions.|
|`scripts/check-core.cmd`|**84passed,7ignored**,0failed.|
|`scripts/check-reliability-core.cmd`|**86passed,8ignored**,0failed.|
|`scripts/check-desktop.cmd`|NativeCPUworkers/Tauribuild passedoffline.|
|`npm.cmd test`; `npm.cmd run build`|**6passed**; TypeScript/Vitebuildpassed.|
|`python -B scripts/test_code_verification_static.py`|**6passed**, no model-generatedPython executed.|
|`python -B scripts/test_source_journal.py`|**9mockedtests passed**; no network.|
|Root/isolatedworker `cargo fmt -- --check`|Bothpassed; newPythonASTchecked.|
|Protectedhashcheck|**703unchanged**, includesall636Eprotectedfiles andEcode/results/binaries; noGGUF/retainedSSDread.|

ParsedRustcounts(passed,failed,ignored):{counts}. Configurationsoverlap; ignorecasesnotpasses. Standalone142graphconfiguration notrerun separately: unchangedexistingfeaturescoveredby159research and newcompilednativepath. NorealF/fullmodel/SSD/physical4GiBtestperformed.

Faileddevelopmentchecks: initialcopiedacceptancetests referencedmissingvocabularyfield andusedfullbodycapinsteadprefixcap; plannerfield/testexpectation correctedoffline, final26pass. Prefillguard originallycomparedhistoricalsequentialunobservablefutureQK; correctedtocompareEprefillcapture, explicitlyunit-testedwithoutnewrealweights. NoNativeparityfailure/crash, loosenedtolerance/sourceverification/replayguard orautomaticweightretry.

Actualsyntheticnativearena53,510,320/used38,763,952,sequential; prefixKV4MiBpeak, cache32,636,928,pendingincluded. NativeprimarysuffixpeakWS132,792,320/private sampled127,152,128; prefixWS50,421,760/private37,490,688; parentdriverWS96,718,848/private57,819,136. Separatemetadata-markerunitpeakWS189,411,328/private90,607,616. Notcombinedphysicalpeaks. Opaqueworkspace8MiBallowance; runtime/transientreserve32MiB; no4GiBproof. FixedCPU1children/30s/3GiBadmission/1.5GiBstop/completionfences/16cap preserved. Noownedchildremains.

Timingsjournal separatesnativebuild11.345393,Rustbuild5.294989,debug/releasetests16.884598/3.562279,research47.037435,core18.929590,reliability21.635301,appbuild25.391978,frontendbuild6.623926,focusednative9.377159s. Sourceinspection/implementationactiveexclusive timeunknown; originalmilestoneclockincludesinterruptionidle. Network/learnedhashvalidation/reference/candidate notrun. SyntheticprimarynativeFFNref/cand token0{copied[0][0]/1e6:.4f}/{copied[0][1]/1e6:.4f}ms,token1{copied[1][0]/1e6:.4f}/{copied[1][1]/1e6:.4f}ms; inclusive phasesoverlap, notSSDlatency/tokensec/speedup. Largestmeasuredcommand47.037435sresearch.

Fullmodelmetadata-onlyplanning:147nonexperttensors311,027,712encodedbytes; globals embeddingQ4_K57,950,208/outputnormF328192/outputheadQ6_K84,510,720.16layerKV256cells32MiB.48expertstacks3,900,702,720bytes; analyticalzero-hitselectedtraffic487,587,840bytes/token, no performanceclaim. Nothingdownloaded/loaded/authorized. AfterapprovedrealFsuccessnextpriorityall16layers+firstvalidatedtoken, no furtherlayer0researchunlessdefect.

Rollback:stopFcommands/useunchangedpriorbuilds, preserveartifacts. NextactionfreshGateBapprovalonlyaftercomplete41table/memory/requestcountreview. No gate-b-approval.json,gate-b-live/orgate-b-compute, no weighttransfer or automaticnextmilestone.

---

'''
    path=ROOT/'docs/TEST_RESULTS.md';old=path.read_text(encoding='utf-8-sig')
    if old.startswith('# V1.9.5F —'):old=old.split('\n---\n\n',1)[1]
    path.write_text(entry+old,encoding='utf-8')
    record({'phase':'documentation','seconds':time.perf_counter()-start,'scope':'evidence/docfilegeneration only; reasoning not separately measured'})

if __name__=='__main__':main()
