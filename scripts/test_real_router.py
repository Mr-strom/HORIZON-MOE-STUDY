"""Offline metadata/HTTP mocks and a SYNTHETIC F32 native-router preflight."""
import hashlib
import json
import struct
import subprocess
import sys
import tempfile
import threading
import unittest
from pathlib import Path
from horizon_source_journal import Journal,replay
from real_router_plan import ROOT,START,LENGTH,FILE_BYTES,preflight,selected_ranges
from real_router_transfer import Transfer


class Response:
    def __init__(self,status=206,body=None,extra=None):
        self.status=status;self.body=bytes(LENGTH) if body is None else body;self.reads=0
        self.headers={"Content-Length":str(LENGTH),"Content-Range":f"bytes {START}-{START+LENGTH-1}/{FILE_BYTES}"}
        self.headers.update(extra or {})
    def getheader(self,name,default=None):return self.headers.get(name,default)
    def getheaders(self):return list(self.headers.items())
    def read(self,n):
        self.reads+=1;b,self.body=self.body[:n],self.body[n:];return b


class Connection:
    def __init__(self,r,path):self.r=r;self.path=path
    def request(self,*args,**kwargs):
        assert replay(self.path)["charged_body_bytes"]==LENGTH
        assert kwargs["headers"]["Range"]==f"bytes={START}-{START+LENGTH-1}"
    def getresponse(self):return self.r
    def close(self):pass


class Tests(unittest.TestCase):
    def attempt(self,response,success=False,cancelled=False):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"journal.jsonl";j=Journal(path,LENGTH,1);flag=threading.Event()
            if cancelled:flag.set()
            t=Transfer(j,flag,lambda host:Connection(response,path))
            try:
                if success:
                    b,h=t.fetch();self.assertEqual(len(b),LENGTH);self.assertEqual(h,hashlib.sha256(b).hexdigest())
                else:
                    with self.assertRaises(Exception):t.fetch()
            finally:j.close()
            self.assertEqual(replay(path)["charged_body_bytes"],LENGTH)
    def test_exact_metadata_and_all_selected_ranges(self):
        self.assertEqual(preflight()["inclusive_end"],340916767)
        for offset in range(0,64,8):
            ranges=selected_ranges(list(range(offset,offset+8)))
            self.assertEqual(len(ranges),24);self.assertEqual(sum(x["bytes"] for x in ranges),32636928)
    def test_invalid_selection_rejected(self):
        for ids in ([0]*8,list(range(7)),list(range(1,8))+[64]):
            with self.assertRaises(ValueError):selected_ranges(ids)
    def test_exact_partial_and_durable_charge(self):self.attempt(Response(),success=True)
    def test_full_response_rejected_before_body(self):
        r=Response(status=200);self.attempt(r);self.assertEqual(r.reads,0)
    def test_wrong_range_or_length_rejected_before_body(self):
        for h in ({"Content-Range":"bytes 0-3/4"},{"Content-Length":str(LENGTH+1)}):
            r=Response(extra=h);self.attempt(r);self.assertEqual(r.reads,0)
    def test_unsafe_redirect_rejected(self):
        r=Response(status=302,extra={"Location":"https://example.invalid/weight"});self.attempt(r);self.assertEqual(r.reads,0)
    def test_short_transfer_charged_in_full(self):self.attempt(Response(body=b"short"))
    def test_cancel_before_request(self):
        r=Response();self.attempt(r,cancelled=True);self.assertEqual(r.reads,0)
    def test_native_synthetic_f32_router_matches_reference_without_experts(self):
        # Synthetic fixture only: never substituted for Gate A learned-weight evidence.
        data=b"".join(struct.pack('<f',((i*11+7)%47-23)/128) for i in range(LENGTH//4))
        r=subprocess.run([sys.executable,"-B",str(ROOT/"scripts/native_router_child.py")],input=data,
                         capture_output=True,timeout=15,cwd=ROOT,creationflags=0x08000000)
        self.assertEqual(r.returncode,0,r.stderr.decode(errors="replace"))
        report=json.loads(r.stdout);self.assertTrue(report["primary_reference_bit_exact"])
        self.assertEqual(report["expert_ffns_executed"],0);self.assertEqual(len(report["expert_ids"]),8)


if __name__=="__main__":unittest.main()
