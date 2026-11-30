"""Offline source-request identity and accidental-invocation checks only."""
import copy
import json
import subprocess
import sys
import unittest
from fetch_v1_9_5a_models import ROOT, PIN, BYTES, BLOB, NAME, entry_from_plan


class SourceGate(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = json.loads((ROOT/"artifacts/v1_9_3-source-plan.json").read_text())

    def test_exact_local_identity(self):
        p = entry_from_plan(self.plan)
        self.assertEqual((p["path"], p["bytes"], p["git_blob_sha1"]), (NAME, BYTES, BLOB))
        self.assertEqual(self.plan["revision"], PIN)

    def test_wrong_pin(self):
        p = dict(self.plan, revision="main")
        with self.assertRaises(RuntimeError):
            entry_from_plan(p)

    def test_wrong_size(self):
        p = copy.deepcopy(self.plan)
        next(f for f in p["files"] if f["path"] == NAME)["bytes"] += 1
        with self.assertRaises(RuntimeError):
            entry_from_plan(p)

    def test_wrong_blob(self):
        p = copy.deepcopy(self.plan)
        next(f for f in p["files"] if f["path"] == NAME)["git_blob_sha1"] = "0"*40
        with self.assertRaises(RuntimeError):
            entry_from_plan(p)

    def test_no_flag_stops_before_network_or_output_creation(self):
        out = ROOT/"artifacts/v1_9_5a/source-header"
        before = out.exists()
        r = subprocess.run([sys.executable, "-B", str(ROOT/"scripts/fetch_v1_9_5a_models.py")],
                           capture_output=True, timeout=5, cwd=ROOT)
        self.assertEqual(r.returncode, 2)
        self.assertIn(b"--approved-source-only", r.stderr)
        self.assertEqual(out.exists(), before)


if __name__ == "__main__":
    unittest.main()
