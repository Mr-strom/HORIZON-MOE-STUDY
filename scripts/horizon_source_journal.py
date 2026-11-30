"""Single-writer, write-ahead source receipts. Not imported by Horizon Chat."""
import hashlib
import json
import os
import time
from datetime import datetime, timezone
from pathlib import Path


def replay(path):
    data = Path(path).read_bytes()
    if len(data) > 512 * 1024:
        raise RuntimeError("Journal bound")
    records = {}
    lines = data.splitlines(keepends=True)
    for index, line in enumerate(lines):
        if not line.endswith(b"\n"):
            if index == len(lines) - 1:
                break  # previous durable reservation still counts in full
            raise RuntimeError("Incomplete nonterminal journal line")
        row = json.loads(line)
        if row["kind"] == "reserve":
            if row["id"] in records:
                raise RuntimeError("Duplicate request identity")
            records[row["id"]] = row
        else:
            old = records[row["id"]]
            if old["kind"] == "complete":
                raise RuntimeError("Event after completion")
            records[row["id"]] = {**old, **row}
    charged = sum(r["actual_body_bytes"] if r["kind"] == "complete"
                  else r["reserved_body_bytes"] for r in records.values())
    return {"charged_body_bytes": charged, "requests": list(records.values())}


class Journal:
    def __init__(self, path, cap, count):
        self.path = Path(path)
        self.cap, self.count = cap, count
        self.file = self.path.open("xb", buffering=0)  # refuses implicit recovery
        self.ids = set()
        self.charged = 0

    def append(self, event):
        event = {**event, "timestamp_utc": datetime.now(timezone.utc).isoformat(),
                 "monotonic_ns": time.monotonic_ns()}
        body = (json.dumps(event, separators=(",", ":")) + "\n").encode()
        if len(body) > 16384 or self.file.tell() + len(body) > 512 * 1024:
            raise RuntimeError("Journal bound")
        # A short/failed write aborts before starting or continuing network I/O.
        if self.file.write(body) != len(body):
            raise RuntimeError("Short receipt write")
        os.fsync(self.file.fileno())

    def reserve(self, request_id, url, revision, maximum):
        if (request_id in self.ids or len(self.ids) >= self.count or maximum <= 0
                or self.charged + maximum > self.cap):
            raise RuntimeError("Reservation bound")
        self.append({"kind": "reserve", "id": request_id, "url": url,
                     "revision": revision, "reserved_body_bytes": maximum,
                     "actual_body_bytes": None, "status": None, "redirect_chain": [],
                     "verification": "incomplete; full reservation charged"})
        self.ids.add(request_id)
        self.charged += maximum

    def event(self, request_id, **fields):
        if request_id not in self.ids:
            raise RuntimeError("Missing durable reservation")
        self.append({"id": request_id, **fields})

    def close(self):
        self.file.close()


def read_source(journal, entry, revision, connection, cancelled=lambda: False):
    """Connection is pre-created but must not issue a request before reserve/fsync."""
    url = f"https://raw.githubusercontent.com/ggml-org/llama.cpp/{revision}/{entry['path']}"
    request_id, maximum = entry["path"], entry["bytes"]
    journal.reserve(request_id, url, revision, maximum)
    body = bytearray()
    try:
        if cancelled():
            raise RuntimeError("Cancelled before request")
        connection.request("GET", f"/ggml-org/llama.cpp/{revision}/{entry['path']}",
                           headers={"Accept-Encoding": "identity", "User-Agent": "Horizon-source-audit/1"})
        response = connection.getresponse()
        journal.event(request_id, kind="headers", status=response.status,
                      content_length=response.getheader("Content-Length"),
                      location=response.getheader("Location"), actual_body_bytes=0)
        if (response.status != 200 or response.getheader("Content-Encoding", "identity") != "identity"
                or response.getheader("Content-Length") != str(maximum)):
            raise RuntimeError("Unexpected status/redirect/encoding/length; body not consumed")
        while len(body) < maximum:
            if cancelled():
                raise RuntimeError("Cancelled/deadline; full reservation retained")
            chunk = response.read(min(8192, maximum - len(body)))
            if not chunk:
                raise RuntimeError("Short body")
            if len(chunk) > maximum - len(body):
                raise RuntimeError("Response exceeded requested read bound")
            body.extend(chunk)
            journal.event(request_id, kind="progress", actual_body_bytes=len(body))
        digest = hashlib.sha1(b"blob " + str(len(body)).encode() + b"\0" + body).hexdigest()
        if digest != entry["git_blob_sha1"]:
            raise RuntimeError("Pinned Git blob mismatch")
        return bytes(body), hashlib.sha256(body).hexdigest()
    except BaseException as error:
        journal.event(request_id, kind="incomplete", actual_body_bytes=None,
                      known_body_bytes_lower_bound=len(body),
                      error=str(error), verification="not complete; full reservation charged")
        raise
    finally:
        connection.close()
