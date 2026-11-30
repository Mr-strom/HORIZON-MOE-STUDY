"""Two separately approved pinned source GETs only; no retries/model URLs."""
import json
from pathlib import Path
from horizon_metadata_http import Budget
OUT=Path(__file__).resolve().parents[1]/'artifacts/v1_9-routing-sources'
def main():
 OUT.mkdir(exist_ok=False)
 b=Budget(1048576,2,allowed_hosts={'raw.githubusercontent.com'})
 try:
  for name,path in [('ggml.h','ggml/include/ggml.h'),('ops.cpp','ggml/src/ggml-cpu/ops.cpp')]:
   (OUT/name).write_bytes(b.get('https://raw.githubusercontent.com/ggml-org/llama.cpp/b12015/'+path))
  print(f'{b.used} documentation body bytes; no weights')
 finally:(OUT/'receipts.json').write_text(json.dumps(b.report(),indent=2),encoding='utf-8')
if __name__=='__main__':main()
