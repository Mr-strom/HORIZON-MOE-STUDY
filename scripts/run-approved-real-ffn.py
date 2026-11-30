"""Requires explicit V1.8.6 three-range approval; no automatic retries."""
import json
import signal
import subprocess
import threading
from real_ffn_transfer import ROOT,URL,TOTAL,NAMED_CEILING,Transfer,preflight,validate_report,Cancelled

OUT=ROOT/'artifacts/v1_8_6-real-ffn'
def main():
    ranges=preflight();exe=ROOT/'target/debug/real_ffn.exe'
    if not exe.is_file():raise RuntimeError('Build fixed real FFN runner first')
    if OUT.exists():raise RuntimeError('Evidence exists; no retry/overwrite')
    cancel=threading.Event()
    def stop(*_):cancel.set()
    signal.signal(signal.SIGINT,stop)
    if hasattr(signal,'SIGBREAK'):signal.signal(signal.SIGBREAK,stop)
    transfer=Transfer(cancel);OUT.mkdir()
    try:
        data,digests=transfer.fetch(ranges)
        transfer.check()
        result=subprocess.run([str(exe)],input=data,capture_output=True,timeout=15,cwd=ROOT)
        del data
        if len(result.stdout)>1048576 or len(result.stderr)>65536:raise RuntimeError('Native output cap')
        (OUT/'native.stderr.log').write_bytes(result.stderr)
        if result.returncode:raise RuntimeError(f'Owned native fixture failed {result.returncode}; no new reads')
        if cancel.is_set():raise Cancelled('Completed child reaped; cancelled report suppressed')
        report=json.loads(result.stdout);validate_report(report,digests)
        (OUT/'parity.json').write_bytes(result.stdout)
        print(f'Real FFN completed: {transfer.used} body bytes, bit-exact native CPU parity; independent weight authenticity unproven.')
    finally:
        text=json.dumps({'source':URL,'ranges':ranges,'body_cap':TOTAL,'body_bytes':transfer.used,'named_buffer_ceiling':NAMED_CEILING,'cancelled':cancel.is_set(),'requests':transfer.records},indent=2)
        if len(text)>65536:raise RuntimeError('Receipt limit')
        (OUT/'receipts.json').write_text(text,encoding='utf-8')
if __name__=='__main__':main()
