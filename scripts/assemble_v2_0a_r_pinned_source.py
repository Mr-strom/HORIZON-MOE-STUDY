#!/usr/bin/env python3
"""Verify receipts and assemble the isolated exact-pin source tree."""

from __future__ import annotations

import hashlib
import json
import os
import shutil
from pathlib import Path, PurePosixPath


REPO = Path(__file__).resolve().parents[1]
RECOVERY = REPO / "artifacts/v2_0a_r/source-recovery"
FROZEN = RECOVERY / "approved-manifest.json"
JOURNAL = RECOVERY / "journal.jsonl"
DOWNLOADS = RECOVERY / "downloaded"
AUDIT = REPO / "artifacts/v2_0a_r/source-closure-local-audit.json"
TARGET = REPO / "artifacts/v2_0a_r/native/source-pinned"
EXPECTED_TOTAL = 6_816_604
EXPECTED_CAP = 7_340_032
REVISION = "a34de8618b25dfc32ee43749db47d767a9f0a25d"


def git_blob_sha1(path: Path, size: int) -> str:
    digest = hashlib.sha1()
    digest.update(f"blob {size}\0".encode("ascii"))
    with path.open("rb") as stream:
        while chunk := stream.read(32 * 1024):
            digest.update(chunk)
    return digest.hexdigest()


def main() -> int:
    if TARGET.exists():
        raise SystemExit(f"Refusing to overwrite {TARGET}")
    frozen = json.loads(FROZEN.read_text(encoding="utf-8"))
    plan = frozen["plan"]
    audit = json.loads(AUDIT.read_text(encoding="utf-8"))
    assert frozen["plan_sha256"] == hashlib.sha256(
        (REPO / "artifacts/v2_0a_r/source-retrieval-approval-plan.json").read_bytes()
    ).hexdigest()
    assert plan["revision"] == REVISION
    assert plan["request_count"] == 266
    assert plan["expected_response_body_bytes"] == EXPECTED_TOTAL
    assert plan["hard_cumulative_response_body_cap_bytes"] == EXPECTED_CAP

    rows = [json.loads(line) for line in JOURNAL.read_text(encoding="utf-8").splitlines()]
    assert rows[0]["event"] == "manifest_frozen"
    assert rows[0]["manifest_sha256"] == frozen["plan_sha256"]
    reservations = [row for row in rows if row["event"] == "reserved"]
    completions = [row for row in rows if row["event"] == "complete"]
    assert len(reservations) == len(completions) == 266
    assert not any(row["event"] in ("failed", "failed_total_mismatch") for row in rows)
    batch = [row for row in rows if row["event"] == "batch_complete"]
    assert len(batch) == 1
    assert batch[0]["response_body_bytes"] == EXPECTED_TOTAL
    assert batch[0]["reserved_bytes"] == EXPECTED_TOTAL
    assert batch[0]["reserved_bytes"] <= EXPECTED_CAP

    request_by_path = {str(item["path"]): item for item in plan["requests"]}
    complete_by_path = {str(row["path"]): row for row in completions}
    assert len(request_by_path) == len(complete_by_path) == 266
    for rel, item in request_by_path.items():
        row = complete_by_path[rel]
        assert row["status"] == 200
        assert row["response_body_bytes"] == item["expected_response_body_bytes"]
        assert row["git_blob_sha1"] == item["expected_git_blob_sha1"]
        part_path = DOWNLOADS.joinpath(*PurePosixPath(rel).parts)
        size = int(item["expected_response_body_bytes"])
        assert part_path.is_file() and part_path.stat().st_size == size
        assert git_blob_sha1(part_path, size) == item["expected_git_blob_sha1"]

    local_verified = audit["verified_files"]
    assert len(local_verified) == 114
    all_entries = []
    # Read the original pinned manifest retained inside the frozen approval plan.
    base_manifest = json.loads((REPO / "artifacts/v1_9_3-source-plan.json").read_text(encoding="utf-8"))
    assert base_manifest["revision"] == REVISION and len(base_manifest["files"]) == 380
    TARGET.mkdir(parents=True, exist_ok=False)
    try:
        for entry in base_manifest["files"]:
            rel = str(entry["path"])
            expected_size = int(entry["bytes"])
            if rel in local_verified:
                source = REPO / local_verified[rel]["path"]
            else:
                source = DOWNLOADS.joinpath(*PurePosixPath(rel).parts)
            if not source.is_file() or source.stat().st_size != expected_size:
                raise RuntimeError(f"missing or wrong-sized closure file: {rel}")
            actual = git_blob_sha1(source, expected_size)
            if actual != entry["git_blob_sha1"]:
                raise RuntimeError(f"pinned Git blob mismatch during assembly: {rel}")
            dest = TARGET.joinpath(*PurePosixPath(rel).parts)
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, dest)
            all_entries.append({"path": rel, "bytes": expected_size, "git_blob_sha1": actual})
        assert len(all_entries) == 380
        assert sum(int(item["bytes"]) for item in all_entries) == 10_616_166
        manifest_out = {
            "repository": "ggml-org/llama.cpp",
            "revision": REVISION,
            "approval_plan_sha256": frozen["plan_sha256"],
            "journal_sha256": hashlib.sha256(JOURNAL.read_bytes()).hexdigest(),
            "file_count": len(all_entries),
            "total_bytes": sum(int(item["bytes"]) for item in all_entries),
            "files": all_entries,
        }
        manifest_path = TARGET / "horizon-pinned-source-manifest.json"
        with manifest_path.open("x", encoding="utf-8", newline="\n") as stream:
            stream.write(json.dumps(manifest_out, indent=2) + "\n")
            stream.flush()
            os.fsync(stream.fileno())
    except Exception:
        # Preserve the verified inputs and partial assembly for audit; do not
        # destroy evidence or retry network work implicitly.
        raise

    print(f"assembled and reverified {len(all_entries)} source files")
    print(f"source bytes={manifest_out['total_bytes']} revision={REVISION}")
    print(f"source tree={TARGET}")
    print(f"journal SHA-256={manifest_out['journal_sha256']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
