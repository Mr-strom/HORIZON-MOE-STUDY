# V1.5 execution update — 2 November 2026

With explicit approval, the same five fixed 128-token prompts were executed once through the supervised Rust inference API, followed by four approved prime/duplicates A/B requests. The nine-request batch passed transport/CPU/authentication/cleanup checks; only two of five fixed cases fully followed instructions by manual review. Raw artifacts are in artifacts/v1_5-evaluation; production UI run history was not populated by this integration test. See HORIZON_V1_5_OPTIMIZATION.md for full outputs, timing, correctness failures and cache/accounting limits. No additional repeats are authorized by that consumed nine-request approval. The original V1.4 build-only record below is retained as historical.

# V1.4 bounded benchmark protocol

31 October 2026. **Implementation and fixture validation only. No real benchmark batch has been executed for V1.4.** The user explicitly chose “Build profiling only; let me start benchmarks later.” All real output, timing, instruction-quality reviews and inference resource conclusions below remain pending.

## User initiation

Build normally, open Horizon's Diagnostics sidebar, then CPU Profiling. “Run 5 fixed prompts · real CPU” starts one suite. “Run 5 + 2 repeats” adds repeats of the function and exact-format cases. Nothing runs automatically at startup or when Diagnostics opens. Cancel benchmark requests cooperative cancellation and the existing supervised fallback. Closing Diagnostics stops optional detailed monitoring; it does not abandon a running worker or disable basic memory safety. Starting a benchmark enables detailed monitoring; it can subsequently be paused.

The fixed approved Qwen model/runtime must still be present and pass existing integrity/CPU/authentication checks. The benchmark does not require changing chat backend selection; every run is explicitly real CPU and fresh-context, stored separately from chat. Mock chat remains separate. Benchmark ownership blocks overlapping requests in the controller even if UI polling lags. Saved chat/history is not used as benchmark prompt context.

## Fixed settings and cases

Four CPU inference threads, 2,048 context tokens, max 128 generated tokens, temperature 0, one model and one request. GGUF embedded chat template via the existing llama-server chat-completions path; no custom template, speculative decode, GPU device or generated-code execution. A build with the optional reliability feature still benchmarks at 128 tokens.

| ID | Exact prompt | Expected review |
|---|---|---|
| short_coding | In one sentence, explain what Python enumerate does. Do not use a code block. | One accurate sentence, no fence. |
| python_function | Return only a Python function add(a, b) that returns a + b. No Markdown and no explanation. | Only correct Python function, no Markdown. Inspect; never execute. |
| python_debugging | Fix this Python function: def first(items): return items[0]. An empty list must return None. Return only corrected Python code, no Markdown. | Empty-list guard and correct nonempty case. |
| bounded_explanation | Explain the loop invariant used in binary search in exactly three numbered points. Use at most 90 words. No code block. | Three numbered points, <=90 words, accurate invariant. |
| reasoning_format | All wugs are zibs. No zibs are tams. Can any wug be a tam? Reply exactly NO with no punctuation or explanation. | Exactly NO, surrounding whitespace ignored. |

Only exact NO and code-fence warnings have simple automated format checks. All semantic/code correctness requires manual review of saved actual output; no code is run. Token-limit truncation is explicitly flagged and is a confound for quality scoring. A transport completion is not an instruction-quality pass.

The first case is labeled startup/file cache unknown, **not truly cold**. Later cases completely reload and unload the server; these are cache-likely relaunches, not resident-model warm reuse. Integrity hashing itself warms the cache. No Windows cache flushing or standby-memory manipulation occurs.

## Timing and resources

All elapsed timing uses Rust monotonic `Instant`; wall-clock milliseconds identify runs only. Reports retain model SHA-256/size and fixed settings, prompt, actual output, finish reason, errors, samples and final owned job report.

- Model ready/load and integrity/probe duration are separate.
- First **content output** is measured at the backend SSE reader. Legacy `ttft_ms` is retained as a compatibility alias for first output; it is not proven tokenizer TTFT.
- True first-token latency, median/p95 tokenizer intervals and maximum token pause are null. SSE chunk-gap statistics remain separately labeled content-chunk measurements.
- Prompt evaluation count/time/speed and decode count/time/speed come from server usage/timings when supplied. No token/sec estimate is derived from UI text chunks. Missing/invalid metrics flag the result partial and stop the batch.
- Generation elapsed time is request-to-stream-DONE, not total startup time. Run elapsed includes startup, execution and cleanup observation.
- CPU peaks and memory sums are sampled; Windows job peak commit is a direct lifetime counter. Logical I/O is cumulative process/job accounting, including pipes and non-disk transfers. Physical disk counters are machine-wide, all disks and applications, not Horizon-specific SSD traffic.
- A physical byte delta requires two fresh distinct samples from one provider epoch with no intermediate falling counter. Sample-window coverage is recorded; it may omit startup/end edges. Missing/reset/stale counters remain unavailable.

See MEMORY_ACCOUNTING.md for measurement sources, shared-page double counting, WebView2/cache exclusions and the unresolved 4 GiB physical target. CPU frequency/temperature, SSD health/temperature, unique resident pages and Horizon-attributed physical SSD bytes are unavailable.

## Bounds and failure behavior

Cases have a 60-second deadline; the suite has a 180-second execution budget. Cleanup may extend beyond those execution deadlines: cooperative grace remains 250 ms with job termination fallback, and the benchmark stops waiting for an unconfirmed terminal after 7 seconds from cancellation. Releasing the reservation joins the actor/owned cleanup; it never authorizes an overlapping worker based solely on a cancellation message. Suite idle is published only after reservation/resource release. Persisted history is saved after each case, not per chunk/sample.

Retained output <=32 KiB, stderr <=256 KiB, protocol frame <=64 KiB, event queue <=256, telemetry <=128 samples per request. History <=12 runs / 4 MiB, same-directory flush+replace, no append-only logs. Input history reads are capped before parsing. Corrupt/oversized history is preserved and benchmark launch fails with a repair message; normal chat remains available. Older runs are evicted by the explicit retention policy. Disk-write failure surfaces an error and stops the batch.

See WORKER_IPC.md/SUPERVISOR.md for existing bounded framing, trusted handles/processes, post-root-exit drain and kill-on-close guarantees. No arbitrary prompt, path, executable, shell arguments, endpoint or credentials are accepted by benchmark UI commands. Run-result text is rendered as escaped React text.

## Instruction-following investigation

Historical V1.3 output returned more asserts than requested; V1.3.1 recovery returned a clarification instead of identity(x). These actual failures remain preserved in INFERENCE_BASELINE.md. No weights, template, decoding settings or historical output were changed to improve the demonstration.

Static inspection found an additional history confound: ordinary chat includes messages with status complete, so a cancelled/error assistant can be omitted while its preceding completed user turn remains. Prompt trimming can also omit early turns. This is a hypothesis for context effects, not proof of the earlier failure's cause. The V1.4 cases use a fresh single-user request to remove this variable; review actual repeat outputs before deciding whether prompting, template or small-model capability is responsible. A maintained server applies the embedded template, but no new real template/output validation occurred this turn. The baseline temperature remains 0; this milestone is not a decoding-parameter experiment.

## Results and next decision

| Evaluation | Status |
|---|---|
| Five real cases / two repeats and actual responses | Not run; awaits user initiation |
| Fresh-context instruction-quality review | Pending actual outputs |
| Inference CPU/RAM/logical/physical disk profiles | Pending |
| Real inference UI responsiveness with profiling | Not reverified in V1.4; V1.3.1 evidence is historical |
| Fixture cancellation, repeat orchestration, bounded storage and parsing | Automated tests; see TEST_RESULTS.md |
| Native profiling controls, pause/resume, scrolling, Settings and Diagnostics visibility | Exercised without inference; unchanged chat file and zero inference processes confirmed |

Recommended next work: run the five-case small-model suite and manually review instruction quality alongside memory/overhead. Then prioritize instruction quality/context handling if those failures reproduce. Do not increase model size or call bigger-than-RAM inference ready: unique physical memory, cache attribution and the combined target remain unresolved.
