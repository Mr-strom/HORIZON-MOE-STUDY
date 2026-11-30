"""Bounded, read-only analysis of the fixed synthetic A/B result; no source execution."""
import json
from pathlib import Path
from statistics import median

root = Path(__file__).resolve().parents[1]
raw = root / "artifacts/v1_6_3-validation.jsonl"
assert raw.stat().st_size <= 2 * 1024 * 1024
rows = [json.loads(line) for line in raw.read_text().splitlines()]
assert len(rows) == 180
assert sum(not r["traced"] for r in rows) == 150
groups = []
identity = ["requests", "hits", "misses", "evictions", "bytes_requested", "bytes_transferred",
            "source_passes", "source_pattern_bytes", "source_hash_bytes", "peak_payload",
            "budget", "peak_outstanding", "outstanding_end", "correctness_failures"]
for r in rows:
    assert r["peak_payload"] <= r["budget"] and r["peak_outstanding"] <= 2
    assert r["outstanding_end"] == r["correctness_failures"] == 0
    assert r["source_passes"] == r["misses"]
    assert r["source_pattern_bytes"] == r["source_hash_bytes"] == r["bytes_transferred"] == r["misses"] * 4096
    assert r["caller_passes"] == (r["requests"] if r["rescan"] else 0)
    assert r["caller_pattern_bytes"] == r["caller_passes"] * 4096
    if not r["traced"]:
        assert not r["stages"]
    else:
        stage = {s["stage"]: s for s in r["stages"]}
        assert "FileApi" not in stage
        assert stage["Verification"]["count"] == r["source_passes"]
        assert stage.get("DriverVerification", {}).get("count", 0) == r["caller_passes"]
    for name in ["caller_hit", "caller_miss", "exact_hit", "exact_miss", "batch"]:
        s = r[name]
        if s:
            assert 1 <= s["count"] <= 512 and s["mean_ns"] <= s["max_ns"]
            assert (s["p95_ns"] is not None) == (s["count"] >= 20)
            if s["p95_ns"] is not None:
                assert s["p50_ns"] <= s["p95_ns"] <= s["max_ns"]
for workload in ["hits", "alternating", "phase", "cyclic", "batch"]:
    for policy in ["none", "lru", "usage"]:
        pairs = []
        originals = []
        candidates = []
        for repeat in range(5):
            selected = [r for r in rows if not r["traced"] and r["workload"] == workload and r["policy"] == policy and r["repeat"] == repeat]
            assert len(selected) == 2
            a = next(r for r in selected if r["rescan"])
            b = next(r for r in selected if not r["rescan"])
            assert all(a[k] == b[k] for k in identity)
            if originals:
                assert all(a[k] == originals[0][k] for k in identity)
            pairs.append({"repeat": repeat, "baseline_ns": a["elapsed_ns"], "candidate_ns": b["elapsed_ns"],
                          "speedup": a["elapsed_ns"] / b["elapsed_ns"],
                          "reduction_pct": 100 * (a["elapsed_ns"] - b["elapsed_ns"]) / a["elapsed_ns"],
                          "exact_miss_change_pct": None if not a["exact_miss"] else 100 * (b["exact_miss"]["mean_ns"] - a["exact_miss"]["mean_ns"]) / a["exact_miss"]["mean_ns"]})
            originals.append(a)
            candidates.append(b)
        metrics = {}
        for key in ["caller_hit", "caller_miss", "exact_hit", "exact_miss", "batch"]:
            if originals[0][key]:
                metrics[key] = {
                    mode: {stat: median(r[key][stat] for r in seq) if seq[0][key][stat] is not None else None
                           for stat in ["mean_ns", "p50_ns", "p95_ns", "max_ns"]}
                    for mode, seq in [("baseline", originals), ("candidate", candidates)]}
        a_ns = median(r["elapsed_ns"] for r in originals)
        b_ns = median(r["elapsed_ns"] for r in candidates)
        groups.append({"workload": workload, "policy": policy, "hits": originals[0]["hits"], "misses": originals[0]["misses"],
                       "baseline_ns": a_ns, "candidate_ns": b_ns, "ratio_of_medians": a_ns / b_ns,
                       "reduction_of_medians_pct": 100 * (a_ns - b_ns) / a_ns,
                       "median_paired_reduction_pct": median(p["reduction_pct"] for p in pairs),
                       "paired_reduction_range_pct": [min(p["reduction_pct"] for p in pairs), max(p["reduction_pct"] for p in pairs)],
                       "median_exact_miss_change_pct": median(p["exact_miss_change_pct"] for p in pairs) if originals[0]["exact_miss"] else None,
                       "metrics": metrics, "pairs": pairs,
                       "cpu_100ns_baseline": [r["process_cpu_100ns"] for r in originals],
                       "cpu_100ns_candidate": [r["process_cpu_100ns"] for r in candidates],
                       "cycles_baseline_median": median(r["process_cycles"] for r in originals),
                       "cycles_candidate_median": median(r["process_cycles"] for r in candidates)})
result = {"rows": len(rows), "primary_rows": 150, "diagnostic_rows": 30, "bytes": raw.stat().st_size,
          "payload_peak": max(r["peak_payload"] for r in rows), "max_outstanding": max(r["peak_outstanding"] for r in rows),
          "total_primary_loop_ns": sum(r["elapsed_ns"] for r in rows if not r["traced"]), "groups": groups}
(root / "artifacts/v1_6_3-summary.json").write_text(json.dumps(result, indent=2) + "\n")
print("Validated 180 rows: identical A/B counters, mandatory verification, bounded payload and queues.")
for g in groups:
    print(f'{g["workload"]:12} {g["policy"]:5} {g["hits"]:3}/{g["misses"]:<3} '
          f'{g["baseline_ns"]/1000:10.1f} -> {g["candidate_ns"]/1000:10.1f} us '
          f'{g["ratio_of_medians"]:5.2f}x {g["reduction_of_medians_pct"]:6.2f}% '
          f'paired range {g["paired_reduction_range_pct"]} miss change {g["median_exact_miss_change_pct"]}')
