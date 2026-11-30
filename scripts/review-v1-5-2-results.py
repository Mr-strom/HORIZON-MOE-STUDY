"""Fixed saved-artifact review: parse syntax and retain MANUAL traces; never exec/eval code."""
import ast
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CASES = [([1, 2, 2, 2, 3], [2]), ([4, 4, 3, 3, 4], [3, 4]),
         ([-3, 1, -3, 2], [-3]), ([4, -2, 4, -2], [-2, 4]),
         ([], []), ([1, 2, 3], []), ([0, 0, -1, -1], [-1, 0]), ([5, 5, 5, 5], [5])]
# Human step-through results tied below to immutable raw-response hashes.
# These are NOT generated-code executions or model-written assertion results.
TRACES = {
    'A': [[2, 2], [3, 4, 4], [3], [2, 4], [], [], [0, 1], [5, 5, 5]],
    'B': [[2, 2], [3, 4, 4], [-3], [-2, 4], [], [], [-1, 0], [5, 5, 5]],
    'C': [[2, 2, 2], [3, 3, 4, 4, 4], [-3, -3], [-2, -2, 4, 4], [], [], [-1, -1, 0, 0], [5, 5, 5, 5]],
    'D': [[2], [3, 4], [-3], [-2, 4], [], [], [-1, 0], [5]],
    'older256': [[2], [3, 4], [], [4], [], [], [0], [5]],
    'native_first': [[2, 2], [3, 4, 4], [-3], [-2, 4], [], [], [-1, 0], [5, 5, 5]],
    'native_revision': [[2], [3, 4], [-3], [-2, 4], [], [], [-1, 0], [5]],
}

def read_record(name, path):
    data = json.loads((ROOT / path).read_text(encoding='utf-8'))
    return name, data['report']['output'], path, data

def main():
    records = [read_record(n, f'artifacts/v1_5_1-quality/{n}.json') for n in ('A', 'B')]
    records += [read_record(n, f'artifacts/v1_5_2-quality-retry/{n}.json') for n in ('C', 'D')]
    records += [read_record('older128', 'artifacts/v1_5-evaluation/07-duplicates128.json'),
                read_record('older256', 'artifacts/v1_5-evaluation/08-duplicates256.json')]
    native = json.loads((ROOT / 'artifacts/v1_5_1-native-saved.json').read_text(encoding='utf-8'))
    chat = next(s for s in native['sessions'] if s['id'] == '1793431812210-0')
    messages = [m for m in chat['messages'] if m['role'] == 'assistant']
    records += [(n, m['text'], 'artifacts/v1_5_1-native-saved.json', None)
                for n, m in zip(('native_first', 'native_revision'), messages)]
    results = []
    for name, raw, path, data in records:
        source = raw.removeprefix('```python\n').removesuffix('\n```')
        try:
            ast.parse(source)
            syntax = 'valid after removing outer Markdown fence'
        except SyntaxError as error:
            syntax = f'invalid: {error.msg} at line {error.lineno}'
        observed = TRACES.get(name)
        score = sum(got == expected for got, (_, expected) in zip(observed, CASES)) if observed else None
        if name in ('C', 'D'):
            r = data['report']
            m = r['metrics']
            assert r['state'] == 'completed' and r['terminal_count'] == 1
            assert r['worker']['exit_code'] == 0 and not r['worker']['active_process_ids']
            assert not r['worker']['errors'] and m['cpu_only_flags_verified'] and m['authentication_verified']
            assert m['maximum_output_tokens'] == 256
            # Match the exact Rust-generated JSON bytes without reserializing floats/text.
            # Stored payload has no floats; compact UTF-8 preserves this fixed C/D body.
            payload = json.dumps(data['http_body'], ensure_ascii=False, separators=(',', ':'), sort_keys=True).encode()
            assert hashlib.sha256(payload).hexdigest() == m['request_body_sha256']
        results.append(dict(name=name, artifact=path, raw_output=raw,
                            output_sha256=hashlib.sha256(raw.encode()).hexdigest(), syntax=syntax,
                            raw_code_only=not raw.startswith('```'), manual_trace_score_out_of_8=score,
                            manual_trace_scope='function body only; whole answer invalid' if name == 'native_first' else 'function body',
                            manual_observed=observed, generated_code_executed=False))
    dest = ROOT / 'artifacts/v1_5_2-review.json'
    dest.write_text(json.dumps(dict(cases=CASES, results=results), indent=2), encoding='utf-8')
    for r in results:
        print(r['name'], r['syntax'], 'MANUAL score', r['manual_trace_score_out_of_8'], '/8; executed=False')

if __name__ == '__main__':
    main()
