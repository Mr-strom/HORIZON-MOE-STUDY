"""Offline preparation; preserves the verified A target and its input closure."""
import hashlib
import json
from pathlib import Path
from prepare_v1_9_5a_native import ROOT, PIN, source
from record_v1_9_5a_native import inputs

OUT = ROOT/'artifacts/v1_9_5b'


def main():
    OUT.mkdir(exist_ok=True)
    baseline=json.loads((ROOT/'artifacts/v1_9_5a/native/native-build.json').read_text())
    if baseline['inputs']!=inputs():raise RuntimeError('A source/build inputs changed')
    exe=ROOT/'artifacts/v1_9_5a/native/bin/horizon_native_attention.exe'
    if hashlib.sha256(exe.read_bytes()).hexdigest()!=baseline['exe_sha256']:raise RuntimeError('A binary changed')
    before=OUT/'protected-before.json'
    if not before.exists():
        old=json.loads((ROOT/'artifacts/v1_9_5a-before/protected.json').read_text())
        paths={Path(r['path']) for r in old}
        paths.update(ROOT/p for p in baseline['inputs'])
        paths.update(p for p in (ROOT/'artifacts/v1_9_5a').rglob('*') if p.is_file() and p.suffix.lower() in {'.exe','.json','.jsonl','.md','.log'})
        paths.update((ROOT/'docs').glob('V1_9_5A*.md'))
        records=[]
        for p in sorted(paths):
            if p.suffix.lower() in {'.gguf','.bin','.pt','.safetensors'}:raise RuntimeError('No weight/SSD reads')
            records.append({'path':str(p),'sha256':hashlib.sha256(p.read_bytes()).hexdigest()})
        for r in old:
            if hashlib.sha256(Path(r['path']).read_bytes()).hexdigest().lower()!=r['sha256'].lower():raise RuntimeError('Old protected hash mismatch')
        before.write_text(json.dumps(records,indent=2))
    graph=source('src/llama-graph.cpp').decode()
    start=graph.index('    const int64_t n_embd   = cur->ne[0];',graph.index('ggml_tensor * llm_graph_context::build_moe_ffn(')+1)
    # Select the overload that actually contains routing, not its forwarding wrapper.
    end=graph.index('    // the experts of host-resident layers',start)
    span=graph[start:end]
    if 'ggml_argsort_top_k' not in span or 'ggml_get_rows' not in span:raise RuntimeError('Pinned routing span missing')
    header='''#pragma once
#include "native-prefix.h"
// Exact routing prefix of the pinned build_moe_ffn; no expert code or provider edits.
struct NativeRouterPrefix:llm_graph_context {
 ggml_tensor * ids=nullptr,* output=nullptr;
 NativeRouterPrefix(const llm_graph_params & p,ggml_tensor * cur,ggml_tensor * gate_inp):llm_graph_context(p) {
 ggml_tensor * probs_in=nullptr,*gate_inp_b=nullptr,*exp_probs_b=nullptr,*selected_experts_in=nullptr;
 const int64_t n_expert=64,n_expert_used=8;const int il=0;
 const bool norm_w=false;const float w_scale=0.f;
 const auto gating_op=LLAMA_EXPERT_GATING_FUNC_TYPE_SOFTMAX;
'''+span+'''
 ids=selected_experts;output=weights;
 }
};
'''
    (OUT/'native-router-prefix.h').write_text(header)
    (OUT/'router-source-receipt.json').write_text(json.dumps({'pin':PIN,'source':'src/llama-graph.cpp','span_sha256':hashlib.sha256(span.encode()).hexdigest(),'source_statements_edited':False,'scope':'routing prefix only; fixed OLMoE arguments; stops before expert binding'},indent=2))
    print('Preserved A target; extracted exact pinned router prefix; no network')


if __name__=='__main__':main()
