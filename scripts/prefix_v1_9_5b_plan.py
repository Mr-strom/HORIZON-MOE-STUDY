"""Fixed, metadata-only Gate A whitelist. No network or checkpoint file reads."""
import json
from plan_v1_9_5_layer import ROOT, REV, PIN, SHA, URL, load, plan

BODY_BYTES=11076736
CEILING=96*1048576
EXPECTED=[(146618912,8192),(148986400,2359296),(144251424,2359296),
          (151353888,3440640),(151345696,8192),(146610720,8192),
          (146627104,2359296),(340916768,8192),(340392480,524288),(144222624,1152)]


def preflight():
    p=plan(load())
    result=[]
    for i,t in enumerate(p['nonexpert_tensors']+[p['embedding_row']]):
        start,size=EXPECTED[i]
        if (t['absolute_offset'],t['bytes'],t['inclusive_end'])!=(start,size,start+size-1):raise ValueError('Fixed Gate A range mismatch')
        result.append({'index':i,'tensor':t.get('name',t.get('tensor')),'type':t['type'],
                       'dims':t['dims'],'start':start,'end':start+size-1,'bytes':size,
                       'strides':t.get('strides', [144,1152,1152,1152]),'alignment':32,
                       'owner':'parent quarantine -> fixed child quarantine -> native CPU buffer',
                       'expected_sha256':'b7607b07b18122a7badf26a4f49cee24cf6df282dba95b5a2c3bfeef83c87cac' if i==8 else None})
    if len(result)!=10 or sum(r['bytes']for r in result)!=BODY_BYTES or p['gate_a']['component_plan']!=94638592:raise ValueError('Fixed transfer/memory total')
    if p['embedding_row']['original_token_id']!=50279:raise ValueError('Original token identity')
    return {'revision':REV,'source_pin':PIN,'url':URL,'snapshot_sha256':SHA,'ranges':result,
            'body_cap':BODY_BYTES,'http_request_cap':40,'logical_requests':10,'deadline_seconds':120,
            'socket_seconds':10,'component_plan':94638592,'component_ceiling':CEILING,
            'memory':p['gate_a']['memory'],'approval_status':'NOT APPROVED',
            'selected_expert_ids':None,'expert_ranges':None,'token':50279,'position':0,
            'file_bytes':4213512736,'weight_authenticity':'independent source authentication UNPROVEN'}


if __name__=='__main__':
    out=ROOT/'artifacts/v1_9_5b';out.mkdir(exist_ok=True)
    p=preflight();(out/'gate-a-plan.json').write_text(json.dumps(p,indent=2))
    print(json.dumps(p,indent=2))
