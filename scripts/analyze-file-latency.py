"""Analyze bounded owned reports only. Never opens the retained expert file."""
import json
from pathlib import Path
from statistics import median
import sys

ROOT = Path(__file__).resolve().parents[1]
CASES = {"hits": (32, 1), "phase": (16, 4), "cyclic": (24, 24), "batch": (8, 8)}


def read_json(path, cap):
    assert path.stat().st_size <= cap
    return json.loads(path.read_text(encoding="utf-8-sig"))


def check_row(r, file_backed=False):
    requests, misses = CASES[r["case"]]
    s = r["stats"]
    assert r["requests"] == requests
    assert (s["hits"], s["misses"]) == (requests - misses, misses)
    assert s["load_completed_bytes"] == misses * 65536
    assert s["peak_payload_bytes"] <= 196608 and s["peak_outstanding"] <= 2
    assert r["outstanding_end"] == s["load_failures"] == 0
    assert r["caller_verification_passes"] == requests
    assert r["caller_verification_bytes"] == requests * 65536
    phases = {s["stage"]: s for s in r["stages"]}
    if not r["traced"]:
        assert not phases
    else:
        assert phases["Verification"]["count"] == misses
        assert phases["DriverVerification"]["count"] == requests
        assert phases["Allocation"]["count"] == misses
        if file_backed:
            assert phases["FileApi"]["count"] == misses * 16
            assert phases["Source"]["total_ns"] >= phases["FileApi"]["total_ns"] + phases["Verification"]["total_ns"]
        else:
            assert "FileApi" not in phases
            assert phases["Source"]["total_ns"] >= phases["Generation"]["total_ns"] + phases["Verification"]["total_ns"]
    for key in ["exact_hit", "exact_miss", "caller_hit", "caller_miss", "batch_caller"]:
        x = r[key]
        if x:
            assert 1 <= x["count"] <= 32
            assert x["mean_ns"] <= x["max_ns"]
            assert (x["p95_ns"] is not None) == (x["count"] >= 20)
    if file_backed:
        io = r["file_api"]
        assert io["submitted_read_lengths"] == io["completed_file_bytes"] == misses * 65536
        assert io["pattern_checks"] == misses and io["pattern_verified_bytes"] == misses * 65536
        assert io["integrity_failures"] == 0


def memory():
    path = ROOT / "artifacts/v1_6_4-memory.jsonl"
    assert path.stat().st_size <= 1024 * 1024
    rows = [json.loads(s) for s in path.read_text(encoding="utf-8-sig").splitlines()]
    assert len(rows) == 40
    for r in rows:
        check_row(r)
    groups = []
    for case in CASES:
        pairs = []
        a, b = [], []
        for repeat in range(5):
            selected = [r for r in rows if r["case"] == case and r["repeat"] == repeat]
            assert len(selected) == 2
            off = next(r for r in selected if not r["traced"])
            on = next(r for r in selected if r["traced"])
            for k in ["hits", "misses", "evictions", "demand_bytes", "load_completed_bytes", "peak_payload_bytes", "peak_outstanding", "cancelled", "load_failures"]:
                assert off["stats"][k] == on["stats"][k]
            pairs.append({"repeat": repeat, "off_pipeline_ns": off["pipeline_ns"], "on_pipeline_ns": on["pipeline_ns"],
                          "pipeline_overhead_pct": 100 * (on["pipeline_ns"] - off["pipeline_ns"]) / off["pipeline_ns"],
                          "caller_overhead_pct": 100 * (on["caller_wall_ns"] - off["caller_wall_ns"]) / off["caller_wall_ns"]})
            a.append(off)
            b.append(on)
        groups.append({"case": case, "off_pipeline_ns": median(r["pipeline_ns"] for r in a),
                       "on_pipeline_ns": median(r["pipeline_ns"] for r in b),
                       "paired_pipeline_overhead_pct": median(p["pipeline_overhead_pct"] for p in pairs),
                       "pipeline_range_pct": [min(p["pipeline_overhead_pct"] for p in pairs), max(p["pipeline_overhead_pct"] for p in pairs)],
                       "paired_caller_overhead_pct": median(p["caller_overhead_pct"] for p in pairs),
                       "hit_exact_off_mean_ns": median(r["exact_hit"]["mean_ns"] for r in a) if a[0]["exact_hit"] else None,
                       "hit_exact_on_mean_ns": median(r["exact_hit"]["mean_ns"] for r in b) if b[0]["exact_hit"] else None,
                       "pairs": pairs})
    output = {"rows": 40, "bytes": path.stat().st_size, "groups": groups,
              "note": "Memory generation plus pattern verification, not read API instrumentation overhead. Negative overhead is scheduling noise; full tracing remains optional."}
    (ROOT / "artifacts/v1_6_4-memory-summary.json").write_text(json.dumps(output, indent=2) + "\n")
    print("Validated 40 memory-only calibration rows; same routes, bytes and budgets; no FileApi observations.")
    for g in groups:
        print(f'{g["case"]}: pipeline off/on {g["off_pipeline_ns"]/1000:.3f}/{g["on_pipeline_ns"]/1000:.3f} us; '
              f'paired overhead {g["paired_pipeline_overhead_pct"]:.2f}%, range {g["pipeline_range_pct"]}; '
              f'caller {g["paired_caller_overhead_pct"]:.2f}%; hit means ns {g["hit_exact_off_mean_ns"]}/{g["hit_exact_on_mean_ns"]}')


def results():
    # Run only after the separately approved child has produced its new JSON report.
    r = read_json(ROOT / "artifacts/v1_6_4-file-latency/results.json", 112 * 1024)
    assert r["status"] == "completed" and len(r["rows"]) == 8
    assert r["data_writes"] == 0 and r["handles_closed"] and r["no_optimized_file_path"]
    assert r["sha256_before"] == r["sha256_after"] == "583fd36bcc001f09ed8d6c9f99d43916cef868471dabc2a32906b3f9680059c6"
    assert r["metadata_before"] == r["metadata_after"]
    io = r["global_file_api"]
    assert io["submitted_read_lengths"] == io["completed_file_bytes"] == 7344128
    assert io["submitted_read_lengths"] <= 8388608 and io["read_calls"] == 1793
    assert io["pattern_checks"] == 80 and io["pattern_verified_bytes"] == 80 * 65536
    assert io["integrity_failures"] == 0
    assert all(c["passed"] for c in r["correctness"]) and len(r["correctness"]) == 3
    assert r["correctness_file_api"]["submitted_read_lengths"] == 397312
    receipt = read_json(ROOT / "artifacts/v1_6_4-file-latency/read-budget-receipt.json", 1024)
    assert receipt["completed"] and receipt["submitted"] == receipt["completed_bytes"] == 7344128
    assert receipt["read_calls"] == 1793 and receipt["read_cap"] == 8388608
    groups = []
    for case in CASES:
        rs = [x for x in r["rows"] if x["case"] == case]
        assert len(rs) == 2 and {x["traced"] for x in rs} == {False, True}
        for row in rs:
            check_row(row, True)
        off = next(x for x in rs if not x["traced"])
        on = next(x for x in rs if x["traced"])
        groups.append({"case": case, "off_caller_ns": off["caller_wall_ns"], "on_caller_ns": on["caller_wall_ns"],
                       "off_pipeline_ns": off["pipeline_ns"], "on_pipeline_ns": on["pipeline_ns"],
                       "off_exact_hit": off["exact_hit"], "off_exact_miss": off["exact_miss"],
                       "off_caller_hit": off["caller_hit"], "off_caller_miss": off["caller_miss"],
                       "off_file_api": off["file_api"], "on_stages": on["stages"]})
    observations = [r["process_before"], r["process_after"]]
    for row in r["rows"]:
        observations.extend([row["process_before"], row["process_after"]])
    max_ws = max((o["memory"]["peak_working_set_bytes"] for o in observations if o["memory"]), default=None)
    max_private = max((o["memory"]["private_commit_bytes"] for o in observations if o["memory"]), default=None)
    available = [o["system_available_bytes"] for o in observations if o["system_available_bytes"] is not None]
    process_io = None
    if r["process_before"]["io"] and r["process_after"]["io"]:
        a, b = r["process_before"]["io"], r["process_after"]["io"]
        process_io = {k: b[k] - a[k] for k in a}
    summary = {"groups": groups, "global_file_api": io, "peak_process_ws_to_last_sample": max_ws,
               "sampled_private_commit_max": max_private, "min_system_available": min(available) if available else None,
               "observation_cost_ns": sum(o["observation_cost_ns"] for o in observations),
               "process_io_delta": process_io, "physical_ssd_bytes": None,
               "note": "One fixed pair per workload; no confidence intervals or physical SSD attribution. Source includes API and pattern validation; caller validation remains additional."}
    encoded = json.dumps(summary, indent=2) + "\n"
    assert len(encoded.encode("utf-8")) <= 64 * 1024
    # One derived report <=64KiB, optionally redirected stdout <=64KiB.
    # Runtime files/logs <=128KiB: total experiment+analysis reports <=256KiB.
    with (ROOT / "artifacts/v1_6_4-file-summary.json").open("x", encoding="utf-8") as f:
        f.write(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    if len(sys.argv) == 2 and sys.argv[1] == "--results":
        results()
    elif len(sys.argv) == 1 or sys.argv[1:] == ["--memory"]:
        memory()
    else:
        raise SystemExit("Use --memory (default) or --results for the fixed report only.")
