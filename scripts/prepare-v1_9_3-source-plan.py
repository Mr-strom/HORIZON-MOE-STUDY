"""Offline whitelist from approved pinned Git-tree metadata; no retrieval."""
import json,hashlib
from pathlib import Path,PurePosixPath
ROOT=Path(__file__).resolve().parents[1]
META=ROOT/'artifacts/v1_9_3-scoped-tree'
def main():
 entries=[]
 for folder in ['', 'src','include','ggml','cmake']:
  doc=json.loads((META/(folder+'.json' if folder else 'root.json')).read_text())
  for e in doc['tree']:
   if e['type']!='blob':continue
   p=(folder+'/' if folder else '')+e['path']
   allowed=(p in ['CMakeLists.txt','LICENSE','ggml/CMakeLists.txt','ggml/LICENSE'] or
    p.startswith(('src/','include/','cmake/','ggml/cmake/','ggml/include/','ggml/src/ggml-cpu/')) or
    (p.startswith('ggml/src/') and '/' not in p[len('ggml/src/'):]))
   if not allowed:continue
   path=PurePosixPath(p)
   if path.is_absolute() or '..' in path.parts or e['mode']!='100644' or path.suffix in ['.gguf','.bin','.pt','.safetensors']:
    raise RuntimeError('Unsupported source entry '+p)
   entries.append({'path':p,'bytes':e['size'],'git_blob_sha1':e['sha']})
 cache={}
 for directory in ['v1_8_5-source-review','v1_8_6-slot-sources','v1_9-routing-sources','v1_9_2a-source-review','v1_9_2a-pinned-comparison','v1_9_3-seam-sources','v1_9_3-build-preflight']:
  for f in (ROOT/'artifacts'/directory).glob('*'):
   if f.is_file() and f.suffix in ['.h','.cpp','.c']:
    b=f.read_bytes();cache[hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()]=str(f.relative_to(ROOT))
 for e in entries:e['cached']=cache.get(e['git_blob_sha1'])
 result={'revision':'a34de8618b25dfc32ee43749db47d767a9f0a25d','files':entries,'file_count':len(entries),'total_bytes':sum(e['bytes'] for e in entries),'missing_count':sum(not e['cached'] for e in entries),'missing_bytes':sum(e['bytes'] for e in entries if not e['cached'])}
 (ROOT/'artifacts/v1_9_3-source-plan.json').write_text(json.dumps(result,indent=2))
 print(json.dumps({k:v for k,v in result.items() if k!='files'}))
if __name__=='__main__':main()
