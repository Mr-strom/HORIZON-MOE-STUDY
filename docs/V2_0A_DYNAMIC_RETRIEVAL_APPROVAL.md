# V2.0A — Dynamic retrieval authorization design

No retrieval or model-weight access is authorized by V2.0A.

## Required constraints for a later run

- Pin the exact `e26cdcd7368f20a8d5eb5926e07242ac69844819` revision and exact GGUF file.
- Read only tensor ranges in the metadata-only manifest after native computation requests them.
- Verify every request against the layer, expert, projection, type, shape, offsets, block size and file bound in the manifest.
- Use exact HTTP 206 and `Content-Range`, exact length, strict streaming byte ceiling, bounded request count, a durable reservation before each request, and full reservation charge for uncertain interrupted transfers.
- Do not retry automatically, request extra regions, fall back to a full-file request, or retain raw checkpoint bytes persistently.
- Keep acquired regions immutable, check local SHA before/after use, and hold the corresponding generation-bound lease through a confirmed CPU completion fence.

## Authorization choices

**Option A — staged exact approval.** Approve global/input/output ranges and layer-0 non-expert ranges first. After each native router runs, stop and present that layer’s exact 24 expert projection ranges. Repeat the approval gate per layer. This limits authorization to observed decisions but can require up to 16 approvals and makes crash/restart accounting operationally cumbersome.

**Option B — bounded dynamic-range policy.** Approve the exact pinned metadata manifest as the only allowed source of ranges, a per-run cumulative response-body limit, maximum request count, maximum active cache bytes, pending-load count, total runtime and stop behavior. A range is requested only after the native router selects it. No guess/prefetch or arbitrary range is allowed. The candidate one-token theoretical payload ceiling is 740,666,496 bytes for a single input embedding row, all per-layer non-expert tensors plus final norm/output tensor, and all eight expert projections in all 16 layers. A real policy would need explicit adjustments for transport verification and chosen resident ranges; this figure alone is not an approval plan.

For scale, the theoretical one-token candidate set consists of 147 non-expert source regions when the embedding row is one region (144 layer tensors, final norm, output matrix, embedding row), plus 384 expert projection regions (8 routed experts × 3 projections × 16 layers): **531 logical range requests** and **740,666,496 response-body bytes** at zero cache hits. A future strict policy could cap at exactly these totals, reject redirects beyond one named HTTPS CDN hop per logical range (1,062 HTTP exchanges total maximum), use zero retries, and stop on any range mismatch. This is an upper bound derived from metadata, not a request to execute it. It omits no required tensor payload, but network headers and journal receipts are not response-body bytes.

The **memory ceiling is not yet approval-ready**: the checked payload lower bound is about 822.6 MB at 4096-token KV capacity (253,078,656 non-expert bytes + 536,870,912 KV bytes + a 32,636,928-byte selected expert set), before ggml workspaces, activations, staging, controller/UI or allocator overhead. A full graph has not been built to measure those categories, so a numerical component cap or whole-process estimate would be invented. Establish it with the synthetic native runner before seeking retrieval approval.

Neither option resolves the reference requirement. A matching independent full-model reference needs a local verified checkpoint or a separately approved way to supply the full weights. Retrieving all 64-expert stacks per layer to simulate conventional resident reference would approach nearly the full 4.2 GB tensor payload and is not an acceptable silent expansion.

## Interrupted run behavior

Persist an append-only, fsynced reservation record before starting a request; record exact pinned URL/range, reservation amount, start, status, redirects, response headers, bytes consumed and final digest. On uncertain interruption charge the full reservation. Never reset the cumulative budget or resume an attempt automatically. A new approval is required if the durable journal cannot reconcile to the approved cap.
