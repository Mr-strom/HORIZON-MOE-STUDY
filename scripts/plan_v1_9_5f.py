"""Offline exact41-range Gate B; no checkpoint reads or network."""
import json,hashlib
from plan_v1_9_5e import ROOT,REV,URL,CAP as PREFIX_BYTES,plan as prefix_plan,digest
from plan_v1_9_5_layer import descriptor,add,mul
OUT=ROOT/'artifacts/v1_9_5f'
BODY=51874048
PLAN=378545152
CEILING=384*1048576
IDS=[[41,13,6,53,31,18,39,47],[13,18,41,53,32,63,6,31]]

def scope(p):return hashlib.sha256(json.dumps(p,sort_keys=True,separators=(',',':')).encode()).hexdigest()

def plan():
    prefix=prefix_plan();e=json.loads((ROOT/'artifacts/v1_9_5e/gate-a-live/result.json').read_text(encoding='utf-8'))
    prior=json.loads((ROOT/'artifacts/v1_9_5e/gate-a-live/gate-b-proposal.json').read_text(encoding='utf-8'))
    if e['original_ids']!=IDS or e['raw_weights_persisted']is not False or e['Gate_B_executed']is not False:raise ValueError('Actual E route/ownership')
    if digest(ROOT/'artifacts/v1_9_5e/gate-a-live/native.jsonl')!=e['native_report_sha256']:raise ValueError('E native provenance')
    m=json.loads((ROOT/'artifacts/v1_8_3-real-metadata-recovery/descriptors.json').read_text(encoding='utf-8'))
    if m['revision']!=REV:raise ValueError('Checkpoint revision')
    ts={t['name']:t for t in m['tensors']};ranges=[]
    for i,s in enumerate(prefix['ranges']):ranges.append({**s,'kind':'prefix','expected_sha256':e['source_sha256'][i]})
    union=sorted(set(IDS[0]+IDS[1]));seen=set()
    for expert in union:
        for role in('gate','up','down'):
            name=f'blk.0.ffn_{role}_exps.weight';t=descriptor(ts[name],m)
            dims=[1024,2048,64]if role=='down'else[2048,1024,64];kind=14 if role=='down'else 12
            if t['dims']!=dims or t['type']!=kind:raise ValueError('Real projection layout')
            row=mul(dims[0]//t['block_values'],t['block_bytes']);n=mul(row,dims[1]);start=add(t['absolute_offset'],mul(expert,n));end=add(start,n)
            if n!=t['strides'][2]or start%32 or n%t['block_bytes']or end>add(t['absolute_offset'],t['bytes'])or end>m['file_bytes']:raise ValueError('Projection bounds/stride/block')
            key=(0,expert,role)
            if key in seen:raise ValueError('Duplicate source identity')
            seen.add(key);ranges.append({'index':len(ranges),'kind':'expert','layer':0,'expert':expert,'projection':role,
                'tensor':name,'type':kind,'type_name':t['type_name'],'dims':dims[:2],'stack_dims':dims,
                'stack_strides':t['strides'],'strides':[t['block_bytes'],row,n,n],'relative_tensor_offset':t['relative_offset'],
                'relative_expert_offset':mul(expert,n),'start':start,'end':end-1,'bytes':n,
                'block_values':t['block_values'],'block_bytes':t['block_bytes'],'alignment':32,'expected_sha256':None,'url':URL})
    if len(ranges)!=41 or sum(r['bytes']for r in ranges)!=BODY:raise ValueError('Exact shared transfer budget')
    for a,b in zip(ranges[11:],prior['ranges']):
        if any(a[k]!=b[k]for k in('layer','expert','projection','tensor','type','dims','start','end','bytes')):raise ValueError('E proposal cross-check')
    ordered=sorted(ranges,key=lambda r:r['start'])
    if any(a['end']>=b['start']for a,b in zip(ordered,ordered[1:])):raise ValueError('Overlapping source ranges')
    components={'four_source_handoff_envelopes':mul(4,BODY),'one_active_eight_expert_cache':32636928,
        'one_sequential_suffix_arena':64*1048576,'prefix_graph_metadata':8*1048576,'two_KV_owners':4*1048576,
        'opaque_workspace':8*1048576,'captures':12*1048576,'provider_metadata':4*1048576,'safety_reserve':32*1048576}
    if sum(components.values())!=PLAN or PLAN>CEILING:raise ValueError('384MiB component gate')
    return {'milestone':'V1.9.5F Gate B','revision':REV,'source_pin':prefix['source_pin'],'url':URL,'file_bytes':m['file_bytes'],
        'metadata_sha256':prefix['metadata_sha256'],'token_ids':[50279,50280],'vocabulary_count':prefix['vocabulary_count'],'positions':[0,1],'sequence':0,
        'expected_ids':IDS,'expected_gate_bits':e['gate_bits'],'expected_E_report_sha256':e['native_report_sha256'],
        'union_ids':union,'ranges':ranges,'body_cap':BODY,'prefix_bytes':PREFIX_BYTES,'expert_bytes':40796160,
        'logical_requests':41,'max_http_requests':82,'max_redirects_each':1,'redirect_hosts':prefix['redirect_hosts'],
        'redirect_explanation':'41fixed range GET chains; pinned resolve URLs previously needed one302 each. Up to82HTTP messages requires explicit approval; no extra weight range.',
        'transfer_seconds':300,'socket_seconds':10,'no_retries':True,'components':components,'component_plan':PLAN,
        'component_ceiling':CEILING,'headroom':CEILING-PLAN,'minimum_available':3*1024*1048576,'stop_available':1536*1048576,
        'child_timeout_seconds':30,'reports_cap':8*1048576,'raw_weights_persisted':False,'source_authentication':'pinned HTTPS/local consistency; independent authenticity unproven',
        'cache_policy':'unchanged four bounded per-token shards; deduplicated source retrieval only; shared experts execute for each original token',
        'previous_weights_available':False,'approval_required':True}

if __name__=='__main__':
    p=plan();OUT.mkdir(exist_ok=True);(OUT/'gate-b-plan.json').write_text(json.dumps(p,indent=2),encoding='utf-8');print(json.dumps({'scope_sha256':scope(p),'ranges':p['ranges'],'body_cap':BODY,'component_plan':PLAN,'ceiling':CEILING},indent=2))
