"""One separately approved Gate B run. Never called from Horizon Chat."""
import contextlib,ctypes,hashlib,json,signal,subprocess,sys,threading
from horizon_source_journal import Journal,replay
from native_router_child import locked_file
from real_moe_plan import ROOT,preflight_b,TRANSFER_BYTES,PLAN,CEILING
from real_moe_transfer import Transfer


class MemoryProbe:
    def __init__(self,stack):
        self.modules=[]
        for name,sha,size in [('ggml-base.dll','61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e',827904),('ggml-cpu-x64.dll','ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228',935936)]:
            path=ROOT/'runtimes/llama-b12015'/name;locked_file(stack,path,sha,size);self.modules.append(ctypes.WinDLL(str(path),winmode=0x1100))
        r=json.loads((ROOT/'artifacts/v1_9_4/moe-native/build.json').read_text());path=ROOT/'artifacts/v1_9_4/moe-native/bin/horizon_real_moe.dll'
        if r['named_plan']!=PLAN or r['named_ceiling']!=CEILING:raise ValueError('Native plan record')
        locked_file(stack,path,r['dll_sha256'],r['dll_bytes']);m=ctypes.WinDLL(str(path),winmode=0x1100);self.modules.append(m)
        plan=m.hzn194_moe_plan;plan.argtypes=[];plan.restype=ctypes.c_uint64
        if plan()!=PLAN:raise ValueError('Native component preflight')
        self.fn=m.hzn194_moe_available;self.fn.argtypes=[];self.fn.restype=ctypes.c_uint64
    def check(self):
        n=self.fn()
        if n<2*1024*1048576:raise RuntimeError(f'Available RAM {n} below2GiB; no further allocation/request')
        return n


def main():
    plan=preflight_b();base=ROOT/'artifacts/v1_9_4';exe=ROOT/'target/debug/real_moe.exe'
    ready=json.loads((base/'moe-software-ready.json').read_text())
    for key,path in [('exe_sha256',exe),('native_sha256',base/'moe-native/bin/horizon_real_moe.dll')]:
        if hashlib.sha256(path.read_bytes()).hexdigest()!=ready[key]:raise ValueError('Software changed since synthetic preflight')
    cancel=threading.Event();signal.signal(signal.SIGINT,lambda *_:cancel.set())
    if hasattr(signal,'SIGBREAK'):signal.signal(signal.SIGBREAK,lambda *_:cancel.set())
    out=base/'gate-b';out.mkdir(exist_ok=False)
    journal=Journal(out/'journal.jsonl',TRANSFER_BYTES,25);transfer=None
    try:
        with contextlib.ExitStack()as stack:
            probe=MemoryProbe(stack);available=probe.check()
            def check_router(data):
                if cancel.is_set():raise RuntimeError('Cancelled before fresh routing check')
                r=subprocess.run([sys.executable,'-B',str(ROOT/'scripts/native_router_child.py')],input=data,capture_output=True,timeout=15,cwd=ROOT,creationflags=0x08000000)
                if len(r.stdout)>65536 or len(r.stderr)>65536 or r.returncode:raise RuntimeError('Fresh router child failed; no expert requests')
                v=json.loads(r.stdout)
                if (v['expert_ids']!=plan['expected_ids'] or v['gate_weight_bits']!=plan['expected_gate_weight_bits'] or v['logit_bits']!=plan['expected_logit_bits'] or not v['primary_reference_bit_exact']):raise RuntimeError('Fresh native route differs from Gate A')
                (out/'fresh-router.json').write_bytes(r.stdout)
            transfer=Transfer(journal,cancel,probe.check,check_router)
            data,digests=transfer.fetch();transfer.check();probe.check()
            result=subprocess.run([str(exe)],input=data,capture_output=True,timeout=30,cwd=ROOT,creationflags=0x08000000);del data
            if len(result.stdout)>8*1048576 or len(result.stderr)>65536:raise RuntimeError('Fixed native output cap')
            (out/'native.stderr.log').write_bytes(result.stderr)
            if cancel.is_set():raise RuntimeError('Cancelled; child reaped, result suppressed')
            if result.returncode:raise RuntimeError(f'Native MoE child failed {result.returncode}; no more reads')
            report=json.loads(result.stdout)
            if (report['synthetic_weights'] or report['expert_ids']!=plan['expected_ids'] or report['gate_weight_bits']!=plan['expected_gate_weight_bits'] or report['projection_sha256']!=digests or len(report['comparison'])!=6 or not all(c['bit_exact'] for c in report['comparison']) or report['cache_peak']!=32636928 or report['peak_leases']!=1024 or report['max_outstanding']>2 or report['outstanding_end']!=0 or report['live_native_end']!=0):raise RuntimeError('Incomplete parity/source/lease evidence')
            if report['reference_router_bits']!=report['candidate_router_bits'] or report['reference_router_bits'][:64]!=plan['expected_logit_bits']:raise RuntimeError('Fresh router parity')
            (out/'parity.json').write_bytes(result.stdout)
            print(f'Gate B completed: {transfer.used} new body bytes, six native stages bit-exact; no layer/model/token inference')
    finally:
        journal.close();ledger=replay(out/'journal.jsonl')
        receipt={'approval':'Explicit user approval for this one gated Gate B experiment; no reuse','plan':plan,'ledger':ledger,'known_consumed_body_bytes':transfer.used if transfer else 0,'http_requests':transfer.requests if transfer else 0,'cancelled':cancel.is_set(),'raw_weight_files_written':0,'independent_weight_authentication':'UNPROVEN'}
        text=json.dumps(receipt,indent=2)
        if len(text)>1048576:raise RuntimeError('Receipt bound')
        (out/'receipt.json').write_text(text)


if __name__=='__main__':main()
