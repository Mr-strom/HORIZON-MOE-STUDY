"""Fixed CPU synthetic two-token layer test. No URL, checkpoint or weight-file input."""
import contextlib
import hashlib
import json
import os
from pathlib import Path
import queue
import struct
import subprocess
import threading
import time
import tomllib

from prepare_v1_9_5d import ROOT, OUT, PLAN, CEILING, digest, records
from native_router_child import locked_file
from run_v1_9_5b_native import available_memory
from time_v1_9_5d import record, sample

DLLS = [('ggml-base.dll', '61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e', 827904),
        ('ggml-cpu-x64.dll', 'ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228', 935936)]
COMPONENTS_MIB = {'prefix_native_with_two_KV_owners': 80, 'suffix_source': 32,
                  'suffix_cache_including_pending': 32, 'sequential_suffix_arena': 64,
                  'opaque_suffix_workspace': 8, 'parent_wire_and_outputs': 16,
                  'retained_two_token_captures': 16, 'graph_metadata': 8,
                  'provider_lease_metadata': 4, 'safety_reserve': 60}


def bits(values):
    return [struct.unpack('<I', struct.pack('<f', v))[0] for v in values]


def ids_checked(ids):
    if len(ids) != 8 or len(set(ids)) != 8 or any(type(x) is not int or not 0 <= x < 64 for x in ids):
        raise ValueError('Invalid exact native route')
    return ids


def router_bytes():
    return b''.join(struct.pack('<f', ((i*11+e*17+3) % 89-44)/8192) for e in range(64) for i in range(2048))


def wire(report):
    ids = ids_checked(report['ids']); state = report['reference']
    x, residual = state['ffn_norm']['values'], state['ffn_inp']['values']
    if len(x) != 2048 or len(residual) != 2048:
        raise ValueError('Fixed owned activation shape')
    return b'HZNLAYC1' + struct.pack('<2048f', *x) + struct.pack('<2048f', *residual) + struct.pack('<8i', *ids) + router_bytes()


def validate_suffix(out, prefix):
    if not out['synthetic_weights'] or out['expert_ids'] != ids_checked(prefix['ids']):
        raise ValueError('Original route changed')
    expected_gate = bits(prefix['router']['ffn_moe_weights']['values'])
    expected_router = bits(prefix['router']['ffn_moe_logits']['values'] + prefix['router']['ffn_moe_probs']['values'])
    if out['gate_weight_bits'] != expected_gate or out['reference_router_bits'] != expected_router or out['candidate_router_bits'] != expected_router:
        raise ValueError('Native routing bits changed')
    if len(out['comparison']) != 7 or sum(c['count'] for c in out['comparison']) != 61440:
        raise ValueError('Complete FFN/residual stages missing')
    if not all(c['bit_exact'] and c['max_absolute_error'] == c['max_relative_error'] == c['rmse'] == 0 for c in out['comparison']):
        raise ValueError('First divergent native suffix stage')
    if out['peak_leases'] != 1024 or out['cache_peak'] != 32636928 or out['max_outstanding'] > 2 or out['outstanding_end'] or out['live_native_end']:
        raise ValueError('Lease/completion/budget mismatch')
    if out['cache_hits'] < 1024 or out['cache_misses'] != 1024 or len(out['synthetic_safety_tests']) != 7:
        raise ValueError('Warm/cold/safety evidence incomplete')


def memory_guard():
    if available_memory() < 3*1024*1048576:
        raise RuntimeError('Available RAM below3GiB; no native launch')


def suffix(prefix, label, stack, env):
    memory_guard(); exe = OUT/'worker/target/release/horizon-layer195d.exe'
    wr=json.loads((OUT/'worker-build.json').read_text())
    if digest(OUT/'worker/src/main.rs')!=wr['source_sha256']:raise RuntimeError('Worker source changed')
    locked_file(stack, exe, wr['exe_sha256'], wr['exe_bytes'])
    start = time.perf_counter(); stop = threading.Event(); fail = []; samples = []
    p = subprocess.Popen([str(exe), '--synthetic-preflight'], cwd=ROOT, env=env,
                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                         creationflags=0x08000000)
    def monitor():
        while not stop.wait(.25):
            samples.append(sample(p))
            if available_memory() < 1536*1048576: fail.append('RAM pressure'); p.kill(); return
    thread = threading.Thread(target=monitor, daemon=True); thread.start()
    try:
        raw, error = p.communicate(wire(prefix), timeout=30)
    except BaseException:
        p.kill(); p.communicate(); raise
    finally:
        stop.set(); thread.join(timeout=2)
    if fail or p.returncode or len(raw) > 8*1048576 or len(error) > 65536:
        (OUT/(label+'.failure.log')).write_bytes(error[:65536])
        raise RuntimeError(f'Fixed suffix failed: {p.returncode}; {error[:800]!r}')
    out = json.loads(raw); validate_suffix(out, prefix)
    (OUT/(label+'.json')).write_bytes(raw); (OUT/(label+'.stderr.log')).write_bytes(error)
    record({'phase': label, 'seconds': time.perf_counter()-start, 'exit_code': p.returncode,
            'scope': 'fixed owned synthetic suffix child inclusive; validation/JSON included',
            'process_samples': samples, 'reference_compute_ns': out['reference_metrics'][7],
            'candidate_compute_ns': out['candidate_metrics'][7], 'binding_inclusive_ns': out['binding_ns']})
    return out


def main():
    # 320MiB calculated specifically for this synthetic fixture; not a larger implicit grant.
    assert sum(COMPONENTS_MIB.values())*1048576 == PLAN <= CEILING
    if (OUT/'synthetic-result.json').exists(): raise RuntimeError('Preserve completed run; no automatic repeats')
    memory_guard(); current=records()
    if json.loads((OUT/'native/build.json').read_text())['inputs'] != current:
        raise RuntimeError('Compiled native source closure changed')
    rootlock=tomllib.loads((ROOT/'Cargo.lock').read_text())
    known={(p['name'],p['version'],p.get('checksum')) for p in rootlock['package']}
    local=tomllib.loads((OUT/'worker/Cargo.lock').read_text())
    if any((p['name'],p['version'],p.get('checksum')) not in known for p in local['package'] if p.get('source')):
        raise RuntimeError('Dependency mismatch')
    env=dict(os.environ); env['PATH']=str(ROOT/'runtimes/llama-b12015')+os.pathsep+env.get('PATH','')
    with contextlib.ExitStack() as stack:
        for name,h,n in DLLS:locked_file(stack,ROOT/'runtimes/llama-b12015'/name,h,n)
        for kind,key,name in [('native','dll','horizon_real_layer.dll'),('prefix-native','exe','horizon_two_token.exe')]:
            r=json.loads((OUT/kind/'build.json').read_text());locked_file(stack,OUT/kind/'bin'/name,r[key+'_sha256'],r[key+'_bytes'])
        exe=OUT/'prefix-native/bin/horizon_two_token.exe'; messages=queue.Queue(maxsize=8)
        start=time.perf_counter(); stderr_path=OUT/'prefix.stderr.log'; reports=[]; suffixes=[]
        with stderr_path.open('wb') as err:
            p=subprocess.Popen([str(exe),'--synthetic-two-token'],cwd=ROOT,env=env,stdin=subprocess.PIPE,
                               stdout=subprocess.PIPE,stderr=err,creationflags=0x08000000)
            watchdog_stop=threading.Event();watchdog_fail=[];prefix_samples=[]
            def watch():
                while not watchdog_stop.wait(.25):
                    prefix_samples.append(sample(p))
                    if time.perf_counter()-start>90 or available_memory()<1536*1048576:
                        watchdog_fail.append('owned lifetime deadline or RAM pressure');p.kill();return
            watchdog=threading.Thread(target=watch,daemon=True);watchdog.start()
            def read():
                try:
                    for _ in range(6):
                        line=p.stdout.readline(2*1048576+1)
                        if len(line)>2*1048576:raise RuntimeError('Native line bound')
                        if not line:break
                        messages.put(json.loads(line),timeout=1)
                except Exception as e:messages.put(e,timeout=1)
            reader=threading.Thread(target=read,daemon=True);reader.start()
            try:
                for token in range(2):
                    msg=messages.get(timeout=30)
                    if isinstance(msg,Exception):raise msg
                    if msg.get('kind')!='token' or msg['token_index']!=token:raise ValueError('Ordered token protocol')
                    (OUT/f'prefix-token{token}.json').write_text(json.dumps(msg))
                    out=suffix(msg,f'sequential-token{token}',stack,env);reports.append(msg);suffixes.append(out)
                    # Native token1 cannot start until token0's entire FFN/residual and fence passed.
                    p.stdin.write(f'DONE {token}\n'.encode());p.stdin.flush()
                prefill=[]
                for token in range(2):
                    msg=messages.get(timeout=30)
                    if isinstance(msg,Exception):raise msg
                    if msg.get('kind')!='prefill' or msg['token_index']!=token:raise ValueError('Prefill protocol')
                    out=suffix(msg,f'prefill-token{token}',stack,env);prefill.append(out)
                    if out['expert_ids']!=suffixes[token]['expert_ids'] or bits(out['reference_outputs'])!=bits(suffixes[token]['reference_outputs']):
                        raise ValueError(f'First full-layer prefill/sequence divergence token{token}')
                summary=messages.get(timeout=30)
                if isinstance(summary,Exception):raise summary
                if summary.get('kind')!='summary' or not summary['prefill_exact'] or summary['max_absolute'] or summary['live_engines'] or summary['live_sessions']:raise ValueError('Native KV/teardown summary')
                p.stdin.close();p.wait(timeout=5);reader.join(timeout=2)
                if p.returncode:raise RuntimeError(f'Native prefix exit {p.returncode}')
                if watchdog_fail:raise RuntimeError(watchdog_fail[0])
                if stderr_path.stat().st_size>65536:raise RuntimeError('Prefix stderr bound')
                record({'phase':'native_prefix_lifetime','seconds':time.perf_counter()-start,
                        'scope':'inclusive retained-KV child lifetime; includes waiting for suffix/parent, overlaps suffix timings',
                        'peak_working_set':summary['peak_working_set'],'private_sample':summary['private_sample'],
                        'process_samples':prefix_samples})
            finally:
                if p.poll() is None:p.kill();p.wait(timeout=5)
                watchdog_stop.set();watchdog.join(timeout=2)
        projection_hashes={}
        for out in suffixes:
            for ordinal,e in enumerate(out['expert_ids']):
                for role in range(3):
                    h=out['projection_sha256'][1+ordinal*3+role];key=(e,role)
                    if key in projection_hashes and projection_hashes[key]!=h:raise ValueError('Same original expert changed across tokens')
                    projection_hashes[key]=h
        result={'verdict':'SYNTHETIC COMPLETE-LAYER CONTINUITY PASS; REAL READS NOT AUTHORIZED',
                'network_requests':0,'checkpoint_weight_bytes':0,'token_ids_plan':[50279,50280],
                'synthetic_embeddings':'native get_rows of synthetic Q4_K matrix rows0/1; not real token embeddings',
                'native_prefix':summary,'ordered_ids':[r['ids'] for r in reports],
                'gate_bits':[r['gate_bits'] for r in reports],
                'dynamic_routes_differ':reports[0]['ids']!=reports[1]['ids'],
                'selected_union':sorted(set(reports[0]['ids']+reports[1]['ids'])),
                'suffix_stage_comparisons':28,'suffix_finite_values':245760,
                'full_output_prefill_vs_sequential_bit_exact':True,
                'cache_peak':max(s['cache_peak']for s in suffixes),'peak_leases':1024,
                'component_plan':PLAN,'ceiling':CEILING,'components_mib':COMPONENTS_MIB,
                'expert_cache_lifetime':'per-token provider, reconstructed; warm replay tested per token, no claimed cross-token expert-cache residency',
                'kv_lifetime':'persistent native reference/candidate KV from token0 through parent completion ACK then token1',
                'max_absolute':0,'max_relative':0,'rmse':0}
        (OUT/'synthetic-result.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2))


if __name__=='__main__':main()
