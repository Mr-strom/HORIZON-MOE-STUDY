"""Requires separate explicit approval: one pinned quarantined projection only."""
import hashlib,http.client,json,ssl,subprocess,time
from pathlib import Path
from urllib.parse import urljoin
from olmoe_metadata_reader import URL,validate_url,validate_response
ROOT=Path(__file__).resolve().parents[1]
START=268433952
LENGTH=1179648
def main():
    out=ROOT/'artifacts/v1_8_4-real-projection'
    if out.exists():raise RuntimeError('Evidence exists; no retry/overwrite')
    meta=ROOT/'crates/horizon-cache-prototype/fixtures/olmoe-e26cdcd-metadata.json'
    if hashlib.sha256(meta.read_bytes()).hexdigest()!='e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8':raise RuntimeError('Manifest identity mismatch')
    m=json.loads(meta.read_bytes())
    t=next(t for t in m['tensors'] if t['name']=='blk.0.ffn_gate_exps.weight')
    if (m['revision']!='e26cdcd7368f20a8d5eb5926e07242ac69844819' or m['file']!='OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf'
        or m['file_bytes']!=4213512736 or t['type']!=12 or t['dims']!=[2048,1024,64]
        or t['absolute_offset']+3*t['strides'][2]!=START or t['strides'][2]!=LENGTH
        or START+LENGTH-1!=269613599):raise RuntimeError('Pinned descriptor/range mismatch')
    exe=ROOT/'target/debug/real_projection.exe'
    if not exe.is_file():raise RuntimeError('Build fixed projection runner first')
    out.mkdir();records=[];used=0;url=URL;deadline=time.monotonic()+60
    try:
        for hop in range(4):
            p=validate_url(url);conn=http.client.HTTPSConnection(p.hostname,timeout=10,context=ssl.create_default_context())
            record={'host':p.hostname,'start':START,'length':LENGTH,'body_bytes':0};records.append(record)
            try:
                conn.request('GET',p.path+('?' + p.query if p.query else ''),headers={'Range':f'bytes={START}-{START+LENGTH-1}','Accept-Encoding':'identity','Cache-Control':'no-cache','User-Agent':'Horizon-projection-research/1'})
                r=conn.getresponse();record['status']=r.status
                record['content_range']=r.getheader('Content-Range');record['content_length']=r.getheader('Content-Length')
                if r.status in (301,302,303,307,308):
                    if hop==3 or not r.getheader('Location'):raise RuntimeError('Redirect limit')
                    url=urljoin(url,r.getheader('Location'));validate_url(url);continue
                validate_response(r.status,dict(r.getheaders()),START,LENGTH)
                data=bytearray()
                while len(data)<LENGTH:
                    if time.monotonic()>deadline:raise RuntimeError('Read deadline')
                    try:b=r.read(min(65536,LENGTH-len(data)))
                    except http.client.IncompleteRead as e:
                        used+=len(e.partial);record['body_bytes']+=len(e.partial);raise
                    used+=len(b);record['body_bytes']+=len(b)
                    if not b or used>LENGTH:raise RuntimeError('Unexpected length')
                    data.extend(b)
                local_hash=hashlib.sha256(data).hexdigest()
                record['local_sha256']=local_hash
                # Only this owned fixed native child; timeout kills and reaps it.
                result=subprocess.run([str(exe)],input=data,capture_output=True,timeout=15,cwd=ROOT)
                if len(result.stdout)>131072 or len(result.stderr)>65536:raise RuntimeError('Report cap')
                (out/'native.stderr.log').write_bytes(result.stderr)
                if result.returncode:raise RuntimeError(f'Owned native fixture exited {result.returncode}')
                report=json.loads(result.stdout)
                if report['source_local_sha256']!=local_hash:raise RuntimeError('Transport-to-native hash disagreement')
                (out/'parity.json').write_bytes(result.stdout)
                del data
                print(f'Projection completed: {used} weight bytes; exact CPU parity. Artifact authenticity remains unverified.')
                break
            finally:conn.close()
        else:raise RuntimeError('No projection response')
    finally:
        (out/'receipts.json').write_text(json.dumps({'source':URL,'offset':START,'length':LENGTH,'body_cap':LENGTH,'body_bytes':used,'requests':records},indent=2),encoding='utf-8')
if __name__=='__main__':main()
