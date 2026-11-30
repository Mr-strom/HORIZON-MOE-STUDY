# V1.5 approved small-model assessment — 2 November 2026

The user approved exactly five fixed 128-token baseline prompts plus prime/duplicates at 128 versus 256. All nine actual supervised CPU requests completed valid transport and cleanup in a 54.53 s integration batch. Raw output and full reports: artifacts/v1_5-evaluation. These were fresh server relaunches with cache unknown/likely warm, not cold SSD tests, a broad sweep or an engine-speedup claim. No model/runtime downloads, GPU work, OS changes or generated-code execution occurred.

Actual decode rates ranged 30.11–34.87 tok/s; load 1,545–1,647 ms; backend first content 420.89–829.36 ms. Full request elapsed was 3.635–9.416 s. The previous 29.49 baseline remains historical and is not a like-for-like A/B. Five fixed prompts yielded two full instruction passes by manual review: short sentence and exact NO. Add/debug code was simple and correct after stripping disallowed Markdown; explanation hit length at 128 and failed formatting/word count.

Prime produced identical 89-token stop responses at 128/256. Duplicates hit length at 128; 256 produced 185 tokens and stop but incorrectly filters out negative numbers. The extra 1.673 s bought syntactic completion, not a correct answer. No strict correct-answer latency exists for those duplicates runs. All actual responses and syntax/manual-case assessments are preserved; unexecuted generated asserts are not counted as passed tests.

Peak observed worker WS sum <=1,779,081,216 bytes; Windows job peak commit <=888,356,864; sampled system availability >=4,310,630,400. Measurements used the test harness, not simultaneous full desktop/WebView2 accounting. Machine-wide sampled physical bytes and separate logical job counters are recorded; no Horizon-specific physical SSD attribution or true tokenizer timing. Combined 4 GiB physical target remains unproven.

V1.5 persists bounded finish reason/token count/request cap and adds explicit 128/256/384 chat choices, keeping 128 default and V1.4 benchmark baseline unchanged. Actual 384-token generation was not run; bounds/ticket/UI controls are tested. OpenAI stop combines EOS/stop-word causes, so the UI says so. Older responses have unknown reasons. The original prime's old UI was found ending mid-assertion with a misleading complete label; exact past cause cannot be proved from missing metadata.

See HORIZON_V1_5_RESEARCH.md, HORIZON_V1_5_OPTIMIZATION.md, HORIZON_SSD_ARCHITECTURE.md and current TEST_RESULTS.md. Next priority is instruction correctness/formatting with controlled fresh prompts, then resident-worker latency work. No sparse SSD engine, training or larger-model experiment is implemented.

Closing native checks observed128 default,256/384 options and truthful unknown reasons on legacy chats; selector change was not confirmed because of popup targeting/concurrent input. A storage discrepancy surfaced: the old window's manual prime chat was not in the file reopened by the new build. Four existing saved chats were preserved by hash comparison; the original prime transcript is retained separately. Its store/save provenance remains unresolved. Investigate that reliability issue before more native inference tests; this is not a full native persistence pass. See current TEST_RESULTS.md for exact evidence.

---

# V1.4 instrumentation — 31 October 2026

Resource profiling and a user-started fixed five/seven-case benchmark are implemented. **No real-model V1.4 runs were performed:** the user chose “Build profiling only; let me start benchmarks later.” Historical speeds/memory below remain historical, not new measurements. See BENCHMARK_V1_4.md, MEMORY_ACCOUNTING.md and the current TEST_RESULTS.md for exact implementation, fixture/system-counter evidence and limitations.

New runtime reports distinguish first content output from unavailable first tokenizer token timing. Legacy ttft_ms remains a first-output alias. SSE chunk gap median/p95/max remain chunk measures; true inter-token metrics are null. Prompt/decode timing and token counts use server counters when available; missing counters make a benchmark partial rather than inventing speed. Generation-total time and finish/truncation reason are retained. These metadata changes compile and have schema tests, but their new real server results await user initiation.

At about 1 Hz the owned job reports per-process CPU time, private commit, WS/peak WS, page faults and logical I/O, plus job CPU/commit/peak/I/O and controller/system RAM. Optional PDH supplies machine-wide physical disk counters/latency/page-ins with freshness/reset handling. A read-only no-model probe measured real system counters; this was development-machine activity, not inference. Fixture accounting/cancellation tests passed. No sensor supports trustworthy CPU/SSD temperature or frequency here; no values or thermal guarantees are fabricated.

The new suite separates startup/cache-unknown and subsequent complete cache-likely relaunches; Windows cache is not flushed, and no resident-model warm mode was added. It saves actual output for manual format/semantic review without executing code. Static review found a possible completed-only chat-history confound after cancelled/error assistant turns; causality for earlier poor instruction-following remains unproven. Weights, chat template, normal decoding and the original baseline were preserved.

The normal desktop was rebuilt and launched. Native monitoring pause/resume, detail expansion, scrolling, Settings/Model library and Diagnostics hide/reopen responded without starting inference. Existing chat file hash remained identical, production benchmark history did not yet exist, and scoped process checks found no inference workers. No active-generation responsiveness or profiling overhead is inferred from those idle checks.

The same CPU-only integrity/authenticated loopback/supervisor path is retained. No new model/runtime downloads, larger models, GPU work, SSD engine, OS tuning or real-model forced failure tests occurred in this milestone. The combined 4 GiB physical target remains unknown. Next: user-initiated small-model profiling and instruction-quality review before deciding on memory efficiency work; no larger-than-RAM readiness claim.

---

# V1.3.1 reliability validation — 31 October 2026

Native genuine streaming, progressive updates, scrolling/diagnostics/search responsiveness, Stop with saved/frozen partial output, real history/backend restoration, and explicitly approved owned-worker failure/reload were exercised. Fixed approved Windows path registration and backend selection restoration. Added a 250 ms post-root-exit pipe drain so descendants cannot delay cleanup; existing completed-tree behavior remains successful.

Real chat now has one progressive update outstanding until React commits and acknowledges it. Actor output/queues remain bounded independently; terminal publication and cancellation do not wait for acknowledgement. Three delivery tests cover frozen/stale/duplicate consumers; native progressive output, Stop and failure/recovery were repeated afterward. No universal UI latency or whole-WebView physical-memory guarantee is inferred.

An opt-in reliability-tests build used a clearly visible 512-token cap and a fixed owned-root failure button, solely for the approved tests. Normal delivered builds retain 128 and compile out failure injection. No additional model/runtime/dependency downloads or OS/GPU changes occurred.

Latest fresh failure/reload run: 17 generated tokens at **29.63 tok/s**, model ready **1,640 ms**, first output **328.92 ms**, integrity/probes **1,191 ms**. Loaded backend modules were only ggml-base.dll, ggml.dll, ggml-cpu-haswell.dll; no inference devices; authentication and loopback ownership verified. Failed and reloaded jobs ended with zero members, frozen single terminals, and unreachable owned listeners.

Successful reload memory: initial/minimum/final system available **5,597,405,184 / 3,612,626,944 / 5,401,411,584 bytes**; peak job commit **887,578,624 bytes**; peak observed summed worker working set **1,771,880,448 bytes**. A longer native history produced **5,939 ms TTFT**, **28.37 tok/s**, **1,534 ms** load, **852.8 MiB** job commit and **1.71 GiB** observed worker working set. These are separate cache-affected runs, not a replacement cold-SSD benchmark.

Stop was verified twice with the labeled long test cap. Cancelled messages of 1,334 and 1,681 characters remained unchanged after later work. Native failure UI showed an error and zero active workers, and subsequent real requests completed. Exact 16-message native history equality and backend restoration passed after restart; all six final delivery-test messages also restored exactly in the final normal build, with real selection, 128-token disclosure and no failure button. Generated code was never executed. One final recovery prompt requested identity(x), but the actual model returned a clarification request; transport recovered, coding-quality compliance did not pass that prompt.

The approved model SHA-256 was unchanged after testing: cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046. A small-file regression verifies read-only sharing rejects write/delete. The model is not modified during inference.

Physical disk observation was incomplete: the read-only observer obtained before-only machine-wide rates but missed a valid server interval. No model-attributed SSD bytes, temperatures or cold reads are claimed. System cache can recover after cleanup; commit is not physical residency. The combined 4 GiB target remains unproven.

V1.4 may profile the **same small approved CPU model** with short bounded fresh-chat runs and existing pressure/Job Object guards. It is not approval or evidence for increasing model size, SSD-native inference or bigger-than-RAM experiments. See current TEST_RESULTS.md for exact commands, changed files, pass/ignored counts and failed attempts.

The original baseline below is retained as historical evidence.

---

# First real CPU inference baseline

Date: 31 October 2026, Asia/Calcutta. This is a controlled small-model baseline, not an SSD inference engine or a larger-than-RAM experiment.

## Approved artifacts and integrity

The user approved both project-local downloads after exact sources, sizes, destinations and licenses were presented. No other model/runtime folders were scanned.

| Artifact | Source / version | Bytes | License | SHA-256 |
|---|---|---:|---|---|
| Model | [Official Qwen repository](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF), revision f86cb2c1fa58255f8052cc32aeede1b7482d4361, qwen2.5-coder-1.5b-instruct-q4_k_m.gguf | 1,117,320,768 | Apache-2.0 | cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046 |
| Runtime ZIP | [Official llama.cpp b12015](https://github.com/ggml-org/llama.cpp/releases/tag/b12015), llama-b12015-bin-win-cpu-x64.zip | 24,574,585 | MIT (bundled dependencies retain their notices) | f3a0097934526c7c937fbe33b8352ee305aa6605cceef1744427a84686edbc48 |

Both actual sizes and SHA-256 values were verified before use. Weights reside at C:\Users\pkuma\projects\HORIZON\models\qwen2.5-coder-1.5b-instruct-q4_k_m.gguf; runtime at C:\Users\pkuma\projects\HORIZON\runtimes\llama-b12015. Per-file runtime hashes are compiled from docs/llama-b12015-manifest.json. Model and runtime files are hash-checked and held read-only denying write/delete sharing during each request. The optional ggml-rpc.dll is moved outside the active runtime folder. No model weights are changed.

Runtime reports `0.8.0-dev (build 12015, commit a34de8618)`, built with Clang 20.1.8 for Windows x86_64. Runtime help was inspected before selecting supported options. The baseline uses four CPU threads, context 2,048, one slot, max 128 generated tokens, zero GPU layers, `--device none`, no speculative decoder, loopback-only host and a fresh random API key. The server applies the GGUF embedded chat template through its chat-completions API. Generic saved settings do not override this baseline.

## CPU-only and supervision evidence

The pinned official CPU package contains no GPU backend DLL. `--list-devices` returned `Available devices: (none)`. Loaded backend modules during actual generation were ggml-base.dll, ggml.dll and ggml-cpu-haswell.dll. The worker rejects GPU/RPC backend modules or unexpected DLLs. Runtime logs confirmed no usable GPU and compilation without GPU support. This verifies runtime configuration/modules for this run; no GPU inference API was enabled. Screen rendering can still use the GPU normally.

The IPC wrapper starts suspended and is assigned to the existing kill-on-close Job Object before execution. All llama-server probes and inference children inherit that job without breakaway. Job limit is 2,560 MiB commit. Initial system available memory must be at least 3 GiB; sampling below 768 MiB triggers job cleanup. No priority, system settings, firmware, drivers, pagefile or security controls were changed. Listener PID ownership and unauthenticated-access rejection were both verified before real inference. Server credentials stay out of React and are redacted from stderr.

## Actual coding response

Prompt: `Write a short Python function is_prime(n) and include two assert tests. Return only code.`

The actual response (not executed) was:

````text
```python
def is_prime(n):
    if n <= 1:
        return False
    for i in range(2, int(n**0.5) + 1):
        if n % i == 0:
            return False
    return True

# Test cases
assert is_prime(2) == True
assert is_prime(11) == True
assert is_prime(4) == False
assert is_prime(1) == False
assert is_prime(17) == True
```
````

The model returned more than two asserts; no output was edited to improve the demonstration. Output contained 108 generated tokens delivered in 107 nonempty SSE content chunks. The raw report is artifacts/inference-smoke.json (local ignored artifact); the first sandbox-restricted failure is retained separately as artifacts/inference-smoke-sandbox-error.json.

## Measured results

| Measure | Actual result |
|---|---:|
| Integrity checks and runtime probes | 3,824 ms |
| Server launch to model ready | 1,851 ms |
| Request to first content | 428.91 ms |
| Prompt evaluation | 48 tokens, 425.714 ms, 112.75 tokens/sec |
| Decode (runtime timing) | 108 tokens, 3,627.916 ms, 29.49 tokens/sec |
| SSE content gap median / p95 / longest | 33.11 / 37.73 / 57.95 ms |
| Generation CPU, normalized across 16 logical CPUs | 24.29% |
| Peak job committed bytes | 887,820,288 |
| Maximum observed summed process private bytes | 887,820,288 |
| Maximum observed summed process working set bytes | 1,772,097,536 |
| Minimum observed system available bytes | 2,249,662,464 |
| Final worker exit | 0; empty active job process list |

Memory is sampled except the Windows job peak counter. Summed working sets may double-count shared pages and exclude controller/WebView2 and system file cache. Commit is distinct from physical residency. This does not prove a strict combined 4 GiB physical-memory limit.

The integrity scan reads the full GGUF and warms Windows file cache before loading. These are cache-affected baseline numbers, not cold SSD read performance. Physical SSD read/write traffic, SSD/CPU temperature, file-cache attribution and true tokenizer inter-token latency were not reliably measured. SSE chunk intervals are explicitly a different measure. Model storage is on the reference laptop's SSD path; actual storage-device topology was not independently audited. No out-of-core SSD-weight engine was implemented or demonstrated.

## Cancellation, recovery and gaps

Real cancellation was exercised during loading/integrity and after progressive generation. Terminal confirmation took 40.40 ms and 264.10 ms respectively, both cooperative, with repeated cancellation calls and no remaining job members. A subsequent supervised runtime probe succeeded. Normal smoke completion also left no descendants. Existing fixture tests cover unresponsive forced termination, tree cleanup, abrupt crashes, broken pipes, bounded quotas, deadlines, duplicate/late terminals and restart.

A real-runtime forced-crash/reload test was not executed: automatic approval review failed due an account usage limit before the proposed command ran. No unverified forced-recovery API/test was added. Repeated full model load/unload endurance, a real incompatible-tensor GGUF load, real HTTP hang/overflow fault injection and native desktop responsiveness during real generation remain unverified. Unit tests reject a corrupt small hash fixture; this is not validation of every malformed GGUF case. The first sandbox smoke failed closed at Windows TCP ownership inspection with access denied; an authorized standard-user execution outside the tool sandbox passed, with no administrator elevation.

The runtime logged a model token metadata warning for `</s>` and applied its own in-memory override; model bytes were unchanged. This is recorded rather than silently treated as a clean compatibility audit.

## Next scoped milestone

Run the built desktop with the approved baseline, verify interactive real streaming/Stop/history recovery, then add and execute deterministic owned-runtime crash, timeout and repeated full load/unload recovery tests. Capture whole-desktop memory and physical disk counters before expanding model size. Horizon is **not ready for a controlled bigger-than-RAM inference experiment** on the evidence here; the small CPU backend is real, but that experiment's memory/SSD and recovery prerequisites remain open.
