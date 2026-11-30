"""Offline Gate B approval preflight. Never opens weights, starts native code or networks."""
import hashlib
import json
from pathlib import Path
from prefix_v1_9_5b_plan import preflight as prefix_plan
from plan_v1_9_5_layer import ROOT, PIN, REV, SHA, URL, load, descriptor, add, mul, plan as layer_plan

OUT=ROOT/'artifacts/v1_9_5c'
IDS=[41,13,6,53,31,18,39,47]
GATES=[1032469606,1032251096,1028753174,1027427132,1025627387,1025145901,1023460949,1022140218]
REPORT_SHA='315a9308fb6e6a8a2174d1acd2143107b4ffa762a18ee42eda2cc0d2b4d2c1d7'
BODY_CAP=43713664
CEILING=384*1048576


def digest(p):
    h=hashlib.sha256()
    with p.open('rb')as f:
        for block in iter(lambda:f.read(65536),b''):h.update(block)
    return h.hexdigest()


def bounded_json(p,maximum):
    if not 0<p.stat().st_size<=maximum:raise ValueError('Local metadata/receipt size bound')
    return json.loads(p.read_text(encoding='utf-8'))


def build(m,prefix,report,proposal,result):
    checked=layer_plan(m)
    if (m['revision']!=REV or prefix['revision']!=REV or prefix['url']!=URL
            or prefix['snapshot_sha256']!=SHA or report['synthetic_weights']is not False):raise ValueError('Pinned learned provenance')
    if prefix['body_cap']!=checked['gate_a']['preferred_embedding_case_bytes'] or len(prefix['ranges'])!=10:raise ValueError('Fixed fresh prefix')
    if prefix['token']!=50279 or prefix['position']!=0 or prefix['file_bytes']!=m['file_bytes']:raise ValueError('Original token/position/file identity')
    expected=checked['nonexpert_tensors']+[checked['embedding_row']]
    for a,b in zip(prefix['ranges'],expected):
        if (a['start']!=b['absolute_offset']or a['end']!=b['inclusive_end']or a['bytes']!=b['bytes']
                or a['type']!=b['type']or a['dims']!=b['dims']):raise ValueError('Exact prefix descriptor')
    if report['expert_ids']!=IDS or report['gate_weight_bits']!=GATES or proposal['selected_original_ids']!=IDS:raise ValueError('Original route/order/bits')
    if (report['stage_comparisons'],report['finite_values'],report['max_abs'],report['max_relative'],report['rmse'])!=(19,34953,0,0,0):raise ValueError('Gate A parity evidence')
    if result['native_report_sha256']!=REPORT_SHA or result['raw_weights_persisted']is not False:raise ValueError('Gate A integrity/ownership receipt')
    if report['source_sha256']!=result['source_sha256'] or len(result['source_sha256'])!=10:raise ValueError('Prefix hash inventory')
    # General descriptor validation checks actual per-tensor type/strides/lengths,
    # followed by the supported layer-0 layout. Do not sum assumed expert constants.
    tensors={t['name']:t for t in m['tensors']}
    if len(tensors)!=len(m['tensors']):raise ValueError('Duplicate tensors')
    ranges=[]
    for i,s in enumerate(prefix['ranges']):
        ranges.append({**s,'kind':'prefix','type_name':{0:'F32',12:'Q4_K',14:'Q6_K'}.get(s['type'],s['type']),
                       'expected_sha256':result['source_sha256'][i]})
    expert=[];seen=set()
    for order,e in enumerate(IDS):
        for role in ('gate','up','down'):
            name=f'blk.0.ffn_{role}_exps.weight'
            if name not in tensors:raise ValueError('Missing projection')
            t=descriptor(tensors[name],m);kind=14 if role=='down'else 12
            dims=[1024,2048,64]if role=='down'else[2048,1024,64]
            if t['type']!=kind or t['dims']!=dims:raise ValueError('Unsupported expert layout')
            row=mul(dims[0]//t['block_values'],t['block_bytes']);n=mul(row,dims[1])
            if n!=t['strides'][2] or t['bytes']!=mul(n,dims[2]):raise ValueError('Expert axis/byte length')
            start=add(t['absolute_offset'],mul(e,n));end=add(start,n)
            if start%32 or n%t['block_bytes']or end>add(t['absolute_offset'],t['bytes'])or end>m['file_bytes']:raise ValueError('Block/file bounds')
            key=(0,e,role)
            if key in seen:raise ValueError('Duplicate projection identity')
            seen.add(key)
            expert.append({'index':len(ranges)+len(expert),'kind':'expert','order':order,'layer':0,'expert':e,'projection':role,
                'tensor':name,'type':kind,'type_name':t['type_name'],'dims':dims[:2],
                'stack_dims':dims,'stack_strides':t['strides'],'selected_strides':[t['block_bytes'],row,n,n],
                'relative_tensor_offset':t['relative_offset'],'relative_expert_offset':mul(e,n),
                'start':start,'end':end-1,'bytes':n,'block_values':t['block_values'],'block_bytes':t['block_bytes'],
                'alignment':32,'expected_sha256':None})
    if len(expert)!=24:raise ValueError('Exactly24 projections')
    # Cross-check the older published proposal, not use it to derive new addresses.
    prior=proposal['ranges']
    if len(prior)!=24:raise ValueError('Missing/duplicate prior projection')
    for a,b in zip(expert,prior):
        if any(a[k]!=b[k]for k in ('layer','expert','projection','tensor','type','start','end','bytes','order')):raise ValueError('Prior proposal mismatch')
    ranges+=expert
    last=0
    for s in sorted(ranges,key=lambda s:s['start']):
        if s['start']<last:raise ValueError('Overlapping requested ranges')
        last=s['end']+1
    total=0
    for s in ranges:total=add(total,s['bytes'])
    if len(ranges)!=34 or total!=BODY_CAP:raise ValueError('Fresh cumulative budget')
    memory={'four_source_handoff_copies':mul(4,total),'cache_including_pending':sum(s['bytes']for s in expert),
            'one_sequential_native_arena':96*1048576,'graph_metadata':8*1048576,'kv':2*1048576,
            'workspace':8*1048576,'captures':8*1048576,'provider_metadata':4*1048576,'reserve':32*1048576}
    component=sum(memory.values())
    if component!=373166592 or component>CEILING:raise ValueError('Memory ceiling')
    return {'status':'READY FOR CONTINGENT APPROVAL; combined executable preflight required before retrieval',
        'source_pin':PIN,'revision':REV,'url':prefix['url'],'file_bytes':m['file_bytes'],'metadata_sha256':SHA,
        'token':50279,'position':0,'sequence':0,'kv_capacity':256,'kv_type':'F16',
        'expected_ids':IDS,'expected_gate_bits':GATES,'gate_a_report_sha256':REPORT_SHA,
        'ranges':ranges,'prefix_bytes':sum(s['bytes']for s in ranges if s['kind']=='prefix'),
        'expert_bytes':sum(s['bytes']for s in expert),'body_cap':total,'logical_requests':34,'http_request_cap':136,
        'deadline_seconds':300,'socket_seconds':10,'child_timeout_seconds':30,'cpu_threads':1,
        'memory':memory,'component_plan':component,'component_ceiling':CEILING,
        'cache_shards':4,'payload_per_shard':8159232,'fragment_leases':1024,'max_outstanding':2,
        'approval_status':'NOT APPROVED','new_network_requests':0,'new_weight_bytes':0,
        'raw_gate_a_weights_available':False,'combined_layer_binary_compiled':False,
        'mandatory_before_any_read':['compile isolated activation/residual-aware native provider without changing prior binaries',
            'actual-dimension synthetic complete-layer stage parity and native residual',
            'source, software, bound, cancellation, stale-generation and lease/completion tests',
            'at least3GiBavailable RAM; exact approval and exclusive durable transfer journal'],
        'mandatory_before_expert_reads':'fresh10prefix hashes plus every Gate A stage/input/router bit must reproduce before range11',
        'integrity_limit':'pinned HTTPS/local preservation; independent weight authenticity UNPROVEN'}


def preflight():
    base=ROOT/'artifacts/v1_9_5b/gate-a-live'
    if (base/'native.stdout.json').stat().st_size!=409293 or digest(base/'native.stdout.json')!=REPORT_SHA:raise ValueError('Gate A report SHA/size')
    if {p.name for p in base.iterdir()}!={'journal.jsonl','native.stdout.json','native.stderr.log','gate-b-proposal.json','result.json'}:raise ValueError('Unexpected Gate A retained artifact; review ownership')
    result=bounded_json(base/'result.json',16384)
    binary=ROOT/'artifacts/v1_9_5b/native/bin/horizon_prefix_adapter.exe'
    native=bounded_json(ROOT/'artifacts/v1_9_5b/native-build.json',262144)
    if native['pin']!=PIN or result['native_exe_sha256']!=native['exe_sha256']or binary.stat().st_size!=native['exe_bytes']or digest(binary)!=native['exe_sha256']:raise ValueError('Native provenance changed')
    return build(load(),prefix_plan(),bounded_json(base/'native.stdout.json',1048576),
                 bounded_json(base/'gate-b-proposal.json',262144),result)


def protect():
    p=OUT/'protected-before.json'
    if p.exists():return
    prior=json.loads((ROOT/'artifacts/v1_9_5b/protected-before.json').read_text())
    paths={Path(s['path'])for s in prior}
    paths.update((ROOT/'docs').glob('V1_9_5B*.md'))
    paths.update((ROOT/'scripts').glob('*v1_9_5b*'))
    paths.add(ROOT/'crates/horizon-cache-prototype/native-attention/prefix_adapter.cpp')
    paths.update(f for f in (ROOT/'artifacts/v1_9_5b').rglob('*')if f.is_file()and f.suffix.lower()in{'.exe','.json','.jsonl','.md','.log'})
    result=[]
    for path in sorted(paths):
        if path.suffix.lower()in{'.gguf','.bin','.safetensors','.pt'}:raise ValueError('No checkpoint/SSD reads')
        result.append({'path':str(path),'sha256':digest(path)})
    for s in prior:
        if digest(Path(s['path'])).lower()!=s['sha256'].lower():raise ValueError('Previous protected file changed')
    p.write_text(json.dumps(result,indent=2))


if __name__=='__main__':
    OUT.mkdir(exist_ok=True);protect();p=preflight()
    (OUT/'gate-b-plan.json').write_text(json.dumps(p,indent=2))
    rows=['|#|Tensor /original expert|Type /selected shape|Inclusive range|Bytes|','|---:|---|---|---|---:|']
    for i,s in enumerate(p['ranges'],1):
        rows.append(f"|{i}|{s['tensor']}"+(f" /expert{s['expert']}"if 'expert'in s else ' /token50279'if i==10 else '')+f"|{s.get('type_name',s['type'])} {s['dims']}|{s['start']}–{s['end']}|{s['bytes']}|")
    (OUT/'range-table.md').write_text('\n'.join(rows)+'\n',encoding='utf-8')
    print(json.dumps({k:v for k,v in p.items()if k not in('ranges','memory')},indent=2))
