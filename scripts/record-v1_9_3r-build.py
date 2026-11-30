"""Record a completed isolated native build, not a replacement runtime."""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "artifacts/v1_9_3r/native"
REV = "a34de8618b25dfc32ee43749db47d767a9f0a25d"
log = (ROOT / "artifacts/v1_9_3r/native-build.log").read_text()
if "error " in log or "fatal error" in log or "Creating library" not in log:
    raise RuntimeError("Successful native build log required")
dll = BASE / "build/bin/horizon_native_seam.dll"
units = {"native-moe-methods": BASE / "native-moe-methods.cpp",
         "native-support-methods": BASE / "native-support-methods.cpp",
         "llama-hparams": BASE / "source/src/llama-hparams.cpp",
         "precision-policy": BASE / "precision-policy.cpp",
         "seam": ROOT / "crates/horizon-cache-prototype/native-seam/seam.cpp"}
for stem, source in units.items():
    obj = BASE / "obj" / (stem + ".obj")
    if obj.stat().st_mtime_ns < source.stat().st_mtime_ns or dll.stat().st_mtime_ns < obj.stat().st_mtime_ns:
        raise RuntimeError("Stale native object/DLL: " + stem)
record = {"revision": REV, "dll_sha256": hashlib.sha256(dll.read_bytes()).hexdigest(),
          "dll_bytes": dll.stat().st_size,
          "method_receipts_sha256": hashlib.sha256((BASE / "method-receipts.json").read_bytes()).hexdigest(),
          "seam_source_sha256": hashlib.sha256((ROOT / "crates/horizon-cache-prototype/native-seam/seam.cpp").read_bytes()).hexdigest(),
          "target": "pinned native MoE method closure; staged provider; installed verified ggml CPU/base DLL imports",
          "compiler": "MSVC cl x64 /std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7; linker /DLL /OPT:REF,NOICF",
          "compiled_input_sha256": {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in units.values()},
          "compiled_header_sha256": hashlib.sha256((BASE / "source/src/llama-graph.h").read_bytes()).hexdigest(),
          "production_replacement": False}
(BASE / "native-build.json").write_text(json.dumps(record, indent=2))
print(json.dumps(record))
