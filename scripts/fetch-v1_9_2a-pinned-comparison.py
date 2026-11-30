"""Five separately approved pinned source GETs; never executes source."""
import json
from pathlib import Path
from horizon_metadata_http import Budget
OUT=Path(__file__).resolve().parents[1]/'artifacts/v1_9_2a-pinned-comparison'
ROOT='https://raw.githubusercontent.com/ggml-org/llama.cpp/a34de8618b25dfc32ee43749db47d767a9f0a25d/ggml/'
TARGETS=[('official-ggml-cpu.c','https://raw.githubusercontent.com/ggml-org/ggml/v0.28.0/src/ggml-cpu/ggml-cpu.c')]+[(name,ROOT+path) for name,path in [('ggml-cpu.h','include/ggml-cpu.h'),('ggml-backend.h','include/ggml-backend.h'),('ggml-cpu.c','src/ggml-cpu/ggml-cpu.c'),('ggml-cpu.cpp','src/ggml-cpu/ggml-cpu.cpp')]]
def main():
 OUT.mkdir(exist_ok=False)
 b=Budget(2097152,5,allowed_hosts={'raw.githubusercontent.com'})
 try:
  for name,url in TARGETS:(OUT/name).write_bytes(b.get(url))
  print(f'{b.used} body bytes, five approved responses; no builds/weights')
 finally:(OUT/'receipts.json').write_text(json.dumps(b.report(),indent=2),encoding='utf-8')
if __name__=='__main__':main()
