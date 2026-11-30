"""Read saved evidence and parse Python syntax. Never execute model output."""
import ast
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
records = []
for name in ('A', 'B'):
    data = json.loads((root / f'artifacts/v1_5_1-quality/{name}.json').read_text())
    report = data['report']
    metrics = report['metrics']
    assert report['state'] == 'completed' and report['terminal_count'] == 1
    assert not report['worker']['active_process_ids']
    assert not report['worker']['errors'] and report['worker']['exit_code'] == 0
    assert metrics['cpu_only_flags_verified'] and metrics['authentication_verified']
    assert metrics['maximum_output_tokens'] == 256
    assert metrics['model_sha256'] == 'cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046'
    source = report['output'].removeprefix('```python\n').removesuffix('\n```')
    ast.parse(source)
    records.append({'name': name, 'syntax_only': 'pass after removing Markdown fence',
                    'transport_cleanup_evidence': 'pass',
                    'generated_code_executed': False})
path = root / 'artifacts/v1_5_1-quality/review.json'
path.write_text(json.dumps(records, indent=2))
print(json.dumps(records, indent=2))
