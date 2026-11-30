# V1.9.5C — layer0 PASS; full-model readiness not established

9 November 2026, Asia/Calcutta. **PASS** for the approved staged native computation of one complete real OLMoE decoder layer0. Native real embedding→attention/KV→first residual→postnorm/router→eight learned FFNs→native weighted sum→final residual produced matching `[2048,1]` outputs:26captured stages/96393finite values bit-exact, error0, originalIDs[41,13,6,53,31,18,39,47] and gate bits preserved.

This is materially beyond V1.9.4's synthetic-input MoEblock and B's attention/router-only prefix. All34fresh approved weight ranges were read after the source/compiled/synthetic safety gate; prefix reproduced B before expert requests and was rerun once all weights were available. No historical hidden-state-only continuation was labeled a complete layer. Cache leases remained protected through native final completion.

The result composes actual pinned native helper graphs through owned F32barriers. The selected-resident reference shares native source/kernels with the cache candidate; it is **not** an independent model-correctness proof or unmodified monolithic stock llama_context run. Empty control vector is a native no-op. Standalone raw WOprojection and unscaled RMS temporaries were not separately logged; their native consumers and complete output were directly compared. These limits are preserved in the parity report.

## Claims now supported versus remaining work

|Claim|Status|
|---|---|
|One learned token embedding and complete real layer0math, explicit token50279/pos0/emptyF16KV|PASS in this fixed staged native experiment.|
|Same exact route/weights and learned expert bytes through Horizon cache|PASS,1024leases/32636928cachepeak/max2pending.|
|Complete16-layer transformer/model|Not executed.|
|Tokenization/chat prompt, vocabulary head, sampling/first generated token|Not executed.|
|Learned multi-token/nonzero-position KVcontinuity|Not executed; A's synthetic two-token test is separate.|
|Production llama_context/scheduler/provider integration|Not implemented or substituted into Qwen.|
|Independent checkpoint-weight authentication/numerical reference|Unproven; pinnedHTTPS/localSHA/shared-kernel parity only.|
|Whole-process/combined4GiBphysical compliance|Unproven;373166592component plan under384MiB, separate samples only.|
|Physical SSDweight streaming, larger-than-RAM model performance, modeltok/s/coding quality|Not established.|

## Smallest recommended next milestone

**Prepare a separately approved two-token real layer0KV-continuity/parity experiment**, before another layer or a whole model. Explicitly specify embedding rows/positions, retain correct layer0KVthrough the second prefix, discover its actual route, plan exact newly required expert ranges and memory. Do not assume the same8experts. Raw Cweights were discarded; any fresh read needs a new exact approval. No requests or implementation of that milestone begin automatically.

Later full-model work still needs authentic activation propagation across16layers, attention/norms/RoPE/residual/KVownership at each position, native scheduler/provider barriers and replay control, tokenizer/output head, an independently trusted conventional reference where practical, whole-source/model integrity and complete memory/IOplanning. Existing encoded non-expert/KVplanning is not a loading authorization. CPUonly, no new model downloads, no GPU/OSchanges remain the safety baseline.

Final approved scope is exhausted. Qwen backend/model registry/chats/Windows/runtime DLLs and prior binaries preserved. All applicable existing/new tests/builds and protected hashes are in TEST_RESULTS; no PASS for full inference or first-token generation.
