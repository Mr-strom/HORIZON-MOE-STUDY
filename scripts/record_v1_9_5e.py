"""Freeze exact compiled native software and preflight evidence before approval."""
import json
from plan_v1_9_5e import ROOT,OUT,plan,scope,digest
from prepare_v1_9_5e import inputs
from native_v1_9_5e import DLLS

if __name__=='__main__':
    p=plan();b=json.loads((OUT/'native-build.json').read_text());r=json.loads((OUT/'synthetic-ready.json').read_text())
    if inputs()!=b['inputs']or not r['quarantine_passed']or r['ceiling']!=p['component_ceiling']:raise RuntimeError('Software gate mismatch')
    files=dict(b['inputs'])
    for f in list((ROOT/'scripts').glob('*v1_9_5e*.py'))+[ROOT/'scripts/build-v1_9_5e.cmd',OUT/'native-build.json',OUT/'gate-a-plan.json',OUT/'synthetic-ready.json',OUT/'prefix-native/bin/horizon_two_token_prefix.exe',ROOT/'scripts/horizon_source_journal.py',ROOT/'scripts/olmoe_metadata_reader.py',ROOT/'artifacts/v1_8_3-real-metadata-recovery/descriptors.json',ROOT/'artifacts/v1_9_5c/gate-b-live/complete-prefix.json']:
        files[str(f.relative_to(ROOT))]=digest(f)
    for name,h,size in DLLS:
        f=ROOT/'runtimes/llama-b12015'/name
        if f.stat().st_size!=size or digest(f)!=h:raise RuntimeError('CPU runtime changed')
        files[str(f.relative_to(ROOT))]=h
    (OUT/'software-ready.json').write_text(json.dumps({'synthetic_quarantine_passed':True,'scope_sha256':scope(p),
        'software_hashes':files,'network_requests':0,'Gate_B_enabled':False},indent=2));print(scope(p))
