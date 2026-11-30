# Fixed, user-authorized V1.8 in-memory correctness fixture. No expert-file I/O.
$ErrorActionPreference = 'Stop'
$parityRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$parityExe = Join-Path $parityRoot 'target\debug\ggml_parity.exe'
$parityOut = Join-Path $parityRoot 'artifacts\v1_8-parity-final.json'
$parityErr = Join-Path $parityRoot 'artifacts\v1_8-parity-final.stderr.log'
if (-not (Test-Path -LiteralPath $parityExe)) { throw 'Build the fixed parity binary first.' }
if ((Test-Path -LiteralPath $parityOut) -or (Test-Path -LiteralPath $parityErr)) { throw 'Preserved run evidence already exists; no overwrite.' }
$parityProcess = Start-Process -FilePath $parityExe -WorkingDirectory $parityRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput $parityOut -RedirectStandardError $parityErr
if (-not $parityProcess.WaitForExit(10000)) {
    $parityProcess.Kill() # Only this directly owned, fixed childless fixture.
    if (-not $parityProcess.WaitForExit(10000)) { throw 'Owned fixture failed to terminate.' }
    throw 'Fixture watchdog expired; retain incomplete evidence.'
}
$parityProcess.Refresh()
if ($parityProcess.ExitCode -ne 0) { throw "Fixture exited $($parityProcess.ExitCode); retain evidence." }
if ((Get-Item -LiteralPath $parityOut).Length -gt 262144) { throw 'Report exceeded fixed output allowance.' }
Write-Output 'Fixed CPU parity fixture completed; reports retained.'
