"""Offline pinned source closure. Never retrieves, builds, or opens model data."""
import hashlib
import json
import re
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts/v1_9_3r"
REV = "a34de8618b25dfc32ee43749db47d767a9f0a25d"
UNITS = ["src/llama-graph.cpp", "src/llama-hparams.cpp", "src/llama-adapter.cpp",
         "src/llama-impl.cpp", "src/llama-batch.cpp", "src/llama-moe-cache.cpp"]
SEARCH = ["src", "include", "ggml/include", "ggml/src"]
CACHES = ["v1_8_5-source-review", "v1_8_6-slot-sources", "v1_9-routing-sources",
          "v1_9_2a-source-review", "v1_9_2a-pinned-comparison",
          "v1_9_3-seam-sources", "v1_9_3-build-preflight", "v1_9_3r/source-headers"]


def blob(data):
    return hashlib.sha1(b"blob " + str(len(data)).encode() + b"\0" + data).hexdigest()


def main():
    plan = json.loads((ROOT / "artifacts/v1_9_3-source-plan.json").read_text())
    if plan["revision"] != REV:
        raise RuntimeError("Pinned provenance mismatch")
    expected = {e["path"]: e for e in plan["files"]}
    cache = {}
    for folder in CACHES:
        for f in (ROOT / "artifacts" / folder).glob("*"):
            if f.is_file() and f.suffix in (".h", ".cpp", ".c"):
                data = f.read_bytes()
                cache[blob(data)] = f
    for f in (ROOT / "artifacts/v1_9_3-native/source").rglob("*"):
        if f.is_file():
            data = f.read_bytes()
            cache[blob(data)] = f
    local = {}
    for name, e in expected.items():
        path = cache.get(e["git_blob_sha1"])
        if path and path.stat().st_size == e["bytes"]:
            local[name] = path

    edges = {}
    required = set()
    external = set()
    todo = list(UNITS) + ["ggml/include/ggml-cpu.h", "ggml/src/ggml-impl.h",
                         "ggml/src/ggml-common.h"]
    while todo:
        name = todo.pop()
        if name in required:
            continue
        if name not in expected:
            raise RuntimeError("Unlisted required source " + name)
        required.add(name)
        if name not in local:
            continue  # its transitive includes remain an explicit unknown
        data = local[name].read_text(encoding="utf-8")
        children = []
        for inc in re.findall(r'^\s*#\s*include\s*"([^"\n]+)"', data, re.M):
            options = [str(PurePosixPath(name).parent / inc)] + [d + "/" + inc for d in SEARCH]
            match = next((n for n in options if n in expected), None)
            if match:
                children.append(match)
                todo.append(match)
            else:
                external.add((name, inc))
        edges[name] = children
    entries = []
    original_missing = {e["path"] for e in json.loads((ROOT / "artifacts/v1_9_3-native/subset-audit.json").read_text())["missing_files"]}
    for name in sorted(required):
        e = expected[name]
        entries.append({**{k: e[k] for k in ("path", "bytes", "git_blob_sha1")},
                        "local": str(local[name].relative_to(ROOT)) if name in local else None,
                        "reason": "direct translation unit" if name in UNITS else "transitive include / native graph layout",
                        "originally_missing": name in original_missing})
    result = {"revision": REV, "strategy": "compile native graph/support translation units; link exact installed CPU/base DLLs using locally generated import libraries; function-level dead stripping; no native math stubs",
              "translation_units": UNITS, "required": entries,
              "verified_local": sum(bool(e["local"]) for e in entries),
              "missing": sum(not e["local"] for e in entries),
              "missing_bytes": sum(e["bytes"] for e in entries if not e["local"]),
              "originally_missing_selected": sum(e["originally_missing"] for e in entries),
              "unused_original_plan": sorted(set(expected) - required),
              "include_edges": edges, "unresolved_quoted_includes": sorted(external),
              "closure_status": "provisional until missing headers are inspected and compiler/linker closure verified"}
    OUT.mkdir(exist_ok=True)
    (OUT / "source-closure.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
    print(json.dumps({k: v for k, v in result.items() if k in ("verified_local", "missing", "missing_bytes", "originally_missing_selected", "unresolved_quoted_includes", "closure_status")}))
    print("Missing:", [e["path"] for e in entries if not e["local"]])


if __name__ == "__main__":
    main()
