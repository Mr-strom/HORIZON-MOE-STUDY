"""Offline V1.9.5B metadata, quarantine and MOCK HTTP safety tests. No weights/network."""
import copy
import hashlib
import json
import tempfile
import threading
import unittest
from pathlib import Path
from unittest.mock import patch
from horizon_source_journal import Journal,replay
from prefix_v1_9_5b_plan import preflight,BODY_BYTES,CEILING
from prefix_v1_9_5b_transfer import Transfer
from test_real_moe_transfer import Response,Connection
from run_v1_9_5b_native import wire,run
from run_approved_v1_9_5b_gate_a import check_approval,scope_digest,main as gated_main


class Tests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.j=Journal(Path(self.tmp.name)/'journal.jsonl',BODY_BYTES,10)
        self.flag=threading.Event();self.p=preflight()
    def tearDown(self):self.j.close();self.tmp.cleanup()
    def transfer(self,responses,memory=lambda:None):
        seq=iter(responses)
        return Transfer(self.j,self.flag,memory,lambda host:Connection(next(seq),self.j))
    def test_fixed_manifest_and_memory(self):
        self.assertEqual(len(self.p['ranges']),10);self.assertEqual(sum(s['bytes']for s in self.p['ranges']),BODY_BYTES)
        self.assertEqual(sum(self.p['memory'].values()),94638592);self.assertLess(self.p['component_plan'],CEILING)
        self.assertEqual(self.p['token'],50279);self.assertIsNone(self.p['selected_expert_ids'])
    def test_snapshot_revision_mismatch(self):
        from plan_v1_9_5_layer import load
        m=load();m['revision']='different'
        with patch('prefix_v1_9_5b_plan.load',return_value=m),self.assertRaises(ValueError):preflight()
    def test_wrong_quantization_or_stride(self):
        from plan_v1_9_5_layer import load
        for field,value in [('type',14),('strides',[144,999,999,999])]:
            m=load();next(t for t in m['tensors']if t['name']=='blk.0.attn_q.weight')[field]=value
            with patch('prefix_v1_9_5b_plan.load',return_value=m),self.assertRaises(ValueError):preflight()
    def test_live_network_disabled(self):
        with self.assertRaises(RuntimeError):Transfer(self.j,self.flag,lambda:None)
    def test_two_ranges_one_shared_budget(self):
        a,b=self.p['ranges'][:2];t=self.transfer([Response(a),Response(b)]);q=bytearray(a['bytes']+b['bytes'])
        t.fetch_one(0,q,0);t.fetch_one(1,q,a['bytes']);self.assertEqual(t.used,len(q));self.assertEqual(replay(self.j.path)['charged_body_bytes'],len(q))
    def test_full_response_or_wrong_range_rejected_before_body(self):
        a=self.p['ranges'][0]
        for status,headers in [(200,{}),(206,{'Content-Range':'bytes 0-8191/4213512736'})]:
            # Each case owns a fresh journal; failures cannot be retried.
            with tempfile.TemporaryDirectory()as d:
                j=Journal(Path(d)/'j',BODY_BYTES,10);r=Response(a,status=status,extra=headers)
                try:
                    t=Transfer(j,self.flag,lambda:None,lambda host:Connection(r,j))
                    with self.assertRaises(Exception):t.fetch_one(0,bytearray(a['bytes']),0)
                    self.assertEqual(r.reads,0)
                finally:j.close()
    def test_declared_oversize_rejected_before_read(self):
        a=self.p['ranges'][0];r=Response(a,extra={'Content-Length':str(a['bytes']+1)});t=self.transfer([r])
        with self.assertRaises(Exception):t.fetch_one(0,bytearray(a['bytes']),0)
        self.assertEqual(r.reads,0)
    def test_short_transfer_charged_full(self):
        a=self.p['ranges'][0];t=self.transfer([Response(a,short=True)])
        with self.assertRaises(Exception):t.fetch_one(0,bytearray(a['bytes']),0)
        self.assertEqual(t.used,17);self.assertEqual(replay(self.j.path)['charged_body_bytes'],a['bytes'])
    def test_cancelled_active_read_suppresses_publication(self):
        a=self.p['ranges'][0];t=self.transfer([Response(a,flag=self.flag)])
        with self.assertRaises(Exception):t.fetch_one(0,bytearray(a['bytes']),0)
        self.assertEqual(t.next,0);self.assertEqual(replay(self.j.path)['charged_body_bytes'],a['bytes'])
    def test_cancel_before_reservation(self):
        self.flag.set();t=self.transfer([])
        with self.assertRaises(Exception):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(replay(self.j.path)['charged_body_bytes'],0)
    def test_memory_before_request_reserves_nothing(self):
        def low():raise RuntimeError('pressure')
        t=self.transfer([],low)
        with self.assertRaises(Exception):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(replay(self.j.path)['charged_body_bytes'],0)
    def test_redirect_host_denied(self):
        a=self.p['ranges'][0];r=Response(a,status=302,extra={'Location':'https://example.invalid/weights'});t=self.transfer([r])
        with self.assertRaises(Exception):t.fetch_one(0,bytearray(8192),0)
        self.assertEqual(r.reads,0)
    def test_safe_redirect_does_not_log_signed_query(self):
        a=self.p['ranges'][0];r=Response(a,status=302,extra={'Location':'https://us.aws.cdn.hf.co/path?secret=do-not-save'});t=self.transfer([r,Response(a)])
        t.fetch_one(0,bytearray(8192),0);self.assertEqual(t.requests,2);self.assertNotIn('do-not-save',self.j.path.read_text())
    def test_no_skipped_range_or_retry(self):
        t=self.transfer([])
        with self.assertRaises(ValueError):t.fetch_one(1,bytearray(BODY_BYTES),0)
        self.assertEqual(replay(self.j.path)['charged_body_bytes'],0)
    def test_whitelist_frozen(self):
        t=self.transfer([]);t.plan['ranges'][0]['start']=0;self.assertEqual(t.ranges[0]['start'],146618912)
        with self.assertRaises(TypeError):t.ranges[0]['start']=0
    def test_wire_wrong_size_and_historical_router_hash(self):
        with self.assertRaises(ValueError):wire(bytes(1))
        with self.assertRaises(ValueError):wire(bytearray(BODY_BYTES))
    def test_cancelled_child_not_launched(self):
        self.flag.set()
        with patch('run_v1_9_5b_native.subprocess.Popen')as popen,self.assertRaises(RuntimeError):run(cancel=self.flag)
        popen.assert_not_called()
    def test_no_extra_cli_mode(self):
        with self.assertRaises(ValueError):run('--model')
    def test_approval_rejects_other_milestone_or_changed_scope(self):
        a={'milestone':'V1.9.5B Gate A','approved':True,'question_id':'call_mock','answer':'mock approval for offline test only','scope_sha256':scope_digest(self.p)}
        check_approval(a,self.p)
        for field,value in [('milestone','V1.9.4 Gate A'),('approved',False),('scope_sha256','wrong'),('question_id','')]:
            bad=dict(a);bad[field]=value
            with self.assertRaises(RuntimeError):check_approval(bad,self.p)
    def test_missing_approval_stops_before_any_native_or_http(self):
        with patch('run_approved_v1_9_5b_gate_a.OUT',Path(self.tmp.name)),patch('run_approved_v1_9_5b_gate_a.run')as native,patch('http.client.HTTPSConnection')as http:
            with self.assertRaises(RuntimeError):gated_main()
            native.assert_not_called();http.assert_not_called()


if __name__=='__main__':unittest.main()
