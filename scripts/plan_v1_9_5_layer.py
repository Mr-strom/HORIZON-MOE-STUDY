"""Offline descriptor/source audit only. No network, model-file I/O or native execution."""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parents[1]
PIN = "a34de8618b25dfc32ee43749db47d767a9f0a25d"
REV = "e26cdcd7368f20a8d5eb5926e07242ac69844819"
FILE = "OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf"
SNAPSHOT = ROOT / "crates/horizon-cache-prototype/fixtures/olmoe-e26cdcd-metadata.json"
SHA = "e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8"
URL = f"https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/{REV}/{FILE}"
MIB = 1 << 20
U64 = (1 << 64) - 1
BLOCKS = {0: (1, 4), 12: (256, 144), 14: (256, 210)}
ROLES = {
    "attn_norm": (0, [2048]),
    "attn_q": (12, [2048, 2048]),
    "attn_k": (12, [2048, 2048]),
    "attn_v": (14, [2048, 2048]),
    "attn_q_norm": (0, [2048]),
    "attn_k_norm": (0, [2048]),
    "attn_output": (12, [2048, 2048]),
    "ffn_norm": (0, [2048]),
    "ffn_gate_inp": (0, [2048, 64]),
}


def require(ok, why):
    if not ok:
        raise ValueError(why)


def add(a, b):
    require(type(a) is int and type(b) is int and 0 <= a <= U64 and 0 <= b <= U64 - a, "u64 addition")
    return a + b


def mul(a, b):
    require(type(a) is int and type(b) is int and 0 <= a <= U64 and 0 <= b <= U64 and (not b or a <= U64 // b), "u64 multiplication")
    return a * b


def descriptor(t, m):
    dims = t["dims"]
    require(isinstance(dims, list) and 1 <= len(dims) <= 3 and all(type(d) is int and 0 < d <= (1 << 20) for d in dims), "dimensions")
    require(t["type"] in BLOCKS, "unsupported tensor type")
    block, size = BLOCKS[t["type"]]
    require(dims[0] % block == 0, "quantization block boundary")
    strides = [size, mul(dims[0] // block, size)]
    for axis in (1, 2):
        strides.append(mul(strides[-1], dims[axis] if axis < len(dims) else 1))
    length = strides[len(dims)]
    absolute = add(m["data_offset"], t["relative_offset"])
    end = add(absolute, length)
    require(absolute == t["absolute_offset"] and length == t["bytes"] and strides == t["strides"], "descriptor geometry")
    require(absolute % m["alignment"] == 0 and end <= m["file_bytes"], "alignment/file bounds")
    return dict(t, inclusive_end=end - 1, block_values=block, block_bytes=size, range_sha256=None,
                payload_available=False)


def load():
    require(SNAPSHOT.stat().st_size <= MIB, "metadata input bound")
    data = SNAPSHOT.read_bytes()
    require(hashlib.sha256(data).hexdigest() == SHA, "pinned metadata SHA256")
    return json.loads(data)


def plan(m):
    require(m["revision"] == REV and m["file"] == FILE and m["file_bytes"] == 4213512736, "checkpoint identity")
    require(m["version"] == 3 and m["metadata_count"] == 39 and m["tensor_count"] == len(m["tensors"]) == 195, "GGUF profile")
    require(m["alignment"] == 32 and m["data_offset"] == 1782304, "GGUF data section")
    expected = {"general.architecture": "olmoe", "olmoe.block_count": 16, "olmoe.embedding_length": 2048,
                "olmoe.feed_forward_length": 1024, "olmoe.expert_count": 64, "olmoe.expert_used_count": 8,
                "olmoe.attention.head_count": 16, "olmoe.attention.head_count_kv": 16}
    for key, value in expected.items():
        require(m["metadata"][key]["value"] == value, "architecture metadata")
    tensors = {}
    end = m["data_offset"]
    for t in sorted(m["tensors"], key=lambda t: t["absolute_offset"]):
        require(t["name"] not in tensors, "duplicate tensor")
        d = descriptor(t, m)
        require(d["absolute_offset"] >= end, "overlapping tensors")
        end = add(d["absolute_offset"], d["bytes"])
        tensors[t["name"]] = d
    require(end == m["file_bytes"], "file extent")
    ranges = []
    for role, (kind, dims) in ROLES.items():
        name = f"blk.0.{role}.weight"
        require(name in tensors, "missing layer tensor")
        t = tensors[name]
        require(t["type"] == kind and t["dims"] == dims, "layer tensor layout")
        ranges.append(t)
    emb = tensors["token_embd.weight"]
    require(emb["type"] == 12 and emb["dims"] == [2048, 50304], "embedding layout")
    token = 50279
    require(m["metadata"]["tokenizer.ggml.bos_token_id"]["value"] == token, "explicit token ID")
    start = add(emb["absolute_offset"], mul(token, emb["strides"][1]))
    length = emb["strides"][1]
    require(start % 32 == 0 and add(start, length) <= add(emb["absolute_offset"], emb["bytes"]), "embedding row range")
    row = dict(tensor=emb["name"], original_token_id=token, type="Q4_K", dims=[2048, 1],
               source_tensor_dims=emb["dims"], absolute_offset=start, inclusive_end=start+length-1,
               bytes=length, quantization_blocks=8, source_strides=emb["strides"], payload_available=False,
               range_sha256=None, local_lookup_slot=0)
    base = sum(t["bytes"] for t in ranges)
    a = add(base, length)
    expert_descriptors = {}
    for role, kind, dims in [("gate", 12, [2048, 1024, 64]), ("up", 12, [2048, 1024, 64]),
                             ("down", 14, [1024, 2048, 64])]:
        name = f"blk.0.ffn_{role}_exps.weight"
        require(name in tensors, "missing expert projection")
        t = tensors[name]
        require(t["type"] == kind and t["dims"] == dims and mul(t["strides"][2], 64) == t["bytes"], "expert stack layout")
        expert_descriptors[role] = dict(tensor=name, type=t["type_name"], dims=dims, strides=t["strides"],
                                        source_base=t["absolute_offset"], bytes_per_expert=t["strides"][2])
    experts = mul(8, sum(t["bytes_per_expert"] for t in expert_descriptors.values()))
    b = add(a, experts)
    a_memory = {"three_transport_handoff_quarantine_copies": mul(3, a), "native_weights": a,
                "graph_metadata": 8*MIB, "kv": 2*MIB, "attention_intermediates": 8*MIB,
                "cpu_workspace": 8*MIB, "captures": 2*MIB, "provider_metadata": 4*MIB, "reserve": 16*MIB}
    b_memory = {"four_transport_handoff_source_copies": mul(4, b), "cache_including_pending": experts,
                "one_sequential_native_arena": 96*MIB, "graph_scheduler_metadata": 8*MIB,
                "kv": 2*MIB, "cpu_workspace": 8*MIB,
                "captures": 8*MIB, "provider_metadata": 4*MIB, "reserve": 32*MIB}
    nonexperts = [t for t in tensors.values() if "_exps." not in t["name"]]
    total = sum(t["bytes"] for t in nonexperts)
    # A planning envelope, not a measured minimum or an allocation authorization.
    full = {"nonexpert_weights": total, "expert_cache": 1024*MIB, "f16_kv_context2048": 256*MIB,
            "activations_scratch": 256*MIB, "pending_transfer": 8*MIB, "selected_native_banks": experts,
            "desktop_allowance": 256*MIB, "runtime_allowance": 128*MIB,
            "metadata_allowance": 16*MIB, "reserve": 512*MIB}
    return {"status": "CONDITIONAL; native attention/KV/scheduler extension not compiled or executed",
            "network_requests": 0, "weight_bytes_received": 0, "execution_authorized": False,
            "source_pin": PIN, "revision": REV, "file": FILE, "url": URL, "metadata_sha256": SHA,
            "layer": 0, "case_a": "synthetic hidden state; plan only; no Gate B IDs assumed",
            "first_proposed_case": "B: one explicit token50279 embedding, position0, empty KV, seq0",
            "nonexpert_tensors": ranges, "embedding_row": row,
            "gate_a": {"synthetic_input_bytes": base, "preferred_embedding_case_bytes": a,
                       "preferred_logical_requests": 10, "max_http_requests": 40,
                       "memory": a_memory, "component_plan": sum(a_memory.values()), "ceiling": 96*MIB},
            "gate_b": {"selected_original_ids": None, "expert_ranges": None,
                       "expert_projection_descriptors": expert_descriptors,
                       "fresh_prefix_bytes": a, "expert_bytes": experts, "proposed_total_bytes": b,
                       "logical_requests": 34, "max_http_requests": 136,
                       "memory": b_memory, "component_plan": sum(b_memory.values()), "ceiling": 384*MIB},
            "two_gate_body_bytes_if_separately_approved": a+b,
            "nonexpert_count": len(nonexperts), "nonexpert_total_bytes": total,
            "nonexpert_category_bytes": {
                "embedding": emb["bytes"], "output": tensors["output.weight"]["bytes"],
                "final_norm": tensors["output_norm.weight"]["bytes"],
                "layer_norms": sum(t["bytes"] for t in nonexperts if any(f".{r}." in t["name"] for r in ("attn_norm", "attn_q_norm", "attn_k_norm", "ffn_norm"))),
                "routers": sum(t["bytes"] for t in nonexperts if "gate_inp" in t["name"]),
                "attention": sum(t["bytes"] for t in nonexperts if any(f".attn_{r}.weight" in t["name"] for r in ("q", "k", "v", "output")))},
            "full_model_planning_envelope": full, "full_model_planning_sum": sum(full.values()),
            "one_layer_f16_kv_capacity256_bytes": 2*2048*256*2,
            "full_model_f16_kv_context4096_bytes": 16*2*2048*4096*2,
            "physical_memory_compliance": "UNKNOWN; no execution or physical attribution"}


def source_audit():
    tree = json.loads((ROOT / "artifacts/v1_9_3-source-plan.json").read_text())
    require(tree["revision"] == PIN, "source tree pin")
    entries = {f["path"]: f for f in tree["files"]}
    names = ["src/models/olmoe.cpp", "src/models/models.h", "src/llama-graph.cpp", "src/llama-graph.h",
             "src/llama-kv-cache.cpp", "src/llama-kv-cache.h", "src/llama-kv-cells.h",
             "src/llama-memory.cpp", "src/llama-memory.h", "src/llama-batch.cpp", "src/llama-batch.h",
             "src/llama-model.cpp", "src/llama-model.h", "src/llama-hparams.cpp", "src/llama-hparams.h",
             "src/llama-cparams.h", "src/llama-context.cpp", "src/llama-adapter.cpp",
             "ggml/include/ggml.h", "ggml/include/ggml-cpu.h", "ggml/include/ggml-backend.h",
             "ggml/src/ggml-backend.cpp"]
    roots = [ROOT / "artifacts/v1_9_3-native/source", ROOT / "artifacts/v1_9_3r/native/source"]
    result = []
    for name in names:
        require(name in entries, "source not in verified pinned tree")
        e = entries[name]
        candidates = ([ROOT/e["cached"]] if e.get("cached") else []) + [r/name for r in roots]
        verified = None
        for path in candidates:
            if not path.is_file() or path.stat().st_size != e["bytes"]:
                continue
            data = path.read_bytes()
            blob = hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()
            if blob == e["git_blob_sha1"]:
                verified = {"local_path": str(path.relative_to(ROOT)), "sha256": hashlib.sha256(data).hexdigest()}
                break
        result.append(dict(path=name, expected_bytes=e["bytes"], git_blob_sha1=e["git_blob_sha1"],
                           verified=verified is not None, **(verified or {})))
    return {"pin": PIN, "scope": "targeted source audit, NOT a final compiler/linker closure",
            "verified": sum(v["verified"] for v in result), "missing": [v["path"] for v in result if not v["verified"]],
            "files": result, "network_requests": 0}


if __name__ == "__main__":
    p = plan(load())
    require(p["gate_a"]["component_plan"] <= p["gate_a"]["ceiling"] and p["gate_b"]["component_plan"] <= p["gate_b"]["ceiling"], "planning ceiling")
    out = ROOT / "artifacts/v1_9_5"
    out.mkdir(exist_ok=True)
    for name, value in [("layer-plan.json", p), ("source-audit.json", source_audit())]:
        data = json.dumps(value, indent=2)
        require(len(data.encode()) <= 256*1024, "report size")
        (out/name).write_text(data, encoding="utf-8")
    print(json.dumps({"status": p["status"], "gate_a_bytes": p["gate_a"]["preferred_embedding_case_bytes"],
                      "gate_b_bytes_planned_not_authorized": p["gate_b"]["proposed_total_bytes"],
                      "network_requests": 0, "layer_evaluations": 0}, indent=2))
