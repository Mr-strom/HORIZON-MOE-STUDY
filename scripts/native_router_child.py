"""Fixed isolated CPU router child. Own code, never generated Python or Chat tool."""
import ctypes
import contextlib
import hashlib
import json
import math
import struct
import sys
import time
from real_router_plan import ROOT,LENGTH,NAMED_PLAN,preflight


def locked_file(stack,path,digest,length):
    # Match the existing fixture's deny-write/delete pin, using documented Win64 C API.
    import msvcrt
    import os
    kernel=ctypes.WinDLL('kernel32',use_last_error=True)
    create=kernel.CreateFileW
    create.argtypes=[ctypes.c_wchar_p,ctypes.c_uint32,ctypes.c_uint32,ctypes.c_void_p,ctypes.c_uint32,ctypes.c_uint32,ctypes.c_void_p]
    create.restype=ctypes.c_void_p
    handle=create(str(path),0x80000000,1,None,3,0x80,None)
    if handle==ctypes.c_void_p(-1).value:raise OSError(ctypes.get_last_error(),"Pinned DLL lock")
    try:fd=msvcrt.open_osfhandle(handle,os.O_RDONLY|os.O_BINARY)
    except BaseException:
        close=kernel.CloseHandle;close.argtypes=[ctypes.c_void_p];close.restype=ctypes.c_int;close(handle);raise
    file=stack.enter_context(os.fdopen(fd,'rb'))
    if os.fstat(file.fileno()).st_size!=length:raise ValueError("Pinned DLL length")
    h=hashlib.sha256()
    for block in iter(lambda:file.read(8192),b''):h.update(block)
    if h.hexdigest()!=digest:raise ValueError("Pinned DLL digest")


def run(data):
    with contextlib.ExitStack() as stack:
        return run_locked(data,stack)


def run_locked(data,stack):
    preflight()
    if len(data)!=LENGTH:
        raise ValueError("Exact router payload required")
    record_path=ROOT/"artifacts/v1_9_4/native/build.json"
    if record_path.stat().st_size>16384:raise ValueError("Native build-record bound")
    record=json.loads(record_path.read_text())
    if record["revision"]!="a34de8618b25dfc32ee43749db47d767a9f0a25d":
        raise ValueError("Native pin")
    runtime=ROOT/"runtimes/llama-b12015"
    handles=[]
    for name,digest,length in [("ggml-base.dll","61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e",827904),
                        ("ggml-cpu-x64.dll","ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228",935936)]:
        path=runtime/name
        locked_file(stack,path,digest,length)
        handles.append(ctypes.WinDLL(str(path),winmode=0x1100))
    dll=ROOT/"artifacts/v1_9_4/native/bin/horizon_real_router.dll"
    if not 0<record["dll_bytes"]<=1048576:raise ValueError("Router target bound")
    locked_file(stack,dll,record["dll_sha256"],record["dll_bytes"])
    native=ctypes.WinDLL(str(dll),winmode=0x1100)
    plan=native.hzn194_router_plan;plan.argtypes=[];plan.restype=ctypes.c_uint64
    if plan()!=NAMED_PLAN:
        raise ValueError("Native memory preflight")
    call=native.hzn194_router
    call.argtypes=[ctypes.c_void_p,ctypes.c_size_t,ctypes.POINTER(ctypes.c_uint32),ctypes.c_size_t,ctypes.POINTER(ctypes.c_uint64),ctypes.c_size_t]
    call.restype=ctypes.c_int
    source=(ctypes.c_ubyte*LENGTH).from_buffer_copy(data)
    before=hashlib.sha256(source).hexdigest()
    output=(ctypes.c_uint32*144)();metrics=(ctypes.c_uint64*8)()
    start=time.monotonic_ns()
    if call(source,LENGTH,output,144,metrics,8)!=0:
        raise ValueError("Native router or reference diverged; no selected experts published")
    elapsed=time.monotonic_ns()-start
    if hashlib.sha256(source).hexdigest()!=before:
        raise ValueError("Router quarantine mutation")
    def floats(a):return [struct.unpack('<f',struct.pack('<I',v))[0] for v in a]
    logits=floats(output[:64]);probs=floats(output[64:128]);ids=list(output[128:136]);gates=floats(output[136:144])
    if len(set(ids))!=8 or any(not 0<=i<64 for i in ids) or not all(math.isfinite(x) for x in logits+probs+gates):
        raise ValueError("Invalid route trace")
    # Independent f64 dot-product sanity trace, not a model-correctness reference.
    weights=memoryview(data).cast('f');x=[((37*i+11)%127-63)/64 for i in range(2048)]
    reference=[math.fsum(float(weights[e*2048+i])*x[i] for i in range(2048)) for e in range(64)]
    return {"scope":"real router ONLY when approved source bytes are supplied; synthetic activation; zero expert computation",
            "source_sha256":before,"router_logits":logits,"logit_bits":list(output[:64]),
            "router_probabilities":probs,"probability_bits":list(output[64:128]),"expert_ids":ids,
            "gate_weights":gates,"gate_weight_bits":list(output[136:144]),"primary_reference_bit_exact":True,
            "independent_f64_logits":reference,"independent_f64_max_abs_delta":max(abs(a-b) for a,b in zip(logits,reference)),
            "independent_reference_limit":"different arithmetic; same supplied weights; not independent checkpoint/model authentication",
            "metrics":[int(v) for v in metrics],"call_wall_ns":elapsed,"expert_weights_received":0,"expert_ffns_executed":0}


if __name__=="__main__":
    if sys.argv[1:]:raise SystemExit("Fixed stdin-only router child")
    data=sys.stdin.buffer.read(LENGTH+1)
    try:
        result=json.dumps(run(data),allow_nan=False)
        if len(result)>65536:raise ValueError("Router report limit")
        print(result)
    except Exception as error:
        print(type(error).__name__+": "+str(error),file=sys.stderr)
        raise SystemExit(1)
