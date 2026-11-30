"""Small bounded HTTP reader for separately approved offline-research scripts only.

Not imported by Horizon Chat. No redirect following, retries, credentials or installs.
Body budget counts consumed response bytes, including unsuccessful partial reads;
it does not measure TLS/header traffic or bytes a remote server sends unsolicited.
"""
import hashlib
import http.client
import ssl
import time
from urllib.parse import urlsplit


class Budget:
    def __init__(self, limit, requests, seconds=60, allowed_hosts=None):
        self.allowed_hosts=set(allowed_hosts) if allowed_hosts is not None else {"huggingface.co", "raw.githubusercontent.com"}
        if not self.allowed_hosts.issubset({"huggingface.co","raw.githubusercontent.com","github.com","api.github.com"}):
            raise ValueError("Unsupported documentation host")
        self.limit = limit
        self.maximum_requests = requests
        self.used = 0
        self.receipts = []
        self.deadline = time.monotonic() + seconds

    def get(self, url):
        parsed = urlsplit(url)
        if (parsed.scheme != "https" or parsed.hostname not in self.allowed_hosts
                or parsed.username or parsed.password or parsed.port not in (None, 443) or parsed.fragment):
            raise ValueError("Unapproved destination")
        if len(self.receipts) >= self.maximum_requests or time.monotonic() >= self.deadline:
            raise RuntimeError("Request/deadline cap")
        record = {"url": url, "method": "GET", "received_body_bytes": 0}
        self.receipts.append(record)
        conn = http.client.HTTPSConnection(parsed.hostname, timeout=10, context=ssl.create_default_context())
        result = bytearray()
        try:
            conn.request("GET", parsed.path + ("?" + parsed.query if parsed.query else ""),
                         headers={"Accept-Encoding": "identity", "User-Agent": "Horizon-metadata-research/1"})
            response = conn.getresponse()
            record.update(status=response.status, headers=dict(response.getheaders()))
            if response.status != 200:
                raise RuntimeError("Non-200/redirect rejected before body; no retry")
            if response.getheader("Content-Encoding", "identity") != "identity":
                raise RuntimeError("Unexpected content encoding")
            length = response.getheader("Content-Length")
            if length is not None and (int(length) < 0 or int(length) > self.limit - self.used):
                raise RuntimeError("Declared body exceeds shared budget")
            while True:
                if time.monotonic() >= self.deadline or self.used >= self.limit:
                    raise RuntimeError("Shared budget/deadline")
                try:
                    block = response.read(min(16384, self.limit - self.used))
                except http.client.IncompleteRead as error:
                    self.used += len(error.partial)
                    record["received_body_bytes"] += len(error.partial)
                    raise
                if not block:
                    break
                self.used += len(block)
                record["received_body_bytes"] += len(block)
                result.extend(block)
            if length is not None and len(result) != int(length):
                raise RuntimeError("Short response")
            record["sha256"] = hashlib.sha256(result).hexdigest()
            return bytes(result)
        except Exception as error:
            record["error"] = str(error)
            raise
        finally:
            conn.close()

    def report(self):
        return {"shared_body_cap": self.limit, "received_body_bytes": self.used, "requests": self.receipts}
