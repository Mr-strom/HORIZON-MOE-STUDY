"""Syntax checks only: never execute generated code. Semantic verdicts are manual."""
import ast
import hashlib
import json
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
directory=ROOT/'artifacts/v1_5-evaluation'
rows=[]
for path in sorted(directory.glob('[0-9]*.json')):
    d=json.loads(path.read_text(encoding='utf-8'));r=d['report'];m=r['metrics'];text=r['output']
    code=text.strip();fenced=code.startswith('```')
    if fenced:
        code='\n'.join(code.splitlines()[1:]);code=code[:-3].rstrip() if code.endswith('```') else code
    syntax=None
    if d['id'] in ['python_function','python_debugging','prime128','prime256','duplicates128','duplicates256']:
        try:ast.parse(code);syntax=True
        except SyntaxError:syntax=False
    rows.append(dict(id=d['id'],limit=d['max_tokens'],tokens=m['output_token_count'],finish=m['finish_reason'],elapsed_ms=d['elapsed_ms'],first_output_ms=m['time_to_first_output_ms'],load_ms=m['load_ms'],decode_tps=m['decode_tokens_per_second'],generation_ms=m['generation_total_ms'],generation_cpu_percent=m['generation_cpu_percent_machine'],job_peak_commit=r['worker']['peak_job_commit_bytes'],resources=d['resource_summary'],storage=d['storage'],fenced=fenced,syntax_after_fence_removal=syntax,output_sha256=hashlib.sha256(text.encode()).hexdigest(),note='No generated code executed; syntax pass is not correctness'))
(directory/'summary.json').write_text(json.dumps(rows,indent=2),encoding='utf-8')
for r in rows:print(f"{r['id']}: finish={r['finish']} syntax={r['syntax_after_fence_removal']} fenced={r['fenced']}")
