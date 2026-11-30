"""Offline structural checks for the pinned V2.0A-R native graph seam.

These checks validate source wiring only; they are not an execution test of a
multi-layer model runner.
"""
from pathlib import Path
import json
import unittest

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts/v2_0a_r/native/source"


class LayerAwareSeamTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.graph = (OUT / "llama-graph.cpp").read_text(encoding="utf-8")
        cls.header = (OUT / "src/llama-graph.h").read_text(encoding="utf-8")
        cls.provider = (OUT / "src/horizon-provider.h").read_text(encoding="utf-8")
        cls.olmoe = (OUT / "models/olmoe.cpp").read_text(encoding="utf-8")
        cls.receipt = json.loads((OUT / "source-receipt.json").read_text(encoding="utf-8"))

    def test_exact_pinned_revision(self):
        self.assertEqual(self.receipt["revision"], "a34de8618b25dfc32ee43749db47d767a9f0a25d")
        self.assertFalse(self.receipt["model_weights_read"])

    def test_provider_is_attached_to_both_graph_parameters_and_context(self):
        self.assertEqual(self.header.count("horizon_cpu_provider_i * horizon_provider"), 2)
        self.assertIn("if (horizon_provider || other.horizon_provider) return false;", self.header)
        self.assertIn("horizon_provider (params.horizon_provider)", self.graph)

    def test_layer_id_reaches_stage_and_every_expert_projection_binding(self):
        self.assertIn("selected_experts, up_exps, gate_exps, down_exps, il)", self.graph)
        self.assertIn("horizon_provider->experts(w, layer_id)", self.graph)
        for projection in ("gate_up_exps", "up_exps", "gate_exps", "down_exps"):
            self.assertIn(f"build_lora_mm_id({projection}, cur, selected_experts", self.graph)
        self.assertEqual(self.graph.count("slots, il);"), 4)
        self.assertIn("int layer_id", self.provider)

    def test_native_olmoe_graph_propagates_hidden_state_across_layers(self):
        self.assertIn("for (int il = 0; il < n_layer; ++il)", self.olmoe)
        self.assertIn("model.layers[il].ffn_gate_inp", self.olmoe)
        self.assertIn("n_expert_used", self.olmoe)
        self.assertIn("inpL = cur;", self.olmoe)
        self.assertIn("model.output_norm", self.olmoe)
        self.assertIn("model.output", self.olmoe)


if __name__ == "__main__":
    unittest.main(verbosity=2)
