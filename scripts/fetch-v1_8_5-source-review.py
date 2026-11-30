"""Four separately approved text GETs only; no checkpoint endpoints."""
import json
from pathlib import Path
from horizon_metadata_http import Budget

OUT=Path(__file__).resolve().parents[1]/'artifacts/v1_8_5-source-review'
ROOT='https://raw.githubusercontent.com/ggml-org/llama.cpp/b12015/'
FILES=('src/models/olmoe.cpp','src/llama-graph.cpp','ggml/src/ggml-quants.h','ggml/src/ggml-common.h')

def main():
    OUT.mkdir(exist_ok=False)
    budget=Budget(1024*1024,4)
    try:
        for path in FILES:
            data=budget.get(ROOT+path)
            (OUT/Path(path).name).write_bytes(data)
        print(f'Source review completed: {budget.used} body bytes, no weights.')
    finally:
        (OUT/'receipts.json').write_text(json.dumps(budget.report(),indent=2),encoding='utf-8')
if __name__=='__main__':main()
