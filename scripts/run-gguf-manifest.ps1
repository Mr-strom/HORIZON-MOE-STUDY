# Fixed synthetic memory fixture; never opens GGUF/model/expert data files.
$ErrorActionPreference = 'Stop'
$manifestRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$manifestExe = Join-Path $manifestRoot 'target\debug\gguf_manifest.exe'
$manifestOut = Join-Path $manifestRoot 'artifacts\v1_8_2-manifest-final.json'
$manifestErr = Join-Path $manifestRoot 'artifacts\v1_8_2-manifest-final.stderr.log'
if (-not (Test-Path -LiteralPath $manifestExe)) { throw 'Build the fixed manifest fixture first.' }
if ((Test-Path -LiteralPath $manifestOut) -or (Test-Path -LiteralPath $manifestErr)) { throw 'Preserved evidence exists; no overwrite.' }
$manifestProcess = Start-Process -FilePath $manifestExe -WorkingDirectory $manifestRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput $manifestOut -RedirectStandardError $manifestErr
if (-not $manifestProcess.WaitForExit(10000)) {
    $manifestProcess.Kill() # Only this owned, childless, fixed fixture.
    if (-not $manifestProcess.WaitForExit(10000)) { throw 'Owned fixture did not exit.' }
    throw 'Watchdog expired; retain evidence; no retry.'
}
$manifestProcess.Refresh()
if ($manifestProcess.ExitCode -ne 0) { throw "Manifest fixture failed: $($manifestProcess.ExitCode)." }
if ((Get-Item -LiteralPath $manifestOut).Length -gt 262144) { throw 'Report limit exceeded.' }
Write-Output 'In-memory GGUF/CPU handoff completed; raw report retained.'
