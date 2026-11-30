"""MOCK transport and offline handoff checks. No Gate B requests."""
import copy,json,sys,tempfile,threading,unittest
from pathlib import Path
from unittest.mock import patch
from plan_v1_9_5c_layer import ROOT,OUT,preflight,BODY_CAP
sys.path.insert(0,str(OUT))
from layer_transfer import Transfer
from horizon_source_journal import Journal,replay
from test_real_moe_transfer import Response,Connection
from native_v1_9_5c import same_prefix,state_wire,validate_suffix,child
from run_approved_v1_9_5c import verify_approval,scope,main


class Tests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.flag=threading.Event();self.p=preflight()
        self.j=Journal(Path(self.tmp.name)/'j',BODY_CAP,34)
    def tearDown(self):self.j.close();self.tmp.cleanup()
    def transport(self,responses):
        it=iter(responses)
        t=Transfer(self.j,self.flag,lambda:None,lambda q,h:None,lambda host:Connection(next(it),self.j))
        return t
    def expert_transport(self,responses):
        t=self.transport(responses);t.next=10;t.prefix_verified=True;return t
    def test_all34_ranges_and_gate(self):
        t=self.transport([]);self.assertEqual(len(t.ranges),34)
        t.next=10
        with self.assertRaises(RuntimeError):t.fetch_one(10,bytearray(1179648),0)
        self.assertEqual(replay(self.j.path)['charged_body_bytes'],0)
    def test_expert206_local_hash_and_shared_budget(self):
        a,b=self.p['ranges'][10:12];t=self.expert_transport([Response(a),Response(b)]);q=bytearray(a['bytes']+b['bytes'])
        t.fetch_one(10,q,0);t.fetch_one(11,q,a['bytes']);self.assertEqual(t.used,len(q));self.assertEqual(replay(self.j.path)['charged_body_bytes'],len(q))
    def test_full_response_denied_before_read(self):
        a=self.p['ranges'][10];r=Response(a,status=200);t=self.expert_transport([r])
        with self.assertRaises(Exception):t.fetch_one(10,bytearray(a['bytes']),0)
        self.assertEqual(r.reads,0)
    def test_wrong_partial_range_denied(self):
        a=self.p['ranges'][10];r=Response(a,extra={'Content-Range':'bytes 0-1/4213512736'});t=self.expert_transport([r])
        with self.assertRaises(Exception):t.fetch_one(10,bytearray(a['bytes']),0)
        self.assertEqual(r.reads,0)
    def test_chunked_encoding_denied_before_body(self):
        a=self.p['ranges'][10];r=Response(a,extra={'Transfer-Encoding':'chunked'});t=self.expert_transport([r])
        with self.assertRaises(Exception):t.fetch_one(10,bytearray(a['bytes']),0)
        self.assertEqual(r.reads,0)
    def test_short_and_cancelled_reads_charge_full(self):
        a=self.p['ranges'][10];t=self.expert_transport([Response(a,short=True)])
        with self.assertRaises(Exception):t.fetch_one(10,bytearray(a['bytes']),0)
        self.assertEqual(replay(self.j.path)['charged_body_bytes'],a['bytes'])
    def test_active_cancel_no_publication(self):
        a=self.p['ranges'][10];t=self.expert_transport([Response(a,flag=self.flag)])
        with self.assertRaises(Exception):t.fetch_one(10,bytearray(a['bytes']),0)
        self.assertEqual(t.used,65536);self.assertEqual(t.next,10)
    def test_failed_prefix_blocks_all_experts(self):
        t=self.transport([]);calls=[]
        def fake(i,q,offset):calls.append(i);return 'mock'
        def reject(q,h):raise RuntimeError('fresh prefix differs')
        t.fetch_one=fake;t.prefix_check=reject
        with self.assertRaises(RuntimeError):t.fetch()
        self.assertEqual(calls,list(range(10)))
    def test_unsafe_redirect_no_body(self):
        a=self.p['ranges'][10];r=Response(a,status=302,extra={'Location':'https://example.invalid/weight'});t=self.expert_transport([r])
        with self.assertRaises(Exception):t.fetch_one(10,bytearray(a['bytes']),0)
        self.assertEqual(r.reads,0)
    def test_contingent_approval_scoped(self):
        a=json.loads((OUT/'gate-b-approval.json').read_text());verify_approval(self.p,a)
        a['scope_sha256']='wrong'
        with self.assertRaises(RuntimeError):verify_approval(self.p,a)
    def test_missing_software_gate_stops_before_http(self):
        with tempfile.TemporaryDirectory()as d:
            p=Path(d);(p/'gate-b-approval.json').write_bytes((OUT/'gate-b-approval.json').read_bytes())
            with patch('run_approved_v1_9_5c.OUT',p),patch('http.client.HTTPSConnection')as http:
                with self.assertRaises(FileNotFoundError):main()
                http.assert_not_called()
    def test_current_prefix_bits_exact_and_changed_input_rejected(self):
        a=json.loads((ROOT/'artifacts/v1_9_5b/gate-a-live/native.stdout.json').read_text());same_prefix(a,a)
        b=copy.deepcopy(a);b['reference_stages']['input']['values'][0]+=1
        with self.assertRaises(ValueError):same_prefix(a,b)
        self.assertEqual(len(state_wire(a)),16392)
    def test_bad_state_shape_rejected(self):
        a={'reference_stages':{'ffn_norm':{'values':[1]},'ffn_inp':{'values':[1]}}}
        with self.assertRaises(ValueError):state_wire(a)
    def test_actual_synthetic_layer_report_passes_and_partial_rejected(self):
        p=json.loads((OUT/'synthetic-prefix.json').read_text());s=json.loads((OUT/'synthetic-layer-suffix.json').read_text());validate_suffix(s,p,True)
        s['comparison'].pop()
        with self.assertRaises(ValueError):validate_suffix(s,p,True)
    def test_prelaunch_cancel_does_not_start_child(self):
        self.flag.set()
        with patch('native_v1_9_5c.subprocess.Popen')as launch:
            with self.assertRaises(RuntimeError):child('suffix',b'',True,self.flag)
            launch.assert_not_called()


if __name__=='__main__':unittest.main()
