"""Offline Git-blob validation only. Does not authorize or resume retrieval."""
import hashlib,json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
BASE=ROOT/'artifacts/v1_9_3-native'
def main():
 plan=json.loads((ROOT/'artifacts/v1_9_3-source-plan.json').read_text());ok=[];missing=[]
 for e in plan['files']:
  f=BASE/'source'/e['path']
  if not f.exists():missing.append(e);continue
  b=f.read_bytes()
  if len(b)!=e['bytes'] or hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()!=e['git_blob_sha1']:raise RuntimeError('Source-subset integrity failure '+e['path'])
  ok.append(e)
 result={'verified_saved_count':len(ok),'missing_count':len(missing),'verified_saved_network_bytes_lower_bound':sum(e['bytes'] for e in ok if not e['cached']),'original_network_cap':12582912,'exact_network_bytes':None,'reason':'tool Ctrl+C terminated process without finally receipt; in-flight body unknown; conditional recovery NOT executed','missing_files':missing}
 (BASE/'subset-audit.json').write_text(json.dumps(result,indent=2));print(json.dumps({k:v for k,v in result.items() if k!='missing_files'}))
if __name__=='__main__':main()
