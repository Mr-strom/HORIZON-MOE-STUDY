"""Validate unchanged prior source; record only the new isolated router target."""
import hashlib
import json
import sys
from pathlib import Path
from real_router_plan import ROOT, preflight

preflight()
old = json.loads((ROOT/"artifacts/v1_9_3r/native/native-build.json").read_text())
for name, sha in old["compiled_input_sha256"].items():
    if hashlib.sha256((ROOT/name).read_bytes()).hexdigest()!=sha:
        raise RuntimeError("Prior native source changed: "+name)
if hashlib.sha256((ROOT/"artifacts/v1_9_3r/native/source/src/llama-graph.h").read_bytes()).hexdigest()!=old["compiled_header_sha256"]:
    raise RuntimeError("Prior native header changed")
if sys.argv[1:]==["--preflight"]:
    print("Pinned prior source unchanged; new target only")
elif not sys.argv[1:]:
    p=ROOT/"artifacts/v1_9_4/native/bin/horizon_real_router.dll"
    record={"revision":old["revision"],"dll_sha256":hashlib.sha256(p.read_bytes()).hexdigest(),
            "dll_bytes":p.stat().st_size,"source_sha256":hashlib.sha256((ROOT/"crates/horizon-cache-prototype/native-router/real_router.cpp").read_bytes()).hexdigest(),
            "scope":"router-only stop before native expert computation; synthetic activation; no old fixture modifications"}
    (ROOT/"artifacts/v1_9_4/native/build.json").write_text(json.dumps(record,indent=2))
    print(json.dumps(record))
else:
    raise RuntimeError("Fixed build recorder arguments")
