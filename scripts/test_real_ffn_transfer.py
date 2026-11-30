"""Offline trusted transport tests. No checkpoint requests or learned code execution."""
import hashlib,http.client,importlib.util,json,tempfile,threading,unittest
from pathlib import Path
from unittest.mock import Mock,patch
import real_ffn_transfer as t

def specs():return [{'role':r,'start':i*1000,'length':n,'expected_local_sha':None} for i,(r,n) in enumerate([('gate',144),('up',144),('down',210)])]
def response(spec,data=None,status=206):
    r=Mock(status=status);headers={'Content-Range':f"bytes {spec['start']}-{spec['start']+spec['length']-1}/{t.FILE_BYTES}",'Content-Length':str(spec['length'])}
    r.getheaders.return_value=list(headers.items());r.getheader.side_effect=lambda k:headers.get(k);r.read.return_value=data if data is not None else bytes(spec['length']);return r
class Tests(unittest.TestCase):
    def test_real_preflight_ranges_without_network(self):
        r=t.preflight();self.assertEqual(sum(x['length'] for x in r),4079616);self.assertEqual([x['start'] for x in r],[268433952,344463904,159955488]);self.assertEqual(r[0]['expected_local_sha'],t.OLD_GATE)
    def test_complete_shared_ledger(self):
        ranges=specs();responses=[response(s) for s in ranges];connections=[Mock(getresponse=Mock(return_value=r)) for r in responses]
        with patch.object(t,'TOTAL',498),patch.object(t.http.client,'HTTPSConnection',side_effect=connections):
            transfer=t.Transfer(threading.Event());data,digests=transfer.fetch(ranges)
        self.assertEqual(len(data),498);self.assertEqual(transfer.used,498);self.assertEqual(len(digests),3);self.assertTrue(all(c.close.called for c in connections))
    def test_full_response_rejected_without_body_or_retry(self):
        r=response(specs()[0],status=200);c=Mock(getresponse=Mock(return_value=r))
        with patch.object(t,'TOTAL',498),patch.object(t.http.client,'HTTPSConnection',return_value=c) as factory:
            transfer=t.Transfer(threading.Event())
            with self.assertRaises(ValueError):transfer.fetch(specs())
        r.read.assert_not_called();self.assertEqual(factory.call_count,1);self.assertEqual(transfer.used,0);c.close.assert_called_once()
    def test_incomplete_body_charged_no_retry(self):
        r=response(specs()[0]);r.read.side_effect=http.client.IncompleteRead(b'x'*17,127);c=Mock(getresponse=Mock(return_value=r))
        with patch.object(t,'TOTAL',498),patch.object(t.http.client,'HTTPSConnection',return_value=c) as factory:
            transfer=t.Transfer(threading.Event())
            with self.assertRaises(http.client.IncompleteRead):transfer.fetch(specs())
        self.assertEqual(transfer.used,17);self.assertEqual(factory.call_count,1);c.close.assert_called_once()
    def test_cancel_before_and_after_active_read(self):
        cancel=threading.Event();cancel.set();transfer=t.Transfer(cancel)
        with patch.object(t.http.client,'HTTPSConnection') as factory:
            with self.assertRaises(t.Cancelled):transfer.fetch(specs())
            factory.assert_not_called()
        cancel.clear();r=response(specs()[0])
        def finish(*_):cancel.set();return bytes(144)
        r.read.side_effect=finish;c=Mock(getresponse=Mock(return_value=r))
        with patch.object(t,'TOTAL',498),patch.object(t.http.client,'HTTPSConnection',return_value=c):
            transfer=t.Transfer(cancel)
            with self.assertRaises(t.Cancelled):transfer.fetch(specs())
        self.assertEqual(transfer.used,144);self.assertEqual(len(transfer.records),1);c.close.assert_called_once()
    def test_historical_hash_mismatch_stops_other_ranges(self):
        ranges=specs();ranges[0]['expected_local_sha']='wrong';r=response(ranges[0]);c=Mock(getresponse=Mock(return_value=r))
        with patch.object(t,'TOTAL',498),patch.object(t.http.client,'HTTPSConnection',return_value=c) as factory:
            with self.assertRaises(ValueError):t.Transfer(threading.Event()).fetch(ranges)
        self.assertEqual(factory.call_count,1)
    def test_unsafe_redirect_and_missing_projection(self):
        r=Mock(status=302);r.getheader.side_effect=lambda k:'https://evil.example/x' if k=='Location' else None;c=Mock(getresponse=Mock(return_value=r))
        with patch.object(t,'TOTAL',498),patch.object(t.http.client,'HTTPSConnection',return_value=c) as factory:
            with self.assertRaises(ValueError):t.Transfer(threading.Event()).fetch(specs())
            self.assertEqual(factory.call_count,1)
        with self.assertRaises(ValueError):t.Transfer(threading.Event()).fetch(specs()[:2])
    def test_wrong_source_or_partial_report_rejected(self):
        report={'projection_sha256':['a','b','c'],'original_layer':0,'original_expert':3,'weight_payload_bytes':t.TOTAL,'comparison':[{'bit_exact':True}]*5};t.validate_report(report,['a','b','c']);report['original_expert']=2
        with self.assertRaises(ValueError):t.validate_report(report,['a','b','c'])
    def test_child_timeout_leaves_receipt_not_parity(self):
        spec=importlib.util.spec_from_file_location('fixed_ffn_runner',t.ROOT/'scripts/run-approved-real-ffn.py');runner=importlib.util.module_from_spec(spec);spec.loader.exec_module(runner)
        with tempfile.TemporaryDirectory() as td,patch.object(runner.signal,'signal'),patch('pathlib.Path.is_file',return_value=True):
            runner.OUT=Path(td)/'run';fake=Mock(used=0,records=[]);fake.fetch.return_value=(b'not-weights',[])
            with patch.object(runner,'Transfer',return_value=fake),patch.object(runner.subprocess,'run',side_effect=runner.subprocess.TimeoutExpired('owned-fixture',15)) as child:
                with self.assertRaises(runner.subprocess.TimeoutExpired):runner.main()
            self.assertTrue((runner.OUT/'receipts.json').is_file());self.assertFalse((runner.OUT/'parity.json').exists());self.assertEqual(child.call_args.kwargs['timeout'],15)
if __name__=='__main__':unittest.main()
