"""Minimal private Dprovider adaptation: dynamic native route-bit guards and learned input."""
import json,sys,subprocess
from plan_v1_9_5f import ROOT,OUT,PLAN,CEILING,plan,digest

def change(s,a,b):
    if s.count(a)!=1:raise RuntimeError('Unique source seam: '+a[:75])
    return s.replace(a,b)

def generate():
    p=plan();base=ROOT/'artifacts/v1_9_5d';n=OUT/'native';w=OUT/'worker'
    (n/'bin').mkdir(parents=True,exist_ok=True);(n/'obj').mkdir(exist_ok=True);(w/'src').mkdir(parents=True,exist_ok=True)
    cpp=(base/'native/real_layer.cpp').read_text();cpp=cpp.replace('hzn195d_layer','hzn195f_layer').replace('335544320',str(PLAN))
    cpp=change(cpp,'std::array<int32_t,K>expected{};','std::array<int32_t,K>expected{};const uint32_t*expected_gates;const uint32_t*expected_route;')
    cpp=change(cpp,'const int32_t*ids):cpu(', 'const int32_t*ids,const uint32_t*eg,const uint32_t*er):cpu(')
    cpp=change(cpp,'bind(fn),state(s){','bind(fn),state(s),expected_gates(eg),expected_route(er){')
    cpp=change(cpp,'if(!synthetic)check(bits==REAL_GATE_BITS[i],"Gate A weight bits");','check(bits==expected_gates[i],"current original gate bits");')
    cpp=change(cpp,'if(!synthetic)check(route_bits[i]==REAL_LOGIT_BITS[i],"Gate A logits");','check(route_bits[i]==expected_route[i]&&route_bits[E+i]==expected_route[E+i],"current original logits/probabilities");')
    cpp=change(cpp,'const int32_t*expected_ids,Bind bind','const int32_t*expected_ids,const uint32_t*expected_gates,const uint32_t*expected_route,Bind bind')
    cpp=change(cpp,'check(synthetic==1&&expected_ids,"synthetic-only IDs");','check(expected_ids&&expected_gates&&expected_route,"owned route descriptors");')
    cpp=change(cpp,'bind,state,expected_ids);','bind,state,expected_ids,expected_gates,expected_route);')
    (n/'real_layer.cpp').write_text(cpp,encoding='utf-8')
    for name in('real-route.h','native-residual-support.cpp'):(n/name).write_bytes((base/'native'/name).read_bytes())
    rust=(base/'worker/src/main.rs').read_text();rust=rust.replace('hzn195d_layer','hzn195f_layer').replace('artifacts/v1_9_5d/native','artifacts/v1_9_5f/native').replace('335544320',str(PLAN))
    rust=change(rust,'    *const i32,\n    Bind,','    *const i32,\n    *const u32,\n    *const u32,\n    Bind,')
    rust=change(rust,'struct State {','struct State {\n    expected_gates: [u32;8],\n    expected_route: [u32;128],')
    rust=change(rust,'            s.provider.bank.ids.as_ptr(),\n            bind,','            s.provider.bank.ids.as_ptr(),\n            s.expected_gates.as_ptr(),\n            s.expected_route.as_ptr(),\n            bind,')
    rust=rust.replace('HZNLAYC1','HZNLAYF1').replace('.len() > 16384','.len() > 65536')
    rust=change(rust,'    let synthetic = args == ["--synthetic-preflight"];','    let quarantine = args == ["--quarantine-preflight"];\n    let synthetic = args == ["--synthetic-preflight"] || quarantine;')
    rust=change(rust,'    if !synthetic {\n        return Err("D accepts only synthetic weights".into());\n    }\n','')
    rust=change(rust,'    validate_ids(ids)?;','''    validate_ids(ids)?;
    let mut guard=[0u8;544];std::io::stdin().read_exact(&mut guard).map_err(|e|e.to_string())?;
    let expected_gates=std::array::from_fn(|i|u32::from_le_bytes(guard[i*4..i*4+4].try_into().unwrap()));
    let expected_route=std::array::from_fn(|i|u32::from_le_bytes(guard[32+i*4..36+i*4].try_into().unwrap()));''')
    old='''        let mut extra = [0];
        if std::io::stdin()
            .read(&mut extra)
            .map_err(|e| e.to_string())?
            != 0
        {
            return Err("extra stdin".into());
        }
'''
    rust=change(rust,old,'')
    rust=change(rust,'    let raw = if synthetic {','    let raw = if synthetic && !quarantine {')
    rust=change(rust,'    let provider = Provider::new(bank.clone())?;', '''    if !synthetic || quarantine {
        let mut expected=[0u8;800];std::io::stdin().read_exact(&mut expected).map_err(|e|e.to_string())?;
        verify_transport(&bank.digests,&expected)?;
        let mut extra=[0u8;1];if std::io::stdin().read(&mut extra).map_err(|e|e.to_string())?!=0{return Err("trailing bounded wire".into());}
    }
    let provider = Provider::new(bank.clone())?;''')
    rust=change(rust,'    let mut state = State {','    let mut state = State {\n        expected_gates, expected_route,')
    begin=rust.index('    let (warm, wi, ww, wm, wr) = evaluate(');end=rust.index('    let stats = state',begin)
    warm=rust[begin:end];warm=warm.replace('    let (warm, wi, ww, wm, wr)','        let (warm, wi, ww, wm, wr)')
    rust=rust[:begin]+'    let wm = if synthetic {\n'+warm+'        Some(wm)\n    } else {None};\n'+rust[end:]
    rust=change(rust,'    let code = unsafe {','''    let mut guarded_gates=s.expected_gates;let mut guarded_route=s.expected_route;
    if s.fault==8 {guarded_gates[0]^=1;}if s.fault==9 {guarded_route[0]^=1;}
    let code = unsafe {''')
    rust=rust.replace('s.expected_gates.as_ptr()','guarded_gates.as_ptr()').replace('s.expected_route.as_ptr()','guarded_route.as_ptr()').replace('for fault in 1..=7','for fault in 1..=9')
    rust+='''
fn verify_transport(digests:&[String],expected:&[u8;800])->Result<(),String>{if digests.len()!=25||digests.iter().zip(expected.chunks_exact(32)).any(|(a,b)|*a!=hex(b)){return Err("transport/source projection digest mismatch".into());}Ok(())}
#[cfg(test)]mod transport_tests{use super::*;#[test]fn rejects_projection_digest_mismatch(){let good=vec!["00".repeat(32);25];let mut expected=[0u8;800];assert!(verify_transport(&good,&expected).is_ok());expected[32]^=1;assert!(verify_transport(&good,&expected).is_err());assert!(verify_transport(&good[..24],&[0;800]).is_err());}}
'''
    (w/'src/main.rs').write_text(rust,encoding='utf-8');subprocess.run(['rustfmt','--edition','2021',str(w/'src/main.rs')],check=True)
    (w/'Cargo.toml').write_text((base/'worker/Cargo.toml').read_text().replace('horizon-layer195d','horizon-layer195f'),encoding='utf-8')
    if not(w/'Cargo.lock').exists():(w/'Cargo.lock').write_text((base/'worker/Cargo.lock').read_text().replace('horizon-layer195d','horizon-layer195f'),encoding='utf-8')
    (OUT/'adaptation.json').write_text(json.dumps({'base_cpp':digest(base/'native/real_layer.cpp'),'base_rust':digest(base/'worker/src/main.rs'),'new_cpp':digest(n/'real_layer.cpp'),'new_rust':digest(w/'src/main.rs'),'native_math_unchanged':True,'purpose':'route guards/current learned bytes; no cache policy change'},indent=2))

def inputs():
    old=json.loads((ROOT/'artifacts/v1_9_5d/native/build.json').read_text());files=dict(old['inputs'])
    for name,h in files.items():
        if digest(ROOT/name)!=h:raise RuntimeError('Preserved provider source changed')
    for f in[OUT/'native/real_layer.cpp',OUT/'native/native-residual-support.cpp',OUT/'native/real-route.h',ROOT/'scripts/prepare_v1_9_5f.py',ROOT/'scripts/build-v1_9_5f.cmd']:
        files[str(f.relative_to(ROOT))]=digest(f)
    return files

if __name__=='__main__':
    if not sys.argv[1:]:generate()
    elif sys.argv[1:]==['--preflight']:(OUT/'build-inputs.json').write_text(json.dumps(inputs(),indent=2))
    elif sys.argv[1:]==['--record']:
        files=inputs()
        if files!=json.loads((OUT/'build-inputs.json').read_text()):raise RuntimeError('Compile input changed')
        dll=OUT/'native/bin/horizon_real_layer.dll'
        (OUT/'native/build.json').write_text(json.dumps({'revision':plan()['source_pin'],'inputs':files,'dll_sha256':digest(dll),'dll_bytes':dll.stat().st_size,'named_plan':PLAN,'named_ceiling':CEILING},indent=2))
    else:raise RuntimeError('Fixed mode')
