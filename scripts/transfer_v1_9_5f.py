"""Prepared V1.9.5F Gate B transport. No live default; only an approval-bound caller supplies TLS."""
import hashlib
import time
from types import MappingProxyType
from urllib.parse import urljoin
from olmoe_metadata_reader import validate_url, validate_response
from plan_v1_9_5f import plan as preflight, BODY as BODY_BYTES


class Transfer:
    def __init__(self,journal,cancel,memory,prefix_check,factory=None):
        if factory is None:raise RuntimeError('Live network driver must come from the approval-bound Gate B runner')
        self.plan=preflight();self.ranges=tuple(MappingProxyType(dict(r))for r in self.plan['ranges'])
        self.journal=journal;self.cancel=cancel;self.memory=memory;self.factory=factory
        self.prefix_check=prefix_check;self.prefix_verified=False
        self.deadline=time.monotonic()+300;self.used=0;self.requests=0;self.next=0

    def check(self):
        if self.cancel.is_set():raise RuntimeError('Cancelled; no late publication or additional request')
        if time.monotonic()>=self.deadline:raise RuntimeError('Transfer deadline')

    def fetch_one(self,index,q,offset):
        self.check();self.memory()
        if index!=self.next:raise ValueError('Exactly-once fixed range order; no retries')
        if index>=11 and not self.prefix_verified:raise RuntimeError('Fresh two-token prefix guard required before expert request')
        s=self.ranges[index];n=s['bytes'];rid=f'layer-{index}'
        if offset<0 or offset+n>len(q) or self.used+n>BODY_BYTES:raise ValueError('Shared body/buffer bound')
        self.journal.reserve(rid,self.plan['url'],self.plan['revision'],n)
        self.journal.event(rid,kind='range_reserved',tensor=s['tensor'],start=s['start'],end=s['end'])
        got=0;url=self.plan['url'];chain=[]
        try:
            for hop in range(2):
                self.check();p=validate_url(url);self.requests+=1
                if self.requests>82:raise RuntimeError('HTTP request bound')
                self.journal.event(rid,kind='request_start',host=p.hostname,path=p.path[:1024],url_sha256=hashlib.sha256(url.encode()).hexdigest(),redirect_chain=chain)
                conn=self.factory(p.hostname)
                try:
                    conn.request('GET',p.path+('?' + p.query if p.query else ''),headers={'Range':f"bytes={s['start']}-{s['end']}",'Accept-Encoding':'identity','User-Agent':'Horizon-prefix-research/1'})
                    r=conn.getresponse();self.journal.event(rid,kind='headers',status=r.status,content_range=r.getheader('Content-Range'),content_length=r.getheader('Content-Length'))
                    if r.status in (301,302,303,307,308):
                        location=r.getheader('Location')
                        if not location or len(location)>8192 or hop==1:raise RuntimeError('Redirect count/length')
                        url=urljoin(url,location);dest=validate_url(url);chain.append({'host':dest.hostname,'path':dest.path[:1024],'url_sha256':hashlib.sha256(url.encode()).hexdigest()});continue
                    validate_response(r.status,dict(r.getheaders()),s['start'],n)
                    if r.getheader('Transfer-Encoding')is not None:raise RuntimeError('Transfer-Encoding unsupported; no body consumed')
                    while got<n:
                        self.check();self.memory();chunk=r.read(min(65536,n-got,BODY_BYTES-self.used))
                        if not chunk or len(chunk)>n-got:raise RuntimeError('Short/oversized body')
                        q[offset+got:offset+got+len(chunk)]=chunk;got+=len(chunk);self.used+=len(chunk)
                        self.journal.event(rid,kind='progress',actual_body_bytes=got,total_body_bytes=self.used);self.check()
                    digest=hashlib.sha256(memoryview(q)[offset:offset+n]).hexdigest()
                    if s['expected_sha256'] and digest!=s['expected_sha256']:raise RuntimeError('Historical router SHA differs')
                    self.check();self.journal.event(rid,kind='complete',actual_body_bytes=got,sha256=digest,redirect_chain=chain,verification='pinned HTTPS/local consistency; independent authentication unproven')
                    self.next+=1;return digest
                finally:conn.close()
            raise RuntimeError('No valid206')
        except BaseException as error:
            self.journal.event(rid,kind='incomplete',actual_body_bytes=None,known_body_bytes_lower_bound=got,error_type=type(error).__name__)
            raise

    def fetch(self):
        self.check();self.memory();q=bytearray(BODY_BYTES);hashes=[];offset=0
        for i,s in enumerate(self.ranges):
            hashes.append(self.fetch_one(i,q,offset));offset+=s['bytes']
            if i==10:
                self.prefix_check(memoryview(q)[:offset],hashes);self.check();self.prefix_verified=True
        if self.used!=BODY_BYTES or offset!=BODY_BYTES:raise RuntimeError('Incomplete fixed transfer')
        self.check();return q,hashes
