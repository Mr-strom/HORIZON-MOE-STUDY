"""Fixed owned CPU children and in-memory layer handoff; no networking."""
import contextlib,ctypes,hashlib,json,os,struct,subprocess,threading
from plan_v1_9_5c_layer import ROOT,OUT,preflight,digest
from native_router_child import locked_file
from run_v1_9_5b_native import available_memory,run as real_prefix_run

DLLS=[('ggml-base.dll','61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e',827904),('ggml-cpu-x64.dll','ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228',935936)]


def child(kind,payload,synthetic=False,cancel=None):
    if available_memory()<3*1024*1048576:raise RuntimeError('Available RAM below3GiB')
    flag=cancel or threading.Event();env=dict(os.environ);env['PATH']=str(ROOT/'runtimes/llama-b12015')+os.pathsep+env.get('PATH','')
    if kind=='prefix':
        exe=OUT/'prefix-native/bin/horizon_layer_prefix.exe';record=json.loads((OUT/'prefix-native/build.json').read_text());args=['--synthetic-quarantine']
    elif kind=='suffix':
        exe=OUT/'worker/target/release/horizon-layer195c.exe';record=json.loads((OUT/'worker-build.json').read_text());args=['--synthetic-preflight']if synthetic else[]
    else:raise ValueError('Fixed child kind')
    if flag.is_set():raise RuntimeError('Pre-launch cancellation')
    with contextlib.ExitStack()as stack:
        for name,h,n in DLLS:locked_file(stack,ROOT/'runtimes/llama-b12015'/name,h,n)
        locked_file(stack,exe,record['exe_sha256'],record['exe_bytes'])
        if kind=='suffix':
            b=json.loads((OUT/'native/build.json').read_text());locked_file(stack,OUT/'native/bin/horizon_real_layer.dll',b['dll_sha256'],b['dll_bytes'])
        proc=subprocess.Popen([str(exe),*args],cwd=ROOT,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,creationflags=0x08000000,close_fds=True)
        stop=threading.Event();fail=[]
        def monitor():
            while not stop.wait(1):
                try:
                    if flag.is_set()or available_memory()<1536*1048576:fail.append('cancel/pressure');proc.kill();return
                except Exception:fail.append('memory monitor unavailable');proc.kill();return
        thread=threading.Thread(target=monitor,daemon=True);thread.start()
        try:stdout,stderr=proc.communicate(payload,timeout=30)
        except subprocess.TimeoutExpired:
            proc.kill();stdout,stderr=proc.communicate()
            for i in range(1,5):
                receipt=OUT/f'child-timeout-{kind}-{i}.json'
                if not receipt.exists():break
            else:raise RuntimeError('Timeout receipt bound')
            if len(stderr)<=65536:receipt.with_suffix('.stderr.log').write_bytes(stderr)
            receipt.write_text(json.dumps({'timeout_seconds':30,'child_kind':kind,'exit_code_after_reap':proc.returncode,'stderr_bytes':len(stderr),'network_requests':0},indent=2))
            raise
        except BaseException:proc.kill();proc.communicate();raise
        finally:stop.set();thread.join(timeout=2)
    if fail or flag.is_set():raise RuntimeError('Cancelled; late child output suppressed')
    if len(stdout)>8*1048576 or len(stderr)>65536:raise RuntimeError('Child output quota')
    if proc.returncode:raise RuntimeError(f'Fixed {kind} failed {proc.returncode}: '+stderr.decode(errors='replace')[:2048])
    return json.loads(stdout),stdout,stderr


def prefix_wire(q):
    p=preflight();wire=bytearray(b'HZNPFXB1');at=0
    for i,s in enumerate(p['ranges'][:10]):
        part=memoryview(q)[at:at+s['bytes']]
        wire+=struct.pack('<II',i,s['bytes'])+hashlib.sha256(part).digest();wire+=part;at+=s['bytes']
    if at!=11076736 or len(wire)!=11077144:raise ValueError('Fixed prefix wire')
    return wire


def state_wire(prefix):
    t=prefix['reference_stages'];x=t['ffn_norm']['values'];res=t['ffn_inp']['values']
    if len(x)!=2048 or len(res)!=2048:raise ValueError('Activation/residual size')
    return b'HZNLAYC1'+struct.pack('<2048f',*x)+struct.pack('<2048f',*res)


def same_prefix(a,b):
    if a['expert_ids']!=b['expert_ids']or a['gate_weight_bits']!=b['gate_weight_bits']:raise ValueError('Native route/weights mismatch; no substitutions')
    ta,tb=a['reference_stages'],b['reference_stages']
    if ta.keys()!=tb.keys():raise ValueError('Stage inventory')
    for name,t in ta.items():
        u=tb[name]
        if t['dims']!=u['dims']or len(t['values'])!=len(u['values']):raise ValueError('Stage shape '+name)
        for x,y in zip(t['values'],u['values']):
            if x is None or y is None:
                if x is not y:raise ValueError('Mask classification '+name)
            elif struct.pack('<f',x)!=struct.pack('<f',y):raise ValueError('Prefix first differing stage '+name)


def validate_suffix(s,prefix,synthetic):
    if s['synthetic_weights']!=synthetic or s['expert_ids']!=prefix['expert_ids']or s['gate_weight_bits']!=prefix['gate_weight_bits']:raise ValueError('Suffix identity/route')
    if len(s['comparison'])!=7 or sum(c['count']for c in s['comparison'])!=61440 or not all(c['bit_exact']and c['max_absolute_error']==c['max_relative_error']==c['rmse']==0 for c in s['comparison']):raise ValueError('Full suffix parity')
    if s['reference_router_bits']!=s['candidate_router_bits']:raise ValueError('Router parity')
    logits=[struct.unpack('<I',struct.pack('<f',v))[0]for v in prefix['reference_stages']['ffn_moe_logits']['values']]
    probs=[struct.unpack('<I',struct.pack('<f',v))[0]for v in prefix['reference_stages']['ffn_moe_probs']['values']]
    if s['reference_router_bits']!=logits+probs:raise ValueError('Prefix/suffix native router bits differ')
    if s['peak_leases']!=1024 or s['cache_peak']!=32636928 or s['max_outstanding']>2 or s['outstanding_end']or s['live_native_end']:raise ValueError('Cache/completion/lease invariant')
    if synthetic and len(s.get('synthetic_safety_tests',[]))!=7:raise ValueError('Incomplete native safety tests')


def synthetic_prefix_bytes():
    # Same native quantizer and row-at-a-time formulas as A; <1row F32 scratch.
    p=preflight();q=bytearray(11076736);offsets=[];at=0
    for s in p['ranges'][:10]:offsets.append(at);at+=s['bytes']
    with contextlib.ExitStack()as stack:
        name,h,n=DLLS[0];path=ROOT/'runtimes/llama-b12015'/name;locked_file(stack,path,h,n)
        base=ctypes.WinDLL(str(path),winmode=0x1100);quant=base.ggml_quantize_chunk
        quant.argtypes=[ctypes.c_int,ctypes.c_void_p,ctypes.c_void_p,ctypes.c_int64,ctypes.c_int64,ctypes.c_int64,ctypes.c_void_p];quant.restype=ctypes.c_size_t
        row=(ctypes.c_float*2048)();view=(ctypes.c_ubyte*len(q)).from_buffer(q)
        for index,salt in [(1,1),(2,2),(3,3),(6,4)]:
            spec=p['ranges'][index];nb=spec['bytes']//2048;kind=14 if index==3 else 12
            for j in range(2048):
                for i in range(2048):row[i]=(((13*i+7*j+19*salt)%97)-48)/4096
                dst=ctypes.addressof(view)+offsets[index]+j*nb
                if dst%16 or quant(kind,row,dst,0,1,2048,None)!=nb:raise ValueError('Native synthetic quantization geometry')
        for index,salt in [(0,1),(4,2),(5,3),(7,4)]:
            for i in range(2048):struct.pack_into('<f',q,offsets[index]+i*4,1+((i+salt)%11-5)/128)
        for e in range(64):
            for i in range(2048):struct.pack_into('<f',q,offsets[8]+(e*2048+i)*4,((i*11+e*17+3)%89-44)/8192)
        q[offsets[9]:offsets[9]+1152]=q[offsets[1]:offsets[1]+1152]
        del view
    prior=json.loads((ROOT/'artifacts/v1_9_5b/synthetic-3.stdout.json').read_text())
    for i,s in enumerate(p['ranges'][:10]):
        if hashlib.sha256(memoryview(q)[offsets[i]:offsets[i]+s['bytes']]).hexdigest()!=prior['source_sha256'][i]:raise ValueError('Synthetic quantizer/source differs from verified B fixture')
    return q,offsets


def synthetic_test(persist=True):
    p=preflight()
    if available_memory()<3*1024*1048576:raise RuntimeError('Available RAM below3GiB')
    q,offsets=synthetic_prefix_bytes();first,_,_=child('prefix',prefix_wire(q),True)
    x=first['reference_stages']['ffn_norm']['values'];col=max(range(2048),key=lambda i:abs(x[i]))
    if abs(x[col])<1e-8:raise ValueError('Nonzero native synthetic activation required')
    q[offsets[8]:offsets[8]+524288]=bytes(524288)
    for e in range(64):
        score=16-p['expected_ids'].index(e)if e in p['expected_ids']else-1
        struct.pack_into('<f',q,offsets[8]+(e*2048+col)*4,score/x[col])
    prefix,raw,stderr=child('prefix',prefix_wire(q),True)
    if prefix['expert_ids']!=p['expected_ids']or prefix['max_abs']!=0 or not prefix['synthetic_weights']:raise ValueError('Synthetic native complete-prefix route')
    if persist:(OUT/'synthetic-prefix.json').write_bytes(raw)
    payload=state_wire(prefix)+memoryview(q)[offsets[8]:offsets[8]+524288]
    suffix,raw,stderr=child('suffix',payload,True);validate_suffix(suffix,prefix,True)
    if persist:
        (OUT/'synthetic-layer-suffix.json').write_bytes(raw);(OUT/'synthetic-layer.stderr.log').write_bytes(stderr)
    else:
        for i in range(1,9):
            log=OUT/f'synthetic-repeat-{i}.stderr.log'
            if not log.exists():break
        else:raise RuntimeError('Diagnostic history bound')
        log.write_bytes(stderr)
    return {'synthetic_complete_layer_passed':True,'primary_prefix_comparisons':19,'primary_prefix_values':34953,'suffix_comparisons':7,'suffix_values':61440,'native_safety_failures_rejected':7,'max_absolute':0,'cache_peak':suffix['cache_peak'],'leases':suffix['peak_leases'],'component_plan':p['component_plan'],'component_ceiling':p['component_ceiling']}


if __name__=='__main__':
    import sys
    if sys.argv[1:]not in([] ,['--verify-repeat']):raise RuntimeError('Fixed synthetic mode')
    repeat=bool(sys.argv[1:]);result=synthetic_test(not repeat)
    (OUT/('synthetic-ready-final.json'if repeat else'synthetic-ready.json')).write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2))
