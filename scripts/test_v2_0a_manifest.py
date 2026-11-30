import unittest

from v2_0a_manifest import build_manifest


class FullModelManifestTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.manifest = build_manifest()

    def test_pinned_metadata_and_tensor_count(self):
        self.assertEqual(self.manifest["revision"], "e26cdcd7368f20a8d5eb5926e07242ac69844819")
        self.assertEqual(self.manifest["tensor_count"], 195)
        self.assertFalse(self.manifest["weights_read"])

    def test_nonexpert_and_expert_byte_totals(self):
        self.assertEqual(self.manifest["all_tensor_bytes"], 4_211_730_432)
        self.assertEqual(self.manifest["nonexpert_all_tensors_bytes"], 311_027_712)
        self.assertEqual(self.manifest["nonexpert_layer_stack_bytes"], 168_558_592)
        self.assertEqual(self.manifest["minimum_nonexpert_bytes_for_one_token_forward"], 253_078_656)
        self.assertEqual(self.manifest["expert_all_layers_bytes"], 3_900_702_720)

    def test_layer_specific_mixed_quantization(self):
        layers = self.manifest["layers"]
        self.assertEqual(len(layers), 16)
        self.assertEqual(layers[0]["active_8_expert_bytes_no_hits"], 32_636_928)
        self.assertEqual(layers[2]["active_8_expert_bytes_no_hits"], 28_311_552)
        self.assertEqual(self.manifest["selected_expert_bytes_per_token_no_cache_hits"], 487_587_840)

    def test_vocab_row_and_kv_bounds(self):
        self.assertEqual(self.manifest["vocabulary"], 50_304)
        self.assertEqual(self.manifest["embedding_row_bytes"], 1_152)
        self.assertEqual(self.manifest["kv_bytes_all_layers_at_context_256_f16"], 33_554_432)
        self.assertEqual(self.manifest["kv_bytes_all_layers_at_context_4096_f16"], 536_870_912)


if __name__ == "__main__":
    unittest.main()
