#!/usr/bin/env python3
"""Retrieve the explicitly approved V2.0A-R pinned source file set.

The script is intentionally single-use and sequential: it freezes the approved
plan, rejects redirects, reserves each exact file length durably before GET,
streams with a cumulative cap, and verifies the Git blob before marking a file
complete. It never retries or resumes an interrupted request.
"""

from __future__ import annotations

import hashlib
import http.client
import json
import os
import ssl
import sys
import time
from pathlib import Path, PurePosixPath
from urllib.parse import urlsplit


REPO = Path(__file__).resolve().parents[1]
PLAN_PATH = REPO / "artifacts/v2_0a_r/source-retrieval-approval-plan.json"
AUDIT_PATH = REPO / "artifacts/v2_0a_r/source-closure-local-audit.json"
RECOVERY = REPO / "artifacts/v2_0a_r/source-recovery"
FROZEN = RECOVERY / "approved-manifest.json"
JOURNAL = RECOVERY / "journal.jsonl"
DOWNLOADS = RECOVERY / "downloaded"
ASSEMBLED = REPO / "artifacts/v2_0a_r/native/source-pinned"
REVISION = "a34de8618b25dfc32ee43749db47d767a9f0a25d"
EXPECTED_REQUESTS = 266
EXPECTED_BYTES = 6_816_604
HARD_CAP = 7_340_032
CHUNK_SIZE = 32 * 1024
HOST = "raw.githubusercontent.com"
PREFIX = f"/ggml-org/llama.cpp/{REVISION}/"


def flush_record(fp, record: dict[str, object]) -> None:
    fp.write(json.dumps(record, sort_keys=True) + "\n")
    fp.flush()
    os.fsync(fp.fileno())


def git_blob_sha1(path: Path, size: int) -> str:
    digest = hashlib.sha1()
    digest.update(f"blob {size}\0".encode("ascii"))
    with path.open("rb") as stream:
        while chunk := stream.read(CHUNK_SIZE):
            digest.update(chunk)
    return digest.hexdigest()


def validate_plan(plan: dict[str, object]) -> list[dict[str, object]]:
    files = plan["requests"]
    assert plan["repository"] == "ggml-org/llama.cpp"
    assert plan["revision"] == REVISION
    assert len(files) == EXPECTED_REQUESTS == plan["request_count"]
    assert plan["expected_response_body_bytes"] == EXPECTED_BYTES
    assert plan["hard_cumulative_response_body_cap_bytes"] == HARD_CAP
    assert plan["redirects"] == "none" and plan["retries"] == 0
    assert sum(int(x["expected_response_body_bytes"]) for x in files) == EXPECTED_BYTES
    seen: set[str] = set()
    for item in files:
        url = str(item["url"])
        path = str(item["path"])
        parsed = urlsplit(url)
        rel = PurePosixPath(path)
        assert parsed.scheme == "https" and parsed.hostname == HOST and not parsed.port
        assert parsed.path == PREFIX + path and not parsed.query and not parsed.fragment
        assert not rel.is_absolute() and ".." not in rel.parts and "\\" not in path
        assert url not in seen
        seen.add(url)
        assert len(str(item["expected_git_blob_sha1"])) == 40
    return files


def main() -> int:
    if RECOVERY.exists() or ASSEMBLED.exists():
        print("Refusing to overwrite an existing recovery or assembled source directory", file=sys.stderr)
        return 2

    plan_bytes = PLAN_PATH.read_bytes()
    plan_sha256 = hashlib.sha256(plan_bytes).hexdigest()
    plan = json.loads(plan_bytes)
    files = validate_plan(plan)
    audit = json.loads(AUDIT_PATH.read_text(encoding="utf-8"))
    assert audit["revision"] == REVISION
    assert len(audit["verified_files"]) == 114
    assert len(audit["missing_manifest_paths"]) == EXPECTED_REQUESTS
    assert {x["path"] for x in files} == set(audit["missing_manifest_paths"])

    RECOVERY.mkdir(parents=True, exist_ok=False)
    DOWNLOADS.mkdir(parents=True, exist_ok=False)
    frozen_obj = {
        "plan_sha256": plan_sha256,
        "frozen_at_unix": time.time(),
        "approval_scope": "V2.0A-R exact 266-file source-only retrieval",
        "request_count": EXPECTED_REQUESTS,
        "expected_response_body_bytes": EXPECTED_BYTES,
        "hard_cumulative_response_body_cap_bytes": HARD_CAP,
        "plan": plan,
    }
    frozen_bytes = (json.dumps(frozen_obj, indent=2) + "\n").encode("utf-8")
    with FROZEN.open("xb") as stream:
        stream.write(frozen_bytes)
        stream.flush()
        os.fsync(stream.fileno())

    context = ssl.create_default_context()
    reserved_total = 0
    consumed_total = 0
    started = time.time()
    with JOURNAL.open("x", encoding="utf-8", newline="\n") as journal:
        flush_record(
            journal,
            {
                "event": "manifest_frozen",
                "revision": REVISION,
                "manifest_sha256": plan_sha256,
                "request_count": EXPECTED_REQUESTS,
                "expected_body_bytes": EXPECTED_BYTES,
                "hard_cap_bytes": HARD_CAP,
                "unix_time": started,
            },
        )

        for index, item in enumerate(files, start=1):
            expected = int(item["expected_response_body_bytes"])
            url = str(item["url"])
            parsed = urlsplit(url)
            rel = PurePosixPath(str(item["path"]))
            dest = DOWNLOADS.joinpath(*rel.parts)
            part = dest.with_name(dest.name + ".part")
            dest.parent.mkdir(parents=True, exist_ok=True)
            if dest.exists() or part.exists():
                raise RuntimeError(f"unexpected existing destination for {rel}")
            request_id = f"{index:03d}-{hashlib.sha256(url.encode()).hexdigest()[:12]}"
            if reserved_total + expected > HARD_CAP:
                raise RuntimeError("cumulative reservation would exceed approved cap")
            reserved_total += expected
            flush_record(
                journal,
                {
                    "event": "reserved",
                    "request_id": request_id,
                    "url": url,
                    "revision": REVISION,
                    "path": str(rel),
                    "reserved_bytes": expected,
                    "reserved_cumulative_bytes": reserved_total,
                    "unix_time": time.time(),
                },
            )

            body_count = 0
            digest = hashlib.sha256()
            last_journal_count = 0
            conn = http.client.HTTPSConnection(HOST, timeout=30, context=context)
            try:
                conn.request(
                    "GET",
                    parsed.path,
                    headers={
                        "Host": HOST,
                        "Accept-Encoding": "identity",
                        "User-Agent": "Project-Horizon-V2.0A-R-source-recovery/1.0",
                    },
                )
                response = conn.getresponse()
                status = response.status
                content_length = response.getheader("Content-Length")
                flush_record(
                    journal,
                    {
                        "event": "response_headers",
                        "request_id": request_id,
                        "status": status,
                        "location": response.getheader("Location"),
                        "content_length": content_length,
                        "content_encoding": response.getheader("Content-Encoding"),
                        "unix_time": time.time(),
                    },
                )
                if status != 200:
                    raise RuntimeError(f"unexpected HTTP status {status} for {rel}; no redirect followed")
                if content_length is None or int(content_length) != expected:
                    raise RuntimeError(f"unexpected Content-Length for {rel}: {content_length!r}")
                encoding = response.getheader("Content-Encoding")
                if encoding not in (None, "identity"):
                    raise RuntimeError(f"unexpected Content-Encoding {encoding!r} for {rel}")

                with part.open("xb") as output:
                    while body_count < expected:
                        allowance = min(CHUNK_SIZE, expected - body_count, HARD_CAP - consumed_total)
                        if allowance <= 0:
                            raise RuntimeError("hard cumulative body cap reached")
                        chunk = response.read(allowance)
                        if not chunk:
                            raise RuntimeError(f"truncated response for {rel}: {body_count}/{expected}")
                        if consumed_total + len(chunk) > HARD_CAP:
                            raise RuntimeError("hard cumulative body cap would be exceeded")
                        output.write(chunk)
                        body_count += len(chunk)
                        consumed_total += len(chunk)
                        digest.update(chunk)
                        if body_count - last_journal_count >= CHUNK_SIZE or body_count == expected:
                            output.flush()
                            os.fsync(output.fileno())
                            flush_record(
                                journal,
                                {
                                    "event": "progress",
                                    "request_id": request_id,
                                    "request_body_bytes_consumed": body_count,
                                    "cumulative_body_bytes_consumed": consumed_total,
                                    "unix_time": time.time(),
                                },
                            )
                            last_journal_count = body_count
                    output.flush()
                    os.fsync(output.fileno())

                if body_count != expected:
                    raise RuntimeError(f"body length mismatch for {rel}")
                actual_git = git_blob_sha1(part, body_count)
                expected_git = str(item["expected_git_blob_sha1"])
                if actual_git != expected_git:
                    raise RuntimeError(f"Git blob SHA-1 mismatch for {rel}")
                os.replace(part, dest)
                flush_record(
                    journal,
                    {
                        "event": "complete",
                        "request_id": request_id,
                        "path": str(rel),
                        "status": status,
                        "response_body_bytes": body_count,
                        "cumulative_body_bytes": consumed_total,
                        "sha256": digest.hexdigest(),
                        "git_blob_sha1": actual_git,
                        "unix_time": time.time(),
                    },
                )
            except Exception as exc:
                flush_record(
                    journal,
                    {
                        "event": "failed",
                        "request_id": request_id,
                        "path": str(rel),
                        "reserved_bytes_charged": expected,
                        "body_bytes_durably_counted": body_count,
                        "cumulative_body_bytes_durably_counted": consumed_total,
                        "error": repr(exc),
                        "unix_time": time.time(),
                    },
                )
                print(f"STOP at request {index}/{EXPECTED_REQUESTS}: {exc}", file=sys.stderr)
                return 3
            finally:
                conn.close()

            if index % 10 == 0 or index == EXPECTED_REQUESTS:
                print(f"verified {index}/{EXPECTED_REQUESTS}; body={consumed_total}/{HARD_CAP}")

        if consumed_total != EXPECTED_BYTES:
            flush_record(
                journal,
                {
                    "event": "failed_total_mismatch",
                    "expected": EXPECTED_BYTES,
                    "actual": consumed_total,
                    "unix_time": time.time(),
                },
            )
            raise RuntimeError(f"total body mismatch {consumed_total} != {EXPECTED_BYTES}")
        flush_record(
            journal,
            {
                "event": "batch_complete",
                "request_count": EXPECTED_REQUESTS,
                "reserved_bytes": reserved_total,
                "response_body_bytes": consumed_total,
                "elapsed_seconds": time.time() - started,
                "unix_time": time.time(),
            },
        )

    print(f"SOURCE RETRIEVAL COMPLETE: {EXPECTED_REQUESTS} files, {consumed_total} bytes")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
