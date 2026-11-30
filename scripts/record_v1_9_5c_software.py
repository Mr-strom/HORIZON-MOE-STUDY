"""Bind compiled native/Rust sources, safety preflight and exact approved scope offline."""
import json,sys,tomllib
from pathlib import Path
from plan_v1_9_5c_layer import ROOT,OUT,preflight,digest
from record_v1_9_5c_worker import inputs as native_inputs
from run_approved_v1_9_5c import scope


def main():
    p=preflight();n=json.loads((OUT/'native/build.json').read_text())
    if native_inputs()!=n['inputs']:raise RuntimeError('Native closure differs from compiled receipt')
    b=json.loads((OUT/'prefix-native/build.json').read_text())
    for name,h in b['inputs'].items():
        if digest(ROOT/name)!=h:raise RuntimeError('Prefix compiled input changed')
    exe=OUT/'prefix-native/bin/horizon_layer_prefix.exe'
    if digest(exe)!=b['exe_sha256']:raise RuntimeError('Prefix executable changed')
    adapter=json.loads((OUT/'adapter-source-receipt.json').read_text())
    if digest(OUT/'worker/src/main.rs')!=adapter['generated_rust_sha256']or digest(OUT/'native/real_layer.cpp')!=adapter['generated_cpp_sha256']:raise RuntimeError('Generated adapter changed after receipt')
    manifest=tomllib.loads((OUT/'worker/Cargo.toml').read_text())
    profile=manifest['profile']['release']
    if profile!={'opt-level':2,'debug-assertions':True,'overflow-checks':True,'panic':'unwind'}:raise RuntimeError('Worker safety/profile changed')
    rootlock=tomllib.loads((ROOT/'Cargo.lock').read_text());workerlock=tomllib.loads((OUT/'worker/Cargo.lock').read_text())
    known={(x['name'],x['version'],x.get('checksum'))for x in rootlock['package']}
    if any((x['name'],x['version'],x.get('checksum'))not in known for x in workerlock['package']if x.get('source')):raise RuntimeError('New dependency/version not authorized')
    worker=OUT/'worker/target/release/horizon-layer195c.exe'
    wr={'exe_sha256':digest(worker),'exe_bytes':worker.stat().st_size,'rust_source_sha256':adapter['generated_rust_sha256'],'profile':profile,'cpu_only':True}
    (OUT/'worker-build.json').write_text(json.dumps(wr,indent=2))
    if sys.argv[1:]==['--worker-only']:
        print('Pinned worker record; complete gate remains disabled until final synthetic tests');return
    if sys.argv[1:]:raise RuntimeError('Fixed recording modes')
    s=json.loads((OUT/'synthetic-ready-final.json').read_text())
    if not s['synthetic_complete_layer_passed']or s['native_safety_failures_rejected']!=7 or s['leases']!=1024 or s['max_absolute']!=0:raise RuntimeError('Missing full final synthetic evidence')
    files=dict(n['inputs']);files.update(b['inputs'])
    paths=[worker,exe,OUT/'native/bin/horizon_real_layer.dll',OUT/'worker-build.json',OUT/'native/build.json',OUT/'prefix-native/build.json',OUT/'worker/Cargo.toml',OUT/'worker/Cargo.lock',OUT/'worker/src/main.rs',OUT/'layer_transfer.py',OUT/'adapter-source-receipt.json',OUT/'synthetic-ready-final.json',ROOT/'artifacts/v1_9_5b/native-build.json',ROOT/'artifacts/v1_9_5b/native/bin/horizon_prefix_adapter.exe',ROOT/'crates/horizon-cache-prototype/Cargo.toml',ROOT/'crates/horizon-cache-prototype/src/lib.rs',ROOT/'crates/horizon-cache-prototype/src/timing.rs',ROOT/'crates/horizon-cache-prototype/fixtures/olmoe-e26cdcd-metadata.json',ROOT/'artifacts/v1_9_5b/gate-a-live/native.stdout.json',ROOT/'artifacts/v1_9_5b/gate-a-live/result.json',ROOT/'artifacts/v1_9_5b/gate-a-live/gate-b-proposal.json']
    paths.extend((ROOT/'scripts').glob('*v1_9_5c*'))
    paths.extend(ROOT/'scripts'/name for name in ['horizon_source_journal.py','olmoe_metadata_reader.py','run_v1_9_5b_native.py','prefix_v1_9_5b_plan.py','plan_v1_9_5_layer.py','native_router_child.py'])
    paths.extend(ROOT/'runtimes/llama-b12015'/name for name in ['ggml-base.dll','ggml-cpu-x64.dll'])
    for path in paths:
        if path.is_file():files[str(path.relative_to(ROOT))]=digest(path)
    ready={**s,'scope_sha256':scope(p),'software_hashes':files,'worker_exe_sha256':wr['exe_sha256'],'native_dll_sha256':n['dll_sha256'],'new_network_requests':0}
    (OUT/'complete-software-ready.json').write_text(json.dumps(ready,indent=2));print(json.dumps({k:v for k,v in ready.items()if k!='software_hashes'},indent=2))


if __name__=='__main__':main()
