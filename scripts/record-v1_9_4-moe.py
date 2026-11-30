"""New MoE target only. Verify prior source unchanged and bind Gate A trace."""
import hashlib,json,sys
from real_moe_plan import ROOT,preflight_b

p=preflight_b();old=json.loads((ROOT/"artifacts/v1_9_3r/native/native-build.json").read_text())
for name,h in old['compiled_input_sha256'].items():
    if hashlib.sha256((ROOT/name).read_bytes()).hexdigest()!=h:raise RuntimeError('Prior source changed')
if hashlib.sha256((ROOT/'artifacts/v1_9_3r/native/source/src/llama-graph.h').read_bytes()).hexdigest()!=old['compiled_header_sha256']:raise RuntimeError('Prior header changed')
out=ROOT/'artifacts/v1_9_4/moe-native'
if sys.argv[1:]==['--preflight']:
    header='#pragma once\n#include <cstdint>\n'
    for typ,name,values in [('int32_t','REAL_IDS',p['expected_ids']),('uint32_t','REAL_GATE_BITS',p['expected_gate_weight_bits']),('uint32_t','REAL_LOGIT_BITS',p['expected_logit_bits'])]:
        header+=f'constexpr {typ} {name}[{len(values)}]={{'+','.join(map(str,values))+'};\n'
    (out/'real-route.h').write_text(header)
    print('Verified pin and Gate A trace; new target only')
elif not sys.argv[1:]:
    dll=out/'bin/horizon_real_moe.dll'
    source=ROOT/'crates/horizon-cache-prototype/native-router/real_moe.cpp'
    if dll.stat().st_mtime_ns<source.stat().st_mtime_ns:raise RuntimeError('Stale target')
    info={'revision':old['revision'],'dll_sha256':hashlib.sha256(dll.read_bytes()).hexdigest(),'dll_bytes':dll.stat().st_size,
          'source_sha256':hashlib.sha256(source.read_bytes()).hexdigest(),'gate_a_trace_sha256':p['gate_a_trace_sha256'],
          'named_plan':p['named_component_plan'],'named_ceiling':p['named_component_ceiling']}
    (out/'build.json').write_text(json.dumps(info,indent=2));print(json.dumps(info))
else:raise RuntimeError('Fixed build arguments')
