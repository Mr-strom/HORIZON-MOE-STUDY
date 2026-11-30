#!/usr/bin/env python3
"""Prepare an isolated full pinned source copy with the recorded provider seam."""

from __future__ import annotations

import hashlib
import json
import shutil
from pathlib import Path


REPO = Path(__file__).resolve().parents[1]
PINNED = REPO / "artifacts/v2_0a_r/native/source-pinned"
LEGACY = REPO / "artifacts/v2_0a_r/native/source"
RECEIPT = LEGACY / "source-receipt.json"
OUT = REPO / "artifacts/v2_0a_r/native/source-provider-fixed2"


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(64 * 1024):
            digest.update(chunk)
    return digest.hexdigest()


def main() -> int:
    if OUT.exists():
        raise SystemExit(f"Refusing to overwrite {OUT}")
    receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
    assert receipt["revision"] == "a34de8618b25dfc32ee43749db47d767a9f0a25d"
    assert receipt["model_weights_read"] is False
    patch_files = {
        "src/llama-graph.cpp": LEGACY / "llama-graph.cpp",
        "src/llama-graph.h": LEGACY / "src/llama-graph.h",
        "src/horizon-provider.h": LEGACY / "src/horizon-provider.h",
    }
    expected_patched = {
        "src/llama-graph.cpp": receipt["patched_build_inputs"]["llama-graph.cpp"],
        "src/llama-graph.h": receipt["patched_build_inputs"]["llama-graph.h"],
        "src/horizon-provider.h": receipt["patched_build_inputs"]["horizon-provider.h"],
    }
    for rel, source in patch_files.items():
        if not source.is_file() or sha256(source) != expected_patched[rel]:
            raise RuntimeError(f"recorded provider patch mismatch: {rel}")
    for rel, expected in (
        ("src/llama-model.h", receipt["pinned_base_files"]["llama-model.h"]),
        ("src/models/models.h", receipt["pinned_base_files"]["models.h"]),
        ("src/models/olmoe.cpp", receipt["pinned_base_files"]["olmoe.cpp"]),
    ):
        if sha256(PINNED / rel) != expected:
            raise RuntimeError(f"pinned provider dependency mismatch: {rel}")

    shutil.copytree(PINNED, OUT)
    changes = []
    for rel, source in patch_files.items():
        destination = OUT / rel
        base_hash = sha256(destination) if destination.is_file() else None
        if rel == "src/llama-graph.cpp" and base_hash != receipt["pinned_base_files"]["llama-graph.cpp"]:
            raise RuntimeError("pinned graph source hash changed before provider patch")
        if rel == "src/llama-graph.h" and base_hash != receipt["pinned_base_files"]["llama-graph.h"]:
            raise RuntimeError("pinned graph header hash changed before provider patch")
        if rel == "src/horizon-provider.h" and base_hash is not None:
            raise RuntimeError("unexpected provider header already present in pinned source")
        shutil.copyfile(source, destination)
        if sha256(destination) != expected_patched[rel]:
            raise RuntimeError(f"provider source copy mismatch: {rel}")
        changes.append(
            {
                "path": rel,
                "pinned_base_sha256": base_hash,
                "provider_sha256": expected_patched[rel],
            }
        )
    # Keep the new provider field at the end of this aggregate. Existing
    # llama_context.cpp positional aggregate initialization must retain its
    # field mapping when the experimental provider is absent.
    graph_h = OUT / "src/llama-graph.h"
    content = graph_h.read_text(encoding="utf-8")
    old_field = "    horizon_cpu_provider_i * horizon_provider = nullptr;\n"
    if content.count(old_field) != 1:
        raise RuntimeError("provider field placement anchor mismatch")
    content = content.replace(old_field, "", 1)
    anchor = "    llm_graph_result * res;\n"
    graph_params_start = content.find("struct llm_graph_params {")
    anchor_at = content.find(anchor, graph_params_start)
    if graph_params_start < 0 or anchor_at < 0:
        raise RuntimeError("llm_graph_params end anchor mismatch")
    content = content[:anchor_at] + content[anchor_at:].replace(
        anchor, anchor + "\n    horizon_cpu_provider_i * horizon_provider = nullptr;\n", 1
    )
    graph_h.write_text(content, encoding="utf-8")
    changes.append(
        {
            "path": "src/llama-graph.h",
            "change": "move provider field to end of aggregate to preserve positional initializers",
            "provider_patch_sha256_before_fix": expected_patched["src/llama-graph.h"],
            "provider_patch_sha256_after_fix": sha256(graph_h),
        }
    )
    result = {
        "revision": receipt["revision"],
        "source_manifest": "artifacts/v2_0a_r/native/source-pinned/horizon-pinned-source-manifest.json",
        "provider_receipt": "artifacts/v2_0a_r/native/source/source-receipt.json",
        "changes": changes,
        "weights_read": False,
    }
    (OUT / "horizon-provider-source-overlay.json").write_text(
        json.dumps(result, indent=2) + "\n", encoding="utf-8"
    )
    print(f"prepared isolated provider source: {OUT}")
    for change in changes:
        digest = change.get("provider_sha256", change.get("provider_patch_sha256_after_fix"))
        print(f"{change['path']}: {digest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
