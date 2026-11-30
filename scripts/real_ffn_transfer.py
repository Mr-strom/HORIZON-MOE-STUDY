"""Fixed three-range research transport. No UI/import into production Horizon."""
import hashlib
import http.client
import json
import ssl
import time
from pathlib import Path
from urllib.parse import urljoin
from olmoe_metadata_reader import URL,FILE_BYTES,validate_url,validate_response

ROOT=Path(__file__).resolve().parents[1]
TOTAL=4079616
NAMED_CEILING=48*1024*1024
OLD_GATE='de99b47618679ec59d53812d85609d7b84fcfe4ccb583c85b5493f3f87c754a8'
EXPECTED=((268433952,1179648,12),(344463904,1179648,12),(159955488,1720320,14))

def preflight():
    path=ROOT/'crates/horizon-cache-prototype/fixtures/olmoe-e26cdcd-metadata.json'
    with path.open('rb') as f:raw=f.read(1048577)
    if len(raw)>1048576 or hashlib.sha256(raw).hexdigest()!='e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8':
        raise ValueError('Pinned descriptor snapshot mismatch')
    m=json.loads(raw)
    if m['revision']!='e26cdcd7368f20a8d5eb5926e07242ac69844819' or m['file']!='OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf' or m['file_bytes']!=FILE_BYTES or m['data_offset']!=1782304:
        raise ValueError('Checkpoint identity mismatch')
    if URL!=f"https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/{m['revision']}/{m['file']}":
        raise ValueError('Pinned endpoint mismatch')
    result=[]
    for role,(start,length,kind) in zip(('gate','up','down'),EXPECTED):
        t=next(t for t in m['tensors'] if t['name']==f'blk.0.ffn_{role}_exps.weight')
        dims=[1024,2048,64] if role=='down' else [2048,1024,64]
        block_bytes=210 if kind==14 else 144
        row=dims[0]//256*block_bytes
        independent=row*dims[1]
        absolute=m['data_offset']+t['relative_offset']+3*independent
        if (t['dims']!=dims or t['type']!=kind or t['strides']!=[block_bytes,row,independent,independent*64]
                or t['bytes']!=independent*64 or t['absolute_offset']!=m['data_offset']+t['relative_offset']
                or absolute!=start or length!=independent or start%32 or length%block_bytes
                or start+length>t['absolute_offset']+t['bytes'] or start+length>FILE_BYTES):
            raise ValueError('Real projection descriptor/range disagreement')
        result.append({'role':role,'start':start,'length':length,'type':kind,'expected_local_sha':OLD_GATE if role=='gate' else None})
    if sum(r['length'] for r in result)!=TOTAL or 3*TOTAL+8*1024*1024+8*1024*1024+4*1024*1024+8*1024*1024+131072>NAMED_CEILING:
        raise ValueError('Transfer/allocation plan mismatch')
    return result

class Cancelled(RuntimeError):pass

class Transfer:
    def __init__(self,cancel):
        self.cancel=cancel;self.used=0;self.records=[];self.deadline=time.monotonic()+120
    def check(self):
        if self.cancel.is_set():raise Cancelled('Cancellation requested; no more requests/results')
        if time.monotonic()>=self.deadline:raise RuntimeError('Transfer deadline')
    def fetch(self,ranges):
        self.check()
        if len(ranges)!=3 or sum(r['length'] for r in ranges)!=TOTAL:raise ValueError('Complete three-range plan required')
        quarantine=bytearray(TOTAL);at=0;digests=[]
        for spec in ranges:
            self.check();start=spec['start'];length=spec['length'];url=URL
            if length<=0 or start<0 or start+length>FILE_BYTES or self.used+length>TOTAL:raise ValueError('Shared range budget')
            for hop in range(4):
                self.check();p=validate_url(url)
                record={'role':spec['role'],'host':p.hostname,'start':start,'length':length,'body_bytes':0};self.records.append(record)
                if len(self.records)>12:raise RuntimeError('HTTP request cap')
                conn=http.client.HTTPSConnection(p.hostname,timeout=10,context=ssl.create_default_context())
                try:
                    conn.request('GET',p.path+('?' + p.query if p.query else ''),headers={
                        'Range':f'bytes={start}-{start+length-1}','Accept-Encoding':'identity','Cache-Control':'no-cache','User-Agent':'Horizon-real-FFN-research/1'})
                    response=conn.getresponse();record.update(status=response.status,content_range=response.getheader('Content-Range'),content_length=response.getheader('Content-Length'))
                    if response.status in (301,302,303,307,308):
                        location=response.getheader('Location')
                        if not location or hop==3:raise RuntimeError('Redirect limit')
                        url=urljoin(url,location);record['redirect_host']=validate_url(url).hostname;continue
                    validate_response(response.status,dict(response.getheaders()),start,length)
                    got=0
                    while got<length:
                        self.check()
                        try:block=response.read(min(65536,length-got,TOTAL-self.used))
                        except http.client.IncompleteRead as error:
                            self.used+=len(error.partial);record['body_bytes']+=len(error.partial);raise
                        self.used+=len(block);record['body_bytes']+=len(block)
                        self.check() # An active read may finish; charge its bytes, suppress cancelled data.
                        if not block or len(block)>length-got or self.used>TOTAL:raise RuntimeError('Short/oversized partial body')
                        quarantine[at+got:at+got+len(block)]=block;got+=len(block)
                    digest=hashlib.sha256(memoryview(quarantine)[at:at+length]).hexdigest();record['local_sha256']=digest
                    if spec.get('expected_local_sha') and digest!=spec['expected_local_sha']:raise ValueError('Historical gate consistency failure')
                    digests.append(digest);at+=length;break
                except Exception as error:
                    record['error']=str(error);raise
                finally:conn.close()
            else:raise RuntimeError('No acceptable partial response')
        self.check()
        if at!=TOTAL or self.used!=TOTAL:raise ValueError('Missing projection bytes')
        return bytes(quarantine),digests

def validate_report(report,digests):
    if report['projection_sha256']!=digests or report['original_layer']!=0 or report['original_expert']!=3 or report['weight_payload_bytes']!=TOTAL:
        raise ValueError('Transport/native source identity or hash disagreement')
    if len(report['comparison'])!=5 or not all(e['bit_exact'] for e in report['comparison']):raise ValueError('Native parity incomplete')
