# V2.0A-R — Real-token readiness

## Two-token authorization completed: PASS (2026-11-10)

One persistent Horizon model/KV session evaluated50279@0→47111 and47111@1→570.
One separate persistent standard pinned reference context matched both complete
50,304-logit vectors bit-exactly, along with layer outputs, original route IDs,
gate bits and prefix-attention probabilities. All16 token0 KV first-cell hashes
and owner identities were preserved. 166,912 F32 values compared, all errors0.
No restart, learned retry or third decode occurred.

Accounted local reads2,289,732,384 /3,221,225,472; named plan1,009,346,432
/1,610,612,736; candidate peak job commit406,700,032, observed peak WS388,804,608.
Candidate sequence17.179s; separate reference6.180s including load. Full evidence
and commands are in `V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md`,
`real-token/comparison-two.json` and `two-token-measurements.json`. Earlier
one-token outputs/software are preserved. No network, saved-state access or
source checkpoint changes. **This authorization is finished; no longer run
or new experiment was started.**

## One-time learned execution completed: PASS (2026-11-10)

Under the user's separate local-read/execution authorization, Horizon completed
one full learned-weight forward pass for explicit token50279 at position0.
Result **47111** matches the separately built, unmodified pinned standard
`llama_decode` reference. All50,304 logits, all16 layer outputs, original expert
IDs/order and gate-weight bits are bit-exact; absolute/relative error and RMSE0.
83,200 floating-point values compared, plus128 selected expert IDs.

Local reads1,230,036,640 bytes including1,782,304 metadata, under1.5GiB. Checked
named plan992,569,216 bytes; candidate job peak commit402,927,616 bytes and
observed peak-working-set counter385,900,544 bytes. Candidate8.832s; reference
6.554s, sequential. All previous full-checkpoint SHA evidence was reused;
no full-file rehash or network request occurred. All16 layers used actual Rust
cache loads from the approved local GGUF; no synthetic fallback.

Full evidence, exact binaries/commands, reference scope, memory limits, read
duplication, test results and limitations are in
`V2_0A_R_TWO_LAYER_NATIVE_ATTEMPT.md` and
`artifacts/v2_0a_r/real-token/comparison.json`. Existing historical approval
restrictions below remain historical; this one authorized prediction is now
finished. **No multi-token generation or further experiment was started.**

## Authorized range resume: acquisition PASS (2026-11-10)

The approved local checkpoint now exists at
`C:\Users\pkuma\projects\HORIZON\models\OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`.
Exact size: **4,213,512,736 bytes**. Streaming SHA-256, checked before
promotion and again afterward:
`52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`.
Source remains `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision
`e26cdcd7368f20a8d5eb5926e07242ac69844819`; no alternate model or revision
was requested.

The original 101,425,393-byte partial matched its expected hash. Its prior
receipt records a full-file HTTP 200 with exact total Content-Length and
sequential writes from offset zero. A new staging copy was verified before
network access. The overlap `101359857–101425392` returned exact HTTP 206
and matched all 65,536 local bytes. Then 246 sequential missing intervals
were received, at most 16 MiB each (final interval 1,669,423 bytes).
Each complete interval was validated in a reusable 16 MiB buffer before
writing; file flush preceded its durable committed-offset journal entry.
Every response had exact Content-Range/length and identity encoding.
No retry, HEAD, API query, full-file GET or special Xet downloader was used.

| Accounting | Bytes |
|---|---:|
| This session: missing checkpoint bytes | 4,112,087,343 |
| This session: overlap bytes | 65,536 |
| This session: confirmed range bodies / conservative charge | **4,112,152,879** |
| This session: unresolved in-flight range reservation | 0 |
| New staging file logical bytes written, including copied prefix | 4,213,512,736 |
| Earlier attempt 1: confirmed checkpoint body / conservative charge | 0 / 4,213,512,736 |
| Earlier attempt 2: confirmed checkpoint body / conservative charge | 101,425,393 / 4,213,512,736 |
| All attempts: confirmed checkpoint bodies, including overlap | 4,213,578,272 |
| All attempts: conservative checkpoint charges, kept separate | 12,539,178,351 |

247 logical range GETs used 494 HTTP messages and 247 HTTPS redirects, zero
application retries. Signed query strings were not recorded. Redirect body
Content-Length values total 280,722 bytes; the script explicitly read none
of those bodies. Transport prefetch/automatic draining is unmeasured, so
the confirmed range-body counter is **not** an exact wire-traffic total.
The previous 4,800-byte identity API body remains separate; no API body was
retrieved this session. Earlier uncertain reservations were not reset.

Bounded local GGUF inspection read only bytes 0–1,782,303 after full integrity
verification and promotion: GGUF v3, 39 metadata fields, all **195 tensor
descriptors** match the pinned manifest, data offset 1,782,304; tokenizer
`gpt2` / `olmo`, vocabulary 50,304. The metadata directory hash also matches.
No tensor payload was executed or separately inspected. Original partial
and previous journal were rehashed and remain unchanged; no saved-state
contents, protected baselines, Qwen, runtime DLLs or Windows settings were
accessed or modified. No inference worker was launched.

Elapsed resume/copy/verification/metadata time: **3,674.904 seconds**.
Evidence: `artifacts/olmoe-acquisition/resume-79831efa862847ac8fe8695ce7e87c83/`:
`journal.jsonl`, `authorization.json`, `download-receipt.json`,
`local-metadata-inspection.json`, `resume-result.json`, `final-audit.json`.
The download receipt's `metadata_inspection=pending` records its earlier
creation before the separate successful metadata receipt; it was not rewritten.

Executed from `C:\Users\pkuma\projects\HORIZON`:

```powershell
& .\scripts\test-horizon-resume-bounds.ps1
& .\scripts\resume-approved-olmoe.ps1 -RunDir C:\Users\pkuma\projects\HORIZON\artifacts\olmoe-acquisition\resume-79831efa862847ac8fe8695ce7e87c83
& .\scripts\verify-olmoe-resume-receipts.ps1 -RunDir C:\Users\pkuma\projects\HORIZON\artifacts\olmoe-acquisition\resume-79831efa862847ac8fe8695ce7e87c83
& .\scripts\test-horizon-acquisition-bounds.ps1
```

The resume command internally invoked
`scripts/inspect-acquired-olmoe.ps1 -RunDir <same-run-directory>` exactly once.
Acquisition and bounded inspection are complete. **Learned-weight tensor
execution, reference inference and real token generation remain unauthorized.**

## Explicitly approved recovery acquisition (2026-11-10)

**PARTIAL — incomplete HTTP body, no retry.** The user supplied a fresh
one-file recovery authorization. The prior receipt, journal and zero-byte
partial were inspected without modification; its separate conservative
4,213,512,736-byte reservation remains charged. The corrected bounded reader
passed nine offline boundary cases and a 4,019-chunk simulation with a
334,368-byte final chunk. Destination remained absent and disk free space was
187,743,424,512 bytes. A new unique receipt directory and partial were used.

One pinned logical GET followed one approved redirect to `us.aws.cdn.hf.co`.
The final response was 200 with exact expected Content-Length. No new API or
other model request was made; the earlier pinned API identity and the
user-specified size/digest were retained as source evidence. The HTTP stream
then failed with `ResponseEnded`: **4,112,087,343 additional bytes expected**.
Confirmed response-body bytes consumed and local bytes written both equal
**101,425,393**. The closed partial file has that exact size and streaming
SHA-256 `64108ccc14c39c6a6a40327f5095ee281119f33ef01439cbfa380395a07469e6`.
This is a partial-file digest, not the expected complete checkpoint digest.

The newly preserved partial is
`models/.OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf.partial.827ec75fd37444529a25960640ed13a3`.
The intended final destination still does not exist. The fresh attempt's full
4,213,512,736-byte reservation remains conservatively charged, inclusive of
the confirmed bytes; transport prefetch is unknown. Redirect bodies were not
consumed. There was no automatic retry, resume, overwrite, promotion, complete
hash verification or checkpoint metadata inspection. The earlier attempt's
accounting is separate and unchanged.

Durable evidence:
`artifacts/olmoe-acquisition/recovery-7ab59c509b954642938fd8dfbaa460d7/`.
The final `acquisition-result.json` records the error, exact partial path,
network/application/disk counts and both reservations. Commands actually run:

```powershell
scripts/test-horizon-acquisition-bounds.ps1
scripts/acquire-approved-olmoe.ps1 -Mode Download -RunDir C:\Users\pkuma\projects\HORIZON\artifacts\olmoe-acquisition\recovery-7ab59c509b954642938fd8dfbaa460d7
Get-FileHash -Algorithm SHA256 -LiteralPath C:\Users\pkuma\projects\HORIZON\models\.OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf.partial.827ec75fd37444529a25960640ed13a3
```

The downloader now separately tracks consumed body bytes and confirmed file
writes, checks each output offset, and fails closed on EOF/invalid lengths.
A PowerShell bounded metadata inspector was prepared and syntax-checked only;
it was not executed against this incomplete checkpoint. No inference, model
execution, saved-state access, Qwen/protected-baseline modification, dependency
or Windows change occurred. This recovery attempt is closed. Any further
network attempt requires another explicit authorization.

## One-time approved checkpoint acquisition attempt (2026-11-10)

**BLOCKED — local streaming-count bug; no retry performed.** The user
explicitly approved acquisition of the pinned Q4_K_M checkpoint to the exact
project model path. The pinned Hugging Face revision API returned 200 and
4,800 bytes, confirming revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`,
file size 4,213,512,736 and published LFS SHA-256
`52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`.
The destination was absent and the disk had 191,511,363,584 free bytes.

The single logical checkpoint attempt received a 302 from the pinned resolve
URL followed by 200/exact Content-Length from approved HTTPS host
`us.aws.cdn.hf.co`. Before the first response-body read, PowerShell selected
the 32-bit `Math.Min` overload for the 4,213,512,736-byte remaining length and
threw a conversion error. Zero checkpoint bytes were consumed by the
application or written to disk. Socket/HTTP prefetch traffic is unknown, so
the durable ledger conservatively charges the entire 4,213,512,736-byte
in-flight reservation. Redirect bodies were not consumed. No automatic retry
or recovery request was made.

The destination still does not exist. A zero-byte, newly created partial file
is preserved at
`models/.OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf.partial.f870c5d62eb3448aa4ced84ac86de19c`.
No existing model was overwritten. Full-file integrity verification and local
GGUF metadata inspection could not run because there is no completed file.
The 64-bit chunk calculation was corrected offline and passed nine boundary
cases plus 4,019 simulated bounded chunks and script syntax validation. The
corrected downloader was not run against the network. Another attempt needs
fresh explicit recovery authorization under the user's no-retry restriction.

Evidence directory:
`artifacts/olmoe-acquisition/run-1da5f494fe5f46d8b72327380c291180/`.
It contains the source API record, fsynced journal/reservations, source identity
and `acquisition-result.json`. Commands actually run:

```powershell
scripts/acquire-approved-olmoe.ps1 -Mode Verify -RunDir C:\Users\pkuma\projects\HORIZON\artifacts\olmoe-acquisition\run-1da5f494fe5f46d8b72327380c291180
scripts/acquire-approved-olmoe.ps1 -Mode Download -RunDir C:\Users\pkuma\projects\HORIZON\artifacts\olmoe-acquisition\run-1da5f494fe5f46d8b72327380c291180
scripts/test-horizon-acquisition-bounds.ps1
```

Source verification took about 1.08 s; the failed transfer command about
3.10 s. No inference, native model worker, tensor execution or full-file RAM
mapping occurred. Protected checks excluded saved state: 702 entries checked,
none missing, only the two known test-only seam sources differed. No protected
baseline, Qwen runtime, saved state or Windows setting was changed.

## First authentic token: local-source gate (2026-11-10)

**BLOCKED — no explicitly authorized local OLMoE source is evidenced.** The
complete synthetic 16-layer/output-head executable now passes; earlier source
and synthetic-execution blockers below are historical. This task inspected
only repository file names, the known project `models` directory and existing
approval/provenance reports. It did not read GGUF contents, saved state,
personal directories or network endpoints.

`models/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf` does not exist. The known model
directory contains only the previously approved Qwen checkpoint. Historical
OLMoE range receipts explicitly state that their RAM-only weights were
discarded and no checkpoint was persisted. No authorization for another local
OLMoE file was found. This does not claim that no such file exists elsewhere.

Required next source approval: the user must identify one exact absolute local
file path and authorize its read-only inspection. The target identity remains
`tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision
`e26cdcd7368f20a8d5eb5926e07242ac69844819`, selected file
`OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf`, expected size 4,213,512,736 bytes.
The published LFS digest recorded previously is
`52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002`;
it has not been verified against a local file.

A first source-inspection authorization can be limited to file metadata plus
the GGUF header/metadata/directory region, bytes 0–1,782,303 inclusive
(1,782,304 bytes, bounded by the previously verified data-section offset).
It would verify source descriptors and tokenizer metadata without reading
tensor payloads. A full-file SHA-256 pass would read all 4,213,512,736 bytes,
including payload, and therefore needs explicit separate approval rather than
being treated as a metadata operation. Subsequent selected tensor reads,
bounded local provider implementation, standard pinned llama.cpp reference
execution and a complete learned-run allocation ceiling also require a concrete
approved plan. No such payload or execution authorization is inferred here.

No authentic input tokens, logits, output token, reference comparison or
learned-run timings were produced. No native worker was launched. No tests or
builds were rerun for this source-gated documentation-only change. The prior
synthetic memory ceiling is not an authentic-run authorization, and 4 GiB
physical-memory compliance remains unproven.

## Continuation decision (2026-11-09)

The exact source pin is confirmed, but the full native runtime is not locally
available. The continuation audit corrects the earlier inventory: model
loader/context sources are present and hash-verified, while essential GGML
build and implementation files remain missing. No network or model-weight
requests were made. The next gate is one source-only archive approval; this is
not authorization to download weights. See
`V2_0A_R_SOURCE_CLOSURE_RECOVERY.md` for the exact URL, transfer cap, redirect
policy, durable journal, and verification method.

## Decision: not ready for real-weight approval

No checkpoint weights, model files, network endpoints, Qwen state, or saved chats were accessed during V2.0A-R. The exact pinned source graph compiles in isolation, but the required 16-layer executable and synthetic logits parity do not exist. A real first-token request would be premature.

## Requirements before an approval-ready plan

1. Build a complete, exact-revision llama.cpp CPU runtime from an already-authorized local source closure; do not mix revisions or guess ABI declarations.
2. Instantiate the pinned OLMoE graph with bounded synthetic tensors and execute two distinct layers through a layer-aware provider, separate KV state, leases, and CPU completion barriers.
3. Execute all 16 layers with hidden-state propagation, per-layer routing/KV, final normalization, the distinct Q6_K output matrix, actual logits, and deterministic argmax; compare against a resident native reference.
4. Measure and validate a complete component plan, including graph workspaces, context rebuilds and process diagnostics where available.
5. Only then prepare a separate real-weight approval request from the pinned manifest. It must include dynamic expert authorization, total transfer/request ceilings, response accounting, authenticity limits, memory bounds, cancellation, cleanup, and an independent correctness criterion.

No transfer allowance or real-inference approval is requested here. The smallest remaining implementation step is the complete local native runtime/test harness; the full-model runner cannot be responsibly called executable before that boundary exists.

## Continuation status

The exact pinned runtime now builds and executes a bounded native CPU vertical
slice, including 16 synthetic MoE FFN stages and a tiny synthetic output
projection. It still does not execute full OLMoE transformer layers, the
checkpoint output head, or the Horizon Rust cache through the native model
runtime. Therefore the real-token approval plan remains **not ready**. No
model-weight retrieval or real inference is authorized. See
`V2_0A_R_RUNTIME_RECOVERY_RESULT.md` for evidence and the remaining boundary.
