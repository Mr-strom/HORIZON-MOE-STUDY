"""Offline source/dependency/profile/executable receipt for the isolated synthetic worker."""
import json
import tomllib
from plan_v1_9_5f import ROOT, OUT, digest

def main():
    w=OUT/'worker';a=json.loads((OUT/'adaptation.json').read_text())
    if digest(w/'src/main.rs')!=a['new_rust']:raise RuntimeError('Generated worker source changed')
    profile=tomllib.loads((w/'Cargo.toml').read_text())['profile']['release']
    if profile!={'opt-level':2,'debug-assertions':True,'overflow-checks':True,'panic':'unwind'}:raise RuntimeError('Safety build options changed')
    known={(p['name'],p['version'],p.get('checksum'))for p in tomllib.loads((ROOT/'Cargo.lock').read_text())['package']}
    for p in tomllib.loads((w/'Cargo.lock').read_text())['package']:
        if p.get('source')and(p['name'],p['version'],p.get('checksum'))not in known:raise RuntimeError('Unapproved dependency')
    exe=w/'target/release/horizon-layer195f.exe'
    receipt={'exe_sha256':digest(exe),'exe_bytes':exe.stat().st_size,'source_sha256':a['new_rust'],
             'manifest_sha256':digest(w/'Cargo.toml'),'lock_sha256':digest(w/'Cargo.lock'),
             'profile':profile,'network_enabled':False,'synthetic_only':False, 'live_launch_requires_fresh_Gate_B_approval':True}
    (OUT/'worker-build.json').write_text(json.dumps(receipt,indent=2));print(json.dumps(receipt,indent=2))

if __name__=='__main__':main()
