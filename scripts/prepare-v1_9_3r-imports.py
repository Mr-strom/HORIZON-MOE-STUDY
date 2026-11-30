"""Generate import declarations from exact installed public C exports; no code stubs."""
import hashlib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts/v1_9_3r/native"
EXPECTED = {"ggml-base": "61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e",
            "ggml-cpu-x64": "ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228"}

for name, sha in EXPECTED.items():
    dll = ROOT / "runtimes/llama-b12015" / (name + ".dll")
    if hashlib.sha256(dll.read_bytes()).hexdigest() != sha:
        raise RuntimeError("Runtime changed")
    exports = (OUT / ("base-exports.txt" if name == "ggml-base" else "cpu-exports.txt")).read_text()
    symbols = re.findall(r"^\s*\d+\s+[0-9A-F]+\s+[0-9A-F]{8}\s+(\w+)\s*$", exports, re.M)
    symbols = [s for s in symbols if s.startswith(("ggml_", "gguf_"))]
    if not symbols:
        raise RuntimeError("Unexpected public export table")
    (OUT / (name + ".def")).write_text("LIBRARY " + name + ".dll\nEXPORTS\n" + "\n".join(symbols) + "\n")
    print(f"{name}: {len(symbols)} exact C exports")
