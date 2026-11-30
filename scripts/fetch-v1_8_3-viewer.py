"""Exactly the approved HTML viewer and b12015 source-text requests; no ranges."""
import json
from pathlib import Path
from horizon_metadata_http import Budget

OUT = Path(__file__).resolve().parents[1] / "artifacts/v1_8_3-viewer"
TARGETS = (
    ("viewer.html", "https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/blob/e26cdcd7368f20a8d5eb5926e07242ac69844819/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf"),
    ("gguf.h", "https://raw.githubusercontent.com/ggml-org/llama.cpp/b12015/ggml/include/gguf.h"),
    ("gguf.cpp", "https://raw.githubusercontent.com/ggml-org/llama.cpp/b12015/ggml/src/gguf.cpp"),
)


def main():
    OUT.mkdir(exist_ok=False)
    budget = Budget(1024 * 1024, 3)
    try:
        for name, url in TARGETS:
            data = budget.get(url)
            (OUT / name).write_bytes(data)
        print(f"Viewer/source batch: {budget.used} body bytes across {len(budget.receipts)} GETs.")
    finally:
        (OUT / "receipts.json").write_text(json.dumps(budget.report(), indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
