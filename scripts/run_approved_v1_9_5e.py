"""Explicitly approved ONE two-token prefix experiment. Never retrieves experts."""
import contextlib,hashlib,http.client,json,signal,ssl,threading,time
from plan_v1_9_5e import ROOT,OUT,plan,scope,digest
from horizon_source_journal import Journal,replay
from transfer_v1_9_5e import Transfer
from native_v1_9_5e import run,available_memory
from native_router_child import locked_file
from union_v1_9_5e import build as union_plan
from time_v1_9_5e import record

def approval(p,a):
    if a.get('approved')is not True or a.get('milestone')!='V1.9.5E Gate A'or a.get('scope_sha256')!=scope(p)or not a.get('question_id')or a.get('answer')!='Approve Gate A only':
        raise RuntimeError('Exact fresh Gate A approval required; previous approvals exhausted')

def main():
    p=plan();approval(p,json.loads((OUT/'gate-a-approval.json').read_text()))
    ready=json.loads((OUT/'software-ready.json').read_text())
    if not ready['synthetic_quarantine_passed']or ready['scope_sha256']!=scope(p):raise RuntimeError('Software preflight incomplete')
    if available_memory()<p['minimum_available']:raise RuntimeError('Available RAM below3GiB; no reads')
    with contextlib.ExitStack()as locks:
        for path,h in ready['software_hashes'].items():
            f=ROOT/path;locked_file(locks,f,h,f.stat().st_size)
        # Exclusive directory: a completed/interrupted approval is never implicitly restarted.
        live=OUT/'gate-a-live';live.mkdir();cancel=threading.Event()
        signal.signal(signal.SIGINT,lambda *_:cancel.set())
        if hasattr(signal,'SIGBREAK'):signal.signal(signal.SIGBREAK,lambda *_:cancel.set())
        def memory():
            if available_memory()<p['stop_available']:cancel.set();raise RuntimeError('Critical RAM; stop/no further requests')
        journal=Journal(live/'journal.jsonl',p['body_cap'],11);transfer=None;start=time.perf_counter()
        try:
            ctx=ssl.create_default_context()
            transfer=Transfer(journal,cancel,memory,None,lambda host:http.client.HTTPSConnection(host,timeout=10,context=ctx))
            q,hashes=transfer.fetch();elapsed=time.perf_counter()-start;memory()
            record({'phase':'approved_network','seconds':elapsed,'actual_body_bytes':transfer.used,'http_requests':transfer.requests})
            rows,result,raw,err,elapsed=run(q,False,cancel)
            if result['native_summary']['source_sha256']!=hashes:raise RuntimeError('Native/transport hash mismatch')
            if cancel.is_set():raise RuntimeError('Cancelled; no late publication')
            future=union_plan(result);(live/'native.jsonl').write_bytes(raw);(live/'native.stderr.log').write_bytes(err)
            (live/'gate-b-proposal.json').write_text(json.dumps(future,indent=2))
            result.update({'status':'PASS — GATE A ONLY','new_body_bytes':transfer.used,'http_requests':transfer.requests,
                'scope_sha256':scope(p),'source_sha256':hashes,'native_report_sha256':hashlib.sha256(raw).hexdigest(),
                'raw_weights_persisted':False,'component_plan':p['component_plan'],'component_ceiling':p['component_ceiling'],
                'Gate_B_executed':False,'independent_weight_authenticity':'UNPROVEN'})
            (live/'result.json').write_text(json.dumps(result,indent=2));del q
            record({'phase':'real_native_prefix','seconds':elapsed,'scope':'resident/staged, retained KV/prefill/recovery; no expert execution'})
            print(json.dumps(result,indent=2))
        except BaseException as e:
            (live/'failure.json').write_text(json.dumps({'status':'STOP; no retry','error_type':type(e).__name__,
                'known_body_bytes':transfer.used if transfer else 0,'charged_body_bytes':replay(live/'journal.jsonl')['charged_body_bytes']},indent=2));raise
        finally:journal.close()
        if sum(f.stat().st_size for f in live.iterdir()if f.is_file())>p['reports_cap']:raise RuntimeError('Report bound')

if __name__=='__main__':main()
