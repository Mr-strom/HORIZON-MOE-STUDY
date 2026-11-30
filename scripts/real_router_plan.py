"""V1.9.4 metadata-only preflight. Never opens checkpoints or the network."""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REV = "e26cdcd7368f20a8d5eb5926e07242ac69844819"
FILE = "OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf"
URL = f"https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/{REV}/{FILE}"
FILE_BYTES, START, LENGTH = 4213512736, 340392480, 524288
SNAPSHOT_SHA = "e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8"
NAMED_PLAN = 4*524288 + 4*1048576 + 524288 + 1048576 + 65536 + 4*1048576
CEILING = 16*1048576


def preflight():
    path = ROOT / "crates/horizon-cache-prototype/fixtures/olmoe-e26cdcd-metadata.json"
    raw = path.read_bytes()
    if len(raw) > 1048576 or hashlib.sha256(raw).hexdigest() != SNAPSHOT_SHA:
        raise ValueError("Approved snapshot identity")
    m = json.loads(raw)
    if (m["revision"],m["file"],m["file_bytes"],m["version"],m["tensor_count"],m["data_offset"],m["alignment"]) != (REV,FILE,FILE_BYTES,3,195,1782304,32):
        raise ValueError("Pinned checkpoint identity")
    matches = [t for t in m["tensors"] if t["name"] == "blk.0.ffn_gate_inp.weight"]
    if len(matches) != 1:
        raise ValueError("Missing/duplicate router")
    t = matches[0]
    if (t["dims"],t["type"],t["strides"],t["bytes"],t["relative_offset"],t["absolute_offset"]) != ([2048,64],0,[4,8192,524288,524288],LENGTH,338610176,START):
        raise ValueError("Router geometry/type/range")
    if (START != m["data_offset"] + t["relative_offset"] or START%32
            or START+LENGTH > FILE_BYTES or LENGTH != 2048*64*4 or NAMED_PLAN > CEILING):
        raise ValueError("Router checked bounds/memory plan")
    return {"url":URL,"revision":REV,"file":FILE,"file_bytes":FILE_BYTES,
            "layer":0,"tensor":t,"inclusive_start":START,"inclusive_end":START+LENGTH-1,
            "body_cap":LENGTH,"snapshot_sha256":SNAPSHOT_SHA,
            "named_component_plan":NAMED_PLAN,"named_component_ceiling":CEILING,
            "synthetic_activation":"x[i]=(((37*i+11)%127)-63)/64; i=0..2047; F32 exact binary fractions",
            "experts_selected":None,"weight_integrity_verified":False}


def selected_ranges(ids):
    preflight()
    if len(ids)!=8 or len(set(ids))!=8 or any(type(e) is not int or not 0<=e<64 for e in ids):
        raise ValueError("Exact eight original IDs required")
    m = json.loads((ROOT/"crates/horizon-cache-prototype/fixtures/olmoe-e26cdcd-metadata.json").read_text())
    result=[]
    for order, expert in enumerate(ids):
        for role in ("gate","up","down"):
            t=next(t for t in m["tensors"] if t["name"]==f"blk.0.ffn_{role}_exps.weight")
            kind, dims, block_bytes = (14,[1024,2048,64],210) if role=="down" else (12,[2048,1024,64],144)
            row=dims[0]//256*block_bytes; size=row*dims[1]
            start=m["data_offset"]+t["relative_offset"]+expert*size
            if (t["type"]!=kind or t["dims"]!=dims or t["strides"]!=[block_bytes,row,size,size*64]
                    or t["absolute_offset"]!=m["data_offset"]+t["relative_offset"]
                    or t["bytes"]!=size*64 or start%32 or start+size>FILE_BYTES):
                raise ValueError("Real expert descriptor mismatch")
            result.append({"order":order,"layer":0,"expert":expert,"projection":role,
                           "tensor":t["name"],"type":kind,"dims":dims,"strides":t["strides"],
                           "start":start,"end":start+size-1,"bytes":size,"expected_sha256":None})
    if sum(r["bytes"] for r in result)!=32636928:
        raise ValueError("Selected payload total")
    return result


if __name__ == "__main__":
    print(json.dumps(preflight(),indent=2))
