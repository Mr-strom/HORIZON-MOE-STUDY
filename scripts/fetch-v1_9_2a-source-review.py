"""Exactly four approved official-source/API reads, no retries or model endpoints."""
import json
from pathlib import Path
from horizon_metadata_http import Budget
OUT=Path(__file__).resolve().parents[1]/'artifacts/v1_9_2a-source-review'
TARGETS=(
 ('release-commit.json','https://api.github.com/repos/ggml-org/ggml/commits/v0.28.0'),
 ('ggml.h','https://raw.githubusercontent.com/ggml-org/ggml/v0.28.0/include/ggml.h'),
 ('ggml-cpu.h','https://raw.githubusercontent.com/ggml-org/ggml/v0.28.0/include/ggml-cpu.h'),
 ('ggml-cpu.cpp','https://raw.githubusercontent.com/ggml-org/ggml/v0.28.0/src/ggml-cpu/ggml-cpu.cpp'),
)
def main():
 OUT.mkdir(exist_ok=False)
 b=Budget(2097152,4,allowed_hosts={'api.github.com','raw.githubusercontent.com'})
 try:
  for name,url in TARGETS:
   body=b.get(url)
   (OUT/name).write_bytes(body)
   if name=='release-commit.json' and not json.loads(body)['sha'].startswith('facdc44'):
    raise RuntimeError('Unexpected official release commit; stop before source requests')
  print(f'{b.used} body bytes, four approved source/API responses; no builds/weights')
 finally:(OUT/'receipts.json').write_text(json.dumps(b.report(),indent=2),encoding='utf-8')
if __name__=='__main__':main()
