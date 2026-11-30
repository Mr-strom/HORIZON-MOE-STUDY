"""GGUF metadata acquisition primitives. No production import, weights, or inference.

Range coalescing never exceeds bytes guaranteed to belong to remaining metadata
under the declared GGUF structure. Readers stop at the final tensor descriptor.
"""
import hashlib
import http.client
import math
import re
import ssl
import struct
import time
from urllib.parse import urlsplit, urljoin

REVISION = "e26cdcd7368f20a8d5eb5926e07242ac69844819"
FILE = "OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf"
URL = f"https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/{REVISION}/{FILE}"
FILE_BYTES = 4213512736
CAP = 4 * 1024 * 1024
TYPES = {0: (1, 4, "F32"), 1: (1, 2, "F16"), 12: (256, 144, "Q4_K"), 14: (256, 210, "Q6_K")}
FORMATS = {0: "B", 1: "b", 2: "H", 3: "h", 4: "I", 5: "i", 6: "f", 7: "B", 10: "Q", 11: "q", 12: "d"}
HOSTS = {"huggingface.co", "cas-bridge.xethub.hf.co", "cdn-lfs.huggingface.co", "cdn-lfs-us-1.huggingface.co", "cdn-lfs.hf.co", "us.aws.cdn.hf.co"}


def validate_url(url):
    p = urlsplit(url)
    if p.scheme != "https" or p.hostname not in HOSTS or p.port not in (None, 443) or p.username or p.password or p.fragment:
        raise ValueError("Unsafe redirect/destination")
    return p


def validate_response(status, headers, start, count):
    h = {k.lower(): v for k, v in headers.items()}
    expected = f"bytes {start}-{start+count-1}/{FILE_BYTES}"
    if status != 206 or h.get("content-range") != expected or h.get("content-length") != str(count) or h.get("content-encoding", "identity") != "identity":
        raise ValueError("Invalid partial response; do not consume body")


class Ranges:
    def __init__(self, previous_bytes=0, maximum_requests=256):
        if not 0 <= previous_bytes < CAP or not 1 <= maximum_requests <= 512:
            raise ValueError("Invalid explicit scope")
        self.previous_bytes = previous_bytes
        self.used = previous_bytes
        self.maximum_requests = maximum_requests
        self.requests = []
        self.deadline = time.monotonic() + 180

    def read(self, start, count):
        if count < 1 or count > 65536 or start < 0 or start + count > FILE_BYTES or self.used + count > CAP:
            raise ValueError("Range/shared budget violation")
        url = URL
        for hop in range(4):
            if len(self.requests) >= self.maximum_requests or time.monotonic() >= self.deadline:
                raise RuntimeError("Request/deadline limit; no retry")
            p = validate_url(url)
            record = {"host": p.hostname, "start": start, "count": count, "body_bytes": 0}
            self.requests.append(record)
            conn = http.client.HTTPSConnection(p.hostname, timeout=10, context=ssl.create_default_context())
            try:
                conn.request("GET", p.path + ("?"+p.query if p.query else ""), headers={
                    "Range": f"bytes={start}-{start+count-1}", "Accept-Encoding": "identity",
                    "Cache-Control": "no-cache", "User-Agent": "Horizon-metadata-research/1"})
                response = conn.getresponse()
                headers = dict(response.getheaders())
                record.update(status=response.status, content_range=response.getheader("Content-Range"),
                              content_length=response.getheader("Content-Length"))
                if response.status in (301, 302, 303, 307, 308):
                    location = response.getheader("Location")
                    if not location or hop == 3:
                        raise RuntimeError("Missing/excessive redirect")
                    url = urljoin(url, location)
                    record["redirect_host"] = validate_url(url).hostname
                    continue  # Redirect bodies never consumed; no cookies/auth forwarded.
                validate_response(response.status, headers, start, count)
                result = bytearray()
                while len(result) < count:
                    if time.monotonic() >= self.deadline:
                        raise RuntimeError("Deadline during body")
                    try:
                        b = response.read(min(16384, count-len(result)))
                    except http.client.IncompleteRead as error:
                        self.used += len(error.partial)
                        record["body_bytes"] += len(error.partial)
                        raise
                    self.used += len(b)
                    record["body_bytes"] += len(b)
                    result.extend(b)
                    if not b:
                        raise RuntimeError("Short partial response; no retry")
                return bytes(result)
            except Exception as error:
                record["error"] = str(error)
                raise
            finally:
                conn.close()
        raise RuntimeError("Redirect limit")


class Reader:
    def __init__(self, source):
        self.source = source
        self.prefix = bytearray()
        self.at = 0

    def take(self, count, floor=0):
        if count < 0 or count > CAP or self.at + count > CAP:
            raise ValueError("Metadata size cap")
        available = len(self.prefix) - self.at
        while available < count:
            # Both count and floor are proven metadata lengths at this cursor.
            n = min(65536, max(count, floor)-available, CAP-len(self.prefix))
            if n <= 0:
                raise ValueError("Prefix budget exhausted")
            block = self.source.read(len(self.prefix), n)
            if len(block) != n:
                raise ValueError("Short/oversized metadata source result")
            self.prefix.extend(block)
            available = len(self.prefix)-self.at
        out = bytes(self.prefix[self.at:self.at+count])
        self.at += count
        return out

    def number(self, fmt, floor=0):
        return struct.unpack("<"+fmt, self.take(struct.calcsize(fmt), floor))[0]

    def string(self, maximum=65535, floor=0):
        n = self.number("Q", floor)
        if n > maximum:
            raise ValueError("String cap")
        raw = self.take(n)
        value = raw.decode("utf-8")
        if "\0" in value:
            raise ValueError("Embedded NUL")
        return value


def scalar(reader, kind):
    if kind not in FORMATS:
        raise ValueError("Unsupported scalar")
    v = reader.number(FORMATS[kind])
    if kind == 7 and v not in (0, 1):
        raise ValueError("Invalid bool")
    if isinstance(v, float) and not math.isfinite(v):
        raise ValueError("Nonfinite metadata")
    return v


def layout(dims, kind):
    if kind not in TYPES or not 1 <= len(dims) <= 4 or any(d < 1 or d > 1 << 24 for d in dims):
        raise ValueError("Unsupported type/dimensions")
    q, b, _ = TYPES[kind]
    if dims[0] % q:
        raise ValueError("Quantization block mismatch")
    strides = [b, dims[0]//q*b]
    for d in (dims+[1]*4)[1:3]:
        strides.append(strides[-1]*d)
    size = math.prod(dims)//q*b
    if size > (1 << 63)-1:
        raise ValueError("Tensor arithmetic overflow")
    return size, strides


def parse(source):
    r = Reader(source)
    header = r.take(24)
    magic, version, tensors, pairs = struct.unpack("<4sIQQ", header)
    if magic != b"GGUF" or version != 3 or not 1 <= tensors <= 2048 or not 1 <= pairs <= 256:
        raise ValueError("Unsupported bounded GGUF header")
    metadata = {}
    source.progress = {"version":version,"tensor_count":tensors,"metadata_count":pairs,"metadata":metadata,"partial_tensors":[],"complete":False}
    for i in range(pairs):
        key = r.string(128, (pairs-i)*13+tensors*24)
        if not key or not key.isascii() or key in metadata:
            raise ValueError("Invalid/duplicate key")
        kind = r.number("I")
        if kind == 8:
            value = r.string()
            if len(value.encode("utf-8")) > 256:
                value = {"string_bytes": len(value.encode("utf-8")), "sha256": hashlib.sha256(value.encode("utf-8")).hexdigest(), "contents_not_retained": True}
        elif kind == 9:
            element = r.number("I")
            n = r.number("Q")
            if n > 100000 or element not in (*FORMATS, 8):
                raise ValueError("Array count/type cap (nested arrays unsupported)")
            if element == 8:
                for j in range(n):
                    r.string(floor=(n-j)*8)
            else:
                size = struct.calcsize(FORMATS[element])
                raw = r.take(n*size)
                if element == 7 and any(b not in (0, 1) for b in raw):
                    raise ValueError("Invalid bool array")
            value = {"element_type": element, "count": n, "contents_not_retained": True}
        else:
            value = scalar(r, kind)
        metadata[key] = {"type": kind, "value": value}
    alignment = metadata.get("general.alignment", {"value": 32})["value"]
    if not isinstance(alignment, int) or alignment < 8 or alignment > 4096 or alignment & (alignment-1):
        raise ValueError("Alignment")
    entries = []
    names = set()
    for i in range(tensors):
        name = r.string(63, (tensors-i)*24)
        rank = r.number("I")
        if not name or name in names or not 1 <= rank <= 4:
            raise ValueError("Tensor name/rank")
        names.add(name)
        dims = [r.number("Q") for _ in range(rank)]
        kind = r.number("I")
        offset = r.number("Q")
        size, strides = layout(dims, kind)
        if offset % alignment:
            raise ValueError("Unaligned relative offset")
        entries.append({"name": name, "dims": dims, "type": kind, "relative_offset": offset,
                        "bytes": size, "strides": strides, "type_name": TYPES[kind][2]})
        source.progress["partial_tensors"] = entries
    if len(r.prefix) != r.at:
        raise ValueError("Metadata prefetch crossed directory boundary")
    data_offset = (r.at+alignment-1)//alignment*alignment
    end = 0
    for t in entries:
        if t["relative_offset"] != end:
            raise ValueError("Unsupported gap/overlap/order for installed GGUF parser")
        absolute = data_offset+t["relative_offset"]
        if absolute+t["bytes"] > FILE_BYTES:
            raise ValueError("Tensor outside published file bounds")
        t["absolute_offset"] = absolute
        end += (t["bytes"]+alignment-1)//alignment*alignment
    result = {"revision": REVISION, "file": FILE, "file_bytes": FILE_BYTES, "version": version,
              "metadata_count": pairs, "tensor_count": tensors, "metadata": metadata,
              "metadata_bytes": r.at, "metadata_sha256": hashlib.sha256(r.prefix).hexdigest(),
              "alignment": alignment, "data_offset": data_offset, "tensors": entries,
              "weight_integrity_verified": False, "weight_bytes_received": 0}
    return result, bytes(r.prefix)
