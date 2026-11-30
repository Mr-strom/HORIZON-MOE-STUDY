# V2.0A-R Continuation — Pinned Runtime Source Closure

Date: 2026-11-09

## Outcome: SOURCE APPROVAL REQUIRED

No network request was made. The local audit confirms that a complete pinned
llama.cpp CPU runtime closure is not available. The narrow acquisition is one
manifest-driven batch containing only the missing exact-revision source/build
text files; approval is required before requesting them.

## Pin and local provenance

- Repository: `ggml-org/llama.cpp`
- Full commit: `a34de8618b25dfc32ee43749db47d767a9f0a25d`
- Local provenance: `artifacts/v1_9_5a/native/build-inputs.json`,
  `artifacts/v1_9_3r/native/native-build.json`,
  `artifacts/v1_9_3r/source-closure.json`, and
  `artifacts/v1_9_3-scoped-tree/root.json`.
- Exact pinned file manifest: `artifacts/v1_9_3-source-plan.json` (380 files,
  10,616,166 source bytes, each with expected length and Git blob SHA-1).
- Reproducible local audit: `python -B scripts/audit_v2_0a_r_source_closure.py`.
- Audit receipt: `artifacts/v2_0a_r/source-closure-local-audit.json`.

The audit searched only the listed Horizon source/artifact roots and explicit
manifest-cached paths. It recomputed Git blob identities. **114/380 files**
(3,799,562 bytes) were found locally with exact expected hashes; **266 files**
(6,816,604 bytes) remain absent from the selected manifest; there were zero
hash mismatches. Missing manifest paths are recorded in the audit receipt.
They comprise 144 `src/`, 106 `ggml/`, 15 `cmake/`, and one `include/` file.

Some key runtime files that the earlier V2.0A-R inventory reported missing are
in fact present and hash-verified locally, including `src/llama-context.cpp`,
`src/llama-model-loader.cpp`, `src/llama-model.cpp`, and
`src/models/olmoe.cpp`. This corrects the earlier inventory. The complete
runtime is still unavailable: `ggml/CMakeLists.txt` and `ggml/src/ggml.c` are
missing, as are substantial GGML CPU, model, and CMake closure files. The
installed artifacts include ggml CPU/base libraries and the isolated native
seam fixtures, but no linkable llama model-runtime library or executable.
The curated source copies cannot configure and link the full pinned runtime.

## Consolidated approval request — source only

Approve one manifest-driven batch of exactly **266 HTTPS GETs** to official
pinned source paths under:

`https://raw.githubusercontent.com/ggml-org/llama.cpp/a34de8618b25dfc32ee43749db47d767a9f0a25d/`

The exact URL, path, expected response length and Git blob SHA-1 for every
request are enumerated in
`artifacts/v2_0a_r/source-retrieval-approval-plan.json`; the base manifest is
`artifacts/v1_9_3-source-plan.json`. This retrieves only the 266 missing
`.c`, `.cpp`, `.h`, `.cmake`, `.in`, and CMake/text files from the pinned
build closure. No archive, GGUF, model weights, binary test fixture,
dependency package, or unrelated source endpoint is included.

- Expected response-body total: **6,816,604 bytes**, from exact per-file
  manifest lengths.
- Hard cumulative body cap: **7,340,032 bytes** (7 MiB), including any
  unexpected response bodies. Stop if reached.
- Maximum: **266 HTTP requests**. No retries, no redirects (stop on any
  redirect), and no HEAD/API requests or other hosts.
- Require HTTP 200 and exact body length per file. Stream each body directly
  to a bounded temporary file; never buffer whole responses.
- Before each request, fsync an exact-length reservation to
  `artifacts/v2_0a_r/source-recovery/journal.jsonl`. Record request ID, URL,
  pin, path, reserved length, start time, status, bytes consumed, response
  length, hash and Git blob result. If interrupted, charge the complete
  reservation unless a durable byte counter proves a lower amount. No
  automatic recovery or retry.
- Storage cap: 7 MiB fetched/in-flight data plus 11 MiB assembled source
  closure (18 MiB total). Preserve receipt records before removing partial
  files.
- Verify each response length and Git blob SHA-1 against the pinned manifest.
  Reverify all 380 files and saved pinned tree entries before build. Stage
  under `artifacts/v2_0a_r/native/source-pinned`; never replace production
  source or DLLs.

Use existing CMake/MSVC tools only. Inspect the pinned build files before
configuration; enable CPU and disable GPU/RPC backends. No dependencies are
installed. If a required file falls outside this exact 380-file manifest,
stop and obtain a new approval before retrieving it.

**Stop condition:** until this exact source-only request is explicitly
approved, make no network request and do not attempt a partial workaround with
different revisions or guessed declarations.

## Build gate after approval

After source verification, configure and link a separate pinned CPU-only
llama.cpp runtime target, then prove supported model/context construction and
actual native CPU execution with bounded synthetic tensors. Continue to the
two-layer and 16-layer runner only if the previous stage passes and stays under
the existing 384 MiB named-component ceiling. The current object-only graph
tests, synthetic seam tests, 16-evaluation cap, and reconstruction fallback
remain unchanged until that evidence exists.

## Continuation result — approved source batch completed

The user approved exactly the 266 listed files. All 266 pinned raw-source GETs
completed with HTTP 200, zero redirects and zero retries. The durable journal
records exactly 6,816,604 response-body bytes, below the 7,340,032-byte cap.
The assembled closure contains 380 files / 10,616,166 bytes and all Git blob
identities were rechecked. The updated receipt is
`artifacts/v2_0a_r/source-transfer-verification.json`; the reproducible
offline verifier is `scripts/verify_v2_0a_r_source_receipt.py`.

No GGUF or model-weight request was made. See
`V2_0A_R_RUNTIME_RECOVERY_RESULT.md` for the pinned native build, executable
results, synthetic provider run, regressions and the remaining full-model
boundary. The earlier approval-needed outcome is historical and is superseded
by this continuation result.
