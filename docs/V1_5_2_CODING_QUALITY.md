# V1.5.2 coding quality — plan and evidence

2 November 2026, Asia/Calcutta. The user approved exactly Prompts C and D at256 tokens, four CPU threads,2048 context, unchanged sampling/security and fresh supervised workers. No generated-code execution is approved or performed. Eight-case results will be manual traces, explicitly separate from executed tests and syntax parsing. Historical A/B and older duplicates artifacts remain unchanged.

## Smallest change, recorded before the new evaluation

Extract the existing HTTP payload into a testable function without changing its JSON fields, add bounded help excerpts for omitted sampling defaults, and record a SHA-256 of the exact payload passed to the HTTP client. Expected benefit: check that exact prompts/settings reach the integration boundary without changing decoding or silently rewriting output. This is diagnostic evidence, not a quality/performance optimization. Limits remain16000 input bytes and32768 output bytes. Measure with contract/escaping/invalid-request tests and the two approved payload hashes. Rollback: restore `artifacts/v1_5_2-recovery/inference.rs`, rebuild normal helpers/desktop; preserve live history and old artifacts. No global prompt, template, sampling, CPU, context, model or token-cap default changes.

The likely smallest usefulness improvement is algorithm-guided Prompt D. Evaluate it as a user prompt only, not an automatically installed system instruction. Compare complete raw outputs and eight independently supplied cases, including format and cap. More guidance increases prefill tokens/latency; correctness must justify it. Rollback is the original prompt. Two generations cannot establish general reliability or statistical significance.

## Integration findings and remaining uncertainty

Source path: controller::start_real copies completed user/assistant text unchanged into bounded ChatMessage values; current prompt is saved before launch, the assistant placeholder is excluded, and the new C/D requests each have exactly one fresh user message. Historical completed-only filtering can leave unpaired user turns after cancelled/error responses and trims by message/bytes, not paired turns; this is a known future context-quality issue, not an explanation of fresh-context A/B/C/D failures. No controller history change was made.

The worker validates input, then POSTs the payload returned by chat_completion_body to /v1/chat/completions with the per-worker credential. The contract test covers exact role/content, quoted text, newline/backslash/Unicode preservation, cap256, temperature0, streaming usage and an exact closed field set; invalid cap fails validation. No tool/schema/template/stop or system-message field is injected into the request. C/D artifact http_body values exactly hash to the worker's request_body_sha256 recorded at the send boundary. Server counters show real prompt/decode activity and completion. This verifies the client payload path and observed inference, not an independently captured decrypted wire trace or server-side rendered token sequence.

The current model's bounded read-only metadata matches the preserved V1.5 metadata: GGUFv3, architecture qwen2, file_type15 (Q4_K_M package),339 tensors,1,117,320,768 bytes,28 layers, native context32768 but runtime2048. Approved SHA-256 cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046 was reverified by each real worker. Runtime llama.cpp b12015/a34de8618 is unchanged.

Embedded Jinja template uses im_start/role/newline/content/im_end framing and appends an assistant generation prefix. Without an explicit system message it supplies the model's generic helpful-Qwen system text; no coding-specific Horizon system instruction is installed. Metadata says BOS151643, EOS151645, padding151643, add_bos_token=false. Horizon neither adds BOS/EOS strings manually nor overrides the embedded template. No custom stop list, ignore-EOS flag or template override is sent. Installed help advertises Jinja enabled by default. OpenAI finish_reason stop combines EOS/stop-word outcomes: natural EOS specifically cannot be distinguished retrospectively. Token IDs/rendered template output were not independently checked through a tokenization/apply-template endpoint. No evidence from these successful streams requires overriding the trusted embedded template.

Installed help captured inside the approved workers reports top_k40, top_p0.95, min_p0.05, repeat_last_n64, repeat_penalty1.0, presence/frequency penalties0; temperature's advertised default0.8 is explicitly overridden to0 by Horizon. Other sampling fields are omitted and unchanged; help describes advertised defaults, not a separately echoed effective per-request sampler configuration. Matching-version [common sampling defaults](https://raw.githubusercontent.com/ggml-org/llama.cpp/a34de8618/common/common.h) agree. The matching [sampling implementation](https://raw.githubusercontent.com/ggml-org/llama.cpp/a34de8618/common/sampling.cpp) uses a greedy terminal sampler for the normal temperature0 chain. This reduces sampling randomness, not logic errors or a guarantee of bitwise output reproducibility across hardware/builds. No decoding adjustment was applied. Official [Qwen llama.cpp guidance](https://qwen.readthedocs.io/en/latest/run_locally/llama.cpp.html) supports using llama.cpp/GGUF; current examples cover newer Qwen versions and were not copied as Qwen2.5 settings. Hugging Face tokenizer-config URLs and a guessed pinned template/server-task source URL were inaccessible via the browser; no exact upstream tokenizer-file comparison is claimed.

SSE parser reads bounded UTF-8 frames, extracts content strings, enforces32768 bytes, requires DONE and preserves actual finish reason/count. IPC sequences content by request; desktop publishes bounded cumulative snapshots and terminal text. MessageBody splits Markdown fences for presentation/highlighting/copy but does not edit stored text or silently repair Python. Incorrect abs(), list append and count-comprehension logic are already present in raw backend artifacts. Neither rendering nor a cap explains A/B/C/D's semantic failures. Native UI/Stop was not rerun in this milestone; prior evidence is preserved.

## Failure classification

| Response | Logic / uniqueness | Negatives | Instruction / format | Truncation | Template / transport |
|---|---|---|---|---|---|
| V1.5 duplicates128 | Incomplete count comprehension; function cannot parse | Prefix incorrectly filters negative values | Raw Markdown; unfinished answer | length128; direct cap evidence | Successful transport; no observed template fault |
| V1.5 duplicates256 | Uniqueness correct on suite | Filters negatives, contradicts own unexecuted assert | Raw Markdown | stop185; complete syntax | Successful transport; no observed template fault |
| V1.5.1 A | Appends every repeat, abs merges signs | Incorrect | Missed uniqueness/sign/code-only instructions | stop104, not cap | Successful transport; no observed template fault |
| V1.5.1 B | Appends every repeat | Preserved | Missed exact-once/code-only instructions | stop50, not cap | Successful transport; no observed template fault |
| V1.5.2 C | count>1 returns every occurrence; O(n²) list counting | Preserved | Missed exact-once/code-only instructions | stop28, not cap | Successful transport/payload hash; no observed template fault |
| V1.5.2 D | Two sets, exact-once and sorted on reviewed inputs | Preserved | Raw Markdown violates executable-code-only | stop51, not cap | Successful transport/payload hash; no observed template fault |
| Older native first answer | List append violates uniqueness; trailing assert invalid | Function preserves signs | Incomplete assertion/raw Markdown | Legacy finish unavailable: cause cannot be proved | Raw saved string is incomplete; UI is not sole cause |
| Older native revision | sorted(set(duplicates)) correct on suite | Preserved | Markdown instead of only executable code | Legacy finish unavailable; complete syntax | No preserved full runtime evidence for this old answer |

The old manual prime response ends mid-assertion, but original finish metadata/save provenance is missing. Cause remains unknown; it is not assigned a new length reason. The V1.5 fresh prime responses were complete89-token stop results, syntactically valid after fence removal and manually correct on small-integer cases; not applicable to the eight duplicates assertions. No new prime generation occurred.

## Fixed independent cases and scores

Eight inputs/expected values are exactly those supplied in this request, not generated model asserts. The review script stores the raw response SHA-256, syntax result, and explicit human step-through outputs in artifacts/v1_5_2-review.json. It does not exec, eval, import or compile generated functions for execution. Its printed scores count declared manual traces, not automated functional tests. Historical native-first traces describe its function body only; the full artifact has an invalid trailing assertion. The incomplete older128 function cannot be scored functionally without inventing missing code.

| Input | Expected | A | B | C | D |
|---|---|---|---|---|---|
| [1,2,2,2,3] | [2] | [2,2] fail | [2,2] fail | [2,2,2] fail | [2] pass |
| [4,4,3,3,4] | [3,4] | [3,4,4] fail | [3,4,4] fail | [3,3,4,4,4] fail | [3,4] pass |
| [-3,1,-3,2] | [-3] | [3] fail | [-3] pass | [-3,-3] fail | [-3] pass |
| [4,-2,4,-2] | [-2,4] | [2,4] fail | [-2,4] pass | [-2,-2,4,4] fail | [-2,4] pass |
| [] | [] | pass | pass | pass | pass |
| [1,2,3] | [] | pass | pass | pass | pass |
| [0,0,-1,-1] | [-1,0] | [0,1] fail | [-1,0] pass | [-1,-1,0,0] fail | [-1,0] pass |
| [5,5,5,5] | [5] | [5,5,5] fail | [5,5,5] fail | [5,5,5,5] fail | [5] pass |

Manual function scores: A2/8, B5/8, C2/8, D8/8; older2565/8; native-first body5/8 (whole response syntax fails), native revision8/8. Older128: N/A functional score, invalid/incomplete. Executed generated-code functional tests: **none**. All six complete artifacts parse after removing Markdown fences; native-first and older128 do not. Every available raw duplicates answer uses Markdown, so none is a strict code-only/full-instruction success. No partial answer is repaired or silently stripped in Horizon.

D's invariant: seen contains encountered integers; duplicates is a set containing those encountered again. Thus triple occurrences add no extra element and signs/zero remain distinct; sorting supplies ascending order. This is a human correctness argument for integer inputs, not evidence of performance on larger or adversarial inputs. D is strongly guided by the supplied algorithm, so its success does not show independent algorithm discovery or general coding intelligence. Tiny related in-sample tasks and deterministic one-shot observations cannot establish pass@1 across demanding tasks.

## New execution and safety evidence

The first approved attempt failed before launching any worker: the existing3GiB availability guard refused it (exact first available-memory value was not saved; unavailable memory also fails closed). No C or D inference occurred. Original failed log and sentinel remain in artifacts/v1_5_2-quality/ and artifacts/v1_5_2-quality-run.log. After the user explicitly confirmed freeing memory and requested retry, a separate retry directory was used, preserving the refusal. Recorded preflight availability6,048,288,768 bytes. The retry ran exactly C and D once each, both completed stop, one terminal each, successful worker exit and no owned active process IDs/errors. The targeted Rust test passed in11.85s; full runner log retained. No third request, cache flush, automated retry, new model, GPU path, OS change, generated-code execution or controller/desktop chat mutation.

Each worker reverified CPU-only devices/modules, authentication, loopback ownership and pinned model. Windows cache was not evicted; hash scans warm cache. Each request fully relaunched with fresh context, no extra warmup. Ordinary background activity remains a confound; no build ran concurrently with the timed requests. Earlier A/B were measured at a different time, not a controlled speed A/B with C/D. Short output sequences also make tokens/sec unstable as a general performance conclusion.

| Measurement | C explicit | D algorithm-guided |
|---|---:|---:|
| Whole request ms | 6911 | 4931 |
| Integrity/probe ms | 3359 | 1122 |
| Load ms | 1642 | 1434 |
| First content ms (excludes load/probe) | 650.06 | 773.597 |
| Generation total ms | 1369.074 | 2159.958 |
| Generated tokens | 28 | 51 |
| Decode tok/s | 37.556 | 36.067 |
| Prompt tok/s | 140.574 | 153.022 |
| Generation CPU % whole machine | 24.823 | 24.641 |
| Sampled peak private sum bytes | 888406016 | 888750080 |
| Sampled peak WS sum bytes | 1780244480 | 1783513088 |
| Peak Job commit bytes | 888434688 | 888799232 |
| System available initial/min/final bytes | 6050365440/4334948352/6063607808 | 6067724288/4316438528/6049837056 |
| Job logical read/write bytes | 1180095203/73710 | 1180049622/75902 |
| System-wide physical sample read/write bytes | 974125056/2195456 | 327680/851968 |
| Physical sample coverage ms | 648–6649 | 909–3910 |

Token TTFT/inter-token timestamps unavailable; first content is not proven first tokenizer token. Working-set sums may double-count shared pages; commit is not physical residency. Measurements use the test harness, excluding full desktop/WebView/cache. Physical counters are all disks/all applications over partial sampled windows, never Horizon-specific SSD bytes. No unique physical4GiB proof or thermal guarantee. Runtime/help metadata includes a bounded sampling excerpt; request digest avoids storing user text in normal metrics. Complete C/D http_body is retained only in this fixed public-prompt test artifact.

Historical A/B measurements remain2/8 and5/8 manual scores here with7.122/5.830s elapsed,31.766/30.214tok/s,468.961/1128.537ms first content,24.891/24.961% generation CPU,888,094,720/888,659,968 sampled private bytes and1,775,751,168/1,787,281,408 sampled WS sums. V1.5 older128/256:7.743/9.416s and32.77/33.37tok/s (full resource reports preserved in their artifacts). Legacy native samples have no reliable per-response resource/timing evidence; unavailable. These are historical observations, not speed changes attributed to this milestone.

Latency to a manually semantically correct D function was4.931s including startup/cleanup, with human Markdown removal still required. Strict full-instruction latency-to-success remains unavailable because D violated code-only formatting. No runtime speedup is claimed.

## Complete outputs and provenance

### A

Source: artifacts/v1_5_1-quality/A.json; response SHA-256 ffb09f1ab04ccd19ffcb0469db7b2ac48509c4cdcc2ac444d7ac0a13ec4e258f.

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

### B

Source: artifacts/v1_5_1-quality/B.json; response SHA-256 dece83c1ea9a849d735035f06c9b87422a635d43a96a9c05a416768f84c0227e.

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

### C

Source: artifacts/v1_5_2-quality-retry/C.json; response SHA-256 5c36b670968e7a56ce4be079b6aace54e6643370feba7526b0ccac6caca4595a.

````text
```python
def find_duplicates(numbers):
    return sorted([num for num in numbers if numbers.count(num) > 1])
```
````

### D

Source: artifacts/v1_5_2-quality-retry/D.json; response SHA-256 d0dd78e1f6ee51f8b1d0c528c8e3bca168b7ae932cad2197880da6a251395040.

````text
```python
def find_duplicates(numbers):
    seen = set()
    duplicates = set()
    for num in numbers:
        if num in seen:
            duplicates.add(num)
        else:
            seen.add(num)
    return sorted(duplicates)
```
````

### older128

Source: artifacts/v1_5-evaluation/07-duplicates128.json; response SHA-256 539c1b16ed411f6e14412746af653713faf0e0348a84668427530a5aeda06414.

````text
```python
def find_duplicates(numbers):
    if not numbers:
        return []
    
    # Filter out negative numbers and sort the remaining numbers
    unique_numbers = sorted([num for num in numbers if num >= 0])
    
    # Use a dictionary to count occurrences of each number
    count_dict = {}
    for num in unique_numbers:
        if num in count_dict:
            count_dict[num] += 1
        else:
            count_dict[num] = 1
    
    # Filter out numbers that occur more than once
    duplicates = [num for num, count in count_dict.items() if count > 
````

### older256

Source: artifacts/v1_5-evaluation/08-duplicates256.json; response SHA-256 460bab449d6c5e304adc63096c10382a6dd1933cd36e1e85605d9da325e5d202.

````text
```python
def find_duplicates(numbers):
    if not numbers:
        return []
    
    # Filter out negative numbers and sort the remaining numbers
    unique_numbers = sorted([num for num in numbers if num >= 0])
    
    # Use a dictionary to count occurrences of each number
    count_dict = {}
    for num in unique_numbers:
        if num in count_dict:
            count_dict[num] += 1
        else:
            count_dict[num] = 1
    
    # Filter out numbers that occur more than once
    duplicates = [num for num, count in count_dict.items() if count > 1]
    
    return duplicates

# Test the function with provided data points
assert find_duplicates([]) == []
assert find_duplicates([2,2,2]) == [2]
assert find_duplicates([-1,0,-1,0]) == [-1,0]
```
````

### native_first

Source: artifacts/v1_5_1-native-saved.json; response SHA-256 259feb7e2c810c396329ae028ad84efd23e8db0a417d098dc9419288a006b8ee.

````text
```python
def find_duplicates(numbers):
    duplicates = []
    seen = set()
    for num in numbers:
        if num in seen:
            duplicates.append(num)
        seen.add(num)
    return sorted(duplicates)

# Test cases
assert find_duplicates([1, 2, 3, 2, 4, 5]) == [2]
assert find_duplicates([10, 20, 30, 40, 50, 10]) == [10]
assert find_duplicates([-1, -2, -3, -2, -4, -5]) ==
````

### native_revision

Source: artifacts/v1_5_1-native-saved.json; response SHA-256 095dadd825156cfdbee7bff251f23122aed31aab4d5f7bff22e45a635d0e7a1c.

````text
```python
def find_duplicates(numbers):
    duplicates = []
    seen = set()
    for num in numbers:
        if num in seen:
            duplicates.append(num)
        seen.add(num)
    return sorted(set(duplicates))

# Test cases
assert find_duplicates([1, 2, 2, 2, 3]) == [2]
assert find_duplicates([4, 4, 3, 3, 4]) == [3, 4]
assert find_duplicates([]) == []
```
````

## Candidate review — no blind configuration changes

| Candidate | Why / correctness risk | Latency and memory cost | Measure / rollback |
|---|---|---|---|
| Keep trusted embedded Qwen template | Current metadata/framing/source path consistent; arbitrary override could break roles/EOS | No new cost | Future server-rendered-template fixture if needed; keep no override. No template change justified by observed evidence |
| Better task prompt / explicit algorithm | D fixes set uniqueness; C demonstrates requirements alone can fail; risks overfitting and requiring user to supply the solution | More prompt tokens/prefill, similar bounded decode/KV | Held-out integer tasks and exact code-only checks; original prompt is rollback. D is tested locally, no global prompt installed |
| Coding-specific system instruction | Could improve code-only adherence; generic embedded default does not expressly require executable code | Small prompt/context cost | One-variable paired test, same user prompt and cap, all semantics/format; remove system instruction to rollback. Unmeasured |
| Deterministic decoding | Already temperature0. Top-p/repetition changes lack quality evidence; greedy may repeat the same mistake | Usually modest runtime effect; no known memory win | Same prompt, one change only with approval; restore current omitted defaults/temp0. No adjustment implemented |
| Output limits/stops | Existing cap256 was ample for A/B/C/D; raising it cannot repair logic | Larger cap may increase latency/KV/CPU | Keep128 UI default, explicit256/384; current genuine finish evidence. No cap/default/stop change |
| UI handling | Preserve raw text and clear completion/format state; automatic stripping can hide missed instructions | Bounded render/telemetry overhead unchanged | Raw/backend/persisted comparisons and existing frontend tests; no UI change this milestone |
| Two-stage generation then independent verification | Could catch uniqueness/sign/format errors; model self-review alone may reproduce them | Second request adds startup/prefill/decode; sequential reuse may save time but complicates lifecycle; verifier needs strict quotas/isolation | Explicit opt-in, fixed independent cases and separately approved runner; no autonomous repair/execution agent. Roll back to single request/human review |
| More capable coding model later | May improve unaided reasoning but not guaranteed correctness or fit | More weight/KV/scratch/commit/WS/storage traffic; potentially much slower CPU | Separately select/license/approve, measure task quality first; keep this baseline. No new model run/download authorized |

## Conclusion and next milestone

Most likely A/B/C failures are task logic and instruction-following limitations of this quantized small-model/configuration, based on raw successful transports and fresh prompts; quantization, model capacity, training and greedy decoding contributions cannot be isolated without further controlled comparisons. No proof that the model alone is responsible for every historical failure: legacy completion provenance and long-history pairing remain gaps. D demonstrates a useful local improvement from explicit algorithm structure, not broad coding competence. Even D ignores strict raw output formatting.

The current1.5B baseline is suitable for supervised simple suggestions with independent review. It is not demonstrated reliable enough for demanding unverified coding or autonomous changes. Better prompting is the smallest supported intervention; decoding changes remain hypotheses. Next smallest safe milestone: design/review a resource-limited isolated correctness runner and obtain separate approval before executing these frozen outputs against the eight fixed assertions. Then use a tiny held-out suite to test whether algorithm/invariant guidance generalizes, with fresh generation approval. Keep the known-good model/runtime and all baselines. Do not advance to bigger-than-RAM models or claim the4GiB target is achieved.

No current UI commands gain execution capabilities. The only shipped source change is payload testability and bounded diagnostic evidence; no automatic prompt rewriting, model execution policy, generation limit, engine optimization or new provider integration.
