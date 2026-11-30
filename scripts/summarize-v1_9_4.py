"""Derived final evidence only; never changes raw results or retrieves anything."""
import hashlib,json
from real_moe_plan import ROOT,TRANSFER_BYTES,PLAN,CEILING
base=ROOT/'artifacts/v1_9_4'
a=json.loads((base/'gate-a/receipt.json').read_text());b=json.loads((base/'gate-b/receipt.json').read_text());p=json.loads((base/'gate-b/parity.json').read_text())
c=p['comparison'];rm,cm=p['reference_metrics'],p['candidate_metrics']
if b['known_consumed_body_bytes']!=TRANSFER_BYTES or b['ledger']['charged_body_bytes']!=TRANSFER_BYTES or not all(r['kind']=='complete' for r in b['ledger']['requests']):raise RuntimeError('Incomplete final transfer evidence')
summary={'verdict':'PASS for routed learned MoE block with synthetic input; not full layer/model/token',
 'gate_a_body_bytes':a['ledger']['charged_body_bytes'],'gate_b_body_bytes':b['known_consumed_body_bytes'],
 'v194_total_body_bytes':a['ledger']['charged_body_bytes']+b['known_consumed_body_bytes'],
 'gate_b_http_requests':b['http_requests'],'gate_b_complete_ranges':len(b['ledger']['requests']),
 'original_expert_ids':p['expert_ids'],'gate_weight_bits':p['gate_weight_bits'],
 'stage_comparisons':len(c),'values_compared':sum(v['count'] for v in c),'bit_exact':all(v['bit_exact'] for v in c),
 'max_abs':max(v['max_absolute_error']for v in c),'max_relative':max(v['max_relative_error']for v in c),'max_rmse':max(v['rmse']for v in c),
 'router_bits_equal':p['reference_router_bits']==p['candidate_router_bits'],
 'cache_peak':p['cache_peak'],'cache_hits':p['cache_hits'],'cache_misses':p['cache_misses'],'peak_leases':p['peak_leases'],
 'max_outstanding':p['max_outstanding'],'pending_peak':p['pending_peak'],'live_native_end':p['live_native_end'],'outstanding_end':p['outstanding_end'],
 'component_plan':PLAN,'component_ceiling':CEILING,'arena_capacity':cm[1],'used_context_reference':rm[2],'used_context_candidate':cm[2],
 'reference_copied_bytes':rm[8],'candidate_copied_bytes':cm[8],'source_to_cache_bytes':p['bytes_source_to_cache'],
 'private_bytes_samples':[rm[11],cm[11]],'working_set_samples':[rm[12],cm[12]],
 'available_system_before':p['available_before'],'available_system_after_reference':rm[10],'available_system_after_candidate':cm[10],
 'reference_router_us':rm[4]/1000,'candidate_router_us':cm[4]/1000,'candidate_readback_us':cm[5]/1000,
 'candidate_binding_inclusive_us':cm[6]/1000,'reference_ffn_reduce_us':rm[7]/1000,'candidate_ffn_reduce_us':cm[7]/1000,
 'pair_wall_us':p['native_wall_ns']/1000,'primary_raw_bytes':(base/'gate-b/parity.json').stat().st_size,
 'primary_raw_sha256':hashlib.sha256((base/'gate-b/parity.json').read_bytes()).hexdigest(),
 'real_native_dll_sha256':json.loads((base/'moe-native/build.json').read_text())['dll_sha256'],
 'weight_authenticity':'Pinned HTTPS/length/range/local consistency only; independent checkpoint authentication UNPROVEN',
 'reference_scope':p['reference_limit']}
(base/'final-summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))
