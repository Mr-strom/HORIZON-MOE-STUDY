# V1.5 coding usefulness and bounded optimization

2 November 2026. Plan recorded before implementation. Historical baseline: Qwen2.5-Coder-1.5B-Instruct Q4_K_M, llama.cpp b12015 CPU, four decode threads, 2,048 context, temperature 0, 128-token normal request cap. V1.4 benchmark history was absent on inspection. Saved duplicates output ends mid-assertion but is labeled complete; original finish reason was not persisted. The reported prime response was not found in saved chats, so its exact termination cannot be proved retrospectively.

## Small isolated changes authorized for this milestone

1. **Completion evidence:** carry bounded server finish reason/token count/request limit through IPC, terminal event and chat persistence; label length as incomplete, stop as server stop (EOG versus stop sequence not distinguished), unknown as unknown, and cancellation/error separately. Expected benefit: avoid presenting truncated code as a finished answer. Measure with synthetic SSE/lifecycle/persistence/UI tests and approved real reports. No token speed improvement claimed. Rollback: restore source/build snapshot; old JSON readers ignore optional new metadata.
2. **Explicit 128/256/384 chat choices:** default stays 128 and V1.4 suite stays 128. The user must choose a larger cap; no automatic continuation. Keep output-byte/context/time/job limits unchanged. Expected benefit: enough bounded space to finish small functions/tests; cost: longer decode, CPU energy and potentially KV use. Measure one variable only: identical fresh prime/duplicates prompts at 128 and 256; inspect complete code and edge cases, compare end-to-useful-answer latency. Rollback: choose 128, or restore snapshot. No default increase or measured win presumed.

No worker reuse, prefix caching, thread split, batch change, KV quantization, model replacement or SSD algorithm will be implemented in this milestone. These need separate profile evidence, failure/cancellation tests and one-variable evaluation. Existing worker unload remains the simple safety baseline.

## Evaluation authorization and scope

User explicitly approved five fixed V1.4 prompts at 128 plus four A/B requests (prime128/prime256, duplicates128/duplicates256), nine short CPU requests total. Four threads, 2,048 context, identical model/template/temperature, no cache flushing or automatic retry. Each worker unloads. Raw results and failures will be preserved. No generated code execution was approved: syntax/static review and manually reviewable correctness cases will be separated from reference-oracle tests; do not label manual checks as executed model code tests.

## Known-good rollback

Before source edits: `artifacts/v1_5-rollback/source-before.zip` contains source/config/scripts/dist; sibling copied horizon-desktop.exe, horizon-inference-worker.exe and horizon-fixture.exe preserve the previous delivery. Desktop SHA-256: 2481dac113b912298fba7f8fcd50fa0abe9162c8e3c864b079e2bd7d42adc8a3. Approved weights/runtime remain in their existing locations and are not changed. Close Horizon before replacing binaries. For full rollback restore source zip into a separate review directory first, copy only the listed project files back, run normal frontend/native build, and restore the three saved executables together if using the prebuilt fallback. Restore dist with source when rebuilding. Never replace or delete unrelated projects or user AppData. New optional completion metadata must remain readable by the older schema; test this explicitly.

## Actual approved evaluation

`cmd.exe /c scripts/check-v1-5-evaluation.cmd` executed the approved batch once: **nine real requests, all transport/lifecycle checks passed**, 54.53 s test duration. No automatic retry or extra real requests. Each used the exact pinned model/CPU flags/template/temperature/context and unloaded; baseline/candidate changed only max_tokens. The fixed five-case V1.4 workload was run through the same supervised inference API by an ignored integration test, not by clicking the UI suite; production benchmark history was not populated. Raw results are `artifacts/v1_5-evaluation/00-short_coding.json` through `08-duplicates256.json`, plus authorization-used.json and syntax/measurement summary.json.

The device/cache is **not cold**: model integrity hashing warms file cache, every case fully relaunches, no cache is flushed. Only one observation per setting/prompt was approved; there are no statistical repeatability or significance claims. Research/doc work and ordinary background apps were present; disk counters therefore remain machine-wide/confounded. No builds ran concurrently with the timed batch. No downloaded runtime or model changed.

| Case / cap | Tokens / server finish | Decode tok/s | Backend first content ms | Load ms | Total launch-to-reaped result ms | Quality review |
|---|---|---:|---:|---:|---:|---|
| Short coding /128 | 21 / stop | 34.87 | 420.89 | 1,562 | 4,568 | One accurate sentence; pass |
| Add function /128 | 17 / stop | 31.77 | 508.43 | 1,647 | 4,412 | Correct simple function, but Markdown fence violates explicit format |
| Debug first /128 | 24 / stop | 33.62 | 550.06 | 1,545 | 4,430 | Empty-list guard correct; Markdown format fails |
| Explanation /128 | 128 / length | 33.68 | 495.64 | 1,614 | 7,341 | Incomplete second point, not three points, exceeds 90 words |
| Reasoning format /128 | 2 / stop | 30.11 | 572.88 | 1,562 | 3,635 | Exact NO; pass |
| Prime baseline /128 | 89 / stop | 32.94 | 768.88 | 1,548 | 6,446 | Complete function and exactly three assertions; Markdown format fails |
| Prime candidate /256 | 89 / stop | 32.89 | 706.91 | 1,545 | 6,453 | Byte-identical response; no usefulness gain from cap |
| Duplicates baseline /128 | 128 / length | 32.77 | 829.36 | 1,564 | 7,743 | Incomplete comprehension; fails syntax after stripping fence |
| Duplicates candidate /256 | 185 / stop | 33.37 | 758.70 | 1,545 | 9,416 | Syntactically complete after stripping fence, but incorrect negative handling |

For duplicates, 256 bought completion at **1,673 ms extra elapsed time**, not correctness. It explicitly filters to num >= 0; input [-1,0,-1,0] therefore produces [0], contradicting the required [-1,0] and its own printed assertion. No speed improvement is attributed to the modest decode-rate difference: output length/cache/timing noise differ. Prime's identical output makes the larger cap unnecessary for this prompt. Keep **128 default**; larger choices remain explicit tools for avoiding truncation, never a “quality mode” or automatic retry.

### Latency per correct and useful answer

Strict full-instruction success in the fixed five cases is **2/5 by manual review** (short sentence and exact NO). Add/debug functions are semantically simple/useful only after a human strips disallowed fences; they are not full instruction passes. First-output latency is not time-to-answer and excludes startup. The strict successful baseline answer latencies were **4.568 s and 3.635 s** from launch to confirmed result; this tiny sample is not a general SLO.

For both prime runs, manual semantic review supports usefulness on the stated small-integer cases after fence removal (6.446 / 6.453 s elapsed), but neither satisfies “only Python code, no Markdown.” There is **no strict correct-answer latency** for duplicates at either cap: baseline is incomplete and candidate is wrong. Do not report 9.416 s as latency to a correct duplicates answer or count its unexecuted asserts as tests passed.

### Correctness cases and execution boundary

`scripts/review-v1-5-results.py` uses ast.parse only; it never execs/imports/evaluates generated code. Prime128/256 parse after fence removal and have equal output hashes; duplicates128 fails syntax, duplicates256 parses. Syntax is not correctness.

The routine Rust test `independent_coding_correctness_cases` runs handwritten reference oracles with expected values. Manual review traces the generated algorithms against those cases; it is explicitly **not an automated execution pass for model code**:

| Function | Reviewable cases | Actual model assessment |
|---|---|---|
| is_prime | -7, 0, 1 false; 2, 3 true; 4, 25, 49 false; 97 true | Guard and trial-divisor loop agree for these small integers. Very large integer/float-square-root behavior is not evaluated |
| find_duplicates | [] -> []; [2,2,2] -> [2]; [4,4,3,3,4] -> [3,4]; [-1,0,-1,0] -> [-1,0]; [1,2] -> [] | Complete candidate agrees on nonnegative examples, fails negative example ([0]). Baseline cannot parse |

No model-generated code was executed, no user source files were modified by model output, and no testing network service was involved.

## Resource observations

Actual runtime: version 0.8.0-dev, build 12015, a34de8618, Clang20.1.8 Windows x64. All nine verified no devices, CPU-only flags/modules, loopback owner and authentication, single terminal and empty owned job on exit. Server counters supply prompt speed **93.93–113.67 tok/s** and decode **30.11–34.87 tok/s**; this is different workload/date from historical 29.49, not evidence of an engine speedup. Real metadata parsing/finish reasons are now verified against this runtime.

Generation normalized CPU was **24.39–25.15% of 16 logical-CPU capacity**, consistent with four configured compute threads, not proof that CPU utilization alone is the limiting resource. Peak job commit across runs was at most **888,356,864 bytes**; largest observed summed worker working set **1,779,081,216 bytes**. Minimum sampled system available RAM **4,310,630,400 bytes**. All these are measured with the Rust test harness, not a simultaneous running desktop/WebView benchmark. The sampled harness working set peaked near 15 MB; it must not be substituted for the full desktop. Unique shared/file-backed residency and system cache remain unattributed.

Sample-window physical reads were **0 to 2,106,368 bytes** and writes **147,456 to 3,350,528 bytes**, all disks/all apps, with explicit partial coverage intervals in each raw report. They are not Horizon SSD-attributed traffic. Process/job logical I/O counters are retained separately, including hash reads/pipes; model storage on SSD is not out-of-core expert streaming. Temperatures, SSD health, true tokenizer TTFT and tokenizer inter-token timing remain unavailable. Job commit cap is unchanged and does not prove combined 4 GiB physical usage.

## Diagnosis of the incomplete response

| Possible cause | Evidence and conclusion |
|---|---|
| Maximum output | Directly reproduced in duplicates128 and explanation128: exactly 128 tokens with finish_reason length and valid stream/cleanup. A code cap can cut an expression mid-token sequence |
| Natural EOG | Prime requests finished with stop at 89 tokens; OpenAI stop combines EOS and stop words. Natural EOG specifically is not independently exposed here |
| Stop sequence error | No custom stop strings are sent. Embedded template/EOS are present; no new evidence of a stop-string bug. OpenAI stop alone cannot distinguish them |
| Transport failure | Approved nine all completed valid IPC/SSE DONE and cleanup. Missing DONE/framing/timeout/quota paths remain errors. No transport failure occurred in this batch |
| UI rendering loss | Saved older duplicates text already ends mid-assertion, so that case is not merely a visual cut. MessageBody renders the bounded saved string without a 128-token visual slice. No exact saved prime instance was found; its specific cause remains unknown |

The previous UI collapsed valid protocol completion into “Generation complete” and did not retain finish metadata in chat. V1.5 corrects that distinction, preserves raw reason/request limit/count, and labels old history reason unavailable rather than fabricating a past cause. It does not silently resume or repair incomplete output. Cancellation and errors take priority over an already received server finish reason.

Later native inspection located the original prime example in the still-open old desktop: its prompt requested three asserts, its displayed answer included more and ended at assert is_prime(0) ==, while the old footer said Generation complete / worker unloaded. The composer was empty, Send disabled and the worker idle. Text evidence is artifacts/v1_5-original-prime-native.json. This establishes the original UI behavior, but not its missing server finish reason. The initial disk inspection had not located that instance; the stronger native observation is recorded without inventing a historical length flag. We did not rerun the original prompt beyond the nine separately approved fixed requests.

## Ranked next candidates, measurement and rollback

| Rank | Candidate / expected benefit | Measurement and correctness gate | Rollback / decision |
|---|---|---|---|
| 1 | Clearer fresh-context task specification at unchanged cap, emphasizing preservation of negative integers and exact output format | Two separately approved fixed duplicates requests, baseline vs one revised instruction; identical model/128 tokens/settings; manual/approved correctness checks before speed | Keep original prompt/settings; do not install a global system prompt or call one result a model-quality proof. **Next smallest experiment** |
| 2 | Paired chat-history handling after cancellation/error | Unit tests for user/assistant pair retention, fresh-context comparison, explicit history trimming disclosure | Revert only history filter; no current change. Existing complete-only filter can leave unpaired user turns; not a demonstrated cause of fresh-context error |
| 3 | Opt-in bounded resident worker reuse | Measure identical consecutive prompts: total load/probe time, first content, memory during idle, stop/unload/shutdown/crash and no orphan listeners | Default fresh worker; one model/one slot, short idle timeout, explicit unload; do not bypass Job Object. Potential short-answer latency win, **not implemented** |
| 4 | Split prompt/decode threads (e.g. four decode, eight prompt) | Same prompt/cap, one variable, CPU+RAM/latency/quality at controlled cache state | Restore four/four; no affinity/priority changes or broad sweep. Supported by installed help, unmeasured benefit |
| 5 | Smaller prompt microbatch/scratch or prefix reuse | Fixed longer prompt, server timings, memory, exact/quality checks; cache identity/cancel tests | Restore defaults; microbatch may trade prompt speed for memory. Prefix reuse needs a resident worker and exact state ownership |
| 6 | KV dtype/context tuning | Quantified KV payload plus compatibility/quality and long-context tests | Restore f16/2048; tiny current KV savings may not justify quality risk. No context increase |

Closing reliability gate: the old window's manual prime chat was not in the saved file loaded by the new build. Four existing saved chats are hash-equivalent after excluding one new empty entry observed during concurrent desktop input; no state file was overwritten for tests. The original prime transcript is preserved, but the old store/save provenance remains unresolved despite the user confirming no alternate launch location/account. Resolve that scoped persistence question before another UI generation experiment. Native default/options/legacy labels were observed; a selector-change action was blocked by popup targeting and concurrent input, so it is not a native pass. This gap takes priority over performance tuning and does not authorize reconstructing user history silently.

Rejected/deferred: default token-cap increase (does not cure semantics); worker reuse without state/cleanup design; more threads by intuition; KV/weight requantization without quality evidence; GPU paths; custom SSD cache/engine; trained prerouter/Recover-LoRA; larger models. No unmeasured optimization is enabled. Only completion evidence and explicit bounded choices were implemented, with a one-variable A/B. The simplest successful change is honest completion handling, **not a measured throughput optimization**.
