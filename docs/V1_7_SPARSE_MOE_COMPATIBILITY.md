# V1.7 — sparse MoE compatibility decision

4 November 2026. **Architecture study only.** Target OLMoE-1B-7B-0924-Instruct first for compatibility research; retain Qwen3-30B-A3B-Instruct-2507 as a more demanding fallback architecture. Neither recommendation authorizes acquiring or running weights. Extending a maintained CPU backend is preferable to writing an inference engine.

## Evidence and scope

**Measured locally, historical:** V1.6.4 completed 7,344,128 logical data-read bytes, zero data writes/integrity failures, 192 KiB peak payload and two outstanding jobs. Its debug synthetic pattern validation dominated buffered file-API time. This establishes a tiny file-path correctness baseline, not SSD bandwidth, model accuracy or larger-model feasibility. No retained-file access was performed for V1.7. See [the completed experiment](V1_6_4_FILE_LATENCY_ANALYSIS.md).

**Source facts:** public model configurations, model implementations, GGUF/ggml definitions and third-party storage interfaces were read through the web research tool. These are source-level compatibility observations, not locally compiled/runtime-verified capabilities. `master`/`main` links below are moving references as reviewed on this date; browser retrieval may be cached. A reproducible implementation must pin a full source revision and file digests. This review did not establish the corresponding source revision for every retrieved file. Installed Horizon uses the separately pinned b12015/a34de8618 runtime; current upstream interfaces must not be assumed present in that binary.

**Analytical estimates and proposed interfaces:** explicitly labeled in the companion reports. No code, tests, dependencies, inference settings, saved chats, model registrations or binaries were changed. No new model/retained-data reads, runtime launch, benchmark, conversion, GPU compute or generated-code execution occurred. Public documentation research is the only external access.

## Candidate architecture facts

Definitions: L=decoder layers, D=hidden width, F=one expert's intermediate width, E=experts/layer, K=selected experts/token/layer. All three selected configurations have attention followed by sparse gated FFNs throughout, SiLU activation and untied input/output embeddings. None has an always-on shared expert. This does **not** describe all Qwen MoE families.

| Configuration | L / D / F | E / K | Attention heads / KV heads / head width | Vocabulary / native context | Routing |
|---|---|---|---|---|---|
| OLMoE-1B-7B-0924-Instruct |16 /2048 /1024|64 /8|16 /16 /128|50,304 /4096|Softmax, top-8, selected probabilities **not** renormalized|
| Qwen3-30B-A3B-Instruct-2507 |48 /2048 /768|128 /8|32 /4 /128|151,936 /262,144|Softmax, top-8, selected probabilities renormalized|
| Mixtral-8x7B-Instruct-v0.1 |32 /4096 /14,336|8 /2|32 /8 /128|32,000 /32,768|Softmax, top-2, selected probabilities renormalized|

Sources: [Ai2 configuration](https://huggingface.co/allenai/OLMoE-1B-7B-0924-Instruct/blob/main/config.json), [Qwen configuration](https://huggingface.co/Qwen/Qwen3-30B-A3B-Instruct-2507/raw/main/config.json), [Mistral configuration](https://huggingface.co/mistralai/Mixtral-8x7B-Instruct-v0.1/blob/main/config.json). Native context is a specification, not a recommendation for this laptop; all memory estimates use 2048 positions and one sequence. Qwen's attention projection width is 4096 despite D=2048; ignoring explicit head width would undercount its trunk.

| Candidate | Total / active parameter evidence | GGUF inventory, not downloaded | CPU/framework evidence | Quality evidence and uncertainty |
|---|---|---|---|---|
| OLMoE |Configuration-derived approximately6.919B /1.282B when both embedding matrices are counted; the name's 1B is rounded|Ai2 publishes Q4_K_M approximately4.21GB, Q4_K_S3.96GB and F16 13.8GB|Current llama.cpp `olmoe` model graph and indexed CPU matmul; Transformers `OlmoeForCausalLM`|Open training/evaluation artifacts; general instruction model, no Horizon coding-quality result|
| Qwen3 |Publisher reports30.5B /3.3B active|Unsloth uploader lists Q4_K_M approximately18.6GB; this is a third-party artifact, not a Qwen-issued checksum approval|Current llama.cpp `qwen3moe`; Transformers `Qwen3MoeForCausalLM`|Publisher reports coding/instruction benchmarks; these do not establish performance or correctness after quantization/offload here|
| Mixtral |Publisher rounds47B /13B active; configuration arithmetic approximately46.70B /12.88B|TheBloke uploader lists Q4_K_M approximately26.4GB|Current llama.cpp Llama/Mixtral graph; Transformers `MixtralForCausalLM`|Published coding/general results, but large active compute and coarse experts make it a poor first engineering target|

Inventory sources: [Ai2 GGUF files](https://huggingface.co/allenai/OLMoE-1B-7B-0924-Instruct-GGUF/tree/main), [Unsloth files](https://huggingface.co/unsloth/Qwen3-30B-A3B-Instruct-2507-GGUF/tree/main), [TheBloke files](https://huggingface.co/TheBloke/Mixtral-8x7B-Instruct-v0.1-GGUF/tree/main). GB here is rounded decimal website size, not GiB or resident RAM. No artifact's actual tensor directory, digest or conversion fidelity was locally verified.

Quality/parameter sources: [OLMoE paper](https://arxiv.org/html/2409.02060v1), [Qwen publisher model card](https://huggingface.co/Qwen/Qwen3-30B-A3B-Instruct-2507/raw/main/README.md), [Mixtral paper](https://arxiv.org/html/2401.04088v1). Published comparisons have different dates, evaluation setups and numeric formats; they are not a controlled ranking for Horizon. An active-parameter count is not a coding-intelligence score.

## Compatibility ranking

Ranks below are engineering judgments: 1 is preferable within this three-candidate set, ties explicit. They do not predict throughput.

| Criterion | OLMoE | Qwen3 | Mixtral |
|---|---|---|---|
| Existing CPU implementation |1, supported source|1, supported source|1, supported source|
| Observable exact routing |1, graph nodes|1, graph nodes|1, graph nodes|
| Inspectable expert tensors / quantized operations |1, standard stacks|1, standard stacks|1, standard stacks|
| Expert-storage isolation difficulty |1, modest geometry|2, many layers/experts|3, very large expert payloads|
| Resident trunk / KV at2048 |1|2, smaller KV but larger trunk|3, larger expert live set|
| Implementation complexity |1, no shared branch|2, expanded Q width and larger manifest|3, live-set/storage/CPU pressure|
| Coding-oriented quality evidence |3, unverified locally|1, stronger publisher evidence|2, older publisher evidence|
| Storage/download burden |1, ~4.21GB example|2, ~18.6GB example|3, ~26.4GB example|

**Select OLMoE for the first compatibility proof, not as a promised upgrade over Qwen1.5B.** Its smaller trunk, 16-layer graph and fine-grained experts reduce the cost of finding correctness bugs. Qwen3 is the fallback design target if useful coding quality later rules out OLMoE. Investigating Qwen's metadata now does not authorize a 30B load. Mixtral remains a useful coarse-expert counterexample, not the initial target.

Known limitations across all candidates: generic upstream CPU support does not provide Horizon's on-demand storage hook; selected GGUF artifacts remain uninspected; numeric parity and 4GiB accounting are unproven; none has a trustworthy local coding evaluation. Unsupported layouts must fail closed rather than silently using approximate routing.

## What Horizon can reuse

Inspected `crates/horizon-cache-prototype/src/{lib,tiny_file,verified_synthetic,timing,read_budget}.rs`, its fixed experiment drivers, current reports and workspace configuration.

| Existing component | Reusable guarantee / required adaptation |
|---|---|
| Actor-owned Cache; LRU/policy interface |Reserve before allocating; deterministic policy, no leased victims. Retain LRU initially; cumulative popularity lost badly on phase changes. No adaptive-policy evidence yet.|
| Immutable Arc-backed leases |Protect bytes from safe-Rust mutation/eviction. Need model/role/epoch identity, backend alignment and lifetime through all kernel tasks. Current `Vec<u8>` is not a SIMD-aligned allocation contract.|
| Pending-load accounting / channels |Bound queued, active and completed-but-unconsumed payloads; cancel retains reservations until completion drains. Production needs a lifetime-wide ledger covering old leases, staging and repacks too.|
| Read-only FileSource / read charging |Useful handle, offset, short-read and cancellation patterns. Fixed deterministic-file geometry/pattern validation is synthetic, not a GGUF verifier.|
| VerifiedSyntheticCache |Demonstrates sealed verified ownership. Its source is deliberately closed; the caller-rescan optimization is **not** a trusted file-provider capability.|
| Timing / bounded telemetry |Monotonic phase aggregates; default tracing off. Tiny timings are probe-sensitive and overlapping. No inference/storage-speed prediction follows.|
| Desktop supervisor/IPC |Reuse security/control concepts in a future separately allowlisted worker; keep current chat and Qwen worker unchanged. JSON IPC carries control/events, not expert payload copies.|

Current hard prototype limits are 256 descriptors, 64KiB per payload, 8MiB cache, at most eight pending requests and two workers. OLMoE has1024 experts before separating projections and needs multi-MiB expert payloads. The current crate cannot host it unchanged. Cache access requires `&mut Cache`; concurrent source workers do not imply a concurrent controller API. Drop joins workers; a permanently blocked kernel read is not promptly interrupted. These are explicit future engineering gaps, not reasons to relax existing bounds now.

## Prior art and portability

Colibri's [expert-store contract](https://github.com/JustVugg/colibri/blob/main/c/expert_store.h) provides layer/expert lookup, gate/down/up views, leases and advisory prefetch. Its [routing telemetry](https://github.com/JustVugg/colibri/blob/main/docs/routing-telemetry.md) records actual expert IDs/gates. These strongly support a storage/compute boundary and observing native routes. Horizon still needs full model-digest identity and bounded logging. [Its Windows compatibility layer](https://github.com/JustVugg/colibri/blob/main/c/compat.h) has explicit Windows I/O/alignment handling; its memory-lock/working-set behavior is not an instruction to adopt those controls here. [Its OLMoE engine](https://github.com/JustVugg/colibri/blob/main/c/olmoe.c) is a separate runtime/storage representation, not proof that GGUF buffers plug into ggml unchanged.

Edge0's [prerouter design](https://github.com/Edge0-AI/Edge0/blob/main/docs/prerouter.md) includes predictions used as executed expert selections; Recover-LoRA is a quality-recovery approach described in its [project documentation](https://github.com/Edge0-AI/Edge0). That changes the parity problem. Horizon proposes only advisory prefetch with mandatory exact-route fallback. [Edge0's Windows implementation](https://github.com/Edge0-AI/Edge0/blob/main/windows/README.md) uses Vulkan dense compute; it is not an approved CPU-only backend. Its MLX allocator figures are not total Windows physical-memory evidence.

These are existing techniques, not Horizon inventions. No third-party source was copied into production. Upstream [llama.cpp is MIT](https://github.com/ggml-org/llama.cpp/blob/master/LICENSE); [Colibri](https://github.com/JustVugg/colibri/blob/main/LICENSE) and [Edge0](https://github.com/Edge0-AI/Edge0/blob/main/LICENSE) currently carry Apache-2.0 licenses. Any future reuse needs pinned-file license/NOTICE review and attribution; no license conclusion grants execution/download approval.

## Companion decisions

Read [tensor/routing analysis](V1_7_TENSOR_ROUTING_ANALYSIS.md), [CPU/memory/traffic model](V1_7_CPU_KERNEL_AND_MEMORY_FEASIBILITY.md) and [integration/parity/V1.8 plan](V1_7_INTEGRATION_PLAN.md). No claim of 10B–30B readiness follows. TEST_RESULTS is deliberately unchanged because this milestone changes documentation only.
