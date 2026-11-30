"""V1.9.4 Gate A ONLY. Do not invoke without explicit router-range approval."""
import hashlib
import json
import signal
import subprocess
import sys
import threading
from horizon_source_journal import Journal,replay
from real_router_plan import ROOT,URL,LENGTH,preflight,selected_ranges
from real_router_transfer import Transfer


def main():
    plan=preflight()
    if not (ROOT/"artifacts/v1_9_4/native/build.json").is_file():raise RuntimeError("Native router target required")
    out=ROOT/"artifacts/v1_9_4/gate-a"
    out.mkdir(exist_ok=False)  # never overwrite evidence or silently retry
    cancel=threading.Event()
    signal.signal(signal.SIGINT,lambda *_:cancel.set())
    if hasattr(signal,"SIGBREAK"):signal.signal(signal.SIGBREAK,lambda *_:cancel.set())
    journal=Journal(out/"journal.jsonl",LENGTH,1)
    transfer=Transfer(journal,cancel)
    try:
        data,digest=transfer.fetch();transfer.check()
        result=subprocess.run([sys.executable,"-B",str(ROOT/"scripts/native_router_child.py")],
                              input=data,capture_output=True,timeout=15,cwd=ROOT,creationflags=0x08000000)
        del data
        if len(result.stdout)>65536 or len(result.stderr)>65536:raise RuntimeError("Fixed child output bound")
        (out/"native.stderr.log").write_bytes(result.stderr)
        if cancel.is_set():raise RuntimeError("Cancelled; owned child reaped, output suppressed")
        if result.returncode:raise RuntimeError(f"Owned router child failed {result.returncode}; no further reads")
        report=json.loads(result.stdout)
        if report["source_sha256"]!=digest or not report["primary_reference_bit_exact"] or report["expert_ffns_executed"]!=0:
            raise RuntimeError("Native/source/routing consistency")
        ranges=selected_ranges(report["expert_ids"])
        (out/"router.json").write_bytes(result.stdout)
        # This is a descriptor proposal, never automatic permission or a fetch.
        proposal={"source":URL,"ranges":ranges,"new_body_bytes":sum(r["bytes"] for r in ranges),
                  "approval":"Gate B NOT APPROVED","named_memory_ceiling":None,
                  "no_expert_bytes_received":True}
        (out/"selected-expert-proposal.json").write_text(json.dumps(proposal,indent=2))
        print(f"Gate A router completed: {transfer.used}body bytes; expert IDs{report['expert_ids']}; STOP at Gate B")
    finally:
        journal.close()
        ledger=replay(out/"journal.jsonl")
        receipt={"plan":plan,"ledger":ledger,"cancelled":cancel.is_set(),
                 "tensor_weight_authentication":"UNPROVEN independently; local hash establishes consistency"}
        text=json.dumps(receipt,indent=2)
        if len(text)>262144:raise RuntimeError("Router receipt bound")
        (out/"receipt.json").write_text(text)


if __name__=="__main__":main()
