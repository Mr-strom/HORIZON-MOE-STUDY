$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'horizon-resume-bounds.ps1')
$total=[long]4213512736;$offset=[long]101425393;$count=0;$sum=[long]0
while($offset -lt $total){$r=Get-HorizonResumeInterval $offset $total;if($r.start -ne $offset -or $r.end -ge $total -or $r.length -gt 16777216){throw 'Interval bound failed'};$sum+=$r.length;$offset=$r.end+1;$count++}
if($sum -ne 4112087343 -or $offset -ne $total -or $count -ne 246 -or $r.length -ne 1669423){throw '64-bit interval sum/count/final length mismatch'}
$range=[Net.Http.Headers.ContentRangeHeaderValue]::new(101359857,101425392,$total)
Assert-HorizonRangeResponse 206 65536 $range 101359857 101425392 $total 0
$bad=@(
 {Assert-HorizonRangeResponse 200 65536 $range 101359857 101425392 $total 0},
 {Assert-HorizonRangeResponse 206 65535 $range 101359857 101425392 $total 0},
 {Assert-HorizonRangeResponse 206 65536 $range 101359858 101425393 $total 0},
 {Assert-HorizonRangeResponse 206 65536 $range 101359857 101425392 ($total-1) 0},
 {Assert-HorizonRangeResponse 206 65536 $range 101359857 101425392 $total 1},
 {Assert-HorizonRangeResponse 206 65536 $null 101359857 101425392 $total 0},
 {Get-HorizonResumeInterval -1 $total},
 {Get-HorizonResumeInterval $total $total},
 {Get-HorizonResumeInterval 101425393 $total 16777217}
)
foreach($case in $bad){$rejected=$false;try{& $case | Out-Null}catch{$rejected=$true};if(-not $rejected){throw 'Malformed response/interval accepted'}}
foreach($name in @('resume-approved-olmoe.ps1','inspect-acquired-olmoe.ps1')){$tokens=$null;$errors=$null;[void][Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot $name),[ref]$tokens,[ref]$errors);if($errors.Count){throw ($errors|Out-String)}}
Write-Output "PASS: $count sequential intervals, $sum remaining bytes, overlap65536, 9 rejection cases, script syntax; no network"
