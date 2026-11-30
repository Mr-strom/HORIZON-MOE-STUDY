"""Gate B descriptor/allocation proposal only; no model/network access."""
import hashlib
import json
from real_router_plan import ROOT,URL,LENGTH,preflight,selected_ranges

EXPERT_BYTES=32636928
TRANSFER_BYTES=LENGTH+EXPERT_BYTES
SHARD_BYTES=8159232
CEILING=256*1048576
PLAN=4*TRANSFER_BYTES+EXPERT_BYTES+64*1048576+4*1048576+2*1048576+1048576+16*1048576
GATE_A_SHA="b7607b07b18122a7badf26a4f49cee24cf6df282dba95b5a2c3bfeef83c87cac"
IDS=[16,41,9,20,61,38,5,35]
TRACE_SHA="e91286a403737a13338adc40455fb66deea18ba8ae2838c2f7d9006a1d32e9ce"


def preflight_b():
    preflight()
    path=ROOT/"artifacts/v1_9_4/gate-a/router.json"
    raw=path.read_bytes()
    if len(raw)>65536 or hashlib.sha256(raw).hexdigest()!=TRACE_SHA:raise ValueError("Gate A report bound/identity")
    r=json.loads(raw)
    if (r['source_sha256']!=GATE_A_SHA or r['expert_ids']!=IDS or not r['primary_reference_bit_exact']
            or r['expert_ffns_executed']!=0 or len(r['gate_weight_bits'])!=8):
        raise ValueError("Approved Gate A route identity")
    ranges=[{'layer':0,'expert':None,'projection':'router','tensor':'blk.0.ffn_gate_inp.weight',
             'type':0,'dims':[2048,64],'strides':[4,8192,LENGTH,LENGTH],
             'start':340392480,'end':340916767,'bytes':LENGTH,'expected_sha256':GATE_A_SHA}]+selected_ranges(IDS)
    if (len(ranges)!=25 or sum(x['bytes'] for x in ranges)!=TRANSFER_BYTES or PLAN>CEILING
            or SHARD_BYTES*4!=EXPERT_BYTES or SHARD_BYTES>8*1048576):
        raise ValueError("Gate B checked totals")
    return {'url':URL,'revision':r.get('checkpoint_revision','e26cdcd7368f20a8d5eb5926e07242ac69844819'),
            'gate_a_trace_sha256':hashlib.sha256(raw).hexdigest(),'expected_ids':IDS,
            'expected_gate_weight_bits':r['gate_weight_bits'],'expected_logit_bits':r['logit_bits'],
            'ranges':ranges,'new_body_cap':TRANSFER_BYTES,'new_logical_gets':25,'http_request_cap':100,
            'named_component_plan':PLAN,'named_component_ceiling':CEILING,
            'expert_payload':EXPERT_BYTES,'cache_shards':4,'per_shard_payload':SHARD_BYTES,
            'fragments_per_expert':128,'total_leases':1024,'descriptors_per_shard':256,
            'global_max_outstanding':2,'cache_workers':4,'native_cpu_threads':1,
            'approval':'NOT APPROVED; no Gate B requests',
            'router_reread_reason':'Gate A raw bytes intentionally not retained; recompute real router in combined run'}


if __name__=='__main__':
    print(json.dumps(preflight_b(),indent=2))
