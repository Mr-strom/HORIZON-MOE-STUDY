"""Offline checks of the planning arithmetic/descriptors; never runs a layer."""
import copy
import unittest
from plan_v1_9_5_layer import U64, add, descriptor, load, mul, plan, source_audit


class LayerPlanTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.m = load()
        cls.p = plan(cls.m)

    def test_exact_nonexpert_set(self):
        self.assertEqual(len(self.p["nonexpert_tensors"]), 9)
        self.assertEqual(self.p["gate_a"]["synthetic_input_bytes"], 11075584)

    def test_embedding_row_original_identity(self):
        t = self.p["embedding_row"]
        self.assertEqual((t["original_token_id"], t["absolute_offset"], t["inclusive_end"], t["bytes"]),
                         (50279, 144222624, 144223775, 1152))
        self.assertEqual(t["quantization_blocks"], 8)

    def test_dynamic_experts_unknown(self):
        self.assertIsNone(self.p["gate_b"]["selected_original_ids"])
        self.assertIsNone(self.p["gate_b"]["expert_ranges"])
        self.assertFalse(self.p["execution_authorized"])
        kinds = self.p["gate_b"]["expert_projection_descriptors"]
        self.assertEqual([kinds[k]["type"] for k in ("gate", "up", "down")], ["Q4_K", "Q4_K", "Q6_K"])
        self.assertEqual(sum(t["bytes_per_expert"] for t in kinds.values()), 4079616)

    def test_fresh_prefix_accounting(self):
        self.assertEqual(self.p["gate_a"]["preferred_embedding_case_bytes"], 11076736)
        self.assertEqual(self.p["gate_b"]["proposed_total_bytes"], 43713664)
        self.assertEqual(self.p["two_gate_body_bytes_if_separately_approved"], 54790400)

    def test_component_plans(self):
        for gate, expected in [("gate_a", 94638592), ("gate_b", 373166592)]:
            p = self.p[gate]
            self.assertEqual(p["component_plan"], expected)
            self.assertEqual(sum(p["memory"].values()), expected)
            self.assertLess(expected, p["ceiling"])

    def test_full_model_inventory_and_kv(self):
        self.assertEqual(self.p["nonexpert_count"], 147)
        self.assertEqual(self.p["nonexpert_total_bytes"], 311027712)
        self.assertEqual(sum(self.p["nonexpert_category_bytes"].values()), 311027712)
        self.assertEqual(self.p["one_layer_f16_kv_capacity256_bytes"], 2097152)

    def test_overflow(self):
        for f, args in [(add, (U64, 1)), (mul, (U64, 2)), (add, (-1, 3)), (mul, (True, 2))]:
            with self.assertRaises(ValueError):
                f(*args)

    def test_wrong_source_identity(self):
        m = copy.deepcopy(self.m)
        m["revision"] = "main"
        with self.assertRaisesRegex(ValueError, "identity"):
            plan(m)

    def test_missing_qk_normalization(self):
        m = copy.deepcopy(self.m)
        t = next(t for t in m["tensors"] if t["name"] == "blk.0.attn_q_norm.weight")
        t["name"] = "wrong.norm.weight"
        with self.assertRaisesRegex(ValueError, "missing layer tensor"):
            plan(m)

    def test_bad_geometry(self):
        original = next(t for t in self.m["tensors"] if t["name"] == "blk.0.attn_q.weight")
        for change in [dict(type=99), dict(dims=[2047, 2048]), dict(absolute_offset=0),
                       dict(strides=[144, 1153, 2359296, 2359296])]:
            t = dict(original, **change)
            with self.assertRaises(ValueError):
                descriptor(t, self.m)

    def test_overlap_rejected(self):
        m = copy.deepcopy(self.m)
        a, b = m["tensors"][:2]
        b["relative_offset"] = a["relative_offset"]
        b["absolute_offset"] = a["absolute_offset"]
        with self.assertRaisesRegex(ValueError, "overlapping"):
            plan(m)

    def test_cached_source_identity(self):
        a = source_audit()
        self.assertEqual(a["network_requests"], 0)
        for name in ["src/models/olmoe.cpp", "src/llama-graph.cpp", "src/llama-kv-cache.cpp"]:
            self.assertTrue(next(f for f in a["files"] if f["path"] == name)["verified"])
        self.assertIn("src/models/models.h", a["missing"])


if __name__ == "__main__":
    unittest.main()
