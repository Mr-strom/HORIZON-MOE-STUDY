function Get-HorizonAcquisitionChunk([long]$Remaining,[int]$Capacity) {
    if($Remaining -lt 0 -or $Capacity -lt 1 -or $Capacity -gt 1048576){throw 'Invalid bounded streaming count'}
    if($Remaining -lt [long]$Capacity){return [int]$Remaining}
    return $Capacity
}
