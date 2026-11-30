"""Offline exact native-method closure for the isolated attention/KV target."""
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT/"artifacts/v1_9_5a/native"
PIN = "a34de8618b25dfc32ee43749db47d767a9f0a25d"
TREE = json.loads((ROOT/"artifacts/v1_9_3-source-plan.json").read_text())
assert TREE["revision"] == PIN
INDEX = {e["path"]: e for e in TREE["files"]}
RECORDS = []


def source(name):
    e = INDEX[name]
    choices = ([ROOT/e["cached"]] if e.get("cached") else []) + [ROOT/f"artifacts/{d}/source"/name for d in ("v1_9_3-native", "v1_9_3r/native")]
    if name == "src/models/models.h":
        choices.insert(0, ROOT/"artifacts/v1_9_5a/source-header/models.h")
    for p in choices:
        if p.is_file() and p.stat().st_size == e["bytes"]:
            b = p.read_bytes()
            if hashlib.sha1(b"blob "+str(len(b)).encode()+b"\0"+b).hexdigest() == e["git_blob_sha1"]:
                return b
    raise RuntimeError("Missing exact native source: "+name)


def block(text, at):
    opening = text.index("{", at)
    depth = 0
    for t in re.finditer(r'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|[{}]', text[opening:], re.S):
        if t.group() == "{":
            depth += 1
        elif t.group() == "}":
            depth -= 1
            if depth == 0:
                return opening+t.end()
    raise RuntimeError("Unbalanced native source")


def functions(name, names, select=lambda n, c: True):
    text = source(name).decode()
    parts = []
    for n in names:
        matches = list(re.finditer(r"^(?=\S).*\b"+re.escape(n)+r"\s*\(", text, re.M))
        if not matches:
            raise RuntimeError("Native method not found: "+n)
        kept = 0
        for m in matches:
            end = block(text, m.end())
            code = text[m.start():end]
            if not select(n, code):
                continue
            parts.append(code)
            kept += 1
            RECORDS.append(dict(source=name, method=n, line=text[:m.start()].count("\n")+1,
                                sha256=hashlib.sha256(code.encode()).hexdigest(), edited=False))
        if not kept:
            raise RuntimeError("No selected overload: "+n)
    return "\n\n".join(parts)+"\n"


def structure(name, anchor):
    text = source(name).decode()
    start = text.index(anchor)
    end = block(text, start)+1  # include semicolon
    code = text[start:end]
    assert code.endswith(";")
    RECORDS.append(dict(source=name, declaration=anchor, sha256=hashlib.sha256(code.encode()).hexdigest(), edited=False))
    return code+"\n"


def main():
    OUT.mkdir(exist_ok=True)  # only this new, unexecuted preparation draft
    closure = json.loads((ROOT/"artifacts/v1_9_5a/model-closure.json").read_text())
    for e in closure["required"]:
        dest = OUT/"source"/e["path"]
        dest.parent.mkdir(parents=True, exist_ok=True)
        data = source(e["path"])
        if dest.exists():
            if dest.read_bytes() != data:
                raise RuntimeError("Staged pinned source changed: "+e["path"])
        else:
            dest.write_bytes(data)
    for name in ["src/llama-hparams.cpp"]:
        (OUT/"source"/name).write_bytes(source(name))
    # Original public headers and class definitions. No provider edits or guessed ABI.
    graph = source("src/llama-graph.cpp").decode()
    includes = graph[:graph.index("// dedup helpers")]
    names = ["build_attn_inp_kq_mask", "can_reuse_kq_mask",
             "llm_graph_input_pos::set_input", "llm_graph_input_pos::can_reuse",
             "llm_graph_input_attn_kv::set_input", "llm_graph_input_attn_kv::can_reuse",
             "llm_graph_result::llm_graph_result", "llm_graph_result::reset", "llm_graph_result::get_max_nodes",
             "llm_graph_result::set_params", "llm_graph_result::set_inputs", "llm_graph_result::add_input",
             "llm_graph_result::add_fused_node", "llm_graph_result::get_hdmd_input", "llm_graph_result::set_hdmd_input",
             "llm_graph_context::llm_graph_context", "llm_graph_context::cb",
             "llm_graph_context::build_hadamard_input", "llm_graph_context::build_lora_mm",
             "llm_graph_context::build_amax_src1_f16", "llm_graph_context::build_norm",
             "llm_graph_context::build_qkv", "llm_graph_context::build_inp_pos",
             "llm_graph_context::build_attn_mha", "build_attn_inp_kv_impl",
             "llm_graph_context::build_attn_inp_kv", "llm_graph_context::build_attn", "llama_relative_position_bucket"]
    def selected(n, c):
        return n != "llm_graph_context::build_attn" or "llm_graph_input_attn_kv * inp," in c
    (OUT/"native-attention.cpp").write_text(includes+functions("src/llama-graph.cpp", names, selected), encoding="utf-8")
    model = '#include "llama-model.h"\n#include "llama-model-loader.h"\n#include "llama-mmap.h"\n#include "llama-impl.h"\n#include "llama-cparams.h"\n'
    model += structure("src/llama-model.cpp", "struct llama_model::impl {")
    model += functions("src/llama-model.cpp", ["llama_model::llama_model", "llama_model::~llama_model",
                       "llama_model::dev_layer", "llama_model::get_rope_freq_base", "llama_model::get_rope_freq_scale",
                       "llama_model::get_rope_factors", "llama_prec_policy::apply", "llama_model_get_vocab"])
    model += functions("src/llama.cpp", ["llama_max_devices"])
    (OUT/"native-model-lifetime.cpp").write_text(model, encoding="utf-8")
    # Only empty-vocabulary construction/destruction is needed, never tokenization.
    vocab = '#include "llama-vocab.h"\n#include "llama-model-loader.h"\n#include <forward_list>\n#include <unordered_map>\n#include <set>\n'
    vocab += structure("src/llama-vocab.cpp", "struct llm_tokenizer {")
    v = source("src/llama-vocab.cpp").decode()
    a = v.index("typedef enum FRAGMENT_BUFFER_VARIANT_TYPE")
    vocab += v[a:v.index(";", block(v, a))+1]+"\n"
    vocab += structure("src/llama-vocab.cpp", "struct fragment_buffer_variant {")
    vocab += structure("src/llama-vocab.cpp", "struct llama_vocab::impl {")
    vocab += functions("src/llama-vocab.cpp", ["llama_vocab::llama_vocab"])
    vocab += functions("src/llama-vocab.cpp", ["llama_vocab::n_tokens", "llama_vocab_n_tokens",
                       "llama_vocab::token_to_piece", "llama_vocab::impl::token_to_piece"],
                       lambda n, c: "token_to_piece" not in n or c.startswith("const std::string &"))
    vocab += "llama_vocab::~llama_vocab() = default;\n"
    assert "llama_vocab::~llama_vocab() = default;" in v
    (OUT/"native-empty-vocab.cpp").write_text(vocab, encoding="utf-8")
    context = '#include "llama-context.h"\n#include "ggml-cpu.h"\n'
    context += functions("src/llama-context.cpp", ["llama_context::get_cparams", "llama_context::get_sched",
                        "llama_context::get_gf_res_reserve", "llama_context::graph_compute",
                        "llama_context::synchronize", "llama_synchronize", "llama_context::n_batch",
                        "llama_context::n_seq_max", "llama_context::get_model", "llama_context::get_memory",
                        "llama_n_batch", "llama_n_seq_max", "llama_get_model", "llama_get_memory",
                        "llama_memory_seq_pos_max"])
    (OUT/"native-context-support.cpp").write_text(context, encoding="utf-8")
    support = '#include "llama-model.h"\n#include "llama-impl.h"\n#include <cstdarg>\n#include <climits>\n'
    support += functions("src/llama-adapter.cpp", ["llama_adapter_lora::get_weight", "llama_adapter_cvec::tensor_for", "llama_adapter_cvec::apply_to"])
    impl = source("src/llama-impl.cpp").decode()
    support += impl[impl.index("struct llama_logger_state"):impl.index("void llama_prefetch_rows")]
    support += functions("src/llama-impl.cpp", ["llama_log_internal_v", "llama_log_internal", "llama_log_callback_default",
                         "llama_clear_tensor_data", "format"])
    (OUT/"native-support.cpp").write_text(support, encoding="utf-8")
    olmoe = source("src/models/olmoe.cpp").decode()
    begin = olmoe.index("        ggml_tensor * inpSA = inpL;")
    end = olmoe.index("        // MoE branch", begin)
    prefix = olmoe[begin:end]
    a = olmoe.index("        cur = build_norm(ffn_inp,", end)
    b = olmoe.index("        cur = build_moe_ffn", a)
    post = olmoe[a:b]
    RECORDS.append(dict(source="src/models/olmoe.cpp", span="layer0 attention through first residual",
                        sha256=hashlib.sha256(prefix.encode()).hexdigest(), edited=False))
    RECORDS.append(dict(source="src/models/olmoe.cpp", span="post-attention normalization",
                        sha256=hashlib.sha256(post.encode()).hexdigest(), edited=False))
    header = '''#pragma once
#include "llama-model.h"
#include "llama-graph.h"
#include "models/models.h"
#include <cmath>
struct NativePrefix : llm_graph_context {
 ggml_tensor * output = nullptr;
 ggml_tensor * mask = nullptr;
 NativePrefix(const llama_model & model,const llm_graph_params & params,ggml_tensor * inpL,bool staged)
 :llm_graph_context(params) {
 const int64_t n_embd_head=hparams.n_embd_head_v();
 ggml_tensor * cur=nullptr;
 auto * inp_pos=build_inp_pos();
 auto * inp_attn=build_attn_inp_kv();
 mask=inp_attn->self_kq_mask;
 ggml_tensor * inp_out_ids=nullptr;
 int il=0;
'''+prefix+'''\n if(staged) output=ffn_inp;
 else {
'''+post+'''\n output=cur;
 }
 ggml_build_forward_expand(params.res->get_gf(),output);
 }
};
inline ggml_tensor * native_postnorm(llm_graph_context & context,const llama_model & model,ggml_tensor * ffn_inp) {
 return context.build_norm(ffn_inp,model.layers[0].ffn_norm,nullptr,LLM_NORM_RMS,0);
}
'''
    (OUT/"native-prefix.h").write_text(header, encoding="utf-8")
    (OUT/"method-receipts.json").write_text(json.dumps({"pin": PIN, "methods": RECORDS,
                        "native_method_edits": 0, "models_header": "verified approved source",
                        "unicode_header": "not needed for exact empty-vocabulary ctor/destructor extraction"}, indent=2))
    print("Prepared exact attention, KV includes, native model/empty-vocabulary lifetime closure")


if __name__ == "__main__":
    main()
