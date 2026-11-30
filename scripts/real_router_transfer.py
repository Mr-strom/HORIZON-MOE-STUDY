"""Approval-gated ONE-range transport. No retries, model cache, or UI caller."""
import hashlib
import http.client
import ssl
import time
from urllib.parse import urljoin
from horizon_source_journal import Journal, replay
from olmoe_metadata_reader import validate_url, validate_response
from real_router_plan import URL, REV, START, LENGTH, preflight


class Transfer:
    def __init__(self,journal,cancel,connection_factory=None):
        self.journal,self.cancel=journal,cancel
        self.deadline=time.monotonic()+120
        self.context=ssl.create_default_context() if connection_factory is None else None
        self.factory=connection_factory or (lambda host: http.client.HTTPSConnection(host,timeout=10,context=self.context))
        self.used=0

    def check(self):
        if self.cancel.is_set():raise RuntimeError("Cancelled; active reads may finish, no new request/publication")
        if time.monotonic()>=self.deadline:raise RuntimeError("Router transfer deadline")

    def fetch(self):
        preflight();j=self.journal;rid="layer0-router";url=URL;chain=[]
        j.reserve(rid,URL,REV,LENGTH)  # fsync before any connection/request
        quarantine=bytearray(LENGTH)
        try:
            for hop in range(4):
                self.check();p=validate_url(url)
                j.event(rid,kind="request_start",request_count=hop+1,
                        request_host=p.hostname,request_path=p.path[:1024],
                        exact_request_url_sha256=hashlib.sha256(url.encode()).hexdigest(),
                        redirect_chain=chain)
                conn=self.factory(p.hostname)
                try:
                    conn.request("GET",p.path+("?"+p.query if p.query else ""),headers={
                        "Range":f"bytes={START}-{START+LENGTH-1}","Accept-Encoding":"identity",
                        "User-Agent":"Horizon-approved-router-research/1"})
                    r=conn.getresponse()
                    j.event(rid,kind="response_headers",status=r.status,content_length=r.getheader("Content-Length"),
                            content_range=r.getheader("Content-Range"),actual_body_bytes=self.used)
                    if r.status in (301,302,303,307,308):
                        location=r.getheader("Location")
                        if not location or len(location)>8192 or hop==3:raise RuntimeError("Redirect bound")
                        url=urljoin(url,location);dest=validate_url(url)
                        chain.append({"host":dest.hostname,"path":dest.path[:1024],
                                      "url_sha256":hashlib.sha256(url.encode()).hexdigest()})
                        continue  # redirect bodies never consumed; no cookies/credentials
                    validate_response(r.status,dict(r.getheaders()),START,LENGTH)
                    while self.used<LENGTH:
                        self.check()
                        block=r.read(min(16384,LENGTH-self.used))
                        if not block or len(block)>LENGTH-self.used:raise RuntimeError("Short/oversized range")
                        end=self.used+len(block);quarantine[self.used:end]=block;self.used=end
                        j.event(rid,kind="progress",actual_body_bytes=self.used)
                        self.check()  # read may finish after cancellation; never publish it
                    digest=hashlib.sha256(quarantine).hexdigest()
                    j.event(rid,kind="complete",actual_body_bytes=self.used,request_count=hop+1,
                            redirect_chain=chain,local_sha256=digest,
                            verification="206/range/length/local SHA consistency; independently authenticated weight origin UNPROVEN")
                    return bytes(quarantine),digest
                finally:
                    conn.close()
            raise RuntimeError("No valid bounded partial response")
        except BaseException as error:
            j.event(rid,kind="incomplete",actual_body_bytes=None,known_body_bytes_lower_bound=self.used,
                    error_type=type(error).__name__,verification="full reserved range charged; no retry")
            raise
