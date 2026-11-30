"""One approved history batch: commits + at most three older revision API GETs."""
import json
import re
from pathlib import Path
from horizon_metadata_http import Budget

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts/v1_8_3-history"
API = "https://huggingface.co/api/models/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF"
PREFERRED = "OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf"


def main():
    OUT.mkdir(exist_ok=False)
    budget = Budget(512 * 1024, 4)
    try:
        body = budget.get(API + "/commits/main")
        (OUT / "commits.json").write_bytes(body)
        commits = json.loads(body)
        current = json.loads((ROOT / "artifacts/v1_8_3-public-metadata/candidate.json").read_bytes())["sha"]
        older = [c["id"] for c in commits if c["id"] != current][:3]
        for i, commit in enumerate(older):
            if not re.fullmatch(r"[a-f0-9]{40}", commit):
                raise ValueError("Invalid returned revision")
            body = budget.get(API + "/revision/" + commit + "?blobs=true")
            (OUT / f"revision-{i}.json").write_bytes(body)
            data = json.loads(body)
            match = [f for f in data.get("siblings", []) if f["rfilename"] == PREFERRED]
            if match:
                print(json.dumps({"revision": data["sha"], "file": match[0]}))
                break
        print(f"History batch: {budget.used} bytes across {len(budget.receipts)} GETs.")
    finally:
        (OUT / "receipts.json").write_text(json.dumps(budget.report(), indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
