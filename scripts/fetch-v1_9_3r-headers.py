"""Approval-gated fixed source-only batch. Never invoke without fresh user approval."""
import http.client
import json
import os
import ssl
import time
from pathlib import Path
from horizon_source_journal import Journal, read_source, replay

ROOT = Path(__file__).resolve().parents[1]
REV = "a34de8618b25dfc32ee43749db47d767a9f0a25d"
NAMES = {"ggml/include/ggml-alloc.h", "ggml/include/ggml-cpp.h", "ggml/include/ggml-opt.h",
         "ggml/include/gguf.h", "ggml/src/ggml-impl.h"}


def main():
    plan = json.loads((ROOT / "artifacts/v1_9_3r/source-closure.json").read_text())
    entries = [e for e in plan["required"] if not e["local"]]
    if (plan["revision"] != REV or {e["path"] for e in entries} != NAMES
            or sum(e["bytes"] for e in entries) != 58649 or len(entries) != 5):
        raise RuntimeError("Approved plan changed")
    out = ROOT / "artifacts/v1_9_3r/source-headers"
    out.mkdir(exist_ok=False)
    journal = Journal(out / "journal.jsonl", 65536, 5)
    context, deadline = ssl.create_default_context(), time.monotonic() + 180
    try:
        for entry in entries:
            if time.monotonic() >= deadline:
                raise RuntimeError("Batch deadline")
            conn = http.client.HTTPSConnection("raw.githubusercontent.com", timeout=10, context=context)
            data, sha = read_source(journal, entry, REV, conn, lambda: time.monotonic() >= deadline)
            dest = out / Path(entry["path"]).name
            with dest.open("xb", buffering=0) as file:
                if file.write(data) != len(data):
                    raise RuntimeError("Short source write")
                os.fsync(file.fileno())
            journal.event(entry["path"], kind="complete", actual_body_bytes=len(data),
                          sha256=sha, git_blob_sha1=entry["git_blob_sha1"], verification="size+Git blob verified")
            print(f"Verified {entry['path']}: {len(data)} bytes", flush=True)
    finally:
        journal.close()
        # This summary is optional: durable write-ahead reservations survive its loss.
        (out / "summary.json").write_text(json.dumps(replay(out / "journal.jsonl"), indent=2))


if __name__ == "__main__":
    main()
