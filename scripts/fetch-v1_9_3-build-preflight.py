"""Two separately approved preflight reads; no code build or model data."""
import json
from pathlib import Path
from horizon_metadata_http import Budget
OUT=Path(__file__).resolve().parents[1]/'artifacts/v1_9_3-build-preflight'
TARGETS=[('ggml-backend.cpp','https://raw.githubusercontent.com/ggml-org/llama.cpp/a34de8618b25dfc32ee43749db47d767a9f0a25d/ggml/src/ggml-backend.cpp'),('tree.json','https://api.github.com/repos/ggml-org/llama.cpp/git/trees/a34de8618b25dfc32ee43749db47d767a9f0a25d?recursive=1')]
def main():
 OUT.mkdir(exist_ok=False)
 b=Budget(1048576,2,seconds=120,allowed_hosts={'raw.githubusercontent.com','api.github.com'})
 try:
  for name,url in TARGETS:(OUT/name).write_bytes(b.get(url))
  print(f'{b.used} bounded preflight body bytes')
 finally:(OUT/'receipts.json').write_text(json.dumps(b.report(),indent=2),encoding='utf-8')
if __name__=='__main__':main()
