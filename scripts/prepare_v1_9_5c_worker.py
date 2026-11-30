"""Isolated, recorded adaptation of the verified provider; no downloads or weights."""
import hashlib,json,tomllib,subprocess
from pathlib import Path
from plan_v1_9_5c_layer import ROOT,OUT,preflight,digest
from prepare_v1_9_5a_native import functions,RECORDS


def replace(s,a,b):
    if s.count(a)!=1:raise RuntimeError('Expected one source seam: '+a[:90])
    return s.replace(a,b)


def main():
    p=preflight();n=OUT/'native';w=OUT/'worker';n.mkdir(exist_ok=True);(w/'src').mkdir(parents=True,exist_ok=True)
    prior=json.loads((ROOT/'artifacts/v1_9_3r/native/native-build.json').read_text())
    for name,h in prior['compiled_input_sha256'].items():
        if digest(ROOT/name)!=h:raise RuntimeError('Pinned provider source changed')
    if digest(ROOT/'artifacts/v1_9_3r/native/source/src/llama-graph.h')!=prior['compiled_header_sha256']:raise RuntimeError('Private provider header changed')
    trace=json.loads((ROOT/'artifacts/v1_9_5b/gate-a-live/native.stdout.json').read_text())
    import struct
    logits=[struct.unpack('<I',struct.pack('<f',v))[0]for v in trace['reference_stages']['ffn_moe_logits']['values']]
    header='#pragma once\n#include <cstdint>\n'
    for ty,name,vs in [('int32_t','REAL_IDS',p['expected_ids']),('uint32_t','REAL_GATE_BITS',p['expected_gate_bits']),('uint32_t','REAL_LOGIT_BITS',logits)]:
        header+=f'constexpr {ty} {name}[{len(vs)}]={{'+','.join(map(str,vs))+'};\n'
    (n/'real-route.h').write_text(header)
    cpp=(ROOT/'crates/horizon-cache-prototype/native-router/real_moe.cpp').read_text()
    cpp=cpp.replace('hzn194_moe','hzn195c_layer')
    cpp=cpp.replace('available()>=2ull*1024*1048576','available()>=3ull*1024*1048576')
    cpp=replace(cpp,'PLAN=256507904,CEILING=256ull*1048576','PLAN=373166592,CEILING=384ull*1048576')
    cpp=replace(cpp,'const uint8_t*raw,size_t size,Bind bind','const uint8_t*raw,size_t size,const float*activation,const float*residual,Bind bind')
    cpp=replace(cpp,'out&&count==59392','out&&count==61440&&activation&&residual')
    cpp=replace(cpp,'Lifetime lifetime;auto start=Clock::now();','for(int i=0;i<D;i++)check(std::isfinite(activation[i])&&std::isfinite(residual[i]),"finite owned activation/residual"); Lifetime lifetime;auto start=Clock::now();')
    cpp=replace(cpp,'for(int i=0;i<D;i++)ggml_set_f32_1d(x,i,float((37*i+11)%127-63)/64.f);','std::memcpy(x->data,activation,D*4);')
    cpp=replace(cpp,'llama_adapter_loras loras;llm_graph_params p{};','llama_adapter_loras loras;llama_adapter_cvec cvec;llm_graph_params p{};p.cvec=&cvec;')
    cpp=replace(cpp,'p.hparams.n_layer_all=1;','p.hparams.n_layer_all=16;')
    cpp=replace(cpp,'LLM_FFN_SILU,false,1.f,','LLM_FFN_SILU,false,0.f,')
    cpp=replace(cpp,'ggml_build_forward_expand(result.get_gf(),sum);','auto*owned_residual=ggml_new_tensor_2d(c,GGML_TYPE_F32,D,1);std::memcpy(owned_residual->data,residual,D*4);auto*layer=ctx.build_cvec(ggml_add(c,sum,owned_residual),0);ggml_build_forward_expand(result.get_gf(),layer);')
    cpp=replace(cpp,'check(at==count,"capture count");','for(int i=0;i<D;i++){float v=ggml_get_f32_1d(layer,i);check(std::isfinite(v),"finite final layer output");out[at++]=v;}check(at==count,"capture count");')
    (n/'real_layer.cpp').write_text(cpp)
    extra='#include "llama-graph.h"\n#include "llama-adapter.h"\n'
    extra+=functions('src/llama-graph.cpp',['llm_graph_context::build_cvec'])
    extra+=functions('src/llama-adapter.cpp',['llama_adapter_cvec::tensor_for','llama_adapter_cvec::apply_to'])
    (n/'native-residual-support.cpp').write_text(extra)
    rust=(ROOT/'crates/horizon-cache-prototype/src/research/real_moe.rs').read_text()
    rust=replace(rust,'[16, 41, 9, 20, 61, 38, 5, 35]','[41, 13, 6, 53, 31, 18, 39, 47]')
    rust=rust.replace('256507904','373166592').replace('268435456','402653184')
    rust=rust.replace('n < 2 * 1024 * 1048576','n < 3 * 1024 * 1048576').replace('below2GiB','below3GiB')
    rust=replace(rust,'.join("../..")','.join("../../..")')
    rust=rust.replace('artifacts/v1_9_4/moe-native','artifacts/v1_9_5c/native').replace('horizon_real_moe.dll','horizon_real_layer.dll').replace('hzn194_moe','hzn195c_layer')
    rust=replace(rust,'    Bind,\n    Cancel,','    *const f32,\n    *const f32,\n    Bind,\n    Cancel,')
    rust=replace(rust,'struct State {','struct State {\n    activation: [f32;2048],\n    residual: [f32;2048],')
    rust=replace(rust,'            raw.len(),\n            bind,','            raw.len(),\n            s.activation.as_ptr(),\n            s.residual.as_ptr(),\n            bind,')
    rust=rust.replace('vec![0.; 59392]','vec![0.; 61440]').replace('[8192, 8192, 8192, 16384, 16384, 2048]','[8192, 8192, 8192, 16384, 16384, 2048, 2048]')
    rust=replace(rust,'fn synthetic(native: &Native)','fn synthetic(native: &Native, input: &[f32;2048])')
    rust=replace(rust,'.find(|i| (37 * i + 11) % 127 == 64)','.max_by(|a,b|input[*a].abs().total_cmp(&input[*b].abs())).filter(|i|input[*i].abs()>1e-8)')
    rust=replace(rust,'(score * 64.).to_le_bytes()','(score / input[col]).to_le_bytes()')
    rust=replace(rust,'    let raw = if synthetic {','''    let mut wire=[0u8;16392];
    std::io::stdin().read_exact(&mut wire).map_err(|e|e.to_string())?;
    if &wire[..8]!=b"HZNLAYC1" {return Err("fixed layer wire version".into());}
    let activation=std::array::from_fn(|i| f32::from_le_bytes(wire[8+i*4..12+i*4].try_into().unwrap()));
    let residual=std::array::from_fn(|i| f32::from_le_bytes(wire[8200+i*4..8204+i*4].try_into().unwrap()));
    if activation.iter().chain(residual.iter()).any(|v|!v.is_finite()){return Err("nonfinite state".into());}
    let raw = if synthetic {''')
    rust=replace(rust,'Bank::synthetic(&n)?','{let mut b=Bank::synthetic(&n,&activation)?;std::io::stdin().read_exact(&mut b[..R]).map_err(|e|e.to_string())?;b}')
    rust=replace(rust,'    let mut state = State {','    let mut state = State {\n        activation, residual,')
    rust=replace(rust,'    let raw = if synthetic {','    let diagnostic_start=Instant::now();\n    if synthetic {eprintln!("phase=source_start elapsed_ms={}",diagnostic_start.elapsed().as_millis());}\n    let raw = if synthetic {')
    for label,statement in [('reference','let (reference, ri, rw, rm, rr) = evaluate(&n, &mut state, false)?;'),('candidate','let (candidate, ci, cw, cm, cr) = evaluate(&n, &mut state, true)?;')]:
        rust=replace(rust,'    '+statement,'    if synthetic {eprintln!("phase='+label+'_start elapsed_ms={}",diagnostic_start.elapsed().as_millis());}\n    '+statement+'\n    if synthetic {eprintln!("phase='+label+'_done elapsed_ms={}",diagnostic_start.elapsed().as_millis());}')
    rust=replace(rust,'        for fault in 1..=7 {','        for fault in 1..=7 {\n            eprintln!("phase=fault{fault}_start elapsed_ms={}",diagnostic_start.elapsed().as_millis());')
    rust=replace(rust,'            safety.push(json!', '            eprintln!("phase=fault{fault}_done elapsed_ms={}",diagnostic_start.elapsed().as_millis());\n            safety.push(json!')
    rust=replace(rust,'    drop(state);','    if synthetic {eprintln!("phase=teardown elapsed_ms={}",diagnostic_start.elapsed().as_millis());}\n    drop(state);')
    rust=rust.replace('real routed MoE block with synthetic activations; not transformer layer/model/token','native FFN plus final residual; complete layer only when joined to current-run native prefix; no full model/token')
    rust=replace(rust,'    let mut comparison = Vec::new();','''    for i in 0..2048 {
        if reference[59392+i].to_bits()!=(reference[57344+i]+state.residual[i]).to_bits(){return Err("final residual arithmetic/operand mismatch".into());}
    }
    let mut comparison = Vec::new();''')
    rust+='\nfn main(){if let Err(e)=main_run(){eprintln!("isolated layer suffix: {e}");std::process::exit(1);}}\n'
    (w/'src/main.rs').write_text(rust)
    subprocess.run(['rustfmt','--edition','2021',str(w/'src/main.rs')],check=True,cwd=ROOT)
    prefix=(ROOT/'crates/horizon-cache-prototype/native-attention/prefix_adapter.cpp').read_text()
    prefix=replace(prefix,'bool synthetic=mode=="--synthetic-adapter";','bool accepted_synthetic=mode=="--synthetic-quarantine";bool synthetic=mode=="--synthetic-adapter"||accepted_synthetic;')
    prefix=replace(prefix,'Bank bank=synthetic?synthetic_bank():read_bank();','Bank bank=(synthetic&&!accepted_synthetic)?synthetic_bank():read_bank();')
    (OUT/'prefix_for_layer.cpp').write_text(prefix)
    lock=tomllib.loads((ROOT/'Cargo.lock').read_text());versions={x['name']:x['version']for x in lock['package']if x['name']in('sha2','serde_json')}
    (w/'Cargo.toml').write_text('[package]\nname="horizon-layer195c"\nversion="0.1.0"\nedition="2021"\n[workspace]\n[dependencies]\nhorizon-cache-prototype={path="../../../crates/horizon-cache-prototype"}\nsha2="='+versions['sha2']+'"\nserde_json="='+versions['serde_json']+'"\n[profile.release]\nopt-level=2\ndebug-assertions=true\noverflow-checks=true\npanic="unwind"\n')
    if not(w/'Cargo.lock').exists():(w/'Cargo.lock').write_bytes((ROOT/'Cargo.lock').read_bytes())
    (OUT/'adapter-source-receipt.json').write_text(json.dumps({'source_pin':p['source_pin'],'base_cpp_sha256':digest(ROOT/'crates/horizon-cache-prototype/native-router/real_moe.cpp'),'base_rust_sha256':digest(ROOT/'crates/horizon-cache-prototype/src/research/real_moe.rs'),'generated_cpp_sha256':digest(n/'real_layer.cpp'),'generated_rust_sha256':digest(w/'src/main.rs'),'native_residual_methods':RECORDS,'external_dependency_versions_reused':versions,'production_modified':False},indent=2))
    print('Prepared recorded isolated native/Rust activation and residual adapters; no network')


if __name__=='__main__':main()
