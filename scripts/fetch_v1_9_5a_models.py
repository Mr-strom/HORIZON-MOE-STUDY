"""One source-only GET, gated by fresh user approval. Not part of Horizon Chat."""
import argparse
import http.client
import json
import os
from pathlib import Path
import ssl
import time
from horizon_source_journal import Journal, read_source, replay

ROOT = Path(__file__).resolve().parents[1]
PIN = "a34de8618b25dfc32ee43749db47d767a9f0a25d"
NAME = "src/models/models.h"
BYTES = 126257
BLOB = "9a8602b9c4d66af6b1fe4e2c7878c8929c83b7ce"
CAP = 131072
URL = f"https://raw.githubusercontent.com/ggml-org/llama.cpp/{PIN}/{NAME}"


def entry_from_plan(plan):
    if plan["revision"] != PIN:
        raise RuntimeError("Source pin changed")
    entries = [f for f in plan["files"] if f["path"] == NAME]
    if len(entries) != 1 or entries[0]["bytes"] != BYTES or entries[0]["git_blob_sha1"] != BLOB:
        raise RuntimeError("Pinned header identity changed")
    return entries[0]


def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--approved-source-only", required=True, action="store_true",
                      help="Accidental-invocation guard only; explicit user approval is still required")
    args.parse_args()
    entry = entry_from_plan(json.loads((ROOT/"artifacts/v1_9_3-source-plan.json").read_text()))
    out = ROOT/"artifacts/v1_9_5a/source-header"
    out.mkdir(exist_ok=False)
    journal = Journal(out/"journal.jsonl", CAP, 1)
    try:
        deadline = time.monotonic() + 120
        connection = http.client.HTTPSConnection("raw.githubusercontent.com", timeout=10,
                                                context=ssl.create_default_context())
        data, sha = read_source(journal, entry, PIN, connection, lambda: time.monotonic() >= deadline)
        with (out/"models.h").open("xb", buffering=0) as file:
            if file.write(data) != BYTES:
                raise RuntimeError("Short local header write")
            os.fsync(file.fileno())
        journal.event(NAME, kind="complete", actual_body_bytes=BYTES, sha256=sha,
                      git_blob_sha1=BLOB, verification="exact pinned Git blob and length verified")
        print(f"Verified {NAME}: {BYTES} source bytes; SHA256 {sha}")
    finally:
        journal.close()
        summary = json.dumps({"source_url": URL, "pin": PIN, "body_cap": CAP,
                              "ledger": replay(out/"journal.jsonl"), "automatic_retry": False}, indent=2).encode()
        if len(summary) > 65536:
            raise RuntimeError("Summary bound")
        temp = out/"summary.pending.json"
        with temp.open("xb", buffering=0) as file:
            if file.write(summary) != len(summary):
                raise RuntimeError("Short summary write")
            os.fsync(file.fileno())
        os.replace(temp, out/"summary.json")


if __name__ == "__main__":
    main()
