# V1.8.2 — expert ranges, cache leases and parity handoff

5 November 2026. Implemented only in the standalone cache research crate. The desktop/Qwen controller has no dependency on this feature. [Fixture/ABI/memory specification](V1_8_2_GGUF_MANIFEST.md) and [readiness decision](V1_8_2_REAL_MODEL_READINESS.md) qualify the supported scope.

## Address calculation

A request is the exact `(layer, original expert, projection)` tuple. Layer0..1, expert0..3 and role0=gate/1=up/2=down are checked before lookup. Tensor identity is resolved by the synthetic naming profile, not guessed from tensor-directory order. For supported Q4_K dimensions `[n0,n1,E]`:

```
row_bytes = (n0 / 256) * 144
expert_stride = row_bytes * n1
tensor_length = expert_stride * E
tensor_absolute = aligned_data_section + tensor_relative_offset
expert_absolute = tensor_absolute + expert_id * expert_stride
```

The manifest binds architecture, original layer/expert/role, tensor index/name/type/shape, derived strides, block geometry, relative/absolute offsets, length, source identity and range SHA-256. Source ranges are sealed, accessed with checked slices, and never exposed as unchecked pointers. The source is an immutable Arc buffer whose whole hash must match a trusted expected digest supplied by the fixture builder. Expected range hashes are derived only after that check. A hash returned alongside unknown bytes does not authenticate an external model; GGUF supplies no standard per-expert digest.

Each projection occupies **one contiguous2304-byte range**, containing16 complete Q4_K blocks. A complete selected expert requires **three nonadjacent ranges /6912 bytes**, because its projections belong to separate stacked tensors. Two selected experts require six source-region copies on a miss. The API does not pretend that one whole expert is one source interval. Arbitrary interleaved/strided projection storage is unsupported and rejected; a future profile must explicitly describe it.

Example layer0/expert3:

| Projection | Absolute interval, half-open | SHA-256 |
|---|---|---|
|gate|[7680,9984)|`5d72cf84b79df85203ced54a2f8a07b25af04afeea8a20e73507329656911fef`|
|up|[16896,19200)|`840333b387f1816eef5c0da09eca2082c326032a2055f499c2774304c10b50ac`|
|down|[26112,28416)|`4f5d78be3ca27374d778465973af06852e8b5e8a5f91c5b05468aeda92386eb5`|

All24 projection hashes for eight layer/expert identities are in the raw report. Tensor alignment is32 bytes in this fixture. Slice boundaries preserve16-byte block alignment and complete144-byte blocks; this does not imply that an arbitrary Vec has a native SIMD-aligned base. Bytes are copied into ggml-owned aligned tensors, never cast directly from the source/cache buffer.

## Ownership and handoff

1. Rust validates metadata, ranges and trusted whole-source hash before constructing the immutable manifest.
2. The source maps exact `ExpertId{layer,index}` to a fixed6912-byte cache payload. It gathers gate/up/down into offsets0/2304/4608, checking each source-region digest and the gathered payload before returning success.
3. The unchanged cache reserves before allocation, with two pending loads/two workers and13824-byte payload budget. Its cancellation flag and completion discard remain authoritative.
4. The typed batch retains the manifest plus two immutable leases. It checks layer/identity/role hashes and equality with the sealed V1.8.1 weights before native use. A separate cache instance owns a separate manifest epoch; no source replacement API exists.
5. Original routes map explicitly to two temporary slots. The existing native Q4_K engine copies six regions into its three selected-expert tensors, checks all packed bytes before/after synchronous CPU execution, captures results, frees the native context, and returns while both leases are still alive.
6. Releasing the batch returns active lease count to0. Teardown joins sources; tests also hold leases after cache destruction to verify owned immutable lifetime.

No caller-rescan optimization was promoted here. Full source/range/foreign-boundary checks remain. Cancellation before computation or failed verification never substitutes another expert. Already-running synchronous kernels are not interruptible by this adapter. A cancellation flag checked during the research acquisition loop can wait for a bounded source completion; this is not an asynchronous UI API. Pending-load tests cancel active and queued requests, retain reservations until drain, discard late results and reload safely. A single-worker test gate makes queued cancellation deterministic; normal parity uses two workers. No claim of instant OS read cancellation is involved because this source performs no file I/O.

## Executed numerical results

Reused all six V1.8.1 route/activation cases in each of two layers at one CPU thread: reordered IDs, reversed hit, eviction to different IDs, reload, experts shared across two tokens, zero activations. Nonuniform original gate-weight bits remain unchanged. Both layers intentionally contain the same bytes but cannot substitute leases across layer identity.

The complete conventional Q4_K stacks and cache-backed selected stacks executed **24 native CPU graphs**, producing **108 bit-exact projection/weighted/combined stage comparisons**. Maximum absolute error0, maximum relative error0, RMSE0. Existing tolerance remains `1e-6 + 1e-5*abs(reference)`; it was not relaxed. This comparison uses identical quantized bytes. Original-F32 quantization loss remains separate in the preserved V1.8.1 results.

| Observed resource | Result |
|---|---:|
|Cache hits /misses /evictions|12 /12 /10|
|Peak outstanding loads|2|
|Peak payload /pending reservations|13824 /13824 bytes, overlapping categories|
|Source gather copying over12 cases|82944 bytes, misses only|
|Candidate native copying per case|13824 bytes /6 calls, including hits|
|Candidate native copying over12 cases|165888 bytes /72 calls|
|Active leases through each computation /at end|2 /0|
|Outstanding requests at end|0|
|Reference /candidate peak arena use|45040 /30960 bytes inside262144-byte arena|
|Reference /candidate work-object+scratch delta|1120..1824 /992..1568 bytes, already inside arena|

Reference copying is27648 bytes/case, separate from candidate copying. Complete-cache source, retained reference bank, temporary native gathered weights, activation/output captures and report allocations are distinct. Two raw snapshots contain at most1920 bytes of output numbers; the six prepared cases contain14336 logical activation bytes per layer's fixture iterator. These figures are **not** a maximum process allocation: reports accumulate and allocator, native metadata/parser, thread stacks, DLLs and temporary quantization/construction storage are excluded. Original F32 quantization input and reconstructed output each temporarily contain16384 bytes per projection, alongside2304-byte aligned quantizer staging and its packed-byte copy. Arena weight/scratch figures must not be added to its full capacity again. Whole-process memory was not measured.

## Adversarial and regression evidence

Thirty new tests cover valid headers/ranges; bad magic/version/counts; every metadata/directory truncation prefix; string/array caps; size/offset overflow; alignment; outside/overlapping ranges; dimensions/type/block mismatch; wrong source/range hash; corrupt metadata bytes; wrong layer/expert/role; missing/duplicate names and metadata keys; noncontiguous whole-expert gathering; rejection of unsupported projection strides/expert-axis layouts; active-lease eviction prevention; concurrent bounded requests; cancellation before acquisition; active/queued cancellation; late-result discard/reload; corrupted provider output; insufficient live-set budget; wrong-layer substitution even with identical weights; lease/source teardown; and native parser/CPU handoff. The cancellation test also receives a successfully verified completion, cancels before actor publication, checks its reservation drains without a lease, then reloads successfully. Invalid descriptors never reach native allocation or compute.

Final feature suite:88 tests; combined feature suite104; original Q4_K58; original F3244; default cache25. Tests overlap and must not be summed as unique cases. Application/core, frontend/evaluator and build outcomes are recorded in TEST_RESULTS. Zero runtime test failures; an initial private-field compilation error was corrected before these tests ran. No desktop/model benchmark was run.

## Limits

No multi-shard source, production OLMoE names, mixed tensor types, fused projections, arbitrary per-projection striding, router execution, attention/KV or real GGUF payload has been validated. The three independent synthetic projections are not full quantized FFN parity. Present cache payload/descriptor limits reject multi-MiB real experts. Source buffers and leases surviving a cache lifetime need a future cross-generation memory ledger; this prototype does not solve that global accounting problem. Rollback uses the before archive described in the manifest report; existing cache behavior and original fixture paths remain available.
