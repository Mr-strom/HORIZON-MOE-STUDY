import json,sys
from plan_v1_9_5c_layer import ROOT,OUT,digest

if __name__=='__main__':
    b=json.loads((ROOT/'artifacts/v1_9_5b/native-build.json').read_text());r=dict(b['inputs'])
    for name,h in r.items():
        if digest(ROOT/name)!=h:raise RuntimeError('Verified prefix closure changed')
    for p in (OUT/'prefix_for_layer.cpp',ROOT/'scripts/build-v1_9_5c-prefix.cmd'):r[str(p.relative_to(ROOT))]=digest(p)
    target=OUT/'prefix-native';target.mkdir(exist_ok=True)
    if sys.argv[1:]==['--preflight']:(target/'inputs.json').write_text(json.dumps(r,indent=2))
    elif not sys.argv[1:]:
        if json.loads((target/'inputs.json').read_text())!=r:raise RuntimeError('Build inputs changed')
        exe=target/'bin/horizon_layer_prefix.exe'
        (target/'build.json').write_text(json.dumps({'inputs':r,'exe_sha256':digest(exe),'exe_bytes':exe.stat().st_size,'synthetic_quarantine_label':True},indent=2))
    else:raise RuntimeError('Fixed mode')
