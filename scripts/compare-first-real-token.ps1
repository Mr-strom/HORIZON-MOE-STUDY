param([switch]$TwoToken,[switch]$EightToken)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$run=Join-Path $root 'artifacts/v2_0a_r/real-token'
function Compare-F32($expected,$actual){
 if($expected.Count -ne $actual.Count -or $expected.Count -lt 1){throw 'Comparison shape mismatch'}
 $exact=0;$maxAbs=0.0;$maxRel=0.0;$sum=0.0;$first=$null
 for($i=0;$i -lt $expected.Count;$i++){$a=[single]$expected[$i];$b=[single]$actual[$i];if(-not [single]::IsFinite($a) -or -not [single]::IsFinite($b)){throw 'Nonfinite computed value'}
  if([BitConverter]::SingleToInt32Bits($a) -eq [BitConverter]::SingleToInt32Bits($b)){$exact++}elseif($null -eq $first){$first=$i}
  $d=[Math]::Abs([double]$a-[double]$b);$maxAbs=[Math]::Max($maxAbs,$d);$maxRel=[Math]::Max($maxRel,$d/[Math]::Max([Math]::Abs([double]$a),1e-12));$sum+=$d*$d
 }
 return [ordered]@{count=$expected.Count;bit_equal=$exact;bit_exact=($exact -eq $expected.Count);maximum_absolute_error=$maxAbs;maximum_relative_error=$maxRel;rmse=[Math]::Sqrt($sum/$expected.Count);first_different_index=$first}
}
if($TwoToken -or $EightToken){
 $count=if($EightToken){8}else{2};$tag=if($EightToken){'eight'}else{'two'};$readCap=if($EightToken){12884901888}else{3221225472}
 $candidate=Get-Content -Raw -LiteralPath (Join-Path $run "candidate-$tag.json")|ConvertFrom-Json
 if($candidate.steps.Count -ne $count -or $candidate.input_tokens[0] -ne 50279 -or ($candidate.positions -join ',') -ne ((0..($count-1)) -join ',') -or -not $candidate.cleanup -or -not $candidate.single_model_kv_session){throw 'Two-token candidate scope/cleanup'}
 $all=$true;$total=0;$first=$null;$results=@();$context=$null;$memoryIdentity=$null
 for($position=0;$position -lt $count;$position++){
  $c=$candidate.steps[$position];$r=Get-Content -Raw -LiteralPath (Join-Path $run "reference-$tag-step-$position.json")|ConvertFrom-Json
  $inputToken=if($position -eq 0){50279}else{$candidate.steps[$position-1].token_id}
  if($c.input_token -ne $inputToken -or ($r.input_tokens -join ',') -ne [string]$inputToken -or $c.position -ne $position -or ($r.positions -join ',') -ne [string]$position -or $c.layers.Count -ne 16 -or -not $r.standard_llama_decode -or $r.kv_position_before -ne $position-1 -or $r.kv_position_after -ne $position){throw 'Reference/input/position continuity mismatch'}
  if($position -eq 0){$context=$r.context_identity;$memoryIdentity=$r.memory_identity}else{if($r.context_identity -ne $context -or $r.memory_identity -ne $memoryIdentity){throw 'Reference context/KV was reconstructed'}}
  $layerResults=@();$stepPass=$true;$owners=@()
  for($layer=0;$layer -lt 16;$layer++){
   $entry=$c.layers[$layer];$hidden=$r.trace.PSObject.Properties["l_out-$layer"].Value;$ids=$r.trace.PSObject.Properties["ffn_moe_topk-$layer"].Value;$weights=$r.trace.PSObject.Properties["ffn_moe_weights-$layer"].Value;$prior=$r.trace.PSObject.Properties["prior_probs-$layer"].Value
   if($null -eq $hidden -or $null -eq $ids -or $null -eq $weights -or $null -eq $prior){throw "Missing reference trace position$position/layer$layer"}
   $hc=Compare-F32 $hidden $entry.output;$pc=Compare-F32 $prior $entry.prior_probabilities
   $idMatch=($ids -join ',') -eq ($entry.router_ids -join ',');$gateMatch=(@($weights|ForEach-Object {[BitConverter]::SingleToInt32Bits([single]$_)}) -join ',') -eq ($entry.gate_bits -join ',')
   $proof=$entry.kv_proof;$owner=[string]$proof[2];$kvOkay=$proof.Count -eq 8 -and $proof[0] -eq $candidate.session_id -and $proof[1] -eq $position -and $proof[4] -eq $position+1 -and $proof[7] -eq 1 -and $entry.kv_bytes -eq 2097152 -and $owner -notin $owners
   $owners+=$owner
   if($position -gt 0){$old=$candidate.steps[0].layers[$layer].kv_proof;foreach($index in @(0,2,3,6)){if([string]$old[$index] -ne [string]$proof[$index]){$kvOkay=$false}}}
   if($EightToken){if($entry.kv_cell_hashes.Count -ne 8){$kvOkay=$false};for($t=0;$t -lt $position;$t++){if([string]$entry.kv_cell_hashes[$t] -ne [string]$candidate.steps[$position-1].layers[$layer].kv_cell_hashes[$t]){$kvOkay=$false}}}
   $handoff=$layer -eq 0 -or $entry.input_sha256 -eq $c.layers[$layer-1].output_sha256
   $ok=$hc.bit_exact -and $pc.bit_exact -and $idMatch -and $gateMatch -and $kvOkay -and $handoff -and $entry.layer -eq $layer -and $entry.position -eq $position -and $entry.peak_leases -eq 1024
   if(-not $ok){$stepPass=$false;if($null -eq $first){$first=@{position=$position;layer=$layer}}}
   $layerResults+=@{layer=$layer;hidden=$hc;prior_attention=$pc;original_ids_match=$idMatch;gate_bits_match=$gateMatch;kv_continuity=$kvOkay;hidden_handoff=$handoff;expert_ids=$entry.router_ids;kv_proof=$proof;prior_probabilities=$entry.prior_probabilities}
   $total+=$hidden.Count+$weights.Count+$prior.Count
  }
  $lc=Compare-F32 $r.logits $c.logits;$total+=$lc.count;$pass=$stepPass -and $lc.bit_exact -and $c.token_id -eq $r.token_id -and $c.session_id -eq $candidate.session_id
  if(-not $pass){$all=$false}
  $results+=@{position=$position;input_token=$inputToken;candidate_prediction=$c.token_id;reference_prediction=$r.token_id;pass=$pass;logits=$lc;layers=$layerResults;payload_read_bytes=$c.payload_read_bytes;logical_file_read_seconds=$c.logical_file_read_ns/1e9;candidate_token_seconds=$c.token_wall_ns/1e9;reference_decode_seconds=$r.decode_seconds;reference_token_seconds=$r.token_seconds;candidate_memory=$c.memory_counters;reference_memory=@{private=$r.private_bytes;working_set=$r.working_set;lifetime_peak_working_set=$r.lifetime_peak_working_set;cumulative_peak_job_commit=$r.cumulative_peak_job_commit}}
 }
 if($candidate.steps[0].token_id -ne 47111 -or -not $(if($EightToken){$candidate.ninth_position_rejected}else{$candidate.third_position_rejected}) -or $candidate.read_accounting.confirmed_reserved_read_bytes -gt $readCap -or $candidate.component_plan -gt 1610612736){$all=$false}
 $result=[ordered]@{verdict=if($all){('PASS — '+$count+' REAL AUTOREGRESSIVE TOKENS')}else{'PARTIAL'};steps=$results;floating_values_compared=$total;selected_ids_compared=(128*$count);first_different_stage=$first;candidate_session_id=$candidate.session_id;reference_context_identity=$context;reference_memory_identity=$memoryIdentity;read_accounting=$candidate.read_accounting;component_plan=$candidate.component_plan;component_ceiling=$candidate.component_ceiling;candidate_resources=(Get-Content -Raw (Join-Path $run "candidate-$tag-resources.json")|ConvertFrom-Json);reference_resources=(Get-Content -Raw (Join-Path $run "reference-$tag-resources.json")|ConvertFrom-Json);same_candidate_model_kv_session=$true;same_reference_context=$true;no_extra_decode=$true;automatic_retries=0;network_requests=0;physical_ssd_traffic='unmeasured; logical file reads reported';reference_limit='standard unmodified pinned llama_decode full-model/controller; shared native kernels'}
 $bytes=[Text.Encoding]::UTF8.GetBytes(($result|ConvertTo-Json -Depth 16));$f=[IO.FileStream]::new((Join-Path $run "comparison-$tag.json"),[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read);try{$f.Write($bytes);$f.Flush($true)}finally{$f.Dispose()}
 [ordered]@{verdict=$result.verdict;predictions=@($candidate.steps|ForEach-Object token_id);both_logit_comparisons=@($results|ForEach-Object logits);floating_values_compared=$total;first_different_stage=$first;read_accounting=$candidate.read_accounting}|ConvertTo-Json -Depth 7
 if(-not $all){exit 1};exit 0
}
$candidate=Get-Content -Raw -LiteralPath (Join-Path $run 'candidate.json')|ConvertFrom-Json
$reference=Get-Content -Raw -LiteralPath (Join-Path $run 'reference.json')|ConvertFrom-Json
if(($candidate.input_tokens -join ',') -ne '50279' -or ($reference.input_tokens -join ',') -ne '50279' -or ($candidate.positions -join ',') -ne '0' -or ($reference.positions -join ',') -ne '0' -or $candidate.layers.Count -ne 16 -or -not $reference.standard_llama_decode){throw 'Input/reference scope mismatch'}
$layers=@();$all=$true;$firstLayer=$null;$total=0
for($layer=0;$layer -lt 16;$layer++){
 $c=$candidate.layers[$layer];$hidden=$reference.trace.PSObject.Properties["l_out-$layer"].Value;$ids=$reference.trace.PSObject.Properties["ffn_moe_topk-$layer"].Value;$weights=$reference.trace.PSObject.Properties["ffn_moe_weights-$layer"].Value
 if($null -eq $hidden -or $null -eq $ids -or $null -eq $weights){throw "Missing independent layer trace $layer"}
 $hiddenComparison=Compare-F32 $hidden $c.output
 $idMatch=($ids -join ',') -eq ($c.router_ids -join ',')
 $weightBits=@($weights|ForEach-Object {[BitConverter]::SingleToInt32Bits([single]$_)})
 $gateMatch=($weightBits -join ',') -eq ($c.gate_bits -join ',')
 $handoff=($layer -eq 0 -or $c.input_sha256 -eq $candidate.layers[$layer-1].output_sha256)
 $ok=$hiddenComparison.bit_exact -and $idMatch -and $gateMatch -and $handoff -and $c.layer -eq $layer
 if(-not $ok){$all=$false;if($null -eq $firstLayer){$firstLayer=$layer}}
 $layers+=@{layer=$layer;hidden=$hiddenComparison;original_expert_ids_match=$idMatch;gate_weight_bits_match=$gateMatch;hidden_handoff_match=$handoff;expert_ids=$c.router_ids;peak_leases=$c.peak_leases;kv_bytes=$c.kv_bytes;kv_hash=$c.kv_hash}
 $total+=$hidden.Count+$weights.Count
}
$logits=Compare-F32 $reference.logits $candidate.logits;$total+=$logits.count
$pass=$all -and $logits.bit_exact -and $candidate.token_id -eq $reference.token_id -and $candidate.cleanup
$result=[ordered]@{verdict=if($pass){'PASS — VALIDATED REAL TOKEN'}else{'PARTIAL'};input_tokens=@(50279);positions=@(0);candidate_token=$candidate.token_id;reference_token=$reference.token_id;selected_token_match=($candidate.token_id -eq $reference.token_id);comparison_values=$total;logits=$logits;layers=$layers;first_different_layer=$firstLayer;checkpoint_reads=$candidate.read_accounting;candidate_resources=(Get-Content -Raw (Join-Path $run 'candidate-resources.json')|ConvertFrom-Json);reference_resources=(Get-Content -Raw (Join-Path $run 'reference-resources.json')|ConvertFrom-Json);reference='unmodified pinned source-pinned llama runtime, standard llama_decode; separate process; shared native kernels, independent full-model graph/controller';strict_criterion='bit equality for all logits, layer outputs, original expert IDs/order and gate-weight bits; no tolerance relaxation';inference_attempts=1;automatic_retries=0;network_requests=0}
$bytes=[Text.Encoding]::UTF8.GetBytes(($result|ConvertTo-Json -Depth 14));$f=[IO.FileStream]::new((Join-Path $run 'comparison.json'),[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read);try{$f.Write($bytes);$f.Flush($true)}finally{$f.Dispose()}
[pscustomobject]@{verdict=$result.verdict;candidate_token=$candidate.token_id;reference_token=$reference.token_id;logits=$logits;all_layers_exact=$all;first_different_layer=$firstLayer;comparison_values=$total;checkpoint_reads=$candidate.read_accounting}|ConvertTo-Json -Depth 6
