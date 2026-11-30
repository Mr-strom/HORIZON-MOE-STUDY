"""Offline C/D preservation and AST review only. No execution backend exists here."""
import ast
import hashlib
import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MAX_SOURCE = 8192
MAX_ARTIFACT = 256 * 1024
MAX_NODES = 512
MAX_DEPTH = 32


def digest(data):
    return hashlib.sha256(data).hexdigest()


def bounded_read(path, limit):
    with path.open('rb') as stream:
        data = stream.read(limit + 1)
    if len(data) > limit:
        raise ValueError('Input exceeds byte limit')
    return data


def extract(raw):
    if len(raw.encode('utf-8')) > MAX_SOURCE:
        raise ValueError('Response exceeds 8192-byte static source limit')
    # Strip exactly one complete enclosing fence, never explanations or code lines.
    if raw.startswith('```python\n') and raw.endswith('\n```') and raw.count('```') == 2:
        return raw[len('```python\n'):-len('\n```')], True
    if '```' in raw:
        raise ValueError('Ambiguous, incomplete or unsupported Markdown framing')
    return raw, False


def analyze(source):
    if not source or len(source.encode('utf-8')) > MAX_SOURCE:
        return {'syntax_valid': False, 'findings': ['Empty or oversized source'], 'eligible_for_isolated_review': False}
    try:
        tree = ast.parse(source, mode='exec')
    except (SyntaxError, ValueError, RecursionError, MemoryError) as error:
        return {'syntax_valid': False, 'findings': [type(error).__name__], 'eligible_for_isolated_review': False}
    findings = set()
    nodes = []
    stack = [(tree, 0)]
    while stack:
        node, depth = stack.pop()
        nodes.append(node)
        if len(nodes) > MAX_NODES or depth > MAX_DEPTH:
            return {'syntax_valid': True, 'findings': ['AST size/depth limit'], 'eligible_for_isolated_review': False}
        stack.extend((child, depth + 1) for child in ast.iter_child_nodes(node))
    functions = [n for n in tree.body if isinstance(n, ast.FunctionDef)]
    shape = len(tree.body) == 1 and len(functions) == 1 and functions[0].name == 'find_duplicates'
    if not shape:
        findings.add('Require exactly one top-level find_duplicates function')
    for fn in functions:
        args = fn.args
        if (fn.decorator_list or fn.returns or fn.type_comment or args.defaults or args.kw_defaults
                or args.vararg or args.kwarg or args.posonlyargs or args.kwonlyargs
                or len(args.args) != 1 or args.args[0].arg != 'numbers' or args.args[0].annotation):
            findings.add('Unexpected function signature, decorator, default or annotation')
    allowed = (ast.Module, ast.FunctionDef, ast.arguments, ast.arg, ast.Return, ast.Call,
               ast.Name, ast.Load, ast.Store, ast.ListComp, ast.comprehension, ast.Compare,
               ast.Gt, ast.Constant, ast.Assign, ast.List, ast.For, ast.If, ast.Expr,
               ast.Attribute, ast.In)
    forbidden = {'open', 'exec', 'eval', 'compile', '__import__', 'getattr', 'setattr',
                 'globals', 'locals', 'input', 'breakpoint', 'os', 'sys', 'socket',
                 'subprocess', 'requests', 'urllib', 'pathlib', 'shutil', 'ctypes'}
    for node in nodes:
        if not isinstance(node, allowed):
            findings.add('Unsupported AST node: ' + type(node).__name__)
        if isinstance(node, (ast.Import, ast.ImportFrom)):
            findings.add('Imports are forbidden (filesystem/network/process access risk)')
        if isinstance(node, ast.Name) and (node.id in forbidden or '__' in node.id):
            findings.add('Forbidden or introspective identifier: ' + node.id)
        if isinstance(node, ast.Attribute):
            target = node.value.id if isinstance(node.value, ast.Name) else ''
            if (target, node.attr) not in {('numbers', 'count'), ('seen', 'add'), ('duplicates', 'add')}:
                findings.add('Unapproved attribute: ' + node.attr)
        if isinstance(node, ast.Call):
            if isinstance(node.func, ast.Name):
                if node.func.id not in {'sorted', 'set'}:
                    findings.add('Unapproved function call: ' + node.func.id)
            elif not isinstance(node.func, ast.Attribute):
                findings.add('Dynamic call target')
            if node.keywords:
                findings.add('Unexpected call keywords')
    return {'syntax_valid': True, 'function_found': any(n.name == 'find_duplicates' for n in functions),
            'ast_nodes': len(nodes), 'findings': sorted(findings),
            'eligible_for_isolated_review': not findings,
            'warning': 'AST inspection is not a security boundary or proof of correctness; no code executed'}


def reference(numbers):
    """Trusted evaluator code; independent count-based oracle, never model source."""
    return sorted(value for value, count in Counter(numbers).items() if count >= 2)


def cases():
    fixed = [([1, 2, 2, 2, 3], [2]), ([4, 4, 3, 3, 4], [3, 4]),
             ([-3, 1, -3, 2], [-3]), ([4, -2, 4, -2], [-2, 4]),
             ([], []), ([1, 2, 3], []), ([0, 0, -1, -1], [-1, 0]), ([5, 5, 5, 5], [5])]
    extras = [([-9, 7, -9, 2, 7, -1, 0], [-9, 7]),
              ([3, -4, 3, 8, -4, 3, 8, -4, 8], [-4, 3, 8]),
              ([0, -0, -1, 1], [0]),
              (list(range(-150, 151)) + [-149, 149, 149], [-149, 149])]
    result = []
    for index, (numbers, expected) in enumerate(fixed + extras, 1):
        assert reference(numbers) == expected
        result.append({'id': index, 'input': numbers, 'expected': expected,
                       'origin': 'user fixed' if index <= 8 else 'independent additional',
                       'note': 'Python integer -0 equals 0; no sign distinction' if index == 11 else ''})
    return result


def preserve_file(path, data):
    # Repeating static review is idempotent; different existing bytes are never replaced.
    if path.exists():
        if bounded_read(path, MAX_ARTIFACT) != data:
            raise ValueError('Existing preservation file differs: ' + str(path))
        return
    with path.open('xb') as stream:
        stream.write(data)


def prepare(destination):
    destination.mkdir(parents=True, exist_ok=True)
    summaries = []
    for name in ('C', 'D'):
        original = ROOT / f'artifacts/v1_5_2-quality-retry/{name}.json'
        artifact = bounded_read(original, MAX_ARTIFACT)
        data = json.loads(artifact)
        raw = data['report']['output']
        raw_bytes = raw.encode('utf-8')
        # Preserve original artifact and raw output before attempting extraction.
        preserve_file(destination / f'{name}.original.json', artifact)
        preserve_file(destination / f'{name}.response.txt', raw_bytes)
        source, fenced = extract(raw)
        source_bytes = source.encode('utf-8')
        preserve_file(destination / f'{name}.source.txt', source_bytes)
        metrics = data['report']['metrics']
        result = {'prompt_identity': name, 'prompt': data['prompt'], 'original_path': str(original),
                  'original_artifact_sha256': digest(artifact), 'raw_response_sha256': digest(raw_bytes),
                  'source_sha256': digest(source_bytes), 'source_bytes': len(source_bytes),
                  'raw_output_bytes': len(raw_bytes), 'markdown_fence_removed': fenced,
                  'instruction_compliance': not fenced, 'algorithm_supplied': name == 'D',
                  'extraction': 'exact removal of outer fence only; function bytes unchanged',
                  'generation_parameters': data['http_body'], 'generation_metrics': metrics,
                  'generation_elapsed_ms': data['elapsed_ms'], 'resources': data['resources'],
                  'completion_reason': metrics['finish_reason'], 'model_sha256': metrics['model_sha256'],
                  'analysis': analyze(source), 'generated_code_executed': False,
                  'functional_pass_count': None, 'functional_status': 'NOT RUN: isolation and specific execution approval required'}
        preserve_file(destination / f'{name}.analysis.json', json.dumps(result, indent=2).encode())
        summaries.append(result)
    preserve_file(destination / 'cases.json', json.dumps(cases(), indent=2).encode())
    return summaries


if __name__ == '__main__':
    for result in prepare(ROOT / 'artifacts/v1_5_3-static'):
        print(result['prompt_identity'], result['source_sha256'], result['analysis'])
    print('12 trusted reference expectations prepared. Generated functions NOT executed. No execution backend.')
