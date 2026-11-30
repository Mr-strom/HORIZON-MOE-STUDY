# V2.0A — Weight manifest and memory feasibility

## Metadata provenance

All calculations use the cached, previously approved metadata-only inspection for `tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF`, revision `e26cdcd7368f20a8d5eb5926e07242ac69844819`, file `OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf` (4,213,512,736 file bytes). Descriptor receipt SHA-256: `e863edabac8cd61e089349735a5bb66293c0059c0db1a598bfb0c629059ff3a9`. This milestone performed zero network requests and received zero weight bytes. The generated [full range manifest](../artifacts/v2_0a/full-weight-manifest.json) includes all tensor names, original layer/projection identity, dimensions, type, relative and absolute offsets, inclusive ends, lengths and strides.

## Re-derived weight totals

| Category | Encoded bytes | Meaning |
|---|---:|---|
| All 195 tensor payloads | 4,211,730,432 | Metadata-derived sum; not read in this milestone |
| All non-expert tensors | 311,027,712 | Includes the entire 57,950,208-byte embedding matrix |
| Per-layer non-expert tensors, layers 0–15 | 168,558,592 | 144 layer tensors; 9 per layer |
| Minimal one-token non-expert ranges | 253,078,656 | Layer tensors + one 1,152-byte embedding row + final norm + full output matrix |
| All 64-expert stacks, all layers | 3,900,702,720 | Three expert projection tensors per layer |
| Selected 8 experts per layer, no hits | 487,587,840 | Layer-specific active projection bytes summed across 16 layers |

Every layer has 64 experts and uses 8. Q4_K gate/up are 1,179,648 bytes per expert projection. In layers 0, 1, 4, 7, 10, 13, 14 and 15, down is Q6_K (1,720,320 bytes); an active expert set is 32,636,928 bytes. In layers 2, 3, 5, 6, 8, 9, 11 and 12, down is Q4_K (1,179,648 bytes); an active set is 28,311,552 bytes. Gate/up/down slices are individually block-aligned and contiguous under the validated stacked descriptor axis. Do not apply one layer’s tensor type to another layer.

The max per-layer active set is 32,636,928 bytes. A single expert’s gate/up/down payload is 4,079,616 bytes on Q6_K-down layers and 3,538,944 bytes on Q4_K-down layers. The generated manifest contains the exact range for every projection; offsets must not be reconstructed from a uniform layer assumption.

## KV and process budget

From the verified V1.9.5A geometry, F16 K and V require `2 × 2048 × cells × 2` bytes per layer. At 256 cells, that is 2 MiB/layer and 32 MiB across 16 layers. At the GGUF’s 4096-token context, it is 32 MiB/layer and 512 MiB total. A runtime may allocate different padded capacities; these are tensor payload calculations, not measured allocator or process memory.

An illustrative inference component inventory therefore includes at least 253.1 MB of minimal non-expert ranges if kept together, one 32.64 MB active expert set at a time, and up to 512 MiB KV at context 4096. Add native graph/workspace buffers, hidden states and scratch, cache metadata, controller/worker/UI, allocator overhead and safety margin. Several are **unknown** for a full graph because that target has not been built. No total-process or 4 GiB compliance claim is supported.

The conventional full-weight reference represents 4,211,730,432 encoded bytes before runtime buffers and is already larger than a 4 GiB combined working-memory target. Memory-mapped reference behavior can reduce resident pages, but that depends on an actual local checkpoint and paging; neither is available as evidence here. A selected-expert resident reference could compare the provider using the same operations, but would not be an independent whole-model implementation check.

For a first real one-token candidate, a theoretical minimal range sum is 253,078,656 non-expert bytes plus 487,587,840 dynamically selected expert bytes = 740,666,496 bytes, excluding protocol overhead, repeated hashes, reference weights, KV capacity, graph/scratch, retries (not allowed without approval), and safety reserve. The second approval plan must compute exact requests from the runtime routes rather than use this total as authorization.

## Limitations

The Q4_K_M label is not treated as a uniform type: the manifest records mixed F32, Q4_K and Q6_K. GGUF descriptor correctness has not been independently re-parsed in this milestone. Remote-pinned metadata and a local hash do not authenticate weight payloads. Full-process memory and file-cache residency remain unknown.
