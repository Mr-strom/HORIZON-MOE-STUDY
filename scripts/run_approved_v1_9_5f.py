"""One exact Gate B attempt. No live action without a fresh matching approval file."""
import contextlib,http.client,json,ssl,signal,threading,time,hashlib
from plan_v1_9_5f import ROOT,OUT,plan,scope,digest
from transfer_v1_9_5f import Transfer
from horizon_source_journal import Journal,replay
from native_v1_9_5e import run as prefix_guard,available_memory
from native_v1_9_5f import checked_token,complete
from native_router_child import locked_file
from time_v1_9_5f import record

def approval(p,a):
    if a.get('approved')is not True or a.get('milestone')!='V1.9.5F Gate B'or a.get('scope_sha256')!=scope(p)or not a.get('question_id')or a.get('answer') not in ('Approve Gate B only','Approve this exact run'):raise RuntimeError('Fresh exact Gate B approval required')

def main():
    p=plan();approval(p,json.loads((OUT/'gate-b-approval.json').read_text(encoding='utf-8')))
    ready=json.loads((OUT/'software-ready.json').read_text(encoding='utf-8'))
    if not ready['focused_native_passed']or ready['scope_sha256']!=scope(p):raise RuntimeError('Native/software gate incomplete')
    if available_memory()<p['minimum_available']:raise RuntimeError('Available RAM below3GiB; no request')
    with contextlib.ExitStack()as locks:
        for name,h in ready['software_hashes'].items():
            f=ROOT/name;locked_file(locks,f,h,f.stat().st_size)
        if(OUT/'gate-b-compute').exists():raise RuntimeError('Prior attempt exists; no replay')
        live=OUT/'gate-b-live';live.mkdir();cancel=threading.Event()
        signal.signal(signal.SIGINT,lambda *_:cancel.set())
        if hasattr(signal,'SIGBREAK'):signal.signal(signal.SIGBREAK,lambda *_:cancel.set())
        def memory():
            if available_memory()<p['stop_available']:cancel.set();raise RuntimeError('Critical RAM; no more requests')
        def guard(data,hashes):
            rows,result,raw,stderr,elapsed=prefix_guard(data,False,cancel)
            for token in range(2):
                checked_token(rows[token],token,False);checked_token(rows[token+2],token,False)
            if result['native_summary']['source_sha256']!=hashes:raise RuntimeError('Fresh prefix hashes')
            (live/'prefix-guard.json').write_text(json.dumps({'matched_E':True,'native_report_sha256':hashlib.sha256(raw).hexdigest(),
                'original_ids':result['original_ids'],'gate_bits':result['gate_bits'],'source_sha256':hashes,'seconds':elapsed},indent=2),encoding='utf-8')
        ctx=ssl.create_default_context();journal=Journal(live/'journal.jsonl',p['body_cap'],41);transfer=None
        try:
            transfer=Transfer(journal,cancel,memory,guard,lambda host:http.client.HTTPSConnection(host,timeout=10,context=ctx))
            start=time.perf_counter();q,hashes=transfer.fetch();record({'phase':'approved-transfer','seconds':time.perf_counter()-start,'body_bytes':transfer.used,'HTTP_requests':transfer.requests})
            memory();result=complete(q,hashes,False,cancel)
            if cancel.is_set():raise RuntimeError('Cancelled; no late result')
            result.update({'new_response_body_bytes':transfer.used,'HTTP_requests':transfer.requests,'scope_sha256':scope(p),
                'source_sha256':hashes,'raw_weights_persisted':False,'independent_authenticity':'UNPROVEN'})
            (live/'result.json').write_text(json.dumps(result,indent=2),encoding='utf-8');del q
            reports=sum(f.stat().st_size for folder in(live,OUT/'gate-b-compute')for f in folder.iterdir()if f.is_file())
            if reports>p['reports_cap']:raise RuntimeError('Combined report bound')
            print(json.dumps(result,indent=2))
        except BaseException as e:
            (live/'failure.json').write_text(json.dumps({'status':'STOP; no retry','error_type':type(e).__name__,
                'known_body_bytes':transfer.used if transfer else 0,'charged_body_bytes':replay(live/'journal.jsonl')['charged_body_bytes']},indent=2),encoding='utf-8');raise
        finally:journal.close()

if __name__=='__main__':main()
