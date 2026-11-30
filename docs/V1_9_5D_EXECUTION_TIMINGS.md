# V1.9.5D — execution time diagnostics

9 November 2026, Asia/Calcutta. All timing is local and monotonic (`perf_counter` / native steady clock). No new network request, weight validation, learned CPU computation, SSD benchmark or monitor installation occurred. Those future learned stages are **not run**, not zero-duration successes.

| Measured phase | Wall seconds | Interpretation |
|---|---:|---|
| Elapsed milestone interval including idle/unobserved gaps | 28514.996046 | Not active inspection/coding time; includes the continuation pause and overlapping commands |
| Earlier partial inspection/implementation interval | 607.683268 | 607-second inclusive checkpoint, not exclusive active work |
| Initial native compile/link | 30.704856 | Both isolated CPU targets |
| Wire-extension failed compile/link | 26.151060 | Missing existing Windows bcrypt import; no execution |
| Final native compile/link | 36.943428 | Both final isolated CPU targets |
| Rust release build | 22.168338 | Existing dependencies, offline |
| Rust worker tests, debug | 15.884656 | Includes first test compilation |
| Rust worker tests, release | 2.777066 | Same eight unique cases |
| Research regression | 38.825203 | 159 passing |
| Graph regression | 24.848555 | 142 passing; overlapping configuration |
| Core regression | 18.045699 | 84 passing, 7 ignored |
| Reliability regression | 162.037816 | 86 passing, 8 ignored; observed sampling gap |
| Native application build | 22.907639 | Existing CPU workers/Tauri |
| Frontend tests | 2.061679 | 6 passing |
| Frontend build | 4.799864 | TypeScript/Vite |
| Static evaluator | 0.663431 | 6 passing; no generated Python executed |
| Receipt tests | 2.844020 | 9 mocked tests, no network |
| New acceptance tests | 1.127581 | 14 passing |
| Prior attention regression | 2.138771 | 17 native synthetic groups |
| Final complete synthetic run | 9.217407 | Entire orchestration, quantization, safety and four suffix children |
| Protected-file verification | 0.488110 | 536 exact known files |
| Report file generation | 0.033273 | Final narrative reasoning not separately attributable |


The 28,514.996-second total interval contains a large **unobserved/idle continuation gap** and must not be reported as eight hours of active coding, native inference or storage I/O. Exclusive source inspection, implementation, Codex reasoning, tool orchestration and user/system idle durations are **unknown**. The earlier partial607.683-second checkpoint is inclusive too. The largest measured individual command was reliability (162.037816s); its87 samples at approximately250ms do not cover the full162-second wall interval, indicating another scheduling/suspension gap. Do not attribute either gap to disk or native inference. Test logs contain no failing or stuck test. No cache flushing or new storage measurement was used to investigate it.

Final measured native durations (single observations, not a speed comparison):

| Token/path | Native prefix reference ms | Native staged prefix ms | Expert reference ms | Cache-backed expert ms |
|---|---:|---:|---:|---:|
| 0 sequential | 6.861600 | 6.091900 | 15.524800 | 15.659600 |
| 1 sequential | 8.910300 | 8.141200 | 13.375600 | 13.154900 |


Prefix times include normalization/attention/KV, routing, graph setup and capture inside the pinned harness. Suffix metric7 is native FFN/reduction/final-residual evaluation, excluding materialization/binding. Inclusive suffix child times are 1.585360s / 1.362006s and also include quantization, integrity, warm replay, seven injected failure/recovery cases and JSON. These times must **not** be added to the whole synthetic-run time. Retained-prefix lifetime includes waiting for the parent/FFNs. Full tracing is not enabled.

| Owned process | Peak working set bytes | Maximum sampled private bytes | Maximum sampled CPU seconds |
|---|---:|---:|---:|
| sequential-token0 | 132345856 | 127356928 | 1.265625 |
| sequential-token1 | 132280320 | 127369216 | 1.062500 |
| native_prefix_lifetime | 50417664 | 37548032 | 1.781250 |

Samples cover the particular owned process only. `time_v1_9_5d.py` uses read-only GetProcessTimes/GetProcessMemoryInfo at 250ms during development; stdout timing rows include sampled one-core CPU percentages where possible. Cargo/cmd CPU measurements exclude compiler/test descendants and are **not** whole-build CPU totals. Native-child CPU seconds above are cumulative sampled process CPU, not a peak utilization percentage. Peak instantaneous utilization and descendant CPU totals are unavailable. Working sets include shared/file-backed pages and must not be summed as unique physical memory. No temperature or disk-latency reading is invented.

Timing journal: `artifacts/v1_9_5d/timings.jsonl`, fsynced bounded256records/256KiB. Command logs capped at16MiB, owned children have bounded deadlines; evidence history is preserved. Sampling overhead is included and not independently calibrated. Earlier inspection before timer setup and manual report reasoning are unmeasured. Activities ran concurrently, so summing all rows would overstate elapsed development time. Network/learned-weight verification was **not run**; a standalone synthetic validation phase was not isolated (included in the suffix children). No storage counters were sampled, so storage I/O attribution is **unknown**. These records show native arithmetic taking milliseconds while compile/test/orchestration takes seconds or longer, but cannot assign a percentage to active Codex versus idle/tool time.
