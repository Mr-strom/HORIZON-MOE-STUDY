"""Local experimental copy only; verify original Git blobs before adding hook."""
import hashlib,json,re
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
BASE=ROOT/'artifacts/v1_9_3-native'
SOURCE=BASE/'source'
def blob(b):return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
def main():
 plan=json.loads((ROOT/'artifacts/v1_9_3-source-plan.json').read_text());expected={e['path']:e['git_blob_sha1'] for e in plan['files']}
 receipt=json.loads((BASE/'source-receipts.json').read_text())
 if len(receipt['completed'])!=380:raise RuntimeError('Complete verified source required')
 backup=BASE/'patch-before';backup.mkdir(exist_ok=False)
 original={p:(SOURCE/p).read_bytes() for p in ['src/llama-graph.h','src/llama-graph.cpp']}
 for p,b in original.items():
  if blob(b)!=expected[p]:raise RuntimeError('Native source mismatch '+p)
 header=original['src/llama-graph.h'].decode();cpp=original['src/llama-graph.cpp'].decode()
 header='#include "horizon-provider.h"\n'+header
 header,n=re.subn(r'(const llama_moe_cache\s*\*\s*moe_cache;)',r'\1\n    horizon_cpu_provider_i * horizon_provider = nullptr;',header)
 if n!=2:raise RuntimeError('Provider field anchors')
 marker='bool allow_reuse(const llm_graph_params & other) const {'
 if header.count(marker)!=1:raise RuntimeError('Reuse guard anchor')
 header=header.replace(marker,marker+'\n        if (horizon_provider || other.horizon_provider) return false; // experimental provider graphs reconstruct\n')
 marker='    moe_cache        (params.moe_cache),'
 if cpp.count(marker)!=1:raise RuntimeError('Provider constructor anchor')
 cpp=cpp.replace(marker,marker+'\n    horizon_provider (params.horizon_provider),')
 marker='ggml_mul_mat_id(ctx0, moe_cache->get_experts(w), cur_mm, slots);'
 if cpp.count(marker)!=1:raise RuntimeError('Indexed native seam anchor')
 cpp=cpp.replace(marker,'ggml_mul_mat_id(ctx0, horizon_provider ? horizon_provider->experts(w) : moe_cache->get_experts(w), cur_mm, slots);')
 marker='    if (moe_cache == nullptr) {'
 if cpp.count(marker)!=1:raise RuntimeError('Slot seam anchor')
 cpp=cpp.replace(marker,'    if (horizon_provider) {\n        if (gate_up_exps) throw std::runtime_error("fused projection unsupported in isolated provider");\n        return horizon_provider->stage(ctx0, gf, selected_experts, up_exps, gate_exps, down_exps);\n    }\n'+marker)
 for p,b in original.items():(backup/Path(p).name).write_bytes(b)
 (SOURCE/'src/llama-graph.h').write_text(header)
 (SOURCE/'src/llama-graph.cpp').write_text(cpp)
 interface='''#pragma once
struct ggml_context; struct ggml_cgraph; struct ggml_tensor;
struct horizon_cpu_provider_i {
 virtual ggml_tensor * stage(ggml_context *,ggml_cgraph *,ggml_tensor *,ggml_tensor *,ggml_tensor *,ggml_tensor *)=0;
 virtual ggml_tensor * experts(ggml_tensor *)=0;
 virtual ~horizon_cpu_provider_i()=default;
};
'''
 (SOURCE/'src/horizon-provider.h').write_text(interface)
 (BASE/'patch-receipts.json').write_text(json.dumps({p:{'original_git_blob':blob(b),'patched_sha256':hashlib.sha256((SOURCE/p).read_bytes()).hexdigest()} for p,b in original.items()},indent=2))
 print('Pinned graph builder patched ONLY in isolated copy; math unchanged, provider graphs cannot reuse')
if __name__=='__main__':main()
