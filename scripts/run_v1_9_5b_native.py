"""Fixed isolated prefix adapter. CLI is synthetic-only; no URL/weight-file inputs."""
import argparse
import contextlib
import ctypes
import hashlib
import json
import os
import struct
import subprocess
import threading
import time
from pathlib import Path
from native_router_child import locked_file
from prefix_v1_9_5b_plan import ROOT, BODY_BYTES, preflight

OUT=ROOT/'artifacts/v1_9_5b'


def available_memory():
    class Status(ctypes.Structure):
        _fields_=[('length',ctypes.c_uint32),('load',ctypes.c_uint32)]+[(n,ctypes.c_uint64)for n in ('total','available','page_total','page_available','virtual_total','virtual_available','extended')]
    s=Status();s.length=ctypes.sizeof(s)
    call=ctypes.WinDLL('kernel32',use_last_error=True).GlobalMemoryStatusEx
    call.argtypes=[ctypes.POINTER(Status)];call.restype=ctypes.c_int
    if not call(ctypes.byref(s)):raise OSError(ctypes.get_last_error(),'Available RAM query')
    return s.available


def wire(data):
    p=preflight()
    if len(data)!=BODY_BYTES:raise ValueError('Fixed quarantine size')
    result=bytearray(b'HZNPFXB1');at=0
    for s in p['ranges']:
        r=memoryview(data)[at:at+s['bytes']];digest=hashlib.sha256(r).digest()
        if s['expected_sha256'] and digest.hex()!=s['expected_sha256']:raise ValueError('Historical router consistency mismatch')
        result+=struct.pack('<II',s['index'],s['bytes'])+digest;result+=r;at+=len(r)
    if len(result)!=BODY_BYTES+408:raise ValueError('Wire bound')
    return result


def run(mode='--synthetic-adapter',data=None,cancel=None):
    p=preflight()
    if mode not in ('--plan','--synthetic-adapter','--quarantine-prefix'):raise ValueError('Fixed child mode')
    if (data is None)!=(mode!='--quarantine-prefix'):raise ValueError('Quarantine mode/data mismatch')
    payload=wire(data) if data is not None else None
    exe=OUT/'native/bin/horizon_prefix_adapter.exe'
    build=json.loads((OUT/'native-build.json').read_text());env=dict(os.environ)
    env['PATH']=str(ROOT/'runtimes/llama-b12015')+os.pathsep+env.get('PATH','')
    flag=cancel or threading.Event()
    if flag.is_set():raise RuntimeError('Cancelled before child launch')
    if available_memory()<3*1024*1048576:raise RuntimeError('Available RAM below3GiB before child')
    with contextlib.ExitStack()as stack:
        for name,digest,n in [('ggml-base.dll','61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e',827904),
                             ('ggml-cpu-x64.dll','ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228',935936)]:
            locked_file(stack,ROOT/'runtimes/llama-b12015'/name,digest,n)
        locked_file(stack,exe,build['exe_sha256'],build['exe_bytes'])
        proc=subprocess.Popen([str(exe),mode],cwd=exe.parent,env=env,stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE,stderr=subprocess.PIPE,creationflags=0x08000000,close_fds=True)
        stop=threading.Event();monitor_error=[]
        def monitor():
            # Read-only system pressure, once/sec; kill only this fixed owned child.
            while not stop.wait(1):
                try:
                    if flag.is_set() or available_memory()<1536*1048576:
                        monitor_error.append('cancelled/critical system RAM');proc.kill();return
                except Exception as e:
                    monitor_error.append(type(e).__name__);proc.kill();return
        thread=threading.Thread(target=monitor,daemon=True);thread.start()
        try:
            stdout,stderr=proc.communicate(payload,timeout=30)
        except BaseException:
            proc.kill();proc.communicate();raise
        finally:stop.set();thread.join(timeout=2)
    if monitor_error or flag.is_set():raise RuntimeError('Owned child stopped; late output suppressed: '+str(monitor_error))
    if len(stdout)>2*1048576 or len(stderr)>65536:raise RuntimeError('Fixed child report bound')
    if proc.returncode:raise RuntimeError(f'Owned prefix child failed {proc.returncode}: '+stderr.decode(errors='replace')[:2048])
    report=json.loads(stdout)
    if report['component_plan']!=p['component_plan'] or report['ceiling']!=p['component_ceiling']:raise ValueError('Native plan mismatch')
    if mode!='--plan':
        if any(report[k]!=0 for k in ('max_abs','max_relative','rmse','live_engines','live_sessions','expert_ffns_executed')):raise ValueError('Native parity/lifetime failure')
        expected=(38,69906)if mode=='--synthetic-adapter'else(19,34953)
        if (report['stage_comparisons'],report['finite_values'])!=expected:raise ValueError('Incomplete stage comparisons')
        if report['synthetic_weights']!=(mode=='--synthetic-adapter'):raise ValueError('Mock/learned label mismatch')
        if report['kv_bytes']!=2097152 or len(set(report['expert_ids']))!=8 or any(type(i)is not int or not 0<=i<64 for i in report['expert_ids']):raise ValueError('Native route/KV evidence')
        if len(report['gate_weight_bits'])!=8 or len(report['source_sha256'])!=10 or report['graph_nodes_max']>=128:raise ValueError('Incomplete routing/source evidence')
    return stdout,stderr,report,build['exe_sha256']


def main():
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--plan-only',action='store_true');args=ap.parse_args()
    mode='--plan' if args.plan_only else '--synthetic-adapter'
    stdout,stderr,r,digest=run(mode)
    label='plan' if args.plan_only else 'synthetic'
    for i in range(1,17):
        stem=OUT/f'{label}-{i}'
        if not stem.with_suffix('.receipt.json').exists():break
    else:raise RuntimeError('Bounded run history exhausted')
    stem.with_suffix('.stdout.json').write_bytes(stdout);stem.with_suffix('.stderr.log').write_bytes(stderr)
    stem.with_suffix('.receipt.json').write_text(json.dumps({'exe_sha256':digest,'stdout_sha256':hashlib.sha256(stdout).hexdigest(),'exit_code':0,'network_requests':0,'weight_bytes_transferred':0,'synthetic':True},indent=2))
    print(json.dumps({k:v for k,v in r.items()if k!='reference_stages'},indent=2))


if __name__=='__main__':main()
