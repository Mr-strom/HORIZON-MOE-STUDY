"""Fixed native two-token prefix child; inputs stay in RAM. No network API."""
import contextlib,json,os,struct,subprocess,threading,time,hashlib
from plan_v1_9_5e import ROOT,OUT,plan,digest
from native_router_child import locked_file
from run_v1_9_5b_native import available_memory
from time_v1_9_5e import record

DLLS=[('ggml-base.dll','61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e',827904),('ggml-cpu-x64.dll','ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228',935936)]

def bits(values):return [None if v is None else struct.pack('<f',v)for v in values]

def wire(q,p):
    if len(q)!=p['body_cap']:raise ValueError('Exact quarantine length')
    out=bytearray(b'HZNTWOD1HZNPFXB1');at=0
    for i,s in enumerate(p['ranges']):
        b=memoryview(q)[at:at+s['bytes']];out+=struct.pack('<II',i,s['bytes'])+hashlib.sha256(b).digest();out+=b;at+=s['bytes']
    if len(out)!=11078344:raise ValueError('Fixed two-row framing')
    return out

def check_report(rows,synthetic,p):
    if len(rows)!=5 or [r.get('kind')for r in rows]!=['token','token','prefill','prefill','summary']:raise ValueError('Fixed native report inventory')
    a,b,pf0,pf1,s=rows
    if s['synthetic_weights']!=synthetic or s['component_plan']!=p['component_plan']or s['ceiling']!=p['component_ceiling']:raise ValueError('Native mode/memory mismatch')
    if any(s[k]!=0 for k in('max_absolute','max_relative','rmse','live_engines','live_sessions'))or not s['cancel_recovery']or s['kv_bytes']!=2097152:raise ValueError('Native parity/lifetime failure')
    for t,r,pf in[(0,a,pf0),(1,b,pf1)]:
        if r['synthetic_weights']!=synthetic or r['token_index']!=t or r['token_id_plan']!=50279+t or r['position']!=t:raise ValueError('Token identity/position')
        ids=r['ids']
        if len(ids)!=8 or len(set(ids))!=8 or any(type(i)is not int or not 0<=i<64 for i in ids):raise ValueError('Invalid native original IDs')
        gate=bits(r['router']['ffn_moe_weights']['values'])
        if gate!=[struct.pack('<I',x)for x in r['gate_bits']]:raise ValueError('Gate bits')
        if pf['ids']!=ids or bits(pf['router']['ffn_moe_weights']['values'])!=gate:raise ValueError('Prefill native routing differs; no expert plan')
        if len(r['router']['ffn_moe_logits']['values'])!=64 or len(r['router']['ffn_moe_probs']['values'])!=64 or r['kv_bytes']!=2097152:raise ValueError('Missing router/KV evidence')
    if bits(a['kv'])!=bits(b['kv'][:len(a['kv'])]):raise ValueError('Token0 KV changed')
    if len(s['source_sha256'])!=11 or s['position1_rotation_delta']<=0 or s['minimum_prior_probability']<=0:raise ValueError('Incomplete source/position1 KV evidence')
    if not synthetic:
        old=json.loads((ROOT/'artifacts/v1_9_5c/gate-b-live/complete-prefix.json').read_text())
        joined={**a['reference'],**a['router']}
        if joined.keys()!=old['reference_stages'].keys():raise ValueError('C token0 inventory')
        for name,t in joined.items():
            u=old['reference_stages'][name]
            if t['dims']!=u['dims']or bits(t['values'])!=bits(u['values']):raise ValueError('First C token0 divergence: '+name)
        if a['ids']!=old['expert_ids']or a['gate_bits']!=old['gate_weight_bits']:raise ValueError('C token0 routing divergence')
    return {'original_ids':[a['ids'],b['ids']],'gate_bits':[a['gate_bits'],b['gate_bits']],
            'union':sorted(set(a['ids']+b['ids'])),'native_summary':s,'expert_reads':0,'full_layer_executed':False}

def run(q=None,synthetic=False,cancel=None):
    p=plan();flag=cancel or threading.Event()
    if flag.is_set()or available_memory()<p['minimum_available']:raise RuntimeError('Cancel/available RAM before launch')
    if q is None and not synthetic:raise ValueError('Learned quarantine unavailable')
    env=dict(os.environ);env['PATH']=str(ROOT/'runtimes/llama-b12015')+os.pathsep+env.get('PATH','')
    mode='--synthetic-two-token'if q is None else '--synthetic-quarantine-two-token'if synthetic else '--quarantine-two-token'
    payload=bytearray()if q is None else wire(q,p);payload+=b'DONE 0\nDONE 1\n'  # Prefix-only discovery: no FFNs run in E.
    b=json.loads((OUT/'native-build.json').read_text());exe=OUT/'prefix-native/bin/horizon_two_token_prefix.exe'
    with contextlib.ExitStack()as stack:
        for n,h,size in DLLS:locked_file(stack,ROOT/'runtimes/llama-b12015'/n,h,size)
        locked_file(stack,exe,b['exe_sha256'],b['exe_bytes'])
        proc=subprocess.Popen([str(exe),mode],cwd=ROOT,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,creationflags=0x08000000)
        stop=threading.Event();failure=[]
        def monitor():
            while not stop.wait(.25):
                if flag.is_set()or available_memory()<p['stop_available']:failure.append('cancel/pressure');proc.kill();return
        thread=threading.Thread(target=monitor,daemon=True);thread.start();start=time.perf_counter()
        try:stdout,stderr=proc.communicate(payload,timeout=30)
        except BaseException:proc.kill();proc.communicate();raise
        finally:stop.set();thread.join(timeout=2)
    if failure or flag.is_set():raise RuntimeError('Stopped child; late result suppressed')
    if proc.returncode or len(stdout)>4*1048576 or len(stderr)>65536:raise RuntimeError(f'Prefix child failed/bound: {proc.returncode}; '+stderr[:1000].decode(errors='replace'))
    rows=[json.loads(line)for line in stdout.splitlines()];summary=check_report(rows,synthetic,p)
    if q is not None:
        at=0
        for s,h in zip(p['ranges'],summary['native_summary']['source_sha256']):
            if hashlib.sha256(memoryview(q)[at:at+s['bytes']]).hexdigest()!=h:raise ValueError('Quarantine/native hash mismatch')
            at+=s['bytes']
    return rows,summary,stdout,stderr,time.perf_counter()-start

def synthetic_preflight():
    first,summary,raw,err,elapsed=run(synthetic=True)
    (OUT/'synthetic-native.jsonl').write_bytes(raw);(OUT/'synthetic-native.stderr.log').write_bytes(err)
    record({'phase':'native-synthetic','seconds':elapsed,'scope':'native child quantization, prefix reference/candidate, prefill, cancellation/recovery'})
    from native_v1_9_5c import synthetic_prefix_bytes
    q,offsets=synthetic_prefix_bytes();q+=q[offsets[1]+1152:offsets[1]+2304]
    rows,result,raw,err,elapsed=run(q,True)
    if result['original_ids']!=summary['original_ids']or result['gate_bits']!=summary['gate_bits']:raise ValueError('Native/quarantine route mismatch')
    for a,b in zip(rows[:2],first[:2]):
        for group in('reference','router'):
            for name,t in a[group].items():
                if bits(t['values'])!=bits(b[group][name]['values']):raise ValueError('Quarantine first differing stage '+name)
    (OUT/'synthetic-quarantine.jsonl').write_bytes(raw);(OUT/'synthetic-quarantine.stderr.log').write_bytes(err)
    record({'phase':'native-quarantine-synthetic','seconds':elapsed,'scope':'exact eleven-range wire, synthetic bytes; no network'})
    ready={'synthetic_prefix_passed':True,'quarantine_passed':True,'component_plan':plan()['component_plan'],
           'ceiling':plan()['component_ceiling'],'new_real_weight_bytes':0,'network_requests':0,
           'synthetic_route_only':result['original_ids'],'native_summary':result['native_summary']}
    (OUT/'synthetic-ready.json').write_text(json.dumps(ready,indent=2));print(json.dumps(ready,indent=2))

if __name__=='__main__':synthetic_preflight()
