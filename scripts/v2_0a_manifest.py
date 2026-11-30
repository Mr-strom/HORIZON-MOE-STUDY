"""Offline V2.0A OLMoE manifest audit; reads only the cached descriptor JSON."""
from __future__ import annotations

import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "artifacts/v1_8_3-real-metadata-recovery/descriptors.json"
OUT = ROOT / "artifacts/v2_0a/full-weight-manifest.json"
REVISION = "e26cdcd7368f20a8d5eb5926e07242ac69844819"
LAYERS = 16
EXPERTS = 64
TOP_K = 8
EMBED = 2048
VOCAB_EXPECTED = 50304


def build_manifest() -> dict:
    m = json.loads(SOURCE.read_text(encoding="utf-8"))
    if m.get("revision") != REVISION or m.get("file") != "OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf":
        raise ValueError("cached metadata identity mismatch")
    if m.get("weight_integrity_verified") is not False or m.get("weight_bytes_received") != 0:
        raise ValueError("manifest must remain metadata-only")
    tensors = m["tensors"]
    if len(tensors) != 195 or m.get("tensor_count") != 195:
        raise ValueError("unexpected tensor count")
    names = [t["name"] for t in tensors]
    if len(set(names)) != len(names):
        raise ValueError("duplicate tensor name")
    file_size = int(m["file_bytes"])
    ranges = []
    data_offset = int(m["data_offset"])
    for t in tensors:
        start = int(t["absolute_offset"])
        length = int(t["bytes"])
        end = start + length
        relative = int(t["relative_offset"])
        if start != data_offset + relative:
            raise ValueError(f"absolute/relative offset mismatch: {t['name']}")
        if start < data_offset or length <= 0 or end > file_size:
            raise ValueError(f"out-of-bounds tensor: {t['name']}")
        ranges.append((start, end, t["name"]))
    for left, right in zip(sorted(ranges), sorted(ranges)[1:]):
        if left[1] > right[0]:
            raise ValueError(f"overlapping tensors: {left[2]} / {right[2]}")

    by_name = {t["name"]: t for t in tensors}
    globals_ = [t for t in tensors if not t["name"].startswith("blk.")]
    layers = []
    expert_total = 0
    nonexpert_layer_total = 0
    single_expert_max = 0
    selected_expert_worst = 0
    per_layer_nonexpert_types = Counter()
    for layer in range(LAYERS):
        prefix = f"blk.{layer}."
        block = [t for t in tensors if t["name"].startswith(prefix)]
        if len(block) != 12:
            raise ValueError(f"layer {layer}: expected 12 tensors, got {len(block)}")
        expert = [t for t in block if ".ffn_" in t["name"] and ("_exps." in t["name"])]
        nonexpert = [t for t in block if t not in expert]
        if len(expert) != 3 or len(nonexpert) != 9:
            raise ValueError(f"layer {layer}: expected 3 expert and 9 nonexpert tensors")
        roles = {t["name"].split(".ffn_")[1].split(".")[0] for t in expert}
        if roles != {"gate_exps", "up_exps", "down_exps"}:
            raise ValueError(f"layer {layer}: unexpected expert projections {roles}")
        expert_bytes = sum(int(t["bytes"]) for t in expert)
        nonexpert_bytes = sum(int(t["bytes"]) for t in nonexpert)
        # In these validated stacked tensors the expert axis is the final dimension;
        # each contiguous expert slice is tensor_bytes / 64 and is block aligned.
        per_expert = []
        for t in expert:
            if int(t["dims"][-1]) != EXPERTS or int(t["bytes"]) % EXPERTS:
                raise ValueError(f"layer {layer}: unsupported expert stack {t['name']}")
            slice_bytes = int(t["bytes"]) // EXPERTS
            block_bytes = {"Q4_K": 144, "Q6_K": 210}.get(t["type_name"])
            if block_bytes is None:
                raise ValueError(f"unsupported expert type: {t['type_name']}")
            if slice_bytes % block_bytes:
                raise ValueError(f"layer {layer}: unaligned expert slice {t['name']}")
            per_expert.append(slice_bytes)
        active = sum(per_expert) * TOP_K
        single_expert_max = max(single_expert_max, sum(per_expert))
        selected_expert_worst += active
        expert_total += expert_bytes
        nonexpert_layer_total += nonexpert_bytes
        per_layer_nonexpert_types.update(t["type_name"] for t in nonexpert)
        layers.append({
            "layer": layer,
            "nonexpert_bytes": nonexpert_bytes,
            "nonexpert_types": dict(Counter(t["type_name"] for t in nonexpert)),
            "expert_bytes_all_64": expert_bytes,
            "expert_bytes_per_expert_gate_up_down": sum(per_expert),
            "active_8_expert_bytes_no_hits": active,
            "projections": [
                {"name": t["name"], "type": t["type_name"], "dims": t["dims"],
                 "bytes": t["bytes"], "offset": t["absolute_offset"],
                 "per_expert_bytes": int(t["bytes"]) // EXPERTS,
                 "block_values": 256, "block_bytes": {"Q4_K": 144, "Q6_K": 210}[t["type_name"]]}
                for t in sorted(expert, key=lambda x: x["name"])
            ],
        })
    if len(globals_) != 3:
        raise ValueError("unexpected global tensor set")
    total = sum(int(t["bytes"]) for t in tensors)
    if total != 4_211_730_432 or expert_total != 3_900_702_720:
        raise ValueError("cached encoded-byte totals changed")
    nonexpert_total = total - expert_total
    if nonexpert_total != 311_027_712:
        raise ValueError("nonexpert total mismatch")
    embed = by_name["token_embd.weight"]
    token_count = int(m["metadata"]["tokenizer.ggml.tokens"]["value"]["count"])
    if token_count != VOCAB_EXPECTED or len(embed["dims"]) != 2 or embed["dims"] != [EMBED, VOCAB_EXPECTED]:
        raise ValueError("vocabulary/embedding descriptor mismatch")
    row_bytes = int(embed["bytes"]) // VOCAB_EXPECTED
    if row_bytes != 1152:
        raise ValueError("unexpected embedding row size")
    # One input row, all layer nonexperts, final norm and output head.
    globals_forward = row_bytes + int(by_name["output_norm.weight"]["bytes"]) + int(by_name["output.weight"]["bytes"])
    one_forward_nonexpert = nonexpert_layer_total + globals_forward
    all_ranges = [{
        "name": t["name"], "dims": t["dims"], "type": t["type_name"],
        "type_code": t["type"], "relative_offset": t["relative_offset"],
        "absolute_offset": t["absolute_offset"], "bytes": t["bytes"],
        "inclusive_end": int(t["absolute_offset"]) + int(t["bytes"]) - 1,
        "strides": t["strides"],
        "block_values": {"Q4_K": 256, "Q6_K": 256}.get(t["type_name"], 1),
        "block_bytes": {"Q4_K": 144, "Q6_K": 210}.get(t["type_name"]),
    } for t in tensors]
    return {
        "revision": REVISION,
        "file": m["file"],
        "file_bytes": file_size,
        "metadata_sha256": m["metadata_sha256"],
        "tensor_count": len(tensors),
        "layer_count": LAYERS,
        "experts_per_layer": EXPERTS,
        "active_experts_per_token": TOP_K,
        "vocabulary": token_count,
        "embedding_row_bytes": row_bytes,
        "all_tensor_bytes": total,
        "nonexpert_all_tensors_bytes": nonexpert_total,
        "nonexpert_layer_stack_bytes": nonexpert_layer_total,
        "minimum_nonexpert_bytes_for_one_token_forward": one_forward_nonexpert,
        "expert_all_layers_bytes": expert_total,
        "selected_expert_bytes_per_token_no_cache_hits": selected_expert_worst,
        "maximum_single_expert_gate_up_down_bytes": single_expert_max,
        "maximum_selected_experts_single_layer_bytes": max(x["active_8_expert_bytes_no_hits"] for x in layers),
        "selected_expert_bytes_by_layer": [x["active_8_expert_bytes_no_hits"] for x in layers],
        "kv_bytes_per_layer_at_context_256_f16": 2 * EMBED * 256 * 2,
        "kv_bytes_all_layers_at_context_256_f16": 2 * EMBED * 256 * 2 * LAYERS,
        "kv_bytes_all_layers_at_context_4096_f16": 2 * EMBED * 4096 * 2 * LAYERS,
        "layers": layers,
        "all_ranges": all_ranges,
        "globals": [{"name": t["name"], "type": t["type_name"], "dims": t["dims"],
                     "bytes": t["bytes"], "offset": t["absolute_offset"],
                     "end": int(t["absolute_offset"]) + int(t["bytes"]) - 1}
                    for t in globals_],
        "weights_read": False,
    }


if __name__ == "__main__":
    result = build_manifest()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(result, indent=2), encoding="utf-8")
    print(json.dumps({k: result[k] for k in result if k not in ("layers", "globals", "all_ranges")}, indent=2))
