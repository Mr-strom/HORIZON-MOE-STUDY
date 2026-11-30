"""ONE approval-bound Gate A run. Refuses missing/mismatched approval before networking."""
import hashlib
import http.client
import json
import os
import ssl
import threading
from pathlib import Path
from horizon_source_journal import Journal,replay
from prefix_v1_9_5b_plan import ROOT,BODY_BYTES,preflight
from prefix_v1_9_5b_transfer import Transfer
from run_v1_9_5b_native import OUT,available_memory,run
from real_router_plan import selected_ranges
from record_v1_9_5b_native import records


def scope_digest(p):return hashlib.sha256(json.dumps(p,sort_keys=True,separators=(',',':')).encode()).hexdigest()


def check_approval(a,p):
    if (a.get('milestone')!='V1.9.5B Gate A' or a.get('approved')is not True
            or not str(a.get('question_id','')).startswith('call_') or not a.get('answer')
            or a.get('scope_sha256')!=scope_digest(p)):
        raise RuntimeError('Missing explicit, exact-scope V1.9.5B Gate A approval')


def main():
    p=preflight();approval=OUT/'gate-a-approval.json'
    if not approval.is_file()or approval.stat().st_size>16384:raise RuntimeError('Gate A NOT APPROVED; no network request')
    check_approval(json.loads(approval.read_text()),p)
    build=json.loads((OUT/'native-build.json').read_text())
    if records()!=build['inputs']:raise RuntimeError('Native inputs changed after tested build')
    software=json.loads((OUT/'software-preflight.json').read_text())
    if software['scope_sha256']!=scope_digest(p)or software['native_exe_sha256']!=build['exe_sha256']:raise RuntimeError('Software/approval/native scope changed')
    for name,digest in software['inputs'].items():
        if hashlib.sha256((ROOT/name).read_bytes()).hexdigest()!=digest:raise RuntimeError('Reviewed software changed')
    if not software['synthetic_passed']:raise RuntimeError('Missing synthetic preflight')
    run('--plan')
    if available_memory()<3*1024*1048576:raise RuntimeError('Available RAM below3GiB; no read')
    live=OUT/'gate-a-live';live.mkdir()  # exclusive: never restart an exhausted approval
    cancel=threading.Event()
    def memory():
        if available_memory()<1536*1048576:cancel.set();raise RuntimeError('System RAM pressure; no further reads')
    context=ssl.create_default_context()
    factory=lambda host:http.client.HTTPSConnection(host,timeout=10,context=context)
    journal=Journal(live/'journal.jsonl',BODY_BYTES,10)
    try:
        transfer=Transfer(journal,cancel,memory,factory)
        q,digests=transfer.fetch()
        memory();stdout,stderr,r,exe_sha=run('--quarantine-prefix',q,cancel)
        if r['synthetic_weights']or r['source_sha256']!=digests:raise RuntimeError('Learned label/hash handoff mismatch')
        memory()
        if len(stdout)>2*1048576 or len(stderr)>65536:raise RuntimeError('Report bounds')
        (live/'native.stdout.json').write_bytes(stdout);(live/'native.stderr.log').write_bytes(stderr)
        # Metadata only. No Gate B transport/import/expert computation is possible here.
        ranges=selected_ranges(r['expert_ids'])
        from plan_v1_9_5_layer import plan,load
        b=plan(load())['gate_b']
        (live/'gate-b-proposal.json').write_text(json.dumps({'status':'UNAPPROVED; metadata only','selected_original_ids':r['expert_ids'],'ranges':ranges,
            'new_expert_bytes':sum(s['bytes']for s in ranges),'fresh_prefix_bytes':BODY_BYTES,
            'total_body_bytes':BODY_BYTES+sum(s['bytes']for s in ranges),'memory_plan':b['memory'],
            'component_plan':b['component_plan'],'proposed_ceiling':b['ceiling'],'logical_requests':34},indent=2))
        (live/'result.json').write_text(json.dumps({'status':'PASS — GATE A ONLY','scope_sha256':scope_digest(p),
            'body_bytes':transfer.used,'http_requests':transfer.requests,'source_sha256':digests,'native_exe_sha256':exe_sha,
            'native_report_sha256':hashlib.sha256(stdout).hexdigest(),'expert_ids':r['expert_ids'],'gate_weight_bits':r['gate_weight_bits'],
            'independent_weight_authenticity':'UNPROVEN','raw_weights_persisted':False,'gate_b_approved':False},indent=2))
        del q
    except BaseException as e:
        (live/'failure.json').write_text(json.dumps({'status':'STOPPED; no automatic retries','error_type':type(e).__name__,
            'journal_charge':replay(live/'journal.jsonl')['charged_body_bytes']},indent=2));raise
    finally:journal.close()
    if sum(f.stat().st_size for f in live.iterdir()if f.is_file())>8*1048576:raise RuntimeError('Report directory allowance')
    print('Gate A complete; Gate B remains unapproved. No worker/raw weights retained.')


if __name__=='__main__':main()
