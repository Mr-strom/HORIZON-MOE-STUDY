"""Focused staged two-token layer software gate. CLI is synthetic only; no networking."""
import contextlib,ctypes,hashlib,json,os,queue,struct,subprocess,threading,time
from plan_v1_9_5f import ROOT,OUT,plan,PLAN,CEILING,digest
from native_v1_9_5e import DLLS,wire as prefix_wire,bits as float_bits
from native_router_child import locked_file
from run_v1_9_5b_native import available_memory
from time_v1_9_5f import record,sample

def u32(v):return [struct.unpack('<I',struct.pack('<f',x))[0]for x in v]

def checked_token(row,token,synthetic):
    if row.get('kind')not in('token','prefill')or row['token_index']!=token:raise ValueError('Native token order')
    ids=row['ids']
    if len(ids)!=8 or len(set(ids))!=8 or any(type(e)is not int or not 0<=e<64 for e in ids):raise ValueError('Original native ID bounds')
    if row['kind']=='token'and(row['token_id_plan']!=50279+token or row['position']!=token or row['synthetic_weights']!=synthetic):raise ValueError('Token/model/position identity')
    if not synthetic:
        old_rows=[json.loads(x)for x in(ROOT/'artifacts/v1_9_5e/gate-a-live/native.jsonl').read_text(encoding='utf-8').splitlines()]
        old=old_rows[token if row['kind']=='token'else token+2]
        if ids!=old['ids']:raise ValueError('Real route differs; no alternative expert read')
        for name in('reference','router'):
            if row[name].keys()!=old[name].keys():raise ValueError('Native stage inventory')
            for key,c in row[name].items():
                if c['dims']!=old[name][key]['dims']or float_bits(c['values'])!=float_bits(old[name][key]['values']):raise ValueError('First E stage divergence '+key)
        if row['kind']=='token'and(float_bits(row['kv'])!=float_bits(old['kv'])or row['gate_bits']!=old['gate_bits']):raise ValueError('E KV/gate identity mismatch')
    return ids

def offsets(p):
    at=0;result={}
    for s in p['ranges']:result[s['index']]=(at,s['bytes']);at+=s['bytes']
    if at!=p['body_cap']:raise ValueError('Source reservation sum')
    return result

def header(row):
    x=row['reference']['ffn_norm']['values'];r=row['reference']['ffn_inp']['values']
    if len(x)!=2048 or len(r)!=2048:raise ValueError('Owned handoff dimensions')
    gate=u32(row['router']['ffn_moe_weights']['values']);route=u32(row['router']['ffn_moe_logits']['values']+row['router']['ffn_moe_probs']['values'])
    return bytearray(b'HZNLAYF1'+struct.pack('<2048f',*x)+struct.pack('<2048f',*r)+struct.pack('<8i',*row['ids'])+struct.pack('<8I',*gate)+struct.pack('<128I',*route))

def selected_payload(q,row,hashes):
    p=plan();loc=offsets(p);wire=header(row);expected=[]
    router=p['ranges'][8];at,n=loc[8];part=memoryview(q)[at:at+n]
    expected.append(hashlib.sha256(part).digest());wire+=part
    lookup={(s['expert'],s['projection']):s for s in p['ranges'][11:]}
    for e in row['ids']:
        for role in('gate','up','down'):
            s=lookup.get((e,role))
            if not s or s['layer']!=0:raise ValueError('Selected source absent from approved union')
            at,n=loc[s['index']];part=memoryview(q)[at:at+n];h=hashlib.sha256(part).digest()
            if h.hex()!=hashes[s['index']]:raise ValueError('Verified union source mutated')
            expected.append(h);wire+=part
    if expected[0].hex()!=hashes[8]:raise ValueError('Router source mutated')
    for h in expected:wire+=h
    if len(wire)!=33178984:raise ValueError('Fixed selected wire bound')
    return wire,[h.hex()for h in expected]

def synthetic_payload(row,quarantine):
    # Same deterministic bytes as the preserved native synthetic quantizer fixture.
    wire=header(row);router=bytearray(524288)
    for e in range(64):
        for i in range(2048):struct.pack_into('<f',router,(e*2048+i)*4,((i*11+e*17+3)%89-44)/8192)
    wire+=router;hashes=[hashlib.sha256(router).digest()]
    if not quarantine:return wire,None
    with contextlib.ExitStack()as stack:
        name,h,n=DLLS[0];dll=ROOT/'runtimes/llama-b12015'/name;locked_file(stack,dll,h,n)
        native=ctypes.WinDLL(str(dll),winmode=0x1100)
        funcs=[native.quantize_row_q4_K_ref,native.quantize_row_q6_K_ref]
        for f in funcs:f.argtypes=[ctypes.c_void_p,ctypes.c_void_p,ctypes.c_int64];f.restype=None
        for e in row['ids']:
            for role,length in enumerate((1179648,1179648,1720320)):
                values=(ctypes.c_float*256)(*[((i*7+e*13+role*17)%41-20)/1024 for i in range(256)])
                aligned=(ctypes.c_uint64*27)();funcs[role==2](values,aligned,256);size=210 if role==2 else 144
                block=ctypes.string_at(aligned,size);part=block*(length//size)
                hashes.append(hashlib.sha256(part).digest());wire+=part
    for h in hashes:wire+=h
    if len(wire)!=33178984:raise ValueError('Synthetic quarantine wire bound')
    return wire,[h.hex()for h in hashes]

def suffix(row,token,synthetic,q,hashes,label,stack,env,cancel):
    checked_token(row,token,synthetic)
    if cancel.is_set()or available_memory()<3*1024*1048576:raise RuntimeError('Cancelled/RAM below3GiB before suffix')
    quarantine=synthetic and row['kind']=='token'
    materialize_start=time.perf_counter()
    payload,expected=synthetic_payload(row,quarantine)if synthetic else selected_payload(q,row,hashes)
    record({'phase':label+'-materialization','seconds':time.perf_counter()-materialize_start,
            'scope':'source hashing/selection, wire copies; synthetic includes native quantizer when used'})
    mode=['--quarantine-preflight']if quarantine else['--synthetic-preflight']if synthetic else[]
    wr=json.loads((OUT/'worker-build.json').read_text());exe=OUT/'worker/target/release/horizon-layer195f.exe'
    locked_file(stack,exe,wr['exe_sha256'],wr['exe_bytes']);nb=json.loads((OUT/'native/build.json').read_text())
    locked_file(stack,OUT/'native/bin/horizon_real_layer.dll',nb['dll_sha256'],nb['dll_bytes'])
    proc=subprocess.Popen([str(exe),*mode],cwd=ROOT,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,creationflags=0x08000000)
    start=time.perf_counter();stop=threading.Event();failure=[];samples=[]
    def monitor():
        while not stop.wait(.25):
            samples.append(sample(proc))
            if cancel.is_set()or available_memory()<1536*1048576:failure.append('cancel/pressure');proc.kill();return
    t=threading.Thread(target=monitor,daemon=True);t.start()
    try:raw,err=proc.communicate(payload,timeout=30)
    except BaseException:proc.kill();proc.communicate();raise
    finally:stop.set();t.join(timeout=2)
    del payload
    if proc.returncode or failure or cancel.is_set()or len(raw)>8*1048576 or len(err)>65536:
        (OUT/(label+'.failure.log')).write_bytes(err[:65536]);raise RuntimeError(f'Owned suffix failed {proc.returncode}: {err[:500]!r}')
    out=json.loads(raw)
    if out['synthetic_weights']!=synthetic or out['expert_ids']!=row['ids']or out['gate_weight_bits']!=u32(row['router']['ffn_moe_weights']['values']):raise ValueError('Original routing changed')
    route=u32(row['router']['ffn_moe_logits']['values']+row['router']['ffn_moe_probs']['values'])
    if out['reference_router_bits']!=route or out['candidate_router_bits']!=route:raise ValueError('Native routing bit mismatch')
    if expected is not None and out['projection_sha256']!=expected:raise ValueError('Transport/cache/native source mismatch')
    if len(out['comparison'])!=7 or sum(x['count']for x in out['comparison'])!=61440 or not all(x['bit_exact']and x['max_absolute_error']==x['max_relative_error']==x['rmse']==0 for x in out['comparison']):raise ValueError('First suffix stage divergence')
    if out['peak_leases']!=1024 or out['cache_peak']!=32636928 or out['max_outstanding']>2 or out['outstanding_end']or out['live_native_end']:raise ValueError('Lease/budget/fence mismatch')
    if synthetic and len(out['synthetic_safety_tests'])!=9:raise ValueError('Nine focused fault cases incomplete')
    if not synthetic and(out['warm_metrics']is not None or out['cache_hits']!=0 or out['cache_misses']!=1024):raise ValueError('Unexpected learned warm replay/cache totals')
    reference=struct.pack('<61440f',*out['reference_outputs'])
    data_dir=OUT/('synthetic-live'if synthetic else'gate-b-compute')
    if row['kind']=='token':
        (data_dir/f'{label}.json').write_bytes(raw)
    else:
        # Preserve primary full traces; bound extra prefill reports to summaries/final bits.
        (data_dir/f'{label}.json').write_text(json.dumps({k:v for k,v in out.items()if k not in('reference_outputs','candidate_outputs')},indent=2),encoding='utf-8')
    (data_dir/f'{label}.stderr.log').write_bytes(err)
    summary={k:v for k,v in out.items()if k not in('reference_outputs','candidate_outputs')}
    record({'phase':label,'seconds':time.perf_counter()-start,'native_reference_compute_ns':out['reference_metrics'][7],
        'native_candidate_compute_ns':out['candidate_metrics'][7],'binding_ns':out['binding_ns'],
        'scope':'one owned suffix inclusive; timings overlap native metrics','process_samples':samples})
    return summary,reference

def complete(q=None,hashes=None,synthetic=False,cancel=None):
    p=plan();flag=cancel or threading.Event()
    if (q is None)!=synthetic:raise ValueError('Synthetic/quarantine mode')
    if q is not None and len(q)!=p['body_cap']:raise ValueError('Exact approved union bank')
    if flag.is_set()or available_memory()<p['minimum_available']:raise RuntimeError('RAM/cancel before pipeline')
    dest=OUT/('synthetic-live'if synthetic else'gate-b-compute');dest.mkdir()  # exclusive, no implicit repeat
    env=dict(os.environ);env['PATH']=str(ROOT/'runtimes/llama-b12015')+os.pathsep+env.get('PATH','')
    refs=[];summaries=[];tokens=[];pf=[];prefix_summary=None
    with contextlib.ExitStack()as stack:
        for n,h,size in DLLS:locked_file(stack,ROOT/'runtimes/llama-b12015'/n,h,size)
        build=json.loads((ROOT/'artifacts/v1_9_5e/native-build.json').read_text());exe=ROOT/'artifacts/v1_9_5e/prefix-native/bin/horizon_two_token_prefix.exe'
        locked_file(stack,exe,build['exe_sha256'],build['exe_bytes'])
        start=time.perf_counter();messages=queue.Queue(maxsize=8);stop=threading.Event();failed=[];samples=[]
        with(dest/'prefix.stderr.log').open('wb')as error,(dest/'prefix.jsonl').open('wb')as capture:
            proc=subprocess.Popen([str(exe),'--synthetic-two-token'if synthetic else'--quarantine-two-token'],cwd=ROOT,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=error,creationflags=0x08000000)
            def reader():
                try:
                    for _ in range(6):
                        raw=proc.stdout.readline(2*1048576+1)
                        if len(raw)>2*1048576:raise RuntimeError('Prefix line bound')
                        if not raw:break
                        messages.put((json.loads(raw),raw),timeout=1)
                except BaseException as e:messages.put(e,timeout=1)
            def monitor():
                while not stop.wait(.25):
                    samples.append(sample(proc))
                    if flag.is_set()or time.perf_counter()-start>30 or available_memory()<p['stop_available']:failed.append('cancel/time/RAM');proc.kill();return
            reader_thread=threading.Thread(target=reader,daemon=True);monitor_thread=threading.Thread(target=monitor,daemon=True);reader_thread.start();monitor_thread.start()
            def receive():
                item=messages.get(timeout=30)
                if isinstance(item,BaseException):raise item
                row,raw=item;capture.write(raw);return row
            try:
                if not synthetic:
                    pw=prefix_wire(memoryview(q)[:p['prefix_bytes']],{'body_cap':p['prefix_bytes'],'ranges':p['ranges'][:11]})
                    proc.stdin.write(pw);proc.stdin.flush();del pw
                for token in range(2):
                    row=receive();checked_token(row,token,synthetic);tokens.append(row)
                    out,ref=suffix(row,token,synthetic,q,hashes,f'token{token}',stack,env,flag);summaries.append(out);refs.append(ref)
                    proc.stdin.write(f'DONE {token}\n'.encode());proc.stdin.flush()
                for token in range(2):
                    row=receive();checked_token(row,token,synthetic)
                    if row['ids']!=tokens[token]['ids']or float_bits(row['router']['ffn_moe_weights']['values'])!=float_bits(tokens[token]['router']['ffn_moe_weights']['values']):raise ValueError('Prefill route/order/weight mismatch')
                    pf.append(row)
                prefix_summary=receive();proc.stdin.close();proc.wait(timeout=5)
                if proc.returncode or failed or prefix_summary.get('kind')!='summary' or prefix_summary['live_engines']or prefix_summary['live_sessions']or prefix_summary['max_absolute']or prefix_summary['max_relative']or prefix_summary['rmse']:raise ValueError('Native prefix cleanup/parity')
                if prefix_summary['component_plan']>p['component_ceiling']or prefix_summary['kv_bytes']!=2097152:raise ValueError('Prefix source plan/KV geometry')
                if not prefix_summary['prefill_exact']:raise ValueError('Observed prefill differs')
                if not synthetic and prefix_summary['source_sha256']!=hashes[:11]:raise ValueError('Native source bank changed')
            finally:
                if proc.poll()is None:proc.kill();proc.wait(timeout=5)
                stop.set();monitor_thread.join(timeout=2);reader_thread.join(timeout=2)
        record({'phase':'retained-prefix-lifetime','seconds':time.perf_counter()-start,'scope':'includes parent/FFN wait; overlaps suffix metrics','process_samples':samples})
        # Prefix has completed and released its KV only after both complete token computations.
        for token,row in enumerate(pf):
            out,ref=suffix(row,token,synthetic,q,hashes,f'prefill{token}',stack,env,flag)
            if ref!=refs[token]:raise ValueError(f'Complete prefill/sequential first divergence token{token}')
    if flag.is_set():raise RuntimeError('Cancelled; no late publication')
    primary=sum(sum(x is not None for x in v['values'])for row in tokens for name in('reference','router')for v in row[name].values())+122880
    result={'status':'SYNTHETIC SOFTWARE GATE PASS'if synthetic else'PASS — TWO COMPLETE REAL LAYER0 TOKENS',
        'synthetic_weights':synthetic,'original_ids':[x['ids']for x in tokens],'gate_bits':[x['gate_bits']for x in tokens],
        'primary_comparisons':52,'primary_finite_values':primary,'max_absolute':0,'max_relative':0,'rmse':0,
        'full_prefill_sequence_exact':True,'prefix_summary':prefix_summary,'suffix_summaries':summaries,
        'cache_peak':32636928,'peak_fragment_leases':1024,'peak_selected_experts':8,
        'distinct_cached_original_experts':len(set(tokens[0]['ids']+tokens[1]['ids'])),
        'cross_token_cache_residency':'not retained; per-token providers reconstruct, source retrieval deduplicated',
        'copied_expert_bytes_primary':4*32636928,'component_plan':PLAN,'component_ceiling':CEILING,
        'full_model_executed':False,'generated_tokens':0,'raw_weights_persisted':False,'owned_children_reaped':True}
    (dest/'result.json').write_text(json.dumps(result,indent=2),encoding='utf-8')
    if sum(f.stat().st_size for f in dest.iterdir()if f.is_file())>p['reports_cap']:raise RuntimeError('Report history bound')
    return result

if __name__=='__main__':
    result=complete(synthetic=True)
    result['executed_driver_sha256']=digest(__import__('pathlib').Path(__file__))
    result['executed_native_sha256']=json.loads((OUT/'native/build.json').read_text())['dll_sha256']
    result['executed_worker_sha256']=json.loads((OUT/'worker-build.json').read_text())['exe_sha256']
    (OUT/'synthetic-ready.json').write_text(json.dumps(result,indent=2),encoding='utf-8');print(json.dumps({k:v for k,v in result.items()if k!='suffix_summaries'},indent=2))
