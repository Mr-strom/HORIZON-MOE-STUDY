"""Fixed approved Gate B whitelist, durable per-range reservations; no retries."""
import hashlib,http.client,ssl,time
from urllib.parse import urljoin
from types import MappingProxyType
from olmoe_metadata_reader import validate_url,validate_response
from real_moe_plan import preflight_b,TRANSFER_BYTES,ROOT


class Transfer:
    def __init__(self,journal,cancel,memory,router_check,factory=None):
        self.plan=preflight_b();self.journal=journal;self.cancel=cancel;self.memory=memory;self.router_check=router_check
        self.ranges=tuple(MappingProxyType(dict(s)) for s in self.plan['ranges'])
        self.context=ssl.create_default_context() if factory is None else None
        self.factory=factory or(lambda host:http.client.HTTPSConnection(host,timeout=10,context=self.context))
        self.deadline=time.monotonic()+300;self.used=0;self.requests=0
    def check(self):
        if self.cancel.is_set():raise RuntimeError('Cancelled; active read may finish; no more publication/requests')
        if time.monotonic()>=self.deadline:raise RuntimeError('Gate B transfer deadline')
    def fetch_one(self,index,q,offset):
        self.check();self.memory()
        spec=self.ranges[index];start=spec['start'];length=spec['bytes'];rid=f"range-{index}-{spec['projection']}-expert-{spec['expert']}"
        if offset<0 or offset+length>len(q) or self.used+length>TRANSFER_BYTES:raise ValueError('Approved buffer/body bound')
        j=self.journal;j.reserve(rid,self.plan['url'],self.plan['revision'],length)
        j.event(rid,kind='range_reserved',start=start,end=spec['end'],tensor=spec['tensor'],expert=spec['expert'],projection=spec['projection'])
        url=self.plan['url'];chain=[];got=0
        try:
            for hop in range(4):
                self.check();p=validate_url(url);self.requests+=1
                if self.requests>100:raise RuntimeError('HTTP request cap')
                j.event(rid,kind='request_start',request_count_total=self.requests,request_host=p.hostname,
                        request_path=p.path[:1024],exact_url_sha256=hashlib.sha256(url.encode()).hexdigest(),redirect_chain=chain)
                conn=self.factory(p.hostname)
                try:
                    conn.request('GET',p.path+('?' + p.query if p.query else ''),headers={
                        'Range':f"bytes={start}-{spec['end']}",'Accept-Encoding':'identity','User-Agent':'Horizon-approved-MoE-research/1'})
                    r=conn.getresponse();j.event(rid,kind='headers',status=r.status,content_range=r.getheader('Content-Range'),content_length=r.getheader('Content-Length'))
                    if r.status in (301,302,303,307,308):
                        location=r.getheader('Location')
                        if not location or len(location)>8192 or hop==3:raise RuntimeError('Redirect bound')
                        url=urljoin(url,location);dest=validate_url(url);chain.append({'host':dest.hostname,'path':dest.path[:1024],'url_sha256':hashlib.sha256(url.encode()).hexdigest()});continue
                    validate_response(r.status,dict(r.getheaders()),start,length)
                    while got<length:
                        self.check();chunk=r.read(min(65536,length-got,TRANSFER_BYTES-self.used))
                        if not chunk or len(chunk)>length-got:raise RuntimeError('Short/oversized partial response')
                        q[offset+got:offset+got+len(chunk)]=chunk;got+=len(chunk);self.used+=len(chunk)
                        j.event(rid,kind='progress',actual_body_bytes=got,total_known_body_bytes=self.used);self.check()
                    digest=hashlib.sha256(memoryview(q)[offset:offset+length]).hexdigest()
                    if spec.get('expected_sha256') and digest!=spec['expected_sha256']:raise ValueError('Fresh router differs from Gate A')
                    j.event(rid,kind='complete',actual_body_bytes=got,local_sha256=digest,redirect_chain=chain,
                            verification='206/exact range/length/local consistency; independent weight authenticity UNPROVEN')
                    return digest
                finally:conn.close()
            raise RuntimeError('No valid partial response')
        except BaseException as error:
            j.event(rid,kind='incomplete',actual_body_bytes=None,known_body_bytes_lower_bound=got,error_type=type(error).__name__,verification='full reservation charged; no automatic recovery')
            raise
    def fetch(self):
        self.check();self.memory();q=bytearray(TRANSFER_BYTES);digests=[];offset=0
        for i,spec in enumerate(self.ranges):
            digests.append(self.fetch_one(i,q,offset))
            if i==0:self.router_check(bytes(memoryview(q)[:spec['bytes']]))  # must pass before ANY expert request
            offset+=spec['bytes'];print(f"Gate B verified range {i+1}/25; {self.used} body bytes",flush=True)
        if offset!=TRANSFER_BYTES or self.used!=TRANSFER_BYTES:raise RuntimeError('Incomplete approved range set')
        return bytes(q),digests
