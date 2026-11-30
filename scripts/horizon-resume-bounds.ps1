function Get-HorizonResumeInterval([long]$Offset,[long]$Total,[long]$Maximum=16777216) {
    if($Total -ne 4213512736 -or $Offset -lt 0 -or $Offset -ge $Total -or $Maximum -lt 1 -or $Maximum -gt 16777216){throw 'Invalid resume interval'}
    $remaining=[long]($Total-$Offset)
    $length=if($remaining -lt $Maximum){$remaining}else{$Maximum}
    return @{start=$Offset;end=[long]($Offset+$length-1);length=[long]$length}
}
function Assert-HorizonRangeResponse([int]$Status,[long]$Length,$Range,[long]$Start,[long]$End,[long]$Total,[int]$EncodingCount) {
    if($Status -ne 206 -or $EncodingCount -ne 0 -or $Length -ne ($End-$Start+1) -or -not $Range -or $Range.Unit -ne 'bytes' -or -not $Range.HasRange -or -not $Range.HasLength -or $Range.From -ne $Start -or $Range.To -ne $End -or $Range.Length -ne $Total){throw 'Exact 206/Content-Range/length/identity encoding required'}
}
