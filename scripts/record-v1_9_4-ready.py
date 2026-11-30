"""Offline proof of completed synthetic software preflight, before any Gate B read."""
import hashlib,json
from real_moe_plan import ROOT,PLAN,CEILING,preflight_b
preflight_b();base=ROOT/'artifacts/v1_9_4';report=json.loads((base/'moe-synthetic-preflight.json').read_text())
if (not report['synthetic_weights'] or not all(v['bit_exact'] for v in report['comparison']) or report['cache_peak']!=32636928 or report['max_outstanding']>2 or report['peak_leases']!=1024 or report['live_native_end']!=0 or report['outstanding_end']!=0 or len(report['synthetic_safety_tests'])!=7 or not all(v['rejected'] for v in report['synthetic_safety_tests']) or report['named_plan']!=PLAN or report['named_ceiling']!=CEILING):raise RuntimeError('Synthetic preflight not complete')
result={'exe_sha256':hashlib.sha256((ROOT/'target/debug/real_moe.exe').read_bytes()).hexdigest(),
        'native_sha256':hashlib.sha256((base/'moe-native/bin/horizon_real_moe.dll').read_bytes()).hexdigest(),
        'synthetic_report_sha256':hashlib.sha256((base/'moe-synthetic-preflight.json').read_bytes()).hexdigest(),
        'named_plan':PLAN,'named_ceiling':CEILING,'no_gate_b_requests_yet':True}
(base/'moe-software-ready.json').write_text(json.dumps(result,indent=2));print(json.dumps(result))
