#!/usr/bin/env python3
"""Audit known local copies against the pinned V2.0A-R Git blob manifest.

This intentionally checks only enumerated project artifact roots and cached
paths recorded in the manifest. It performs no network or broad filesystem scan.
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path


REPO = Path(__file__).resolve().parents[1]
MANIFEST = REPO / "artifacts/v1_9_3-source-plan.json"
OUTPUT = REPO / "artifacts/v2_0a_r/source-closure-local-audit.json"
REQUEST_PLAN = REPO / "artifacts/v2_0a_r/source-retrieval-approval-plan.json"
KNOWN_ROOTS = (
    REPO / "artifacts/v1_9_3-native/source",
    REPO / "artifacts/v1_9_3r/native/source",
    REPO / "artifacts/v1_9_5a/native/source",
    REPO,
)
CRITICAL_PATHS = (
    "CMakeLists.txt",
    "src/CMakeLists.txt",
    "src/llama-context.cpp",
    "src/llama-model-loader.cpp",
    "src/llama-model.cpp",
    "src/models/olmoe.cpp",
    "ggml/CMakeLists.txt",
    "ggml/include/ggml.h",
    "ggml/src/ggml.c",
    "ggml/src/ggml-cpu/ggml-cpu.c",
)


def git_blob_sha1(data: bytes) -> str:
    header = f"blob {len(data)}\0".encode("ascii")
    return hashlib.sha1(header + data).hexdigest()


def main() -> int:
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    if manifest.get("revision") != "a34de8618b25dfc32ee43749db47d767a9f0a25d":
        raise SystemExit("Pinned revision mismatch in source manifest")

    verified: dict[str, dict[str, object]] = {}
    mismatches: list[str] = []
    for entry in manifest["files"]:
        rel = entry["path"]
        candidates = [root / rel for root in KNOWN_ROOTS]
        cached = entry.get("cached")
        if cached:
            candidates.append(REPO / Path(cached))
        existing: list[str] = []
        for path in candidates:
            if not path.is_file():
                continue
            existing.append(str(path.relative_to(REPO)))
            data = path.read_bytes()
            if len(data) == entry["bytes"] and git_blob_sha1(data) == entry["git_blob_sha1"]:
                verified[rel] = {
                    "path": str(path.relative_to(REPO)),
                    "bytes": len(data),
                    "git_blob_sha1": entry["git_blob_sha1"],
                }
                break
        else:
            mismatches.extend(existing)

    missing = [entry for entry in manifest["files"] if entry["path"] not in verified]
    critical = {
        rel: {
            "status": "verified" if rel in verified else "missing",
            "expected_bytes": next(
                (entry["bytes"] for entry in manifest["files"] if entry["path"] == rel), None
            ),
        }
        for rel in CRITICAL_PATHS
    }
    result = {
        "revision": manifest["revision"],
        "repository": "ggml-org/llama.cpp",
        "manifest": str(MANIFEST.relative_to(REPO)),
        "manifest_files": len(manifest["files"]),
        "manifest_bytes": manifest["total_bytes"],
        "verified_local_files": len(verified),
        "verified_local_bytes": sum(int(item["bytes"]) for item in verified.values()),
        "missing_files": len(missing),
        "missing_manifest_bytes": sum(int(item["bytes"]) for item in missing),
        "mismatched_local_paths": mismatches,
        "critical_paths": critical,
        "verified_files": verified,
        "missing_manifest_paths": [entry["path"] for entry in missing],
        "network_access": False,
    }
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    requests = []
    for entry in missing:
        requests.append(
            {
                "path": entry["path"],
                "url": (
                    "https://raw.githubusercontent.com/ggml-org/llama.cpp/"
                    f"{manifest['revision']}/{entry['path']}"
                ),
                "expected_response_body_bytes": entry["bytes"],
                "expected_git_blob_sha1": entry["git_blob_sha1"],
            }
        )
    request_plan = {
        "repository": "ggml-org/llama.cpp",
        "revision": manifest["revision"],
        "manifest": str(MANIFEST.relative_to(REPO)),
        "request_count": len(requests),
        "expected_response_body_bytes": sum(item["expected_response_body_bytes"] for item in requests),
        "hard_cumulative_response_body_cap_bytes": 7_340_032,
        "redirects": "none",
        "retries": 0,
        "requests": requests,
    }
    REQUEST_PLAN.write_text(json.dumps(request_plan, indent=2) + "\n", encoding="utf-8")
    print(
        f"revision={result['revision']} verified={result['verified_local_files']}/"
        f"{result['manifest_files']} ({result['verified_local_bytes']} bytes) "
        f"missing={result['missing_files']} ({result['missing_manifest_bytes']} bytes) "
        f"mismatches={len(mismatches)}"
    )
    for rel, info in critical.items():
        print(f"{info['status']}: {rel}")
    return 0 if not mismatches else 2


if __name__ == "__main__":
    raise SystemExit(main())
