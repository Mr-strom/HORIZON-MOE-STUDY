"""Offline approval-plan regression. No native evaluation, networking or model reads."""
import copy
import json
import unittest
from plan_v1_9_5_layer import ROOT,load
from prefix_v1_9_5b_plan import preflight as prefix_plan
from plan_v1_9_5c_layer import build,preflight,BODY_CAP,CEILING


class Tests(unittest.TestCase):
    def setUp(self):
        b=ROOT/'artifacts/v1_9_5b/gate-a-live'
        self.args=[load(),prefix_plan(),json.loads((b/'native.stdout.json').read_text()),
                   json.loads((b/'gate-b-proposal.json').read_text()),json.loads((b/'result.json').read_text())]
    def reject(self,mutate):
        args=copy.deepcopy(self.args);mutate(args)
        with self.assertRaises(ValueError):build(*args)
    def test_exact_fresh_total_and_memory(self):
        p=preflight();self.assertEqual(len(p['ranges']),34);self.assertEqual(p['prefix_bytes'],11076736)
        self.assertEqual(p['expert_bytes'],32636928);self.assertEqual(p['body_cap'],BODY_CAP)
        self.assertEqual(sum(p['memory'].values()),373166592);self.assertLess(p['component_plan'],CEILING)
    def test_exact_identity_inventory_and_no_overlap(self):
        p=preflight();a=[s for s in p['ranges']if s['kind']=='expert']
        self.assertEqual(len({(s['layer'],s['expert'],s['projection'])for s in a}),24)
        self.assertTrue(all(s['start']%32==0 and s['bytes']%s['block_bytes']==0 for s in a))
        spans=sorted((s['start'],s['end'])for s in p['ranges']);self.assertTrue(all(b<c for (a,b),(c,d)in zip(spans,spans[1:])))
    def test_prefix_hashes_all_rechecked(self):
        p=preflight();self.assertTrue(all(len(s['expected_sha256'])==64 for s in p['ranges'][:10]))
        self.assertTrue(all(s['expected_sha256']is None for s in p['ranges'][10:]))
    def test_changed_native_route_order(self):self.reject(lambda a:a[2]['expert_ids'].reverse())
    def test_changed_gate_bits(self):self.reject(lambda a:a[2]['gate_weight_bits'].__setitem__(0,0))
    def test_wrong_checkpoint_revision(self):self.reject(lambda a:a[0].__setitem__('revision','main'))
    def test_wrong_url(self):self.reject(lambda a:a[1].__setitem__('url','https://example.invalid/weights'))
    def test_changed_prefix_range(self):self.reject(lambda a:a[1]['ranges'][0].__setitem__('start',0))
    def test_wrong_token_or_position(self):
        self.reject(lambda a:a[1].__setitem__('token',0))
        self.reject(lambda a:a[1].__setitem__('position',1))
    def test_wrong_prefix_tensor_type(self):self.reject(lambda a:a[1]['ranges'][1].__setitem__('type',14))
    def test_wrong_quantization_type(self):
        self.reject(lambda a:next(t for t in a[0]['tensors']if t['name']=='blk.0.ffn_down_exps.weight').__setitem__('type',12))
    def test_wrong_stride_or_expert_axis(self):
        self.reject(lambda a:next(t for t in a[0]['tensors']if t['name']=='blk.0.ffn_up_exps.weight').__setitem__('strides',[144,1152,1,64]))
    def test_integer_overflow(self):
        self.reject(lambda a:next(t for t in a[0]['tensors']if t['name']=='blk.0.ffn_gate_exps.weight').__setitem__('relative_offset',2**64-1))
    def test_missing_projection(self):
        self.reject(lambda a:a[0]['tensors'].__setitem__(slice(None),[t for t in a[0]['tensors']if t['name']!='blk.0.ffn_up_exps.weight']))
    def test_duplicate_tensor(self):self.reject(lambda a:a[0]['tensors'].append(copy.deepcopy(a[0]['tensors'][0])))
    def test_prior_proposal_mismatch(self):self.reject(lambda a:a[3]['ranges'][0].__setitem__('expert',13))
    def test_prior_proposal_missing_or_duplicate(self):
        self.reject(lambda a:a[3]['ranges'].pop())
        self.reject(lambda a:a[3]['ranges'].__setitem__(1,copy.deepcopy(a[3]['ranges'][0])))
    def test_gate_a_not_real_or_not_exact(self):
        self.reject(lambda a:a[2].__setitem__('synthetic_weights',True))
        self.reject(lambda a:a[2].__setitem__('max_abs',0.01))
    def test_retained_source_not_assumed(self):
        self.reject(lambda a:a[4].__setitem__('raw_weights_persisted',True))
        p=preflight();self.assertFalse(p['raw_gate_a_weights_available']);self.assertEqual(p['approval_status'],'NOT APPROVED')
        self.assertFalse(p['combined_layer_binary_compiled']);self.assertEqual(p['new_network_requests'],0)


if __name__=='__main__':unittest.main()
