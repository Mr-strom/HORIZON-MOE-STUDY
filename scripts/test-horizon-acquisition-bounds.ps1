$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'horizon-acquisition-bounds.ps1')
$cases=@(@([long]4213512736,1048576,1048576),@([long]2147483648,1048576,1048576),@([long]1048577,1048576,1048576),@([long]1048576,1048576,1048576),@([long]1,1048576,1),@([long]0,1048576,0))
foreach($case in $cases){if((Get-HorizonAcquisitionChunk $case[0] $case[1]) -ne $case[2]){throw 'Chunk boundary mismatch'}}
foreach($case in @(@(-1,1048576),@(1,0),@(1,1048577))){$rejected=$false;try{Get-HorizonAcquisitionChunk $case[0] $case[1]|Out-Null}catch{$rejected=$true};if(-not $rejected){throw 'Invalid bounds accepted'}}
$used=[long]0;$expected=[long]4213512736;$chunks=0
while($used -lt $expected){$n=Get-HorizonAcquisitionChunk ($expected-$used) 1048576;if($n -lt 1 -or $n -gt 1048576 -or $used+$n -gt $expected){throw 'Stream cap failed'};$used+=$n;$chunks++}
if($used -ne $expected -or $chunks -ne 4019 -or $n -ne 334368){throw 'Incorrect simulated full-file accounting/chunk count/final length'}
$errors=$null;$tokens=$null;[Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot 'acquire-approved-olmoe.ps1'),[ref]$tokens,[ref]$errors)|Out-Null;if($errors.Count){throw 'Acquisition script syntax error'}
Write-Output "PASS: 9 boundary cases, $chunks bounded simulated chunks, script syntax; zero network requests"
