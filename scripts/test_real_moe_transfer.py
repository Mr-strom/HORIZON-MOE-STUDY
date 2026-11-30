"""Gate B HTTP is MOCKED. No learned bytes or network in this suite."""
import tempfile,threading,unittest
from pathlib import Path
from horizon_source_journal import Journal,replay
from real_moe_plan import preflight_b,TRANSFER_BYTES
from real_moe_transfer import Transfer
from real_router_plan import FILE_BYTES


class Response:
    def __init__(self,s,status=206,extra=None,short=False,flag=None):
        self.status=status;self.remaining=17 if short else s['bytes'];self.reads=0;self.flag=flag
        self.headers={'Content-Length':str(s['bytes']),'Content-Range':f"bytes {s['start']}-{s['end']}/{FILE_BYTES}"};self.headers.update(extra or {})
    def getheader(self,n,default=None):return self.headers.get(n,default)
    def getheaders(self):return list(self.headers.items())
    def read(self,n):
        self.reads+=1;n=min(n,self.remaining);self.remaining-=n
        if self.flag:self.flag.set()
        return bytes(n)


class Connection:
    def __init__(self,r,j):self.r,self.j=r,j
    def request(self,*a,**kw):assert replay(self.j.path)['charged_body_bytes']>0
    def getresponse(self):return self.r
    def close(self):pass


class Tests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.j=Journal(Path(self.tmp.name)/'journal.jsonl',TRANSFER_BYTES,25);self.flag=threading.Event();self.plan=preflight_b()
    def tearDown(self):self.j.close();self.tmp.cleanup()
    def transfer(self,responses,memory=lambda:None):
        seq=iter(responses)
        return Transfer(self.j,self.flag,memory,lambda _:None,lambda host:Connection(next(seq),self.j))
    def test_exact_twenty_five_ranges_and_checked_memory_totals(self):
        self.assertEqual(len(self.plan['ranges']),25);self.assertEqual(sum(r['bytes']for r in self.plan['ranges']),TRANSFER_BYTES);self.assertLess(self.plan['named_component_plan'],self.plan['named_component_ceiling'])
    def test_two_ranges_share_one_cumulative_charge(self):
        a,b=self.plan['ranges'][1:3];t=self.transfer([Response(a),Response(b)]);q=bytearray(a['bytes']+b['bytes']);t.fetch_one(1,q,0);t.fetch_one(2,q,a['bytes']);self.assertEqual(t.used,len(q));self.assertEqual(replay(self.j.path)['charged_body_bytes'],len(q))
    def test_full_response_and_wrong_range_rejected_before_body(self):
        a=self.plan['ranges'][1];r=Response(a,status=200);t=self.transfer([r])
        with self.assertRaises(Exception):t.fetch_one(1,bytearray(a['bytes']),0)
        self.assertEqual(r.reads,0)
    def test_oversize_declared_length_rejected_without_consuming(self):
        a=self.plan['ranges'][1];r=Response(a,extra={'Content-Length':str(a['bytes']+1)});t=self.transfer([r])
        with self.assertRaises(Exception):t.fetch_one(1,bytearray(a['bytes']),0)
        self.assertEqual(r.reads,0)
    def test_short_failed_body_charged_full_reservation(self):
        a=self.plan['ranges'][1];t=self.transfer([Response(a,short=True)])
        with self.assertRaises(Exception):t.fetch_one(1,bytearray(a['bytes']),0)
        self.assertEqual(replay(self.j.path)['charged_body_bytes'],a['bytes'])
    def test_cancelled_active_read_counted_and_not_published(self):
        a=self.plan['ranges'][1];t=self.transfer([Response(a,flag=self.flag)])
        with self.assertRaises(Exception):t.fetch_one(1,bytearray(a['bytes']),0)
        self.assertEqual(t.used,65536);self.assertEqual(replay(self.j.path)['charged_body_bytes'],a['bytes'])
    def test_unsafe_redirect_never_read(self):
        a=self.plan['ranges'][1];r=Response(a,status=302,extra={'Location':'https://example.invalid/weights'});t=self.transfer([r])
        with self.assertRaises(Exception):t.fetch_one(1,bytearray(a['bytes']),0)
        self.assertEqual(r.reads,0)
    def test_safe_redirect_queries_are_not_persisted(self):
        a=self.plan['ranges'][1];r=Response(a,status=302,extra={'Location':'https://us.aws.cdn.hf.co/source?secret=do-not-save'});t=self.transfer([r,Response(a)]);t.fetch_one(1,bytearray(a['bytes']),0);self.assertEqual(t.requests,2);self.assertNotIn('do-not-save',self.j.path.read_text())
    def test_low_ram_before_request_reserves_nothing(self):
        def low():raise RuntimeError('RAM')
        a=self.plan['ranges'][1];t=self.transfer([],low)
        with self.assertRaises(Exception):t.fetch_one(1,bytearray(a['bytes']),0)
        self.assertEqual(replay(self.j.path)['charged_body_bytes'],0)
    def test_frozen_whitelist_cannot_be_changed_by_display_plan(self):
        a=self.plan['ranges'][1];t=self.transfer([Response(a)]);t.plan['ranges'][1]['start']=0;self.assertEqual(t.ranges[1]['start'],a['start'])
    def test_router_must_pass_before_any_expert_fetch(self):
        t=self.transfer([])
        calls=[]
        def fake(index,q,offset):calls.append(index);return 'fake'
        def reject(_):raise RuntimeError('wrong router')
        t.fetch_one=fake;t.router_check=reject
        with self.assertRaises(RuntimeError):t.fetch()
        self.assertEqual(calls,[0])


if __name__=='__main__':unittest.main()
