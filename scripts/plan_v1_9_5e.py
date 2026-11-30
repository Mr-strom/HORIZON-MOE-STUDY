"""Independently recompute the eleven prefix descriptors from verified local metadata."""
import hashlib
import json
from pathlib import Path
from plan_v1_9_5_layer import descriptor, add, mul
from prepare_v1_9_5d import ROOT, PIN, digest

OUT=ROOT/'artifacts/v1_9_5e'
REV='e26cdcd7368f20a8d5eb5926e07242ac69844819'
META_SHA='e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8'
URL=f'https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/{REV}/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf'
CAP=11077888
CEILING=128*1048576
HOSTS=['huggingface.co','cas-bridge.xethub.hf.co','cdn-lfs.huggingface.co','cdn-lfs-us-1.huggingface.co','cdn-lfs.hf.co','us.aws.cdn.hf.co']


def scope(p):return hashlib.sha256(json.dumps(p,sort_keys=True,separators=(',',':')).encode()).hexdigest()


def plan():
    path=ROOT/'artifacts/v1_8_3-real-metadata-recovery/descriptors.json'
    if path.stat().st_size>2*1048576 or digest(path)!=META_SHA:raise ValueError('Metadata provenance')
    m=json.loads(path.read_text());prior=json.loads((ROOT/'artifacts/v1_9_5d/real-weight-proposal.json').read_text())
    if m['revision']!=REV or prior['revision']!=REV or prior['url']!=URL:raise ValueError('Pinned checkpoint identity')
    tensors={t['name']:t for t in m['tensors']}
    if len(tensors)!=195 or m['file_bytes']!=4213512736 or m['metadata']['tokenizer.ggml.tokens']['value']['count']!=50304:raise ValueError('Checkpoint inventory')
    ranges=[]
    names=['attn_norm','attn_q','attn_k','attn_v','attn_q_norm','attn_k_norm','attn_output','ffn_norm','ffn_gate_inp']
    for i,name in enumerate(names):
        d=descriptor(tensors[f'blk.0.{name}.weight'],m)
        kind=14 if name=='attn_v'else 12 if name in('attn_q','attn_k','attn_output')else 0
        dims=[2048,64]if name=='ffn_gate_inp'else[2048,2048]if kind in(12,14)else[2048]
        if d['type']!=kind or d['dims']!=dims:raise ValueError('Model-specific tensor shape/type')
        ranges.append({'index':i,'tensor':f'blk.0.{name}.weight','type':kind,'type_name':d['type_name'],'dims':dims,
                       'strides':d['strides'],'start':d['absolute_offset'],'end':d['inclusive_end'],'bytes':d['bytes'],
                       'relative_tensor_offset':d['relative_offset'],'block_values':d['block_values'],
                       'block_bytes':d['block_bytes'],'alignment':32})
    emb=descriptor(tensors['token_embd.weight'],m)
    if emb['dims']!=[2048,50304]or emb['type']!=12 or emb['strides'][1]!=1152:raise ValueError('Embedding layout')
    for token in(50279,50280):
        start=add(emb['absolute_offset'],mul(token,1152));end=add(start,1152)
        if end>add(emb['absolute_offset'],emb['bytes']):raise ValueError('Embedding bounds')
        ranges.append({'index':len(ranges),'tensor':'token_embd.weight','token_id':token,'type':12,'type_name':'Q4_K',
                       'dims':[2048,1],'strides':[144,1152,1152,1152],'start':start,'end':end-1,'bytes':1152,
                       'block_values':256,'block_bytes':144,'alignment':32})
    for a,b in zip(ranges,prior['ranges']):
        if any(a[k]!=b[k]for k in('start','end','bytes','type','dims')):raise ValueError('D proposal disagrees with independent metadata arithmetic')
        a['expected_sha256']=b.get('expected_sha256');a['url']=URL
        a['ownership']='parent bounded quarantine -> framed pipe -> immutable child source -> shared native CPU backing; rows map original token IDs to slots0/1'
        if a['start']%32 or a['bytes']%a['block_bytes']or a['end']>=m['file_bytes']:raise ValueError('Alignment/file bounds')
    ordered=sorted(ranges,key=lambda r:r['start'])
    if any(a['end']>=b['start']for a,b in zip(ordered,ordered[1:])):raise ValueError('Overlapping regions')
    if len(ranges)!=11 or sum(r['bytes']for r in ranges)!=CAP:raise ValueError('Cumulative cap')
    components={'parent_quarantine':CAP,'parent_framed_wire':CAP+456,'child_quarantine':CAP,
                'native_weight_and_embedding_backings':11076736+4096+2304+4096,
                'router_arena':1048576,'weight_and_row_metadata':1048576+65536,
                'two_native_F16_KV_owners':4194304,'graph_scheduler_allowance':8*1048576,
                'opaque_CPU_workspace_allowance':8*1048576,'captures_and_serialization':12*1048576,
                'transport_chunk':262144,'safety_reserve':32*1048576}
    component=sum(components.values())
    if component>CEILING:raise ValueError('128MiB allocation gate')
    return {'milestone':'V1.9.5E Gate A','source_pin':PIN,'revision':REV,'url':URL,'metadata_sha256':META_SHA,
            'file_bytes':m['file_bytes'],'token_ids':[50279,50280],'vocabulary_count':50304,
            'literal_token_strings':'unknown; not retained in verified metadata','positions':[0,1],'sequence':0,
            'ranges':ranges,'body_cap':CAP,'logical_requests':11,'max_http_requests':44,'redirect_hosts':HOSTS,
            'max_redirects_each':3,'transfer_seconds':120,'socket_seconds':10,'no_retries':True,
            'components':components,'component_plan':component,'component_ceiling':CEILING,
            'minimum_available':3*1024*1048576,'stop_available':1536*1048576,'child_timeout_seconds':30,
            'reports_cap':8*1048576,'raw_weight_persistence':False,'independent_weight_authenticity':'UNPROVEN',
            'gate_b_authorized':False,'selected_experts':None}


if __name__=='__main__':
    p=plan();OUT.mkdir(exist_ok=True);(OUT/'gate-a-plan.json').write_text(json.dumps(p,indent=2))
    print(json.dumps({'scope_sha256':scope(p),'body_cap':p['body_cap'],'component_plan':p['component_plan'],'ceiling':CEILING,'ranges':p['ranges']},indent=2))
