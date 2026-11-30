# Fixed CPU-only native Q4_K correctness fixture; no model or expert-file input.
$ErrorActionPreference = 'Stop'
$q4Root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$q4Exe = Join-Path $q4Root 'target\debug\q4k_parity.exe'
$q4Out = Join-Path $q4Root 'artifacts\v1_8_1-q4k.json'
$q4Err = Join-Path $q4Root 'artifacts\v1_8_1-q4k.stderr.log'
if (-not (Test-Path -LiteralPath $q4Exe)) { throw 'Build the fixed Q4_K fixture first.' }
if ((Test-Path -LiteralPath $q4Out) -or (Test-Path -LiteralPath $q4Err)) { throw 'Preserved evidence already exists; no overwrite.' }
$q4Process = Start-Process -FilePath $q4Exe -WorkingDirectory $q4Root -WindowStyle Hidden -PassThru -RedirectStandardOutput $q4Out -RedirectStandardError $q4Err
if (-not $q4Process.WaitForExit(10000)) {
    $q4Process.Kill() # Only this directly owned, fixed childless fixture.
    if (-not $q4Process.WaitForExit(10000)) { throw 'Owned fixture did not exit after watchdog.' }
    throw 'Watchdog expired; retain incomplete evidence; no automatic retry.'
}
$q4Process.Refresh()
if ($q4Process.ExitCode -ne 0) { throw "Q4_K fixture failed with exit $($q4Process.ExitCode)." }
if ((Get-Item -LiteralPath $q4Out).Length -gt 524288) { throw 'Bounded report limit exceeded.' }
Write-Output 'Q4_K CPU fixture completed; fixed raw evidence retained.'
