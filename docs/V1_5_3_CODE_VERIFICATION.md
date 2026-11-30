# V1.5.3 — offline code verification preparation

2 November 2026, Asia/Calcutta. **Static analysis and reference-suite preparation completed; generated-code execution blocked and not performed.** No execution backend or Chat execution command was implemented. This is a standalone, fixed-artifact research tool, not a Python sandbox or general runner.

## Preserved evidence

Originals remain `artifacts/v1_5_2-quality-retry/C.json` and `D.json`, unchanged. `artifacts/v1_5_3-static/` contains byte-for-byte `.original.json` copies, exact decoded UTF-8 `.response.txt` copies including Markdown, `.source.txt` working copies and `.analysis.json` metadata, plus `cases.json`. Text files deliberately use .txt so they cannot be mistaken for launched scripts. Preservation uses exclusive creation and refuses different existing bytes; an identical repeat is allowed. Original artifact copies retain complete prompts, HTTP payload, model/runtime/completion, timing, memory and storage evidence. Separate checksums distinguish container JSON, raw response and extracted source.

| Identity | C | D |
|---|---|---|
| Original artifact SHA-256 | 93235e0113d2de787f4a3a149319bd2c6b6d6e82e96415f1415b9ddcce6d4ba2 | 357deae6be01f1339bd3ed77860d48efaa7fd67b43ca3dc2741dc09bb8bc1a8f |
| Raw response SHA-256 | 5c36b670968e7a56ce4be079b6aace54e6643370feba7526b0ccac6caca4595a | d0dd78e1f6ee51f8b1d0c528c8e3bca168b7ae932cad2197880da6a251395040 |
| Extracted source SHA-256 | 654a4a804dc43b44987a3c75a4f3670dc0e5adc8f9edac80c1f433744470e56b | 3a0be1b94b1c2ec96904b70221364ab4ca2ba26c80a505579a485881a05e6b3c |
| Raw / source UTF-8 bytes | 113 / 99 | 233 / 219 |
| Algorithm provided by prompt | No | Yes: two sets and return sorted(duplicates) |
| Generated tokens / finish | 28 / stop | 51 / stop |
| Generation time saved | 1,369.074ms | 2,159.958ms |
| Whole request saved | 6,911ms | 4,931ms |
| First content saved, excludes startup | 650.060ms | 773.597ms |
| Decode saved | 37.556tok/s | 36.067tok/s |
| Generation CPU saved, whole machine | 24.823% | 24.641% |
| Sampled worker private peak sum saved | 888,406,016bytes | 888,750,080bytes |
| Sampled worker WS peak sum saved | 1,780,244,480bytes | 1,783,513,088bytes |

These are historical V1.5.2 generation measurements, **not evaluation-runtime measurements**. Model: official approved Qwen2.5-Coder-1.5B-Instruct GGUF Q4_K_M, SHA-256 cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046; llama.cpp b12015/a34de8618 CPU. Both used temperature0, cap256, four inference threads, context2048, embedded template, fresh worker/context and unchanged omitted sampler defaults. Exact prompts/configuration are preserved in analysis JSON/original copies. Working-set sums may double-count pages and exclude full desktop/cache; commit is not physical residency. No4GiB conclusion.

## Static analysis — implemented and executed

`scripts/code_verification_static.py` has no execution, subprocess, model-load or networking path. It reads only the two fixed artifact paths, limits each artifact to256KiB and response/source to8KiB, extracts only a single exact enclosing python fence, and rejects ambiguous/partial/multiple fences or explanation outside the fence. It does not repair code, append newlines, remove statements, or alter function bytes. The only transformation for both candidates is removing the14-byte outer Markdown wrapper. Both raw outputs therefore fail code-only instruction compliance even though the extracted functions parse.

AST parsing is performed without executing, importing or evaluating the generated function. Traversal is limited to512 nodes and depth32. The narrow review policy requires exactly one synchronous find_duplicates(numbers) definition, no decorators/defaults/annotations, and a small expression/loop/set/list subset. Imports, unknown constructs/calls, suspicious identifiers, dynamic call targets and unapproved attributes are flagged; only sorted/set and the observed count/add method shapes are eligible. Tests exercise import/file/network/subprocess/eval/introspection/default/decorator/dynamic-call rejection as **strings**, never executing those strings.

| Static finding | C | D |
|---|---|---|
| Complete single outer Markdown fence | Yes: violation retained | Yes: violation retained |
| Extracted syntax validity | Valid | Valid |
| find_duplicates(numbers) exists | Yes | Yes |
| AST nodes | 26 | 50 |
| Imports / suspicious operations detected | None | None |
| Eligible for later isolated review | Yes | Yes |
| Safe arbitrary-host execution proven | **No** | **No** |

This is a conservative syntactic screen, not type inference, a Python security proof, termination proof or functional test. Allowed syntax can still exhaust resources; arbitrary attribute receivers/runtime semantics cannot be proved safe through this whitelist. AST parsing itself is host work on bounded data, not an isolation boundary. No passing AST result unlocks execution.

Exact working source C:

```python
def find_duplicates(numbers):
    return sorted([num for num in numbers if numbers.count(num) > 1])
```

Exact working source D:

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

## Isolation assessment — blocker

Read-only probes found EditionID CoreSingleLanguage, build26300, display26H2; registry ProductName says Windows10 Home Single Language (recorded verbatim, not used to infer exact Windows marketing version). `C:\WINDOWS\System32\WindowsSandbox.exe` does not exist. Microsoft lists Sandbox support for Pro/Enterprise/Education and explicitly excludes Home. Thus the preferred existing Sandbox environment is unavailable here. No feature installation, DISM enablement, virtualization/BIOS/settings change or administrator probe was attempted. [Microsoft Sandbox requirements](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/).

Docker's CLI is installed, but both restricted and ordinary-user read-only checks failed to connect to dockerDesktopLinuxEngine because its named pipe is absent. Existing local Python image availability could not be inspected. WSL listing was denied under tool restrictions; a read-only ordinary-user retry listed docker-desktop only. That does not establish an isolated, configured guest/interpreter safe for untrusted evaluation. Docker/WSL were not started; no image was fetched, distro launched, socket mounted or container created. No suitable ready execution environment was verified. Evidence: `artifacts/v1_5_3-isolation.json`.

**Execution approval status: not requested, not granted for this run, not executed.** The user's authorization is to prepare/assess; their explicit gate remains in force. An approval alone cannot remove the isolation blocker. Following the requested fallback, work stops at static analysis and trusted reference preparation. Ordinary host Python and the inference worker are expressly excluded. Existing Job Objects provide lifecycle/resource controls, not filesystem/network isolation for arbitrary Python.

## Proposed execution method — design only, not launchable or verified

Once an independently isolated disposable guest is already available and separately assessed, prepare a hash-manifested bundle containing only C or D's source, the same cases.json, a trusted runner/reference and an approved offline Python interpreter if not already in the guest. One fresh guest per candidate; no full checkout, host profile, credentials or model weights. Transfer only that bundle through a read-only input mount; no writable host folders, clipboard, network or device sharing. Use an unprivileged guest account. Never load the model source on the host as a module.

For a future supported Windows Sandbox, explicitly disable networking, vGPU, clipboard, audio/video and printer redirection, use only the small read-only staging folder, and check protected-client compatibility. Host-installed Python is not automatically present in Sandbox. No installer/download can occur implicitly. Current configuration controls and default-enabled network/clipboard are documented by [Microsoft](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-configure-using-wsb-file); these are future design constraints, not tested settings on this laptop.

Proposed quotas for review: one vCPU and2GiB guest RAM initially; within the guest use a supervisor-owned Job Object with256MiB child commit, active-process limit1, normal priority,1CPU-second and5seconds wall time per candidate's full12-case suite. Capture at most16KiB stdout/stderr before decoding; bounded exception text and result size. Parse/check hashes again inside the guest; launch the isolated child suspended, assign to the guest Job Object then resume. Timeout/quota/error kills only that owned job. Guest boundary supplies isolation; the Job Object supplies resource/cleanup controls. Actual guest startup memory/CPU constraints and interpreter availability must be verified before this design is accepted; Sandbox configuration alone does not supply every quota.

Trusted runner would import/execute the exact extracted file **only inside the approved guest**, use fresh input copies, compare every result to the independent expected list including exact integer types/ordering/uniqueness, and retain per-case exception/timeout/mismatch details. Defaults/decorators/top-level actions are rejected by static policy. Run C/D independently, without rewriting logic or treating generated assertions as tests. Record source/test/runtime hashes. Result export needs a bounded reviewed mechanism without writable host mappings (for example displayed guest JSON manually transcribed and checked); it is not implemented. After collection, destroy the entire disposable guest and verify its processes, files/mounts and handles are gone. Do not claim reliable cleanup until this procedure is actually tested. No .wsb launcher, execution switch or stub producing invented pass/fail results is delivered.

Before seeking approval, a future agent must provide the exact assessed guest/runtime identity, bundle hashes, enforced limits, result channel, cleanup mechanism and a concrete two-candidate run proposal. No automatic execution in Horizon Chat, including after a positive AST review.

## Independent12-case suite — prepared, not run on model code

`cases.json` contains exact input/expected arrays. The first eight cases are the user's fixed suite, unchanged. Expected values are checked by a trusted independently authored collections.Counter oracle; only that reference function ran on host data. It does not use/copy/execute either generated function.

| # | Input | Expected |
|---|---|---|
| 1 | [1,2,2,2,3] | [2] |
| 2 | [4,4,3,3,4] | [3,4] |
| 3 | [-3,1,-3,2] | [-3] |
| 4 | [4,-2,4,-2] | [-2,4] |
| 5 | [] | [] |
| 6 | [1,2,3] | [] |
| 7 | [0,0,-1,-1] | [-1,0] |
| 8 | [5,5,5,5] | [5] |
| 9 | [-9,7,-9,2,7,-1,0] | [-9,7] |
| 10 | [3,-4,3,8,-4,3,8,-4,8] | [-4,3,8] |
| 11 | [0,-0,-1,1] | [0] |
| 12 | list(range(-150,151)) followed by [-149,149,149] (304 integers; fully materialized in JSON) | [-149,149] |

Python integer -0 equals0; JSON materializes both as0. This case verifies repeated-zero identity, not floating signed-zero semantics. Tests must accept no invented distinction. The larger case is small/bounded and mostly unique, not a memory/stress benchmark.

## Actual usefulness status

| Metric | C | D |
|---|---|---|
| Extracted syntax | Passed AST parse | Passed AST parse |
| Executed fixed/new tests | **NOT RUN /12** | **NOT RUN /12** |
| Functional correctness demonstrated by execution | Unknown | Unknown |
| Historical manual fixed-eight review | 2/8 | 8/8 |
| Original code-only formatting compliance | Failed (0/1) | Failed (0/1) |
| Function changed to improve correctness | No | No |
| Algorithm supplied | No | Yes |

C statically selects every occurrence of a value whose count exceeds1; it does not collapse duplicates. For [1,2,2,2,3], manual reasoning predicts [2,2,2], violating [2]. This is enough to identify a logic error without pretending an execution result. Its list.count inside a comprehension is also quadratic for large input. D's two sets support exact-once semantics by manual argument, but its actual12-case result remains unknown until approved isolated execution. Both finished with saved stop, not length; formatting failures remain separate. Neither supplies evidence of general coding-agent reliability.

## Next recommendation

Prioritize **B: an optional, consent-gated checking workflow**, beginning with assessment of an already available disposable isolation environment; keep the implemented static tool useful offline meanwhile. Do not install or start components automatically. A (clearer prompts) has limited task-specific evidence from D, but broad generalization is unproven. C (decoding/template adjustments) has no new supporting failure evidence here. D (a more capable model) is deferred pending separately approved, memory-aware comparison. E (SSD/cache research) is independent and cannot fix this algorithmic uniqueness mistake.

Smallest next improvement: resolve the isolation prerequisite, then obtain approval for exactly C and D against this frozen12-case suite. No new generation is needed. If no approved isolation can be supplied, remain static-only rather than weaken the boundary. The historical missing-prime cause and combined4GiB physical target remain unresolved.

See TEST_RESULTS.md for executed utility/regression commands and counts. Application source, settings, model/runtime, saved conversations and original transcripts are not modified. Rollback consists of ceasing use of these standalone scripts; no application rebuild, storage migration or dependency removal is needed.
