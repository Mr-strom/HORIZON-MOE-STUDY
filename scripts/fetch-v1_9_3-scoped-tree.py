"""Five approved Git-tree metadata GETs maximum; no source/model blobs."""
import json,re
from pathlib import Path
from horizon_metadata_http import Budget
OUT=Path(__file__).resolve().parents[1]/'artifacts/v1_9_3-scoped-tree'
BASE='https://api.github.com/repos/ggml-org/llama.cpp/git/trees/'
REV='a34de8618b25dfc32ee43749db47d767a9f0a25d'
def main():
 OUT.mkdir(exist_ok=False)
 b=Budget(2097152,5,seconds=180,allowed_hosts={'api.github.com'})
 try:
  body=b.get(BASE+REV);(OUT/'root.json').write_bytes(body);root=json.loads(body)
  if root.get('truncated') or root['sha']!=REV:raise RuntimeError('Invalid root tree')
  for directory in ['src','include','ggml','cmake']:
   entry=next(e for e in root['tree'] if e['path']==directory and e['type']=='tree')
   sha=entry['sha']
   if not re.fullmatch('[0-9a-f]{40}',sha):raise RuntimeError('Invalid tree hash')
   body=b.get(BASE+sha+'?recursive=1');(OUT/(directory+'.json')).write_bytes(body)
   if json.loads(body).get('truncated'):raise RuntimeError('Truncated source subtree')
  print(f'{b.used} scoped metadata bytes')
 finally:(OUT/'receipts.json').write_text(json.dumps(b.report(),indent=2),encoding='utf-8')
if __name__=='__main__':main()
