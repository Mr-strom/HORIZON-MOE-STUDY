"""Small prefix-only clone with its own128MiB accounting; preserves D and production."""
import json
import sys
from plan_v1_9_5e import ROOT,OUT,PIN,digest,plan

def change(s,a,b):
    if s.count(a)!=1:raise RuntimeError('Unique source seam '+a[:70])
    return s.replace(a,b)

def inputs():
    old=json.loads((ROOT/'artifacts/v1_9_5d/prefix-native/build.json').read_text())
    files=dict(old['inputs'])
    for path,h in files.items():
        if digest(ROOT/path)!=h:raise RuntimeError('Preserved native input changed '+path)
    for p in [OUT/'prefix-native/two_token_prefix.cpp',OUT/'prefix-native/prefix-library.h',ROOT/'scripts/prepare_v1_9_5e.py',ROOT/'scripts/build-v1_9_5e.cmd']:
        files[str(p.relative_to(ROOT))]=digest(p)
    return files

def generate():
    p=plan();d=OUT/'prefix-native';(d/'obj').mkdir(parents=True,exist_ok=True);(d/'bin').mkdir(exist_ok=True)
    cpp=(ROOT/'crates/horizon-cache-prototype/native-attention/two_token.cpp').read_text()
    cpp=change(cpp,'DPLAN=320*MiB,DCEILING=384*MiB',f'DPLAN={p["component_plan"]},DCEILING=128*MiB')
    cpp=change(cpp,'\\"max_absolute\\":%.17g,\\"kv_bytes\\"', '\\"max_absolute\\":%.17g,\\"max_relative\\":%.17g,\\"rmse\\":%.17g,\\"kv_bytes\\"')
    cpp=change(cpp,'prefill_max,maximum,max_backend','prefill_max,maximum,primary_relative,std::sqrt(primary_squares/std::max<size_t>(1,compared)),max_backend')
    cpp=change(cpp,'\\"cancel_recovery\\":true}\\n','\\"cancel_recovery\\":true,')
    cpp=change(cpp,'DPLAN,DCEILING);return 0;', '''DPLAN,DCEILING);
 std::printf("\\\"synthetic_weights\\\":%s,\\\"source_sha256\\\":[",synthetic?"true":"false");for(size_t i=0;i<11;i++)std::printf("%s\\\"%s\\\"",i?",":"",hex(i<10?bank[i].digest:second.digest).c_str());std::printf("]}\\n");return 0;''')
    (d/'two_token_prefix.cpp').write_text(cpp)
    (d/'prefix-library.h').write_bytes((ROOT/'artifacts/v1_9_5d/prefix-native/prefix-library.h').read_bytes())
    (OUT/'adaptation.json').write_text(json.dumps({'pin':PIN,'original_cpp_sha256':digest(ROOT/'crates/horizon-cache-prototype/native-attention/two_token.cpp'),'new_cpp_sha256':digest(d/'two_token_prefix.cpp'),'math_modified':False,'changes':['prefix-only memory plan','additional error/hash reporting'],'component_plan':p['component_plan']},indent=2))

if __name__=='__main__':
    if not sys.argv[1:]:generate()
    elif sys.argv[1:]==['--preflight']:(OUT/'build-inputs.json').write_text(json.dumps(inputs(),indent=2))
    elif sys.argv[1:]==['--record']:
        f=inputs()
        if f!=json.loads((OUT/'build-inputs.json').read_text()):raise RuntimeError('Source changed during build')
        exe=OUT/'prefix-native/bin/horizon_two_token_prefix.exe';p=plan()
        (OUT/'native-build.json').write_text(json.dumps({'pin':PIN,'inputs':f,'exe_sha256':digest(exe),'exe_bytes':exe.stat().st_size,'component_plan':p['component_plan'],'ceiling':p['component_ceiling']},indent=2))
    else:raise RuntimeError('Fixed mode')
