"""Fixed offline native adapter build receipt, no existing artifact writes."""
import ast,hashlib,json,sys
from plan_v1_9_5c_layer import ROOT,OUT,preflight,digest


def inputs():
    old=json.loads((ROOT/'artifacts/v1_9_3r/native/native-build.json').read_text())
    files=dict(old['compiled_input_sha256'])
    header=ROOT/'artifacts/v1_9_3r/native/source/src/llama-graph.h'
    files[str(header.relative_to(ROOT))]=old['compiled_header_sha256']
    for name,h in files.items():
        if digest(ROOT/name)!=h:raise RuntimeError('Original native closure changed')
    tree=json.loads((ROOT/'artifacts/v1_9_3-source-plan.json').read_text());index={e['path']:e for e in tree['files']}
    author=ROOT/'scripts/slice-v1_9_3r-native.py'
    literals=[n.value for n in ast.walk(ast.parse(author.read_text()))if isinstance(n,ast.Constant)and isinstance(n.value,str)and 'virtual ggml_tensor * stage' in n.value]
    rows=[]
    for h in (ROOT/'artifacts/v1_9_3r/native/source').rglob('*.h'):
        rel=h.relative_to(ROOT/'artifacts/v1_9_3r/native/source').as_posix();data=h.read_bytes();sha=hashlib.sha256(data).hexdigest()
        if rel=='src/llama-graph.h':ok=sha==old['compiled_header_sha256'];authority='preserved provider extension'
        elif rel=='src/horizon-provider.h':ok=h.read_text()in literals;authority='exact authored interface in preserved preparation script'
        else:
            e=index.get(rel);ok=bool(e and len(data)==e['bytes']and hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()==e['git_blob_sha1']);authority='original pinned Git blob'
        if not ok:raise RuntimeError('Unverified provider include: '+rel)
        files[str(h.relative_to(ROOT))]=sha;rows.append({'path':str(h.relative_to(ROOT)),'sha256':sha,'authority':authority})
    files[str(author.relative_to(ROOT))]=digest(author)
    (OUT/'provider-header-check.json').write_text(json.dumps({'pin':tree['revision'],'header_count':len(rows),'headers':rows},indent=2))
    for p in (OUT/'native/real_layer.cpp',OUT/'native/native-residual-support.cpp',OUT/'native/real-route.h',ROOT/'scripts/build-v1_9_5c-layer.cmd'):
        files[str(p.relative_to(ROOT))]=digest(p)
    return files


if __name__=='__main__':
    p=preflight();files=inputs();n=OUT/'native'
    if sys.argv[1:]==['--preflight']:(n/'build-inputs.json').write_text(json.dumps(files,indent=2))
    elif not sys.argv[1:]:
        if json.loads((n/'build-inputs.json').read_text())!=files:raise RuntimeError('Inputs changed during compilation')
        dll=n/'bin/horizon_real_layer.dll'
        (n/'build.json').write_text(json.dumps({'revision':p['source_pin'],'dll_sha256':digest(dll),'dll_bytes':dll.stat().st_size,
            'named_plan':p['component_plan'],'named_ceiling':p['component_ceiling'],'inputs':files,'cpu_only':True},indent=2))
    else:raise RuntimeError('Fixed build mode')
