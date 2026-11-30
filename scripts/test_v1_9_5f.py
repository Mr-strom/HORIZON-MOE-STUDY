"""Offline Gate A acceptance, injected HTTP and metadata-only union tests."""
import copy,hashlib,json,tempfile,threading,unittest
from pathlib import Path
from unittest.mock import patch
from plan_v1_9_5f import plan,scope,BODY as CAP,CEILING,OUT
from transfer_v1_9_5f import Transfer
from horizon_source_journal import Journal,replay
from run_approved_v1_9_5f import approval
from union_v1_9_5e import build
from native_v1_9_5f import checked_token,header,selected_payload

class Response:
    def __init__(self,s,status=206,headers=None,short=False):
        self.status=status;self.reads=0;self.left=s['bytes'];self.short=short
        self.headers={'Content-Range':f"bytes {s['start']}-{s['end']}/4213512736",'Content-Length':str(s['bytes'])}
        if headers:self.headers.update(headers)
    def getheader(self,k,default=None):return self.headers.get(k,default)
    def getheaders(self):return list(self.headers.items())
    def read(self,n):
        self.reads+=1
        if self.short:return b''
        take=min(n,self.left);self.left-=take;return bytes(take)

class Connection:
    def __init__(self,r):self.r=r;self.requests=0;self.closed=False
    def request(self,*a,**k):self.requests+=1
    def getresponse(self):return self.r
    def close(self):self.closed=True

class GateTests(unittest.TestCase):
    def setUp(self):
        self.p=plan();self.p['ranges'][0]['expected_sha256']=hashlib.sha256(bytes(8192)).hexdigest()
        self.tmp=tempfile.TemporaryDirectory();self.path=Path(self.tmp.name)/'journal.jsonl'
        self.j=Journal(self.path,CAP,11);self.cancel=threading.Event()
    def tearDown(self):self.j.close();self.tmp.cleanup()
    def transfer(self,response):
        c=Connection(response)
        with patch('transfer_v1_9_5f.preflight',return_value=self.p):t=Transfer(self.j,self.cancel,lambda:None,None,lambda host:c)
        return t,c
    def test_exact_plan_and_vocab(self):
        p=plan();self.assertEqual(len(p['ranges']),41);self.assertEqual(sum(s['bytes']for s in p['ranges']),CAP)
        self.assertEqual(p['token_ids'],[50279,50280]);self.assertLess(max(p['token_ids']),p['vocabulary_count'])
    def test_independently_derived_second_row(self):
        s=plan()['ranges'][10];self.assertEqual((s['start'],s['end'],s['bytes']),(144223776,144224927,1152))
        self.assertEqual(s['type_name'],'Q4_K');self.assertEqual(s['bytes']//s['block_bytes'],8)
    def test_memory_includes_both_KV_and_source_owners(self):
        p=plan();self.assertEqual(sum(p['components'].values()),378545152);self.assertLess(p['component_plan'],CEILING)
        self.assertEqual(p['components']['two_KV_owners'],4194304)
    def test_approval_is_new_and_exact(self):
        p=plan();a={'approved':True,'milestone':'V1.9.5F Gate B','scope_sha256':scope(p),'question_id':'unit-test-only','answer':'Approve Gate B only'}
        approval(p,a);a['milestone']='V1.9.5C Gate B'
        with self.assertRaises(RuntimeError):approval(p,a)
        a['milestone']='V1.9.5F Gate B';a['scope_sha256']='wrong'
        with self.assertRaises(RuntimeError):approval(p,a)
        a['scope_sha256']=scope(p);a['answer']='Approve this exact run'
        approval(p,a)
        a['answer']='Approve a different scope'
        with self.assertRaises(RuntimeError):approval(p,a)
    def test_no_live_factory_default(self):
        with self.assertRaises(RuntimeError):Transfer(self.j,self.cancel,lambda:None,None)
    def test_valid_partial_receipt_and_no_retry(self):
        r=Response(self.p['ranges'][0]);t,c=self.transfer(r);q=bytearray(8192);t.fetch_one(0,q,0)
        self.assertEqual(t.used,8192);self.assertTrue(c.closed);self.assertEqual(replay(self.path)['charged_body_bytes'],8192)
        with self.assertRaises(ValueError):t.fetch_one(0,q,0)
    def test_full_file_status_rejected_without_consumption(self):
        r=Response(self.p['ranges'][0],200);t,c=self.transfer(r)
        with self.assertRaises(ValueError):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(r.reads,0);self.assertTrue(c.closed)
    def test_wrong_content_range_rejected(self):
        r=Response(self.p['ranges'][0],headers={'Content-Range':'bytes 0-8191/4213512736'});t,_=self.transfer(r)
        with self.assertRaises(ValueError):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(r.reads,0)
    def test_oversized_length_rejected(self):
        r=Response(self.p['ranges'][0],headers={'Content-Length':'4213512736'});t,_=self.transfer(r)
        with self.assertRaises(ValueError):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(r.reads,0)
    def test_encoding_and_chunked_rejected(self):
        r=Response(self.p['ranges'][0],headers={'Transfer-Encoding':'chunked'});t,_=self.transfer(r)
        with self.assertRaises(RuntimeError):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(r.reads,0)
    def test_unsafe_redirect_rejected_without_body(self):
        r=Response(self.p['ranges'][0],302,{'Location':'https://unapproved.example/weights'});t,_=self.transfer(r)
        with self.assertRaises(ValueError):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(r.reads,0)
    def test_redirect_hops_bound(self):
        r=Response(self.p['ranges'][0],302,{'Location':self.p['url']});t,c=self.transfer(r)
        with self.assertRaises(RuntimeError):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(c.requests,2);self.assertEqual(r.reads,0)
    def test_cancel_before_request(self):
        r=Response(self.p['ranges'][0]);t,c=self.transfer(r);self.cancel.set()
        with self.assertRaises(RuntimeError):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(c.requests,0)
    def test_cancel_after_active_read_charges_full_reservation(self):
        r=Response(self.p['ranges'][0]);original=r.read
        def read(n):
            b=original(n);self.cancel.set();return b
        r.read=read;t,c=self.transfer(r)
        with self.assertRaises(RuntimeError):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(c.requests,1);self.assertTrue(c.closed)
        self.assertEqual(replay(self.path)['charged_body_bytes'],8192)
    def test_short_body_fully_charged(self):
        r=Response(self.p['ranges'][0],short=True);t,c=self.transfer(r)
        with self.assertRaises(RuntimeError):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(replay(self.path)['charged_body_bytes'],8192)
    def test_hash_mismatch_rejected(self):
        self.p['ranges'][0]['expected_sha256']='bad';r=Response(self.p['ranges'][0]);t,c=self.transfer(r)
        with self.assertRaises(RuntimeError):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(replay(self.path)['charged_body_bytes'],8192)
    def test_buffer_bound_before_request(self):
        r=Response(self.p['ranges'][0]);t,c=self.transfer(r)
        with self.assertRaises(ValueError):t.fetch_one(0,bytearray(8191),0)
        self.assertEqual(c.requests,0)
    def test_synthetic_native_gate_passed(self):
        r=json.loads((OUT/'synthetic-ready.json').read_text());self.assertTrue(not r['full_model_executed'] and r['full_prefill_sequence_exact'])
        self.assertEqual(r['max_absolute'],0);self.assertEqual(r['prefix_summary']['live_engines'],0)
    def test_union_refuses_synthetic_ids(self):
        with self.assertRaises(ValueError):build({'native_summary':{'synthetic_weights':True}})
    def test_union_descriptor_arithmetic_with_fictional_test_route(self):
        # Only validates metadata arithmetic; never persisted or called a discovered learned route.
        s={'native_summary':{'synthetic_weights':False},'original_ids':[list(range(8)),list(range(4,12))],'gate_bits':[[0]*8]*2}
        p=build(s);self.assertEqual(p['distinct_experts'],12);self.assertEqual(len(p['ranges']),36)
        self.assertEqual(p['expert_bytes'],12*4079616);self.assertEqual(p['fresh_prefix_bytes_required'],plan()['prefix_bytes'])
        self.assertEqual(len({(r['expert'],r['projection'])for r in p['ranges']}),36)
        self.assertFalse(p['Gate_A_raw_weights_available_after_exit'])

class BoundaryTests(unittest.TestCase):
    def test_selected_byte_ranges_follow_original_expert_and_projection(self):
        p=plan();q=bytearray(CAP);at=0;hashes=[]
        for s in p['ranges']:
            q[at]=s['index'];hashes.append(hashlib.sha256(memoryview(q)[at:at+s['bytes']]).hexdigest());at+=s['bytes']
        rows=[json.loads(x)for x in(Path(__file__).resolve().parents[1]/'artifacts/v1_9_5e/gate-a-live/native.jsonl').read_text(encoding='utf-8').splitlines()]
        # Fictional marker bytes test range addressing only; never sent to native kernels.
        wire,expected=selected_payload(q,rows[1],hashes);pos=16968+524288
        self.assertEqual(len(wire),33178984);self.assertEqual(len(expected),25)
        for expert in rows[1]['ids']:
            for role,length in enumerate((1179648,1179648,1720320)):
                index=11+p['union_ids'].index(expert)*3+role
                self.assertEqual(wire[pos],index);pos+=length
        self.assertEqual(pos+800,len(wire))
        q[0]^=1
        # Source outside selected range is irrelevant; mutation of the selected router must fail.
        router_at=sum(s['bytes']for s in p['ranges'][:8]);q[router_at]^=1
        with self.assertRaises(ValueError):selected_payload(q,rows[1],hashes)
    def test_fresh_expert_guard_before_network(self):
        p=plan();tmp=tempfile.TemporaryDirectory();j=Journal(Path(tmp.name)/'j',CAP,41)
        try:
            t=Transfer(j,threading.Event(),lambda:None,None,lambda host:None);t.next=11
            with self.assertRaises(RuntimeError):t.fetch_one(11,bytearray(p['ranges'][11]['bytes']),0)
            self.assertEqual(t.requests,0)
        finally:j.close();tmp.cleanup()
    def test_no_duplicate_shared_expert_requests(self):
        p=plan();self.assertEqual(p['union_ids'],[6,13,18,31,32,39,41,47,53,63])
        keys={(s['expert'],s['projection'])for s in p['ranges'][11:]};self.assertEqual(len(keys),30)
        self.assertEqual(sum(s['bytes']for s in p['ranges'][11:]),40796160)
    def test_native_software_gate_reports_complete_layers_and_faults(self):
        r=json.loads((OUT/'synthetic-ready.json').read_text());self.assertEqual(r['primary_comparisons'],52);self.assertEqual(r['primary_finite_values'],192787)
        for s in r['suffix_summaries']:
            self.assertEqual(len(s['synthetic_safety_tests']),9);self.assertEqual(s['cache_hits'],1024);self.assertEqual(s['cache_misses'],1024)
    def test_prefill_uses_prefill_reference_not_unobservable_seq_logits(self):
        rows=[json.loads(x)for x in(Path(__file__).resolve().parents[1]/'artifacts/v1_9_5e/gate-a-live/native.jsonl').read_text(encoding='utf-8').splitlines()]
        for token in range(2):checked_token(rows[token],token,False);checked_token(rows[token+2],token,False)
        bad=copy.deepcopy(rows[0]);bad['gate_bits'][0]^=1
        with self.assertRaises(ValueError):checked_token(bad,0,False)
    def test_owned_header_carries_unmodified_route_bits(self):
        r=json.loads((OUT/'synthetic-live/token0.json').read_text());rows=[json.loads(x)for x in(OUT/'synthetic-live/prefix.jsonl').read_text().splitlines()];wire=header(rows[0])
        self.assertEqual(len(wire),16968)
        self.assertEqual(list(__import__('struct').unpack('<8i',wire[16392:16424])),r['expert_ids'])

if __name__=='__main__':unittest.main()
