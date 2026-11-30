"""Exactly four approved documentation/API GETs; no checkpoint URLs or retries."""
import hashlib
import http.client
import json
from pathlib import Path
import ssl
import time
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts" / "v1_8_3-public-metadata"
LIMIT = 1024 * 1024
TARGETS = (
    ("candidate.json", "https://huggingface.co/api/models/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF?blobs=true"),
    ("upstream.json", "https://huggingface.co/api/models/allenai/OLMoE-1B-7B-0924-Instruct"),
    ("hub-gguf.html", "https://huggingface.co/docs/hub/gguf"),
    ("gguf-spec.md", "https://raw.githubusercontent.com/ggml-org/ggml/master/docs/gguf.md"),
)


def main():
    OUT.mkdir(exist_ok=False)
    total = 0
    records = []
    deadline = time.monotonic() + 60
    try:
        for name, url in TARGETS:
            record = {"url": url, "method": "GET", "received_body_bytes": 0}
            records.append(record)
            parsed = urlsplit(url)
            connection = http.client.HTTPSConnection(parsed.hostname, timeout=10, context=ssl.create_default_context())
            chunks = bytearray()
            try:
                if time.monotonic() >= deadline:
                    raise RuntimeError("Batch deadline")
                path = parsed.path + ("?" + parsed.query if parsed.query else "")
                connection.request("GET", path, headers={"Accept-Encoding": "identity", "User-Agent": "Horizon-metadata-research/1"})
                response = connection.getresponse()
                record["status"] = response.status
                record["headers"] = dict(response.getheaders())
                if response.status != 200:
                    raise RuntimeError("Non-200/redirect; body not consumed; no retry")
                if response.getheader("Content-Encoding", "identity") != "identity":
                    raise RuntimeError("Unexpected compression")
                length = response.getheader("Content-Length")
                if length is not None and int(length) > LIMIT - total:
                    raise RuntimeError("Declared body exceeds remaining shared budget")
                while True:
                    if time.monotonic() >= deadline or total >= LIMIT:
                        raise RuntimeError("Shared response-body cap/deadline; no retry")
                    try:
                        chunk = response.read(min(16384, LIMIT - total))
                    except http.client.IncompleteRead as error:
                        chunk = error.partial
                        chunks.extend(chunk)
                        total += len(chunk)
                        record["received_body_bytes"] += len(chunk)
                        raise
                    if not chunk:
                        break
                    chunks.extend(chunk)
                    total += len(chunk)
                    record["received_body_bytes"] += len(chunk)
                if length is not None and len(chunks) != int(length):
                    raise RuntimeError("Short body")
                record["sha256"] = hashlib.sha256(chunks).hexdigest()
                with (OUT / name).open("xb") as handle:
                    handle.write(chunks)
            except Exception as error:
                record["error"] = str(error)
                raise
            finally:
                connection.close()
    finally:
        with (OUT / "receipts.json").open("x", encoding="utf-8") as handle:
            json.dump({"approved_shared_body_cap": LIMIT, "received_body_bytes": total, "requests": records}, handle, indent=2)
    print(f"Completed {len(records)} approved GETs; {total} response-body bytes; no checkpoint request.")


if __name__ == "__main__":
    main()
