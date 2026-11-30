"""Validate fixed in-memory observations; no experiment-data/model files opened."""
import json
import statistics as stats
from pathlib import Path

root = Path(__file__).resolve().parents[1]
path = root / 'artifacts/v1_6_2-latency.jsonl'
assert path.stat().st_size <= 1024 * 1024
rows = [json.loads(line) for line in path.read_text().splitlines()]
assert len(rows) == 120
summary = []
for workload in ('hits', 'alternating', 'phase', 'cyclic', 'bounded_batch', 'cancellation'):
    for policy in ('lru', 'usage'):
        group = [r for r in rows if r['workload'] == workload and r['policy'] == policy]
        for r in group:
            assert r['peak_payload'] <= r['budget'] and r['peak_outstanding'] <= 2
            assert r['outstanding_end'] == 0
        for key in ('hits', 'misses', 'evictions', 'bytes', 'cancelled', 'verified_leases'):
            assert len({r[key] for r in group}) == 1, (workload, policy, key)
        traced = [r for r in group if r['timing']]
        off = [r for r in group if not r['timing']]
        assert len(off) == len(traced) == 5
        phases = {}
        for r in traced:
            m = {s['stage']: s for s in r['stages']}
            assert m.get('FileApi') is None  # This executable uses memory only.
            assert m['LeaseRelease']['count'] == r['verified_leases']
            for s in r['stages']:
                assert s['total_ns'] <= s['max_ns'] * s['count']
                assert (s['p95_bucket_ns'] is not None) == (s['count'] >= 20)
                phases.setdefault(s['stage'], []).append(s)
            if workload != 'cancellation':
                assert m['Source']['total_ns'] >= m['Generation']['total_ns'] + m['Verification']['total_ns']
                assert m['Source']['count'] == r['misses']
                if workload != 'bounded_batch':
                    assert m['MissExact']['count'] == r['misses']
                    assert m['MissExact']['total_ns'] >= m['Source']['total_ns'] + m['QueueDelay']['total_ns']
            else:
                assert r['cancelled'] == 2 and m['CancelCleanup']['count'] == 2
                assert m['CancelLatency']['count'] == 2
        off_ns = stats.median(r['client_pipeline_ns'] for r in off)
        on_ns = stats.median(r['client_pipeline_ns'] for r in traced)
        paired = []
        for repeat in range(5):
            a = next(r for r in off if r['repeat'] == repeat)['client_pipeline_ns']
            b = next(r for r in traced if r['repeat'] == repeat)['client_pipeline_ns']
            paired.append((b - a) / a * 100)
        summary.append(dict(workload=workload, policy=policy, hits=group[0]['hits'], misses=group[0]['misses'],
                            off_pipeline_ns=off_ns, on_pipeline_ns=on_ns,
                            paired_overhead_percent=paired,
                            median_paired_overhead_percent=stats.median(paired),
                            phases={name: dict(count=values[0]['count'], mean_ns_median=stats.median(s['mean_ns'] for s in values),
                                               mean_ns_min=min(s['mean_ns'] for s in values), mean_ns_max=max(s['mean_ns'] for s in values),
                                               sample_p50_bucket_ns=values[2]['p50_bucket_ns'], sample_p95_bucket_ns=values[2]['p95_bucket_ns'])
                                    for name, values in phases.items()}))
destination = root / 'artifacts/v1_6_2-summary.json'
destination.write_text(json.dumps(summary, indent=2))
for s in summary:
    print(s['workload'], s['policy'], 'hits/misses', s['hits'], s['misses'],
          'off/on pipeline us', round(s['off_pipeline_ns']/1000, 3), round(s['on_pipeline_ns']/1000, 3),
          'median paired overhead %', round(s['median_paired_overhead_percent'], 2))
print('120 rows validated: bounds, repeat counts, phase consistency, cleanup, withheld percentiles, memory-only sources')
