"""One separately approved bounded run. No invocation without fresh run approval."""
import json
from pathlib import Path
from olmoe_metadata_reader import Ranges, parse, CAP, URL, FILE_BYTES
from compare_olmoe_native_metadata import compare

OUT = Path(__file__).resolve().parents[1] / "artifacts/v1_8_3-real-metadata"
def save(out,name,value,cap):
    text=json.dumps(value,indent=2,ensure_ascii=True)
    if len(text.encode("utf-8"))>cap:
        raise ValueError("Bounded metadata report limit")
    with (out/name).open("x",encoding="utf-8") as f:
        f.write(text)


def run(out,source):
    out.mkdir(exist_ok=False)
    try:
        parsed, prefix = parse(source)
        # Retain parsed descriptors only; never persist checkpoint/header byte buffers.
        save(out,"descriptors.json",parsed,1024*1024)
        independent = compare(parsed, prefix)
        save(out,"independent-native.json",independent,65536)
        del prefix
        print(f"Metadata-only read completed: {source.used-source.previous_bytes} new body bytes, {source.used} cumulative; {len(parsed['tensors'])} descriptors; independent comparison passed.")
    finally:
        save(out,"receipts.json",{"source": URL, "published_file_bytes": FILE_BYTES, "shared_cap": CAP,
                                 "previous_body_bytes":source.previous_bytes,"received_body_bytes": source.used-source.previous_bytes,
                                 "cumulative_body_bytes":source.used,"requests": source.requests},262144)
        if hasattr(source,"progress") and not (out/"descriptors.json").exists():
            save(out,"partial-descriptors.json",source.progress,1024*1024)


def main():
    run(OUT,Ranges())


if __name__ == "__main__":
    main()
