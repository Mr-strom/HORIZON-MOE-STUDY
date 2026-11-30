# V1.5.1 persistence recovery and controlled quality comparison

2 November 2026. Recovery corrections and required native selection/restart checks verified. Historical missing-prime provenance remains unresolved.

Before source edits, preserved state.json, its SHA-256/source path, matching source/dist and three built executables in `artifacts/v1_5_1-recovery/20261102-120001-107/`. Original state path: `C:\Users\pkuma\AppData\Roaming\local.horizon.desktop\state.json`, 16,376 bytes, SHA-256 dcd256b486db889aada00bd3b48f036f6051c4548eea385f7237d5406caf23c7. Contains the four previously verified chats plus one empty chat. No pending/benchmark history file was present. Existing backups/transcript from V1.5 remain untouched.

## Evidence-supported scope

The original prime response's missing saved record remains an unresolved historical question: no old storage-path/save-error record survives. Source shows all normal/reliability builds use the same Tauri identifier and app_data_dir, while development/native WebView origins can have separate UI-local selection storage. No evidence justifies destructive merging, silently adopting a pending file or reconstructing a chat as exact original data.

Concrete source gaps: restart always picked the first chat; final save failure kept output in memory without an explicit unsaved-response marker; a leftover state.pending could be truncated by the next save; missing state.json returned an empty store even when recovery data existed. Small corrections restore a valid selected-chat ID, show actual native storage path/status, retain failed-save state with Retry save and prevent normal close while unsaved, preserve different pending bytes, and reject missing-state/pending-only ambiguity. Exact prepared bytes can retry rename without rewriting the candidate. No chat schema migration, model/runtime/security or output-cap change.

## Traced lifecycle

Creation saves a new session before returning its ID. Prompt begin saves user plus streaming assistant placeholder. Progressive chunks update memory/UI only. Finish or Stop saves text/status/completion metadata. A failed finish keeps the response and marks it unsaved; edits are blocked until Retry save succeeds. Normal close checks unsaved state; forced process loss still cannot guarantee streamed-chunk persistence. Restart validates JSON, changes persisted streaming placeholders to interrupted, restores valid UI-local session/backend selections, and does not infer missing assistant output. There is no separate hidden manual-save mode; Retry save is recovery for a failed automatic save. Search is a client-side filter, not a history database index.

## Controlled quality plan (approved)

The user explicitly approved exactly the two prompts in the V1.5.1 request, both at256 tokens, four CPU threads, context2048, temperature0, identical pinned GGUF/template and existing owned worker/authentication/limits. Prompt A and B are fixed in tests/quality_v151.rs and are retained in raw artifacts. Each has fresh single-user context and full server relaunch; integrity hashing warms OS cache. No added warmup, cache flush, retry, download or generated-code execution. No statistical significance from two observations. Shared correctness cases cover repeated duplicates, mixed signed values, empty/no duplicates and sorted uniqueness. Syntax/manual traces remain distinct from execution of generated code, which is not approved.

## Performance candidates

Keep per-launch integrity verification and worker unload unchanged. Resident-worker reuse might avoid repeated hash/probe/load cost, but needs a separate bounded lifecycle design and approval. No thread/batch/KV/SSD optimization or GPU path is enabled. Assess correctness and persistence first.

## Native verification actually performed

Used the existing debug custom-protocol desktop, through the computer-use skill, during the user-approved quiet window. Switched Real CPU -> Horizon Demo with keyboard selection; observed DEMO / MOCK BACKEND and Mock adapter. Created exactly one isolated conversation, `1793621708404-0`, titled “Horizon V1.5.1 recovery verification — MOCK ONLY”. Its scripted response streamed and finished with MOCK / Demo complete. Switched back to Real CPU without sending a prompt. Selected the older coding chat `1793431812210-0`, closed idle Horizon and reopened the same executable. The older chat, its actual contents, Real CPU selection and 128-token default were restored. Then opened the new test chat: original user and complete assistant strings were restored and the assistant remained MOCK despite the current Real selection. Storage details visibly showed the actual Roaming path, six chats, no pending file and “No save yet” in this new process (distinct from existing file modification time). No real inference was triggered by selection or restart.

Artifacts: `v1_5_1-native-before-restart.json`, `v1_5_1-native-after-restart.json`, `v1_5_1-native-mock-restored.json`, `v1_5_1-native-storage.json`, `v1_5_1-native-saved.json`, and `v1_5_1-preservation.json` under artifacts/. Some focused accessibility snapshots reported only “Message”; screenshot observations were used, with the complete accessible document obtained after restart. One accessibility-index click did not focus the selector; screenshot/keyboard interaction succeeded. One scroll failed against a 15x15 related screenshot; refreshed state plus the main screenshot ID succeeded. No inference or destructive action was retried.

Deep JSON comparison: all five pre-existing session records (including the four historical chats and one empty chat), models, settings and other saved fields remained equal. Exactly the isolated test chat was added. Entire saved state equaled the pre-restart test snapshot after reopening: 17,295 bytes, SHA-256 `09b83cd43f4121bb80e50eb4ea18ed16dcce790f16549f5b9d389ea7b2995250`. No pending file. The new test chat was deliberately retained. Read-only process inventory after tests found no horizon-inference-worker or llama-server processes.

## Approved two-request results

Raw artifacts A.json and B.json preserve exact prompts, complete outputs, bounded stderr, measurements and owned-job reports. Only these two real requests were run. Both returned stop, without truncation, one terminal event, exit code0, no supervisor errors and no active owned process IDs. Independent read-only artifact assertions and syntax parsing passed. The final live test-runner console/exit status was not retained across context compaction; therefore the runner is not counted as an independently captured passing Rust test. It was not rerun. Artifact checks directly verify the recorded completion, CPU/authentication/hash settings and cleanup evidence.

Same Qwen2.5-Coder-1.5B Q4_K_M, llama.cpp b12015/a34de8618, four CPU threads, context2048, temperature0, cap256 and embedded GGUF chat template, with no template or sampling change. Each request used a fresh server and fresh single-user context. Hash/probe reads warm Windows cache; these are comparable relaunches, not genuinely cold tests. No extra warmup/repeat. CPU evidence: no advertised inference devices, only ggml-base/ggml/ggml-cpu-haswell loaded, CPU controls verified, authenticated endpoint ownership verified. Model opened read-only, although its filesystem ReadOnly attribute is false.

| Measurement | A basic | B explicit |
|---|---:|---:|
| Whole request incl cleanup, ms | 7122 | 5830 |
| Integrity/probe, ms | 1205 | 1179 |
| Model load, ms | 1742 | 1639 |
| First content after submission, ms | 468.961 | 1128.537 |
| Generation total, ms | 3711.472 | 2750.45 |
| Output tokens | 104 | 50 |
| Decode tokens/sec | 31.766 | 30.214 |
| Prompt tokens/sec | 133.089 | 130.583 |
| Generation CPU percent of whole machine | 24.891 | 24.961 |
| Sampled peak worker private sum, bytes | 888094720 | 888659968 |
| Sampled peak worker WS sum, bytes | 1775751168 | 1787281408 |
| Peak Job commit, bytes | 888135680 | 888696832 |
| System available initial/min/final, bytes | 6711541760/4963303424/6705008640 | 6704455680/4961517568/6710853632 |
| Job logical read/write, bytes | 1180095324/80279 | 1180049632/74914 |
| Sample-window system physical read/write, bytes | 98304/1691648 | 303104/1613824 |
| Physical sample interval, ms | 677–6679 | 741–5744 |

Token-level TTFT, token-gap median/p95 and maximum tokenizer pause unavailable. Raw SSE chunk gaps are transport observations, not tokenizer timing. Sampled peaks may miss short spikes. Job private commit is not physical residency; process WS sums may double-count shared pages. Controller figures here belong to the test harness, not the complete desktop/WebView tree. Logical reads include integrity scans/mappings/pipes, not just physical disk reads. System disk counters cover all applications and partial sample windows; no Horizon-attributed SSD measurement. No combined 4GiB conclusion, SSD temperature or thermal protection claim.

## Complete generated responses

### Prompt A

Exact prompt:

```text
Write a Python function named find_duplicates(numbers) that returns a sorted list containing each duplicated integer exactly once.

Handle negative numbers and empty lists.

Return only Python code.
```

Raw response (Markdown fences included):

````text
```python
def find_duplicates(numbers):
    # Convert all numbers to positive to handle negative numbers
    numbers = [abs(num) for num in numbers]
    # Use a set to track seen numbers
    seen = set()
    # Use a list to store duplicates
    duplicates = []
    
    for num in numbers:
        if num in seen:
            duplicates.append(num)
        else:
            seen.add(num)
    
    # Return the sorted list of duplicates
    return sorted(duplicates)
```
````

### Prompt B

Exact prompt:

```text
Implement find_duplicates(numbers) in Python.

Requirements:
- Return each repeated integer exactly once.
- Preserve negative numbers.
- Return results sorted in ascending order.
- Return [] if no integer is duplicated.
- Use no external libraries.
- Return only Python code.

Required examples:
find_duplicates([1, 2, 2, 2]) == [2]
find_duplicates([-3, 1, -3, 2]) == [-3]
find_duplicates([4, -2, 4, -2]) == [-2, 4]
find_duplicates([]) == []
```

Raw response (Markdown fences included):

````text
```python
def find_duplicates(numbers):
    seen = set()
    duplicates = []
    for num in numbers:
        if num in seen:
            duplicates.append(num)
        else:
            seen.add(num)
    return sorted(duplicates)
```
````

## Shared correctness review — manual traces, not execution

Both responses parse as Python only after removing their Markdown fences; both violate “only Python code” in their raw form. No model-written assert or generated code was executed. The following outputs are manual step-throughs of each returned algorithm against the same independently chosen suite.

| Input | Expected | A trace | B trace |
|---|---|---|---|
| [1,2,2,2] | [2] | [2,2] FAIL | [2,2] FAIL |
| [-3,1,-3,2] | [-3] | [3] FAIL | [-3] pass |
| [4,-2,4,-2] | [-2,4] | [2,4] FAIL | [-2,4] pass |
| [] | [] | [] pass | [] pass |
| [3,1,-2] | [] | [] pass | [] pass |
| [-2,2] | [] | [2] FAIL (false duplicate) | [] pass |
| [4,4,3,3,4] | [3,4] | [3,4,4] FAIL | [3,4,4] FAIL |

A fails5/7 manual cases; B fails2/7. Neither is a correct and useful answer to the full task. A converts values to absolute values and both append every repeated occurrence to a list without deduplicating it. Prompt B improves signed-value handling but does not fix uniqueness or raw format. This demonstrates a wording effect in two observations only, with no statistical or general model-quality claim. Neither failure was caused by a 256-token cap: both stopped naturally well below it. B took fewer total seconds by producing fewer tokens, but this is not a throughput optimization and does not establish latency per correct answer; neither answer qualified.

## Regression evidence, gaps and rollback

Six new Rust recovery tests cover missing/pending-only files, exact prepared retry, preservation of differing pending bytes, cancellation/completion metadata restart, interrupted placeholders and deterministic failed final save/retry. The frontend selection helper covers valid older selection, deleted/missing selection and empty history. All old supervisor, bounded IPC, handles, mock, registry and completion tests remain passing. See TEST_RESULTS.md for exact commands/counts.

Not verified: native injected storage failure/Retry save/close-guard flow, power-loss durability, recovery of the historical missing prime chat, native real streaming/Stop recheck in this milestone, full physical-memory attribution, or any speed improvement. Native close guard compiled; controlled controller save failure/retry tested in temporary fixtures. Forced process exit can still lose unsaved streaming chunks. A different/partial pending candidate intentionally blocks save and requires manual review; no automatic adoption/deletion. Startup pending-only fails visibly rather than creating an empty history. UI-local selection is origin-specific and optional; unavailable localStorage falls back safely. Windows rename and sync are not a promise against every hardware/power failure.

Known-good rollback is preserved in artifacts/v1_5_1-recovery/20261102-120001-107: source-before.zip, dist and the three matching executables, plus raw state/manifest. Stop Horizon normally, preserve the current state.json/state.pending and current source in a new backup, then restore the old source/dist and matching binaries as a set, build with existing offline scripts if needed. Do not replace the live history with the older snapshot: that would remove the new test conversation or later user work. Selection key horizon.selectedSession.v1 is additive and ignored by the old build. Never remove an ambiguous pending file without comparing it and preserving both copies. There is no Git repository here, so no commit/revert is claimed.

## Next scoped milestone

Prioritize coding usefulness: prepare an explicit invariant/counterexample prompt (“a value appearing three times is returned once; -2 and2 are distinct”) and seek separate approval for a tiny paired quality check with an approved isolated runner. Preserve these raw baselines. No larger model experiment is justified by these answers.

Performance candidates are proposals only: A spent2.947s and B2.818s on hash/probe plus load. B's full request was5.830s, so bounded opt-in resident reuse could reduce startup latency, but requires fresh-context isolation, bounded idle timeout, explicit unload/Stop, crash recovery and no orphan listener. Measure identical prompts/repeated requests and correctness before accepting it; rollback is fresh-per-request default. Do not weaken hashing. Separate prompt/decode threads, batch/KV changes and template tuning remain unmeasured; current embedded template/stop transport has no new failure evidence. No weights, threads, caps, runtime, engine, GPU path or SSD policy were changed.
