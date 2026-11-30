"""Tests of trusted evaluator utilities. Candidate strings are parsed, never executed."""
import tempfile
import unittest
from pathlib import Path
from code_verification_static import (MAX_SOURCE, analyze, bounded_read, cases, digest,
                                      extract, preserve_file, reference)


class StaticVerificationTests(unittest.TestCase):
    def test_exact_outer_fence_only(self):
        source = 'def find_duplicates(numbers):\n    return []'
        self.assertEqual(extract('```python\n' + source + '\n```'), (source, True))
        self.assertEqual(extract(source), (source, False))
        for bad in ['explanation\n```python\n' + source + '\n```', '```python\n' + source,
                    '```py\n' + source + '\n```', '```python\n```\n```']:
            with self.assertRaises(ValueError):
                extract(bad)

    def test_malformed_empty_oversized_and_depth(self):
        for bad in ['', 'def broken(', 'x' * (MAX_SOURCE + 1), 'x = ' + '[' * 300 + '0' + ']' * 300]:
            self.assertFalse(analyze(bad)['eligible_for_isolated_review'])
        with self.assertRaises(ValueError):
            extract('x' * (MAX_SOURCE + 1))
        self.assertFalse(analyze('def find_duplicates(numbers):\n' + '    x=0\n' * 140)['eligible_for_isolated_review'])
        nested = 'def find_duplicates(numbers):\n    return ' + '[' * 40 + '0' + ']' * 40
        self.assertEqual(analyze(nested)['findings'], ['AST size/depth limit'])

    def test_suspicious_operations_are_flagged_without_running(self):
        strings = ['import os\ndef find_duplicates(numbers):\n    return []',
                   'def find_duplicates(numbers):\n    return open("secret")',
                   'def find_duplicates(numbers):\n    return eval("1")',
                   'def find_duplicates(numbers):\n    return __import__("socket")',
                   'def find_duplicates(numbers):\n    return numbers.__class__',
                   'def find_duplicates(numbers):\n    return subprocess.run(numbers)',
                   'def find_duplicates(numbers):\n    return socket.socket()',
                   'def find_duplicates(numbers=open("secret")):\n    return []',
                   '@dangerous\ndef find_duplicates(numbers):\n    return []',
                   'def find_duplicates(numbers):\n    return (lambda: 1)()']
        for candidate in strings:
            with self.subTest(candidate=candidate):
                self.assertFalse(analyze(candidate)['eligible_for_isolated_review'])

    def test_shape_and_narrow_valid_function(self):
        good = 'def find_duplicates(numbers):\n    return sorted(set())'
        result = analyze(good)
        self.assertTrue(result['syntax_valid'])
        self.assertTrue(result['function_found'])
        self.assertTrue(result['eligible_for_isolated_review'])
        for bad in ['def other(numbers):\n    return []', good + '\nprint("run")',
                    'def find_duplicates(a,b):\n    return []']:
            self.assertFalse(analyze(bad)['eligible_for_isolated_review'])

    def test_preservation_never_overwrites_and_reads_are_bounded(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'evidence.txt'
            preserve_file(path, b'original')
            preserve_file(path, b'original')
            with self.assertRaises(ValueError):
                preserve_file(path, b'replacement')
            self.assertEqual(path.read_bytes(), b'original')
            with self.assertRaises(ValueError):
                bounded_read(path, 2)
            self.assertEqual(digest(b'original'), digest(path.read_bytes()))

    def test_twelve_independent_expected_values_and_integer_zero(self):
        suite = cases()
        self.assertEqual(len(suite), 12)
        self.assertEqual([case['id'] for case in suite], list(range(1, 13)))
        self.assertEqual(suite[10]['expected'], [0])
        self.assertEqual(reference([0, -0]), [0])
        self.assertEqual(suite[11]['expected'], [-149, 149])
        self.assertGreater(len(suite[11]['input']), 300)


if __name__ == '__main__':
    unittest.main()
