#!/usr/bin/env python3
"""Offline verification of the approved V2.0A-R source transfer and closure."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path, PurePosixPath


ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "artifacts/v2_0a_r"
RECOVERY = ART / "source-recovery"
PIN = "a34de8618b25dfc32ee43749db47d767a9f0a25d"
EXPECTED = 6_816_604
CAP = 7_340_032


def git_blob_sha1(path: Path, size: int) -> str:
    digest = hashlib.sha1()
    digest.update(f"blob {size}\0".encode("ascii"))
    with path.open("rb") as stream:
        while chunk := stream.read(32 * 1024):
            digest.update(chunk)
    return digest.hexdigest()


def main() -> int:
    plan_path = ART / "source-retrieval-approval-plan.json"
    frozen_path = RECOVERY / "approved-manifest.json"
    journal_path = RECOVERY / "journal.jsonl"
    tree_path = ART / "native/source-pinned/horizon-pinned-source-manifest.json"
    plan_hash = hashlib.sha256(plan_path.read_bytes()).hexdigest()
    frozen = json.loads(frozen_path.read_text(encoding="utf-8"))
    plan = frozen["plan"]
    assert frozen["plan_sha256"] == plan_hash
    assert plan["revision"] == PIN
    assert plan["request_count"] == 266
    assert plan["expected_response_body_bytes"] == EXPECTED
    assert plan["hard_cumulative_response_body_cap_bytes"] == CAP

    rows = [json.loads(line) for line in journal_path.read_text(encoding="utf-8").splitlines()]
    reservations = [row for row in rows if row["event"] == "reserved"]
    headers = [row for row in rows if row["event"] == "response_headers"]
    completed = [row for row in rows if row["event"] == "complete"]
    terminal = [row for row in rows if row["event"] == "batch_complete"]
    assert rows[0]["event"] == "manifest_frozen"
    assert rows[0]["manifest_sha256"] == plan_hash
    assert len(reservations) == len(headers) == len(completed) == 266
    assert len(terminal) == 1
    assert not any(row["event"].startswith("failed") for row in rows)
    assert all(row["status"] == 200 and row["location"] is None for row in headers)

    by_path = {row["path"]: row for row in completed}
    by_plan = {str(item["path"]): item for item in plan["requests"]}
    reserve_by_id = {row["request_id"]: row for row in reservations}
    assert len(by_path) == len(by_plan) == 266
    for rel, item in by_plan.items():
        row = by_path[rel]
        reservation = reserve_by_id[row["request_id"]]
        assert row["status"] == 200
        assert reservation["path"] == rel
        assert reservation["url"] == f"https://raw.githubusercontent.com/ggml-org/llama.cpp/{PIN}/{rel}"
        assert reservation["reserved_bytes"] == item["expected_response_body_bytes"]
        assert row["response_body_bytes"] == item["expected_response_body_bytes"]
        assert row["git_blob_sha1"] == item["expected_git_blob_sha1"]
    total = sum(int(row["response_body_bytes"]) for row in completed)
    assert total == EXPECTED <= CAP
    assert terminal[0]["response_body_bytes"] == total
    assert terminal[0]["reserved_bytes"] == total
    assert all(int(row["reserved_cumulative_bytes"]) <= CAP for row in reservations)

    tree = json.loads(tree_path.read_text(encoding="utf-8"))
    assert tree["revision"] == PIN
    assert tree["approval_plan_sha256"] == plan_hash
    assert tree["journal_sha256"] == hashlib.sha256(journal_path.read_bytes()).hexdigest()
    assert tree["file_count"] == 380 and tree["total_bytes"] == 10_616_166
    for item in tree["files"]:
        rel = str(item["path"])
        size = int(item["bytes"])
        path = ART / "native/source-pinned" / Path(*PurePosixPath(rel).parts)
        assert path.is_file() and path.stat().st_size == size, rel
        assert git_blob_sha1(path, size) == item["git_blob_sha1"], rel

    receipt = {
        "repository": "ggml-org/llama.cpp",
        "revision": PIN,
        "approval_plan_sha256": plan_hash,
        "journal_sha256": hashlib.sha256(journal_path.read_bytes()).hexdigest(),
        "requests": len(completed),
        "http_statuses": {"200": len(headers), "redirects": 0, "retries": 0},
        "response_body_bytes": total,
        "approved_cap_bytes": CAP,
        "verified_blob_count": len(tree["files"]),
        "verified_source_bytes": tree["total_bytes"],
        "network_weight_requests": 0,
    }
    out = ART / "source-transfer-verification.json"
    out.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(receipt, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
