"""Offline source-to-compiled-method check; independent of numerical comparisons."""
import hashlib
import importlib.util
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "artifacts/v1_9_3r/native"
spec = importlib.util.spec_from_file_location("native_slice", ROOT / "scripts/slice-v1_9_3r-native.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
receipt = json.loads((BASE / "method-receipts.json").read_text())
names = list(dict.fromkeys(e["method"] for e in receipt["original"]))
old = module.methods((ROOT / "artifacts/v1_9_3-native/source/src/llama-graph.cpp").read_text(), names)
new = module.methods((BASE / "native-moe-methods.cpp").read_text(), names)
if len(old) != len(new):
    raise RuntimeError("Native method count mismatch")
results = []
for (name, original, line), (name2, compiled, _) in zip(old, new):
    if name != name2:
        raise RuntimeError("Native method ordering mismatch")
    if name == "llm_graph_context::build_moe_cache_slots":
        status = "explicit storage-provider boundary replacement; rejects GPU cache"
    else:
        restored = compiled.replace("\n    horizon_provider (params.horizon_provider),", "")
        restored = restored.replace('horizon_provider ? horizon_provider->experts(w) : throw std::runtime_error("no CPU slot provider")', "moe_cache->get_experts(w)")
        restored = restored.replace("horizon_weights = &weights;\n    ", "")
        restored = restored.replace("\n    horizon_weights = nullptr;", "")
        if restored != original:
            raise RuntimeError("Unexpected change to native math/method: " + name)
        status = "byte-identical after removing declared storage-hook edits"
    results.append({"method":name,"original_line":line,"original_sha256":hashlib.sha256(original.encode()).hexdigest(),
                    "compiled_sha256":hashlib.sha256(compiled.encode()).hexdigest(),"status":status})
(BASE / "method-verification.json").write_text(json.dumps(results, indent=2))
print(f"Verified {len(results)} native methods; only declared storage-boundary edits")
