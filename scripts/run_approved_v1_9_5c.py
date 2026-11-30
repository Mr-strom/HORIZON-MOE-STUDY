"""ONE contingent approved complete-layer experiment; gates must pass before network."""
import contextlib,hashlib,http.client,json,signal,ssl,sys,threading
from plan_v1_9_5c_layer import ROOT,OUT,preflight,digest
from horizon_source_journal import Journal,replay
from run_v1_9_5b_native import available_memory,run as prefix_run
from native_v1_9_5c import state_wire,child,validate_suffix,same_prefix
from native_router_child import locked_file


def scope(p):return hashlib.sha256(json.dumps(p,sort_keys=True,separators=(',',':')).encode()).hexdigest()


def verify_approval(p,a):
    if (a.get('milestone')!='V1.9.5C Gate B'or a.get('approved')is not True
        or a.get('question_id')!='call_33cbdea668164b1daea6918cec6f453e'
        or a.get('answer')!='Approve contingent Gate B only'or a.get('scope_sha256')!=scope(p)):
        raise RuntimeError('Missing exact contingent Gate B approval')


def fresh_prefix(data,cancel=None):
    raw,stderr,r,_=prefix_run('--quarantine-prefix',data,cancel)
    old=json.loads((ROOT/'artifacts/v1_9_5b/gate-a-live/native.stdout.json').read_text())
    same_prefix(r,old)
    return raw,stderr,r


def main():
    p=preflight();verify_approval(p,json.loads((OUT/'gate-b-approval.json').read_text()))
    ready=json.loads((OUT/'complete-software-ready.json').read_text())
    if not ready['synthetic_complete_layer_passed']or ready['scope_sha256']!=scope(p):raise RuntimeError('Missing complete synthetic software gate')
    with contextlib.ExitStack()as locks:
        return execute_locked(p,ready,locks)


def execute_locked(p,ready,locks):
    for name,h in ready['software_hashes'].items():
        path=ROOT/name
        locked_file(locks,path,h,path.stat().st_size)
    if available_memory()<3*1024*1048576:raise RuntimeError('Available RAM below3GiB; no reads')
    sys.path.insert(0,str(OUT))
    from layer_transfer import Transfer
    live=OUT/'gate-b-live';live.mkdir()  # exclusive; never restart an approval
    cancel=threading.Event();signal.signal(signal.SIGINT,lambda *_:cancel.set())
    if hasattr(signal,'SIGBREAK'):signal.signal(signal.SIGBREAK,lambda *_:cancel.set())
    def memory():
        if available_memory()<1536*1048576:cancel.set();raise RuntimeError('Critical memory; stop without further requests')
    def check_prefix(data,hashes):
        raw,stderr,r=fresh_prefix(data,cancel)
        if r['source_sha256']!=hashes:raise RuntimeError('Prefix transport/native hash mismatch')
        (live/'fresh-prefix-guard.json').write_bytes(raw)
    context=ssl.create_default_context();journal=Journal(live/'journal.jsonl',p['body_cap'],34);transfer=None
    try:
        transfer=Transfer(journal,cancel,memory,check_prefix,lambda h:http.client.HTTPSConnection(h,timeout=10,context=context))
        q,hashes=transfer.fetch();memory();transfer.check()
        # Fresh prefix with ALL required weights available, not historical continuation.
        raw,stderr,prefix=fresh_prefix(memoryview(q)[:11076736],cancel);memory();transfer.check()
        (live/'complete-prefix.json').write_bytes(raw)
        at=sum(s['bytes']for s in p['ranges'][:8]);router=memoryview(q)[at:at+524288]
        payload=bytearray(state_wire(prefix));payload+=router;payload+=memoryview(q)[11076736:]
        if len(payload)!=33177608:raise RuntimeError('Fixed suffix wire bound')
        suffix,raw,stderr=child('suffix',payload,False,cancel);validate_suffix(suffix,prefix,False)
        if suffix['projection_sha256']!=[hashes[8],*hashes[10:]]:raise RuntimeError('Quantized handoff/lease hashes differ')
        memory()
        if cancel.is_set():raise RuntimeError('Cancelled; no late layer result')
        (live/'complete-suffix.json').write_bytes(raw);(live/'native.stderr.log').write_bytes(stderr)
        result={'status':'PASS — COMPLETE LAYER0 ONLY','scope_sha256':scope(p),'body_bytes':transfer.used,'http_requests':transfer.requests,
            'stage_comparisons':prefix['stage_comparisons']+len(suffix['comparison']),
            'finite_values':prefix['finite_values']+sum(x['count']for x in suffix['comparison']),
            'max_absolute':0,'max_relative':0,'rmse':0,'mask_infinities':prefix['mask_infinities'],
            'original_ids':prefix['expert_ids'],'gate_weight_bits':prefix['gate_weight_bits'],
            'cache_peak':suffix['cache_peak'],'peak_leases':suffix['peak_leases'],'max_outstanding':suffix['max_outstanding'],
            'component_plan':p['component_plan'],'component_ceiling':p['component_ceiling'],
            'prefix_sha256':hashlib.sha256((live/'complete-prefix.json').read_bytes()).hexdigest(),
            'suffix_sha256':hashlib.sha256(raw).hexdigest(),'source_sha256':hashes,'raw_weight_files':0,
            'independent_checkpoint_authentication':'UNPROVEN','full_model_executed':False,'tokens_generated':0}
        (live/'result.json').write_text(json.dumps(result,indent=2));del q,payload
        print(json.dumps(result,indent=2))
    except BaseException as e:
        (live/'failure.json').write_text(json.dumps({'status':'STOP; no retries','error_type':type(e).__name__,
            'known_body_bytes':transfer.used if transfer else 0,'charged_body_bytes':replay(live/'journal.jsonl')['charged_body_bytes']},indent=2));raise
    finally:journal.close()
    if sum(f.stat().st_size for f in live.iterdir()if f.is_file())>8*1048576:raise RuntimeError('Report directory bound')


if __name__=='__main__':main()
