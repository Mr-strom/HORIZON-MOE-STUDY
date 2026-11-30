"""Only execute with explicit new approval; shares ORIGINAL 4MiB file-body cap."""
import importlib.util
import json
from pathlib import Path
from olmoe_metadata_reader import Ranges

ROOT = Path(__file__).resolve().parents[1]


def main():
    old = json.loads((ROOT/"artifacts/v1_8_3-real-metadata/receipts.json").read_bytes())
    if old["received_body_bytes"] != 1782172 or len(old["requests"]) != 256:
        raise ValueError("Original receipt differs from explicitly proposed recovery scope")
    spec = importlib.util.spec_from_file_location("fixed_runner", ROOT/"scripts/read-approved-olmoe-metadata.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.run(ROOT/"artifacts/v1_8_3-real-metadata-recovery", Ranges(previous_bytes=1782172, maximum_requests=512))


if __name__ == "__main__":
    main()
