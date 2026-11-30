"""Offline source/build receipt for the fixed native attention target."""
import hashlib
import json
import sys
from pathlib import Path
from prepare_v1_9_5a_native import ROOT, OUT, PIN, source


def inputs():
    paths = sorted((OUT/"source").rglob("*"))
    records = {}
    for path in paths:
        if not path.is_file():
            continue
        name = path.relative_to(OUT/"source").as_posix()
        data = path.read_bytes()
        if data != source(name):
            raise RuntimeError("Pinned staged source changed: "+name)
        records[str(path.relative_to(ROOT))] = hashlib.sha256(data).hexdigest()
    for path in list(OUT.glob("native-*.cpp")) + [OUT/"native-prefix.h", OUT/"method-receipts.json",
            ROOT/"crates/horizon-cache-prototype/native-attention/attention.cpp",
            ROOT/"scripts/build-v1_9_5a-attention.cmd"]:
        records[str(path.relative_to(ROOT))] = hashlib.sha256(path.read_bytes()).hexdigest()
    return records


if __name__ == "__main__":
    current = inputs()
    if sys.argv[1:] == ["--preflight"]:
        (OUT/"build-inputs.json").write_text(json.dumps({"pin": PIN, "inputs": current}, indent=2))
    elif not sys.argv[1:]:
        old = json.loads((OUT/"build-inputs.json").read_text())
        if old["pin"] != PIN or old["inputs"] != current:
            raise RuntimeError("Source changed during build")
        exe = OUT/"bin/horizon_native_attention.exe"
        report = {**old, "exe_bytes": exe.stat().st_size, "exe_sha256": hashlib.sha256(exe.read_bytes()).hexdigest(),
                  "runtime_cpu_only": True, "production_dll_replaced": False,
                  "scope": "original native attention prefix/methods and unmodified KV class; synthetic model, no loader"}
        (OUT/"native-build.json").write_text(json.dumps(report, indent=2))
    else:
        raise RuntimeError("Fixed record mode only")
