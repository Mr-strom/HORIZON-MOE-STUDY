"""Six approved pinned source-only GETs; no retries/builds/model endpoints."""
import json
from pathlib import Path
from horizon_metadata_http import Budget
OUT=Path(__file__).resolve().parents[1]/'artifacts/v1_9_3-seam-sources'
ROOT='https://raw.githubusercontent.com/ggml-org/llama.cpp/a34de8618b25dfc32ee43749db47d767a9f0a25d/'
TARGETS=[('llama.h','include/llama.h'),('llama-graph.h','src/llama-graph.h'),('llama-context.cpp','src/llama-context.cpp'),('llama-model.cpp','src/llama-model.cpp'),('llama-model-loader.cpp','src/llama-model-loader.cpp'),('ggml-backend.cpp','ggml/src/ggml-backend.cpp')]
def main():
 OUT.mkdir(exist_ok=False)
 b=Budget(3145728,6,allowed_hosts={'raw.githubusercontent.com'})
 try:
  for name,path in TARGETS:(OUT/name).write_bytes(b.get(ROOT+path))
  print(f'{b.used} source body bytes; no models/builds')
 finally:(OUT/'receipts.json').write_text(json.dumps(b.report(),indent=2),encoding='utf-8')
if __name__=='__main__':main()
