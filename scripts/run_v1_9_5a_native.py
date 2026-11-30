"""Fixed, timeout-bounded synthetic native target. No URL/model/weight input."""
import argparse
import contextlib
import hashlib
import json
import os
from pathlib import Path
import subprocess
from native_router_child import locked_file

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT/"artifacts/v1_9_5a"
COMPONENTS = {"weight_arena":16, "graph_scheduler":8, "intermediates":8, "cpu_workspace":8,
              "kv":2, "captures":4, "model_metadata":2, "reserve":32}


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan-only",action="store_true")
    args=parser.parse_args()
    assert sum(COMPONENTS.values())==80 and sum(COMPONENTS.values())<96
    exe=BASE/"native/bin/horizon_native_attention.exe"
    env=dict(os.environ)
    env["PATH"]=str(ROOT/"runtimes/llama-b12015")+os.pathsep+env.get("PATH","")
    with contextlib.ExitStack()as stack:
        for name,sha,size in [("ggml-base.dll","61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e",827904),
                              ("ggml-cpu-x64.dll","ca12e05d137b3ef00dcd60cd43e3e8cc358e09effd7f604996abd717f4d83228",935936)]:
            locked_file(stack,ROOT/"runtimes/llama-b12015"/name,sha,size)
        digest=hashlib.sha256(exe.read_bytes()).hexdigest()
        build=json.loads((BASE/"native/native-build.json").read_text())
        if digest!=build["exe_sha256"] or exe.stat().st_size!=build["exe_bytes"]:raise RuntimeError("Native build identity changed")
        locked_file(stack,exe,digest,exe.stat().st_size)
        result=subprocess.run([str(exe),"--plan" if args.plan_only else "--synthetic-attention"],
                              cwd=exe.parent,env=env,capture_output=True,timeout=30,creationflags=0x08000000)
    if len(result.stdout)>4*1048576 or len(result.stderr)>65536:raise RuntimeError("Fixed output bound")
    label="native-plan" if args.plan_only else "native-synthetic"
    original=label
    for attempt in range(1,33):
        if not (BASE/f"{label}.receipt.json").exists():break
        label=f"{original}-{attempt+1}"
    else:raise RuntimeError("Bounded fixture-run history exhausted")
    (BASE/f"{label}.stdout.json").write_bytes(result.stdout)
    (BASE/f"{label}.stderr.log").write_bytes(result.stderr)
    record={"exe_sha256":digest,"exit_code":result.returncode,"component_plan":80*1048576,
            "ceiling":96*1048576,"components_mib":COMPONENTS,"model_weights":False,"cpu_threads":1}
    (BASE/f"{label}.receipt.json").write_text(json.dumps(record,indent=2))
    if result.returncode:raise RuntimeError(f"Native child failed: {result.returncode}; see {label}.stderr.log")
    report=json.loads(result.stdout)
    if report["component_plan"]!=record["component_plan"] or report["ceiling"]!=record["ceiling"]:raise RuntimeError("Plan mismatch")
    if not args.plan_only and (len(report["tests_passed"])!=17 or report["max_abs"]!=0 or report["primary_max_relative"]!=0
            or report["primary_rmse"]!=0 or not report["prefill_bit_exact"] or report["kv_bytes"]!=2097152
            or report["live_engines_end"]!=0 or report["live_sessions_end"]!=0):raise RuntimeError("Incomplete native parity/lifetime evidence")
    print(json.dumps({"exit_code":0,"mode":label,"exe_sha256":digest,
                      "report":{k:v for k,v in report.items() if k!="reference_stages"}},indent=2))


if __name__=="__main__":main()
