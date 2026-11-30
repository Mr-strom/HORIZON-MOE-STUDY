"""Metadata-only future Gate B proposal, callable only with actual validated route reports."""
import json
from plan_v1_9_5e import ROOT,REV,CAP
from plan_v1_9_5_layer import descriptor,add,mul

def build(summary):
    if summary['native_summary']['synthetic_weights']is not False:raise ValueError('Synthetic IDs must not choose learned ranges')
    routes=summary['original_ids'];weights=summary['gate_bits']
    if len(routes)!=2 or len(weights)!=2:raise ValueError('Two actual token routes required')
    for ids in routes:
        if len(ids)!=8 or len(set(ids))!=8 or any(type(i)is not int or not 0<=i<64 for i in ids):raise ValueError('Invalid original route')
    union=sorted(set(routes[0]+routes[1]));overlap=sorted(set(routes[0])&set(routes[1]))
    m=json.loads((ROOT/'artifacts/v1_8_3-real-metadata-recovery/descriptors.json').read_text())
    tensors={t['name']:t for t in m['tensors']};ranges=[]
    for expert in union:
        for role in('gate','up','down'):
            name=f'blk.0.ffn_{role}_exps.weight';t=descriptor(tensors[name],m)
            kind=14 if role=='down'else 12;dims=[1024,2048,64]if role=='down'else[2048,1024,64]
            if t['type']!=kind or t['dims']!=dims:raise ValueError('Unsupported learned expert descriptor')
            n=t['strides'][2];start=add(t['absolute_offset'],mul(expert,n));end=add(start,n)
            if start%32 or n%t['block_bytes']or end>m['file_bytes']or end>add(t['absolute_offset'],t['bytes']):raise ValueError('Expert range bounds')
            ranges.append({'layer':0,'expert':expert,'projection':role,'tensor':name,'type':kind,'type_name':t['type_name'],
                'dims':dims[:2],'stack_dims':dims,'strides':t['strides'],'start':start,'end':end-1,'bytes':n,
                'block_values':t['block_values'],'block_bytes':t['block_bytes'],'alignment':32})
    expertbytes=sum(s['bytes']for s in ranges);total=add(CAP,expertbytes)
    components={'four_source_handoff_envelopes':mul(4,total),'one_active_eight_expert_cache':32636928,
                'one_sequential_suffix_arena':64*1048576,'prefix_graph_metadata':8*1048576,
                'two_KV_owners':4*1048576,'opaque_workspace':8*1048576,'captures':12*1048576,
                'provider_metadata':4*1048576,'safety_reserve':32*1048576}
    planned=sum(components.values());ceiling=max(384*1048576,((planned+64*1048576-1)//(64*1048576))*(64*1048576))
    return {'status':'FUTURE PROPOSAL ONLY; Gate B not authorized','revision':REV,
            'original_ordered_ids':routes,'gate_bits':weights,'union_ids':union,'common_ids':overlap,
            'distinct_experts':len(union),'ranges':ranges,'projection_requests':len(ranges),'expert_bytes':expertbytes,
            'fresh_prefix_bytes_required':CAP,'total_new_body_cap_proposed':total,'total_logical_requests':11+len(ranges),
            'components':components,'component_plan':planned,'proposed_component_ceiling':ceiling,
            'requires_increased_ceiling_approval':ceiling>384*1048576,'Gate_A_raw_weights_available_after_exit':False,
            'potential_shared_expert_payload':len(overlap)*4079616,
            'reuse_status':'potential only; current per-token source/provider reconstructs, requires stable union identities before cross-token cache reuse',
            'lifetime_rule':'complete CPU fence then release prior leases before eviction; preserve native selection/order and reload exact misses',
            'software_gate':'learned dynamic FFN mode, checked shared-union mapping, complete two-token prefix/FFN orchestration, memory/cancel tests required before any Gate B read'}
