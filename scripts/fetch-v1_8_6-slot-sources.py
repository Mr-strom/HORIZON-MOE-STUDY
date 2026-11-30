"""Exactly seven approved source/discussion GETs; no model endpoints."""
import json
from pathlib import Path
from horizon_metadata_http import Budget
OUT=Path(__file__).resolve().parents[1]/'artifacts/v1_8_6-slot-sources'
TARGETS=(
 ('pinned-cache.h','https://raw.githubusercontent.com/ggml-org/llama.cpp/b12015/src/llama-moe-cache.h'),
 ('pinned-cache.cpp','https://raw.githubusercontent.com/ggml-org/llama.cpp/b12015/src/llama-moe-cache.cpp'),
 ('master-cache.h','https://raw.githubusercontent.com/ggml-org/llama.cpp/master/src/llama-moe-cache.h'),
 ('master-cache.cpp','https://raw.githubusercontent.com/ggml-org/llama.cpp/master/src/llama-moe-cache.cpp'),
 ('discussion.html','https://github.com/ggml-org/llama.cpp/discussions/28248'),
 ('pinned-tag.json','https://api.github.com/repos/ggml-org/llama.cpp/git/ref/tags/b12015'),
 ('master-commit.json','https://api.github.com/repos/ggml-org/llama.cpp/commits/master'),
)
def main():
 OUT.mkdir(exist_ok=False)
 b=Budget(2*1024*1024,7,allowed_hosts={'raw.githubusercontent.com','github.com','api.github.com'})
 try:
  for name,url in TARGETS:(OUT/name).write_bytes(b.get(url))
  print(f'Slot audit: {b.used} response-body bytes, no weights.')
 finally:(OUT/'receipts.json').write_text(json.dumps(b.report(),indent=2),encoding='utf-8')
if __name__=='__main__':main()
