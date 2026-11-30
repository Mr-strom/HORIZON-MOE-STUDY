"""Offline two-token approval plan. Reads verified JSON metadata only, never checkpoints."""
import json
from pathlib import Path
from prepare_v1_9_5d import ROOT, OUT, digest
from plan_v1_9_5_layer import descriptor, add, mul

REV='e26cdcd7368f20a8d5eb5926e07242ac69844819'
META_SHA='e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8'


def plan():
    path=ROOT/'artifacts/v1_8_3-real-metadata-recovery/descriptors.json'
    if path.stat().st_size>2*1048576 or digest(path)!=META_SHA:raise ValueError('Verified metadata identity')
    m=json.loads(path.read_text()); old=json.loads((ROOT/'artifacts/v1_9_5c/gate-b-plan.json').read_text())
    if m['revision']!=REV or old['revision']!=REV or m['file']!=old['url'].rsplit('/',1)[-1]:raise ValueError('Pinned checkpoint mismatch')
    tokens=m['metadata']['tokenizer.ggml.tokens']['value']['count']
    tensors={t['name']:t for t in m['tensors']}
    row=descriptor(tensors['token_embd.weight'],m)
    if row['dims']!=[2048,50304] or row['type']!=12 or row['strides'][1]!=1152:raise ValueError('Embedding row geometry')
    prefix=[dict(s)for s in old['ranges'][:9]]
    for token in (50279,50280):
        if not 0<=token<tokens:raise ValueError('Vocabulary ID out of bounds')
        start=add(row['absolute_offset'],mul(token,row['strides'][1]));n=row['strides'][1]
        if start%32 or n%144 or add(start,n)>m['file_bytes']:raise ValueError('Row bounds/alignment')
        prefix.append({'index':len(prefix),'tensor':'token_embd.weight','token_id':token,
                       'type':12,'type_name':'Q4_K','dims':[2048,1],'strides':[144,1152,1152,1152],
                       'start':start,'end':add(start,n)-1,'bytes':n,'block_values':256,'block_bytes':144,
                       'expected_sha256':old['ranges'][9]['expected_sha256']if token==50279 else None})
    total=sum(s['bytes']for s in prefix)
    assert total==11077888 and len(prefix)==11
    components={'parent_quarantine':total,'framed_handoff':total+512,'child_quarantine':total,
                'native_weight_backing':total+4096,'two_KV_owners':4194304,
                'graph_metadata':8*1048576,'opaque_workspace':8*1048576,
                'captures':8*1048576,'transport_chunk':262144,'metadata':1048576,
                'safety_reserve':32*1048576}
    component=sum(components.values());assert component<128*1048576
    sizes=[]
    for role in ('gate','up','down'):
        t=descriptor(tensors[f'blk.0.ffn_{role}_exps.weight'],m)
        if t['dims']!=([1024,2048,64]if role=='down'else[2048,1024,64]):raise ValueError('Expert axis')
        sizes.append(t['strides'][2])
    expert_bytes=sum(sizes);assert expert_bytes==4079616
    return {'status':'PROPOSAL ONLY; no network authorized','revision':REV,'url':old['url'],
            'file_bytes':m['file_bytes'],'metadata_sha256':META_SHA,'token_ids':[50279,50280],
            'token_identity':'numeric vocabulary entries; literal token strings were not retained and are unknown',
            'positions':[0,1],'sequence':0,'vocabulary_count':tokens,'ranges':prefix,
            'gate_a_body_cap':total,'gate_a_logical_requests':11,'gate_a_max_http_requests':44,
            'gate_a_transfer_seconds':120,'socket_seconds':10,'max_redirects_each':3,
            'redirect_hosts':['huggingface.co','cas-bridge.xethub.hf.co','cdn-lfs.huggingface.co',
                              'cdn-lfs-us-1.huggingface.co','cdn-lfs.hf.co','us.aws.cdn.hf.co'],
            'minimum_available_ram':3*1024*1048576,'stop_available_ram':1536*1048576,
            'gate_a_components':components,'gate_a_component_plan':component,'gate_a_proposed_ceiling':128*1048576,
            'gate_a_expected_experts':None,'real_weights_retained':False,
            'gate_b':'Separate future approval after real attention identifies routes for both tokens; no synthetic IDs reused',
            'bytes_per_expert':expert_bytes,'gate_b_union_experts_bounds':[8,16],
            'gate_b_projection_bytes_bounds':[8*expert_bytes,16*expert_bytes],
            'gate_b_projection_requests_bounds':[24,48],
            'gate_b_exact_ranges':None,'gate_b_component_ceiling':None,
            'gate_b_fresh_prefix_if_discarded':total,
            'gate_b_transfer_bounds_if_prefix_discarded':[total+8*expert_bytes,total+16*expert_bytes],
            'gate_b_authorized':False,'no_retries':True,'raw_weights_persisted':False,
            'journal':'artifacts/v1_9_5d/gate-a-live/journal.jsonl (not created; future fsynced reservation journal)',
            'required_pre_read_gate':'Compile/test two-row real-quarantine adapter against these exact descriptors and synthetic wire; freeze hashes, approval digest and bounds before any request',
            'integrity_assurance':'Pinned HTTPS/ranges/local SHA consistency only; independent checkpoint authenticity unproven'}


if __name__=='__main__':
    p=plan();(OUT/'real-weight-proposal.json').write_text(json.dumps(p,indent=2));print(json.dumps({k:v for k,v in p.items()if k not in('ranges','gate_a_components')},indent=2))
