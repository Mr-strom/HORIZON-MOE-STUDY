"""Hash the preserved source closure and new adapter before/after isolated compilation."""
import hashlib
import json
import sys
from prepare_v1_9_5b_native import ROOT, OUT, PIN
from record_v1_9_5a_native import inputs


def records():
    old=json.loads((ROOT/'artifacts/v1_9_5a/native/native-build.json').read_text())
    r=inputs()
    if r!=old['inputs']:raise RuntimeError('Preserved native closure changed')
    for p in [OUT/'native-router-prefix.h',OUT/'router-source-receipt.json',
              ROOT/'crates/horizon-cache-prototype/native-attention/prefix_adapter.cpp',
              ROOT/'scripts/build-v1_9_5b-prefix.cmd']:
        r[str(p.relative_to(ROOT))]=hashlib.sha256(p.read_bytes()).hexdigest()
    return r


if __name__=='__main__':
    r=records()
    if sys.argv[1:]==['--preflight']:
        (OUT/'build-inputs.json').write_text(json.dumps({'pin':PIN,'inputs':r},indent=2))
    elif not sys.argv[1:]:
        old=json.loads((OUT/'build-inputs.json').read_text())
        if old['inputs']!=r:raise RuntimeError('Input changed during build')
        exe=OUT/'native/bin/horizon_prefix_adapter.exe'
        (OUT/'native-build.json').write_text(json.dumps({**old,'exe_sha256':hashlib.sha256(exe.read_bytes()).hexdigest(),'exe_bytes':exe.stat().st_size,'cpu_only':True,'production_changed':False},indent=2))
    else:raise RuntimeError('Fixed recording modes')
