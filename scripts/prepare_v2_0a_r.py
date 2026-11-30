"""Prepare an isolated, locally pinned provider-interface build for V2.0A-R."""
from pathlib import Path
import hashlib
import json
import shutil

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts/v2_0a_r/native/source"
PINNED = ROOT / "artifacts/v1_9_5a/native/source/src"
PROVIDER = ROOT / "artifacts/v1_9_3r/native/source/src/horizon-provider.h"
REV = "a34de8618b25dfc32ee43749db47d767a9f0a25d"


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def prepare() -> dict:
    target = OUT / "src"
    target.mkdir(parents=True, exist_ok=True)
    base_header = PINNED / "llama-graph.h"
    base_model = PINNED / "llama-model.h"
    base_graph = PINNED / "llama-graph.cpp"
    base_models_h = PINNED / "models/models.h"
    base_olmoe = PINNED / "models/olmoe.cpp"
    if not all(p.is_file() for p in (base_header, base_model, base_graph, base_models_h, base_olmoe, PROVIDER)):
        raise FileNotFoundError("verified pinned provider sources missing")
    # Copy only pinned internal declarations into the isolated include root.
    # This prevents quoted includes from falling back to a second unpatched
    # source tree during the experimental compile.
    source_root = PINNED
    copied_headers = sorted(source_root.rglob("*.h"))
    for header in copied_headers:
        rel = header.relative_to(source_root)
        destination = target / rel
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(header, destination)
    h = base_header.read_text(encoding="utf-8")
    if "#pragma once" not in h or "struct llm_graph_params" not in h or "struct llm_graph_context" not in h:
        raise ValueError("pinned graph header mismatch")
    # Keep the experimental seam opaque and version-local. The layer identity is
    # explicit at both staging and expert-bank binding boundaries.
    p = """#pragma once
struct ggml_context; struct ggml_cgraph; struct ggml_tensor;
struct horizon_cpu_provider_i {
    virtual ggml_tensor * stage(ggml_context *, ggml_cgraph *, ggml_tensor *,
        ggml_tensor *, ggml_tensor *, ggml_tensor *, int layer_id) = 0;
    virtual ggml_tensor * experts(ggml_tensor *, int layer_id) = 0;
    virtual ~horizon_cpu_provider_i() = default;
};
"""
    h = h.replace("#pragma once", '#pragma once\n#include "horizon-provider.h"', 1)
    moe_anchor = "    const llama_moe_cache        * moe_cache;"
    if h.count(moe_anchor) != 2:
        raise ValueError("expected one provider field in params and context")
    first = h.index(moe_anchor)
    h = h[:first] + h[first:].replace(moe_anchor, moe_anchor + "\n    horizon_cpu_provider_i * horizon_provider = nullptr;", 1)
    second = h.index(moe_anchor, first + len(moe_anchor) + 1)
    h = h[:second] + h[second:].replace(moe_anchor, moe_anchor + "\n    horizon_cpu_provider_i * horizon_provider;", 1)
    # Disallow topology reuse while a stateful provider is attached.
    h = h.replace("    bool allow_reuse(const llm_graph_params & other) const {", "    bool allow_reuse(const llm_graph_params & other) const {\n        if (horizon_provider || other.horizon_provider) return false;", 1)
    # Keep descriptor lookup/graph implementation at the pinned revision; only provider dispatch changes.
    graph = base_graph.read_text(encoding="utf-8")
    ctor_anchor = "    moe_cache        (params.moe_cache),"
    if graph.count(ctor_anchor) != 1:
        raise ValueError("graph constructor field anchor missing")
    graph = graph.replace(ctor_anchor, ctor_anchor + "\n    horizon_provider (params.horizon_provider),", 1)
    old_slots = "    if (moe_cache == nullptr) {\n        return nullptr;\n    }"
    if graph.count(old_slots) != 1:
        raise ValueError("cache-slot hook anchor missing")
    graph = graph.replace(old_slots, "    if (horizon_provider) {\n        if (gate_up_exps) throw std::runtime_error(\"fused expert bank unsupported\");\n        return horizon_provider->stage(ctx0, gf, selected_experts, up_exps, gate_exps, down_exps, il);\n    }\n" + old_slots, 1)
    # Carry the checked original layer identity from the native MoE builder to the tensor bind.
    h = h.replace("             ggml_tensor * slots = nullptr) const;", "             ggml_tensor * slots = nullptr,\n                     int   layer_id = -1) const;", 1)
    old_sig = "          ggml_tensor * slots) const {"
    if graph.count(old_sig) != 1:
        raise ValueError("indexed matmul definition anchor missing")
    graph = graph.replace(old_sig, "          ggml_tensor * slots,\n                  int layer_id) const {", 1)
    old_mm = "        ggml_mul_mat_id(ctx0, moe_cache->get_experts(w), cur_mm, slots);"
    if graph.count(old_mm) != 1:
        raise ValueError("expert tensor binding anchor missing")
    graph = graph.replace(old_mm, "        ggml_mul_mat_id(ctx0, horizon_provider ? horizon_provider->experts(w, layer_id) : moe_cache->get_experts(w), cur_mm, slots);")
    for old in (
        "build_lora_mm_id(gate_up_exps, cur, selected_experts, up_exps_s, slots)",
        "build_lora_mm_id(up_exps, cur, selected_experts, up_exps_s, slots)",
        "build_lora_mm_id(gate_exps, cur, selected_experts, gate_exps_s, slots)",
        "build_lora_mm_id(down_exps, cur, selected_experts, down_exps_s, slots)",
    ):
        if graph.count(old) != 1:
            raise ValueError(f"MoE matmul call anchor missing: {old}")
        graph = graph.replace(old, old[:-1] + ", il)", 1)
    (target / "llama-graph.h").write_text(h, encoding="utf-8")
    (target / "llama-model.h").write_bytes((PINNED / "llama-model.h").read_bytes())
    (OUT / "llama-graph.cpp").write_text(graph, encoding="utf-8")
    (target / "horizon-provider.h").write_text(p, encoding="utf-8")
    (OUT / "models").mkdir(exist_ok=True)
    (OUT / "models/models.h").write_bytes(base_models_h.read_bytes())
    (OUT / "models/olmoe.cpp").write_bytes(base_olmoe.read_bytes())
    receipt = {
        "revision": REV,
        "source_root": "artifacts/v1_9_3r/native/source and artifacts/v1_9_5a/native/source",
        "pinned_base_files": {
            "llama-graph.h": sha(base_header),
            "horizon-provider.h": sha(PROVIDER),
            "llama-model.h": sha(base_model),
            "llama-graph.cpp": sha(base_graph),
            "models.h": sha(base_models_h),
            "olmoe.cpp": sha(base_olmoe),
        },
        "patched_build_inputs": {
            "llama-graph.h": sha(target / "llama-graph.h"),
            "horizon-provider.h": sha(target / "horizon-provider.h"),
            "llama-model.h": sha(target / "llama-model.h"),
            "llama-graph.cpp": sha(OUT / "llama-graph.cpp"),
            "models.h": sha(OUT / "models/models.h"),
            "olmoe.cpp": sha(OUT / "models/olmoe.cpp"),
        },
        "copied_pinned_internal_headers": {
            str(header.relative_to(source_root)).replace("\\", "/"): sha(header)
            for header in copied_headers
        },
        "changes": ["layer-aware provider fields in graph params/context", "native MoE stage receives explicit original layer id", "expert weight binding delegated to layer-aware provider"],
        "model_weights_read": False,
    }
    (OUT / "source-receipt.json").write_text(json.dumps(receipt, indent=2), encoding="utf-8")
    return receipt


if __name__ == "__main__":
    print(json.dumps(prepare(), indent=2))
