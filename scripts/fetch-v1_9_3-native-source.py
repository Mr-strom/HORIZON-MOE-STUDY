"""Approved exact whitelist only. Source retrieval, never configures/builds."""
import hashlib,json,re
from pathlib import Path,PurePosixPath
from horizon_metadata_http import Budget
ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'artifacts/v1_9_3-native'
REV='a34de8618b25dfc32ee43749db47d767a9f0a25d'
def main():
 plan=json.loads((ROOT/'artifacts/v1_9_3-source-plan.json').read_text())
 if (plan['revision'],plan['file_count'],plan['missing_count'],plan['missing_bytes'])!=(REV,380,362,8835659):raise RuntimeError('Approval-plan mismatch')
 OUT.mkdir(exist_ok=False);source=OUT/'source';source.mkdir()
 budget=Budget(12582912,362,seconds=1800,allowed_hosts={'raw.githubusercontent.com'})
 completed=[]
 try:
  for index,e in enumerate(plan['files']):
   p=PurePosixPath(e['path']);dest=source.joinpath(*p.parts)
   if p.is_absolute() or '..' in p.parts or p.suffix in ['.gguf','.bin','.pt','.safetensors'] or not re.fullmatch('[0-9a-f]{40}',e['git_blob_sha1']):raise RuntimeError('Unsafe source descriptor')
   if not dest.resolve().is_relative_to(source.resolve()) or not 0<=e['bytes']<=2097152:raise RuntimeError('Source bounds')
   if e['cached']:
    cache=(ROOT/e['cached']).resolve()
    if not cache.is_relative_to((ROOT/'artifacts').resolve()):raise RuntimeError('Cache path')
    data=cache.read_bytes()
   else:data=budget.get('https://raw.githubusercontent.com/ggml-org/llama.cpp/'+REV+'/'+p.as_posix())
   if len(data)!=e['bytes'] or hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()!=e['git_blob_sha1']:raise RuntimeError('Git blob identity mismatch '+str(p))
   dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(data);completed.append(e['path'])
   if index%20==0:print(f'Verified {index+1}/380 files; {budget.used} network body bytes',flush=True)
  print(f'Completed {len(completed)} files; {budget.used} bytes; no builds/weights',flush=True)
 finally:(OUT/'source-receipts.json').write_text(json.dumps({'completed':completed,**budget.report()},indent=2))
if __name__=='__main__':main()
