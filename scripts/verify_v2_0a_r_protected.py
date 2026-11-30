#!/usr/bin/env python3
"""Compare the V2.0A-R continuation against the protected V1.9.5F snapshot."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "artifacts/v1_9_5f/protected-before.json"
OUT = ROOT / "artifacts/v2_0a_r/protected-check.json"


def main() -> int:
    entries = json.loads(BASE.read_text(encoding="utf-8"))
    mismatches: list[str] = []
    missing: list[str] = []
    for entry in entries:
        path = Path(entry["path"])
        if not path.is_file():
            missing.append(str(path))
            continue
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if digest != entry["sha256"]:
            mismatches.append(str(path))
    receipt = {
        "baseline": str(BASE.relative_to(ROOT)),
        "checked": len(entries),
        "missing": missing,
        "mismatches": mismatches,
        "passed": not missing and not mismatches,
    }
    OUT.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(receipt, indent=2))
    return 0 if receipt["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
