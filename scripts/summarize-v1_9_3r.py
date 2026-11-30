"""Offline summaries of compiler dependency evidence and actual native results."""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts/v1_9_3r"
base = OUT / "native/source"
plan = json.loads((ROOT / "artifacts/v1_9_3-source-plan.json").read_text())
expected = {e["path"]: e for e in plan["files"]}
missing = {e["path"] for e in json.loads((ROOT / "artifacts/v1_9_3-native/subset-audit.json").read_text())["missing_files"]}
used = set()
system = set()
for line in (OUT / "native-includes.log").read_text().splitlines():
    if "including file:" not in line:
        continue
    p = Path(line.split("including file:", 1)[1].strip()).resolve()
    if p.is_relative_to(base.resolve()):
        used.add(p.relative_to(base.resolve()).as_posix())
    else:
        system.add(str(p.parent))
used.discard("src/horizon-provider.h")  # authored hook, not upstream source
# Original definitions supplying compiled native methods, not entire model objects.
used.update(["src/llama-graph.cpp", "src/llama-hparams.cpp", "src/llama-adapter.cpp",
             "src/llama-impl.cpp", "src/llama-model.cpp"])
entries = [{**{k: expected[p][k] for k in ("path", "bytes", "git_blob_sha1")},
            "originally_missing": p in missing} for p in sorted(used)]
closure = {"revision": plan["revision"], "used_upstream_files": entries,
           "compiler_closure_count": len(entries), "originally_missing_needed": sum(e["originally_missing"] for e in entries),
           "originally_missing_unneeded": len(missing) - sum(e["originally_missing"] for e in entries),
           "system_include_directories": sorted(system), "network_fetched_headers": 5,
           "source_generation": "15 pinned graph methods, native support/precision methods, full hparams.cpp; only declared storage-boundary edits"}
(OUT / "compiler-closure.json").write_text(json.dumps(closure, indent=2))
report = json.loads((OUT / "native-parity.json").read_text())
rows = report["cases"]
comparison = [v for row in rows for v in row["comparison"]]
def span(key, divisor=1000):
    data = [r[key] for r in rows]
    return [min(data)/divisor, max(data)/divisor]
def metric(index, kind="staged_metrics"):
    data = [r[kind][index] for r in rows]
    return [min(data), max(data)]
summary = {"scope": report["scope"], "comparisons": len(comparison),
           "values": sum(v["count"] for v in comparison),
           "bit_exact": all(v["bit_exact"] for v in comparison),
           "max_abs": max(v["max_absolute_error"] for v in comparison),
           "max_relative": max(v["max_relative_error"] for v in comparison),
           "max_rmse": max(v["rmse"] for v in comparison),
           "routing_ids_checked": len(rows)*8, "routing_gate_bits_checked": len(rows)*8,
           "routing_logit_values_checked": len(rows)*64,
           "native_preflight": report["native_preflight"],
           "peak_context_used_ref": metric(2,"reference_metrics")[1],
           "peak_context_used_candidate": metric(2)[1],
           "peak_private_bytes_sample": max(metric(14)[1],metric(14,"reference_metrics")[1]),
           "peak_working_set_sample": max(metric(15)[1],metric(15,"reference_metrics")[1]),
           "route_compute_us": [v/1000 for v in metric(4)],
           "readback_us": [v/1000 for v in metric(6)],
           "native_provider_inclusive_us": [v/1000 for v in metric(7)],
           "expert_and_reduction_cpu_us": [v/1000 for v in metric(5)],
           "candidate_wall_us": span("staged_wall_ns"),
           "reference_weight_copy_bytes": sum(r["reference_metrics"][9] for r in rows),
           "candidate_weight_copy_bytes": sum(r["staged_metrics"][9] for r in rows),
           "frozen_router_copy_bytes": sum(r["staged_metrics"][13] for r in rows),
           "cache_peak": report["cache_peak"], "pending_peak": report["pending_peak"],
           "max_outstanding": report["max_outstanding"], "hits": [r["hits"] for r in rows],
           "misses": [r["misses"] for r in rows], "raw_sha256": hashlib.sha256((OUT / "native-parity.json").read_bytes()).hexdigest()}
for key in ("peak_leases", "source_to_cache_bytes", "native_live_after_return"):
    summary[key] = report.get(key)
if "queue_wait_ns_inclusive" in rows[0]:
    summary["provider_wait_inclusive_us"] = span("queue_wait_ns_inclusive")
(OUT / "native-parity-summary.json").write_text(json.dumps(summary, indent=2))
print(json.dumps({"closure": {k:v for k,v in closure.items() if k != "used_upstream_files"}, "parity": summary}, indent=2))
