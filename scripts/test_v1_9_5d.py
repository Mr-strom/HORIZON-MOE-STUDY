"""Offline metadata, route, timing and complete-output acceptance tests. No weight execution."""
import json
import struct
import unittest
from unittest.mock import patch
from run_v1_9_5d import ids_checked, bits, wire, validate_suffix, COMPONENTS_MIB
from plan_v1_9_5d import plan
from prepare_v1_9_5d import OUT, PLAN, CEILING


class TwoTokenTests(unittest.TestCase):
    def test_nonsequential_native_ids_preserved(self):
        x=[57,31,5,10,41,11,15,29];self.assertEqual(ids_checked(x),x)

    def test_ids_reject_duplicates(self):
        with self.assertRaises(ValueError):ids_checked([0,1,2,3,4,5,6,6])

    def test_ids_reject_bounds_type_and_length(self):
        for x in ([0]*7,[0,1,2,3,4,5,6,64],[0,1,2,3,4,5,6,-1],[0,1,2,3,4,5,6,7.0]):
            with self.assertRaises(ValueError):ids_checked(x)

    def test_wire_keeps_owned_state_and_ids(self):
        p={'ids':list(range(8)),'reference':{'ffn_norm':{'values':[.25]*2048},'ffn_inp':{'values':[-.5]*2048}}}
        with patch('run_v1_9_5d.router_bytes',return_value=bytes(524288)):b=wire(p)
        self.assertEqual(len(b),540712);self.assertEqual(struct.unpack('<8i',b[16392:16424]),tuple(range(8)))
        self.assertEqual(struct.unpack('<f',b[8:12])[0],.25)
        self.assertEqual(struct.unpack('<f',b[8200:8204])[0],-.5)

    def test_wire_rejects_partial_state(self):
        with self.assertRaises(ValueError):wire({'ids':list(range(8)),'reference':{'ffn_norm':{'values':[0]},'ffn_inp':{'values':[0]}}})

    def test_f32_bits_preserve_signed_zero(self):
        self.assertNotEqual(bits([0.]),bits([-0.]))

    def test_memory_plan_is_new_checked_synthetic_bound(self):
        self.assertEqual(sum(COMPONENTS_MIB.values())*1048576,PLAN)
        self.assertEqual(PLAN,320*1048576);self.assertLess(PLAN,CEILING)

    def test_gate_a_exact_two_rows_and_shared_prefix(self):
        p=plan();self.assertEqual(p['gate_a_body_cap'],11077888);self.assertEqual(len(p['ranges']),11)
        self.assertEqual(p['ranges'][-1]['start'],144223776)
        self.assertEqual(p['ranges'][-1]['end'],144224927)
        self.assertEqual(p['ranges'][-1]['bytes'],1152)

    def test_real_routes_and_gate_b_not_invented(self):
        p=plan();self.assertIsNone(p['gate_a_expected_experts']);self.assertIsNone(p['gate_b_exact_ranges'])
        self.assertIsNone(p['gate_b_component_ceiling']);self.assertFalse(p['gate_b_authorized'])

    def test_exact_expert_bytes_not_checkpoint_filename_assumption(self):
        p=plan();self.assertEqual(p['bytes_per_expert'],4079616)
        self.assertEqual(p['gate_b_projection_bytes_bounds'],[32636928,65273856])

    def test_completed_native_evidence(self):
        p=json.loads((OUT/'synthetic-result.json').read_text())
        self.assertTrue(p['dynamic_routes_differ']);self.assertEqual(p['network_requests'],0)
        self.assertEqual(p['native_prefix']['live_engines'],0);self.assertEqual(p['native_prefix']['kv_bytes'],2097152)
        self.assertTrue(p['full_output_prefill_vs_sequential_bit_exact'])

    def test_suffix_rejects_wrong_identity_and_stage(self):
        s=json.loads((OUT/'sequential-token0.json').read_text());p=json.loads((OUT/'prefix-token0.json').read_text())
        validate_suffix(s,p)
        s['expert_ids'][0]=63
        with self.assertRaises(ValueError):validate_suffix(s,p)
        s=json.loads((OUT/'sequential-token0.json').read_text());s['comparison'][0]['bit_exact']=False
        with self.assertRaises(ValueError):validate_suffix(s,p)

    def test_suffix_rejects_gate_bits_and_early_lease_release(self):
        s=json.loads((OUT/'sequential-token1.json').read_text());p=json.loads((OUT/'prefix-token1.json').read_text())
        s['gate_weight_bits'][0]^=1
        with self.assertRaises(ValueError):validate_suffix(s,p)
        s=json.loads((OUT/'sequential-token1.json').read_text());s['peak_leases']=0
        with self.assertRaises(ValueError):validate_suffix(s,p)

    def test_synthetic_no_real_weights_or_downloads(self):
        p=plan();self.assertFalse(p['real_weights_retained']);self.assertFalse(p['raw_weights_persisted'])
        self.assertEqual(p['revision'],'e26cdcd7368f20a8d5eb5926e07242ac69844819')


if __name__=='__main__':unittest.main()
