"""Freeze the actual native/software gate; never authorizes or initiates retrieval."""
import json
from plan_v1_9_5f import ROOT,OUT,plan,scope,digest
from prepare_v1_9_5f import inputs
from native_v1_9_5e import DLLS

def main():
    p=plan();n=json.loads((OUT/'native/build.json').read_text());w=json.loads((OUT/'worker-build.json').read_text());s=json.loads((OUT/'synthetic-ready.json').read_text())
    if inputs()!=n['inputs']or not s['synthetic_weights']or s['primary_comparisons']!=52 or s['primary_finite_values']!=192787 or not s['full_prefill_sequence_exact']:raise RuntimeError('Complete native software gate missing')
    if s['component_plan']!=p['component_plan']or s['component_ceiling']!=p['component_ceiling']:raise RuntimeError('Allocation plan mismatch')
    if s.get('executed_driver_sha256')!=digest(ROOT/'scripts/native_v1_9_5f.py')or s.get('executed_native_sha256')!=n['dll_sha256']or s.get('executed_worker_sha256')!=w['exe_sha256']:raise RuntimeError('Native preflight differs from frozen software')
    if digest(OUT/'worker/src/main.rs')!=w['source_sha256']or digest(OUT/'worker/target/release/horizon-layer195f.exe')!=w['exe_sha256']:raise RuntimeError('Worker changed')
    files=dict(n['inputs']);prefix=json.loads((ROOT/'artifacts/v1_9_5e/native-build.json').read_text());files.update(prefix['inputs'])
    for f in list(ROOT.joinpath('scripts').glob('*v1_9_5f*.py'))+[ROOT/'scripts/build-v1_9_5f.cmd',OUT/'native/build.json',OUT/'worker-build.json',OUT/'native/bin/horizon_real_layer.dll',OUT/'worker/target/release/horizon-layer195f.exe',OUT/'worker/src/main.rs',OUT/'worker/Cargo.toml',OUT/'worker/Cargo.lock',OUT/'gate-b-plan.json',OUT/'synthetic-ready.json',ROOT/'artifacts/v1_9_5e/native-build.json',ROOT/'artifacts/v1_9_5e/prefix-native/bin/horizon_two_token_prefix.exe',ROOT/'artifacts/v1_9_5e/gate-a-live/native.jsonl',ROOT/'artifacts/v1_9_5e/gate-a-live/result.json',ROOT/'scripts/horizon_source_journal.py',ROOT/'scripts/olmoe_metadata_reader.py',ROOT/'scripts/native_v1_9_5e.py',ROOT/'scripts/plan_v1_9_5e.py',ROOT/'artifacts/v1_8_3-real-metadata-recovery/descriptors.json']:
        files[str(f.relative_to(ROOT))]=digest(f)
    for name,h,size in DLLS:
        f=ROOT/'runtimes/llama-b12015'/name
        if f.stat().st_size!=size or digest(f)!=h:raise RuntimeError('CPU runtime changed')
        files[str(f.relative_to(ROOT))]=h
    (OUT/'software-ready.json').write_text(json.dumps({'focused_native_passed':True,'scope_sha256':scope(p),
        'software_hashes':files,'network_requests':0,'real_weight_bytes':0,'gate_b_authorized':False},indent=2),encoding='utf-8')
    print(scope(p))

if __name__=='__main__':main()
