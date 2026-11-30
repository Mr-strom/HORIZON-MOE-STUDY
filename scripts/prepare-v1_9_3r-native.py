"""Offline verified-source staging and minimal test-only native provider hook."""
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "artifacts/v1_9_3r/native"
REV = "a34de8618b25dfc32ee43749db47d767a9f0a25d"


def blob(b):
    return hashlib.sha1(b"blob " + str(len(b)).encode() + b"\0" + b).hexdigest()


def main():
    plan = json.loads((ROOT / "artifacts/v1_9_3r/source-closure.json").read_text())
    if plan["revision"] != REV or plan["missing"]:
        raise RuntimeError("Complete verified closure required")
    source = BASE / "source"
    source.mkdir(parents=True, exist_ok=False)
    for e in plan["required"]:
        data = (ROOT / e["local"]).read_bytes()
        if len(data) != e["bytes"] or blob(data) != e["git_blob_sha1"]:
            raise RuntimeError("Pinned closure mismatch " + e["path"])
        out = source / e["path"]
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(data)
    header_path, cpp_path = source / "src/llama-graph.h", source / "src/llama-graph.cpp"
    header, cpp = header_path.read_text(), cpp_path.read_text()
    header = '#include "horizon-provider.h"\n' + header
    header, n = re.subn(r'(const llama_moe_cache\s*\*\s*moe_cache;)',
                       r'\1\n    horizon_cpu_provider_i * horizon_provider = nullptr;', header)
    if n != 2:
        raise RuntimeError("Native provider field anchors")
    replacements = [
        ("    moe_cache        (params.moe_cache),", "    moe_cache        (params.moe_cache),\n    horizon_provider (params.horizon_provider),"),
        ("ggml_mul_mat_id(ctx0, moe_cache->get_experts(w), cur_mm, slots);",
         "ggml_mul_mat_id(ctx0, horizon_provider ? horizon_provider->experts(w) : moe_cache->get_experts(w), cur_mm, slots);"),
        ("    if (moe_cache == nullptr) {",
         '    if (horizon_provider) {\n        if (gate_up_exps) throw std::runtime_error("fused projection unsupported");\n        return horizon_provider->stage(ctx0, gf, selected_experts, up_exps, gate_exps, down_exps);\n    }\n    if (moe_cache == nullptr) {')]
    for old, new in replacements:
        if cpp.count(old) != 1:
            raise RuntimeError("Pinned graph patch anchor " + old)
        cpp = cpp.replace(old, new)
    old = "bool allow_reuse(const llm_graph_params & other) const {"
    if header.count(old) != 1:
        raise RuntimeError("Native reuse guard anchor")
    header = header.replace(old, old + "\n        if (horizon_provider || other.horizon_provider) return false;")
    header_path.write_text(header)
    cpp_path.write_text(cpp)
    (source / "src/horizon-provider.h").write_text('''#pragma once
struct ggml_context; struct ggml_cgraph; struct ggml_tensor;
struct horizon_cpu_provider_i {
 virtual ggml_tensor * stage(ggml_context *,ggml_cgraph *,ggml_tensor *,ggml_tensor *,ggml_tensor *,ggml_tensor *)=0;
 virtual ggml_tensor * experts(ggml_tensor *)=0;
 virtual ~horizon_cpu_provider_i()=default;
};
''')
    # Use the exact native precision-policy method, without pulling unrelated model builders.
    oldplan = json.loads((ROOT / "artifacts/v1_9_3-source-plan.json").read_text())
    e = next(e for e in oldplan["files"] if e["path"] == "src/llama-model.cpp")
    model = (ROOT / "artifacts/v1_9_3-native/source/src/llama-model.cpp").read_bytes()
    if len(model) != e["bytes"] or blob(model) != e["git_blob_sha1"]:
        raise RuntimeError("Precision policy source identity")
    text = model.decode()
    start = text.index("bool llama_prec_policy::apply(ggml_tensor * res) const {")
    end = text.index("\n}\n", start) + 3
    function = text[start:end]
    (BASE / "precision-policy.cpp").write_text('#include "llama-model.h"\n#include "llama-impl.h"\n' + function)
    (BASE / "patch-receipts.json").write_text(json.dumps({
        "revision": REV, "closure_files": len(plan["required"]),
        "graph_original_git": next(e["git_blob_sha1"] for e in plan["required"] if e["path"] == "src/llama-graph.cpp"),
        "graph_patched_sha256": hashlib.sha256(cpp_path.read_bytes()).hexdigest(),
        "header_patched_sha256": hashlib.sha256(header_path.read_bytes()).hexdigest(),
        "precision_original_git": e["git_blob_sha1"],
        "precision_method_sha256": hashlib.sha256(function.encode()).hexdigest(),
        "precision_method_original_line": text[:start].count("\n") + 1
    }, indent=2))
    print("Staged exact native graph, default-null provider hook and original precision-policy method")


if __name__ == "__main__":
    main()
