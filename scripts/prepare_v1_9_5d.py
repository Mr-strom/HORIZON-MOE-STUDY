"""Recorded offline copies of the preserved native layer provider. No model/file reader."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'artifacts/v1_9_5d'
PIN = 'a34de8618b25dfc32ee43749db47d767a9f0a25d'
PLAN = 320 * 1048576
CEILING = 384 * 1048576


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def change(s, a, b):
    if s.count(a) != 1:
        raise RuntimeError('Unique source boundary required: ' + a[:90])
    return s.replace(a, b)


def records():
    result = {}
    for name in ('native/build.json', 'prefix-native/build.json'):
        receipt = json.loads((ROOT / 'artifacts/v1_9_5c' / name).read_text())
        for p, h in receipt['inputs'].items():
            if digest(ROOT / p) != h:
                raise RuntimeError('Preserved source changed: ' + p)
            result[p] = h
    for p in [ROOT/'crates/horizon-cache-prototype/native-attention/two_token.cpp',
              ROOT/'scripts/prepare_v1_9_5d.py', ROOT/'scripts/build-v1_9_5d.cmd',
              OUT/'native/real_layer.cpp', OUT/'native/native-residual-support.cpp',
              OUT/'native/real-route.h', OUT/'prefix-native/prefix-library.h']:
        result[str(p.relative_to(ROOT))] = digest(p)
    return result


def generate():
    (OUT / 'native/bin').mkdir(parents=True, exist_ok=True)
    (OUT / 'native/obj').mkdir(exist_ok=True)
    (OUT / 'prefix-native/bin').mkdir(parents=True, exist_ok=True)
    (OUT / 'prefix-native/obj').mkdir(exist_ok=True)
    w = OUT / 'worker'; (w / 'src').mkdir(parents=True, exist_ok=True)
    base = ROOT/'artifacts/v1_9_5c'
    library=(ROOT/'crates/horizon-cache-prototype/native-attention/prefix_adapter.cpp').read_text()
    if library.count('\nint main(')!=1:raise RuntimeError('Exact preserved prefix library boundary')
    (OUT/'prefix-native/prefix-library.h').write_text(library.split('\nint main(')[0]+'\n')
    cpp = (base/'native/real_layer.cpp').read_text()
    cpp = cpp.replace('hzn195c_layer', 'hzn195d_layer').replace('373166592', str(PLAN))
    cpp = change(cpp, 'Bind bind;void*state;', 'Bind bind;void*state;std::array<int32_t,K>expected{};')
    cpp = change(cpp, 'Bind fn,void*s):cpu(b),c(ctx),raw(p),cached(cache),synthetic(syn),bind(fn),state(s){}',
                 'Bind fn,void*s,const int32_t*ids):cpu(b),c(ctx),raw(p),cached(cache),synthetic(syn),bind(fn),state(s){std::copy(ids,ids+K,expected.begin());}')
    cpp = change(cpp, 'ids[i]==REAL_IDS[i]', 'ids[i]==expected[i]')
    cpp = change(cpp, 'const float*residual,Bind bind', 'const float*residual,const int32_t*expected_ids,Bind bind')
    cpp = change(cpp, 'Lifetime lifetime;auto start=Clock::now();',
                 'check(synthetic==1&&expected_ids,"synthetic-only IDs");for(int i=0;i<K;i++){check(expected_ids[i]>=0&&expected_ids[i]<E,"ID bounds");for(int j=0;j<i;j++)check(expected_ids[i]!=expected_ids[j],"duplicate ID");} Lifetime lifetime;auto start=Clock::now();')
    cpp = change(cpp, 'bind,state);if(!candidate)', 'bind,state,expected_ids);if(!candidate)')
    cpp = '#include <algorithm>\n' + cpp
    (OUT/'native/real_layer.cpp').write_text(cpp)
    for name in ('real-route.h', 'native-residual-support.cpp'):
        (OUT/'native'/name).write_bytes((base/'native'/name).read_bytes())
    rust = (base/'worker/src/main.rs').read_text()
    rust = rust.replace('horizon-layer195c', 'horizon-layer195d').replace('hzn195c_layer', 'hzn195d_layer')
    rust = rust.replace('artifacts/v1_9_5c/native', 'artifacts/v1_9_5d/native').replace('373166592', str(PLAN))
    rust = change(rust, '    *const f32,\n    Bind,', '    *const f32,\n    *const i32,\n    Bind,')
    rust = change(rust, 'struct Bank {', 'struct Bank {\n    ids: [i32;8],')
    rust = change(rust, 'fn new(raw: Vec<u8>, synthetic: bool)', 'fn new(raw: Vec<u8>, synthetic: bool, ids: [i32;8])')
    rust = change(rust, 'fn synthetic(native: &Native, input: &[f32; 2048])', 'fn synthetic(native: &Native, input: &[f32; 2048], ids: [i32;8])')
    before, marker, after = rust.partition('impl Bank {')
    impl, end, tail = after.partition('\nstruct Source {')
    impl = impl.replace('IDS.iter()', 'ids.iter()').replace('let score = IDS', 'let score = ids')
    impl = change(impl, 'Ok(Arc::new(Self {', 'Ok(Arc::new(Self {\n            ids,')
    rust = before + 'impl Bank {' + impl + end + tail
    rust = change(rust, '!= IDS {', '!= s.provider.bank.ids {')
    rust = change(rust, 'let ordinal = IDS', 'let ordinal = s.provider.bank.ids')
    rust = change(rust, '            s.residual.as_ptr(),\n            bind,', '            s.residual.as_ptr(),\n            s.provider.bank.ids.as_ptr(),\n            bind,')
    rust = change(rust, '    let diagnostic_start = Instant::now();', '''    if !synthetic {return Err("D accepts only synthetic weights".into());}
    let mut ids_wire=[0u8;32];std::io::stdin().read_exact(&mut ids_wire).map_err(|e|e.to_string())?;
    let ids: [i32;8]=std::array::from_fn(|i|i32::from_le_bytes(ids_wire[i*4..i*4+4].try_into().unwrap()));
    validate_ids(ids)?;
    let diagnostic_start = Instant::now();''')
    rust = change(rust, 'Bank::synthetic(&n, &activation)?', 'Bank::synthetic(&n, &activation, ids)?')
    rust = change(rust, 'Bank::new(raw, synthetic)?', 'Bank::new(raw, synthetic, ids)?')
    rust = change(rust, 'ri != IDS', 'ri != ids')
    rust = change(rust, '    let stats = state', '''    let (warm,wi,ww,wm,wr)=evaluate(&n,&mut state,true)?;
    if warm.iter().map(|x|x.to_bits()).ne(candidate.iter().map(|x|x.to_bits()))||wi!=ci||ww.map(f32::to_bits)!=cw.map(f32::to_bits)||wr!=cr {return Err("warm replay mismatch".into());}
    let stats = state''')
    rust = change(rust, 'report["reference_router_bits"]', 'report["warm_metrics"]=json!(wm);\n    report["reference_router_bits"]')
    rust = rust.replace('Bank::new(vec![0; TOTAL - 1], false)', 'Bank::new(vec![0; TOTAL - 1], false, IDS)')
    rust = rust.replace('            synthetic: true,', '            synthetic: true,\n            ids: IDS,')
    rust += '''
fn validate_ids(ids:[i32;8])->Result<(),String>{for(i,id)in ids.iter().enumerate(){if !(0..64).contains(id)||ids[..i].contains(id){return Err("invalid original route".into());}}Ok(())}
#[cfg(test)] mod route_tests {use super::*;#[test]fn reject_bad_ids(){assert!(validate_ids([0,1,2,3,4,5,6,64]).is_err());assert!(validate_ids([0,1,2,3,4,5,6,6]).is_err());assert!(validate_ids([63,41,2,3,4,5,6,0]).is_ok());}}
'''
    (w/'src/main.rs').write_text(rust)
    subprocess.run(['rustfmt', '--edition', '2021', str(w/'src/main.rs')], check=True)
    (w/'Cargo.toml').write_text((base/'worker/Cargo.toml').read_text().replace('horizon-layer195c','horizon-layer195d'))
    if not (w/'Cargo.lock').exists():
        (w/'Cargo.lock').write_text((base/'worker/Cargo.lock').read_text().replace('horizon-layer195c','horizon-layer195d'))
    (OUT/'adaptation.json').write_text(json.dumps({'pin':PIN,'plan':PLAN,'ceiling':CEILING,
        'base_cpp':digest(base/'native/real_layer.cpp'),'base_rust':digest(base/'worker/src/main.rs'),
        'new_cpp':digest(OUT/'native/real_layer.cpp'),'new_rust':digest(w/'src/main.rs'),
        'native_math_unchanged':True,'synthetic_only':True,'network_enabled':False},indent=2))


if __name__ == '__main__':
    args=sys.argv[1:]
    if not args: generate()
    elif args==['--preflight']:
        (OUT/'build-inputs.json').write_text(json.dumps(records(),indent=2))
    elif args==['--record']:
        inputs=records()
        if inputs!=json.loads((OUT/'build-inputs.json').read_text()):raise RuntimeError('Compile inputs changed')
        for target, filename, key in [('native','horizon_real_layer.dll','dll'),('prefix-native','horizon_two_token.exe','exe')]:
            p=OUT/target/'bin'/filename
            (OUT/target/'build.json').write_text(json.dumps({'revision':PIN,'named_plan':PLAN,'named_ceiling':CEILING,
                key+'_sha256':digest(p),key+'_bytes':p.stat().st_size,'inputs':inputs},indent=2))
    else: raise RuntimeError('Fixed offline preparation mode')
