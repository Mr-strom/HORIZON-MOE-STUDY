"""Compile exact pinned native methods, excluding unrelated loader/attention code.

No numerical implementation or symbol stub is introduced. Method hashes/lines and
the explicit provider-storage hook differences are recorded for review.
"""
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "artifacts/v1_9_3r/native"
SOURCE = BASE / "source/src"


def methods(text, names):
    result = []
    for name in names:
        matches = list(re.finditer(r"^(?=\S).*\b" + re.escape(name) + r"\s*\(", text, re.M))
        if not matches:
            raise RuntimeError("Missing native method " + name)
        for m in matches:
            begin = m.start()
            opening = text.index("{", m.end())
            depth = 0
            # Skip comments/string literals before counting braces.
            tokens = re.finditer(r'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|[{}]', text[opening:], re.S)
            for token in tokens:
                value = token.group()
                if value == "{":
                    depth += 1
                elif value == "}":
                    depth -= 1
                    if not depth:
                        end = opening + token.end()
                        result.append((name, text[begin:end], text[:begin].count("\n") + 1))
                        break
            else:
                raise RuntimeError("Native method parse " + name)
    return result


def main():
    names = ["llm_graph_result::llm_graph_result", "llm_graph_result::reset",
             "llm_graph_result::set_params", "llm_graph_result::get_hdmd_input",
             "llm_graph_result::set_hdmd_input", "llm_graph_context::llm_graph_context",
             "llm_graph_context::cb", "llm_graph_context::build_hadamard_input",
             "llm_graph_context::build_lora_mm", "llm_graph_context::build_lora_mm_id",
             "llm_graph_context::build_amax_src1_f16",
             "llm_graph_context::build_norm", "llm_graph_context::build_moe_ffn",
             "llm_graph_context::build_moe_cache_slots"]
    text = (SOURCE / "llama-graph.cpp").read_text()
    includes = text[:text.index("// dedup helpers")]
    body = methods(text, names)
    outputs = []
    records = []
    for name, code, line in body:
        if name == "llm_graph_context::build_moe_cache_slots":
            head = code[:code.index("{") + 1].replace("ggml_tensor * selected_experts", "ggml_tensor *& selected_experts")
            code = head + '''
    if (horizon_provider) {
        if (gate_up_exps) throw std::runtime_error("fused expert bank unsupported");
        return horizon_provider->stage(ctx0, gf, selected_experts, horizon_weights, up_exps, gate_exps, down_exps);
    }
    if (moe_cache) throw std::runtime_error("GPU cache unsupported in CPU seam target");
    return nullptr;
}'''
        # Native indexed matmul changes only its expert storage provider, not IDs/math.
        code = code.replace("horizon_provider ? horizon_provider->experts(w) : moe_cache->get_experts(w)",
                            'horizon_provider ? horizon_provider->experts(w) : throw std::runtime_error("no CPU slot provider")')
        if name == "llm_graph_context::build_moe_ffn":
            code = code.replace("ggml_tensor * slots = build_moe_cache_slots(selected_experts,",
                                "horizon_weights = &weights;\n    ggml_tensor * slots = build_moe_cache_slots(selected_experts,")
            code = code.replace("gate_up_exps, il);", "gate_up_exps, il);\n    horizon_weights = nullptr;")
        outputs.append(code)
        records.append({"method": name, "patched_source_line": line,
                        "compiled_method_sha256": hashlib.sha256(code.encode()).hexdigest()})
    (BASE / "native-moe-methods.cpp").write_text(includes + "\n\n".join(outputs) + "\n")
    h = SOURCE / "llama-graph.h"
    backup = BASE / "header-before-slice.h"
    if not backup.exists():
        backup.write_bytes(h.read_bytes())
    header = backup.read_text()
    header = re.sub(r"^    (?:mutable )?ggml_tensor \*\* horizon_weights = nullptr;\n", "", header, flags=re.M)
    # Only context owns this pointer, not llm_graph_params; pointer is valid during build.
    mark = "struct llm_graph_context {"
    if header.count(mark) != 1:
        raise RuntimeError("Native context marker")
    header = header.replace(mark, mark + "\n    mutable ggml_tensor ** horizon_weights = nullptr;")
    header = header.replace("build_moe_cache_slots(\n             ggml_tensor * selected_experts,",
                            "build_moe_cache_slots(\n             ggml_tensor *& selected_experts,")
    h.write_text(header)
    interface = SOURCE / "horizon-provider.h"
    interface.write_text('''#pragma once
struct ggml_context; struct ggml_cgraph; struct ggml_tensor;
struct horizon_cpu_provider_i {
 virtual ggml_tensor * stage(ggml_context *,ggml_cgraph *,ggml_tensor *&,ggml_tensor **,ggml_tensor *,ggml_tensor *,ggml_tensor *)=0;
 virtual ggml_tensor * experts(ggml_tensor *)=0;
 virtual ~horizon_cpu_provider_i()=default;
};
''')
    adapter = (SOURCE / "llama-adapter.cpp").read_text()
    support = '#include "llama-model.h"\n#include "llama-impl.h"\n#include <cstdarg>\n#include <cstring>\n'
    support += "\n".join(c for _, c, _ in methods(adapter, ["llama_adapter_lora::get_weight"]))
    impl = (SOURCE / "llama-impl.cpp").read_text()
    support += "\n" + impl[impl.index("struct llama_logger_state"):impl.index("void llama_prefetch_rows")]
    support += "\n".join(c for _, c, _ in methods(impl, ["llama_log_internal_v", "llama_log_internal", "llama_log_callback_default"]))
    (BASE / "native-support-methods.cpp").write_text(support)
    original = (ROOT / "artifacts/v1_9_3-native/source/src/llama-graph.cpp").read_text()
    # Original native method digests distinguish unchanged math from storage seam edits.
    originals = [{"method": n, "line": line, "sha256": hashlib.sha256(c.encode()).hexdigest()}
                 for n, c, line in methods(original, names)]
    (BASE / "method-receipts.json").write_text(json.dumps({"compiled": records, "original": originals,
        "excluded": "loader/attention/GPU-cache methods; no substitute implementations",
        "boundary": "owned frozen original IDs/weights after prefix completion; clear prefix edges; native FFN suffix"}, indent=2))
    print("Prepared pinned native MoE method closure; storage hook only, no numerical replacement")


if __name__ == "__main__":
    main()
