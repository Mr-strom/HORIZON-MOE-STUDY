# Explicit one-run approval required. Build/test separately; this script performs no build or retry.
$ErrorActionPreference = 'Stop'
$experimentRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$experimentExe = Join-Path $experimentRoot 'target\debug\tiny_file_io.exe'
$experimentData = Join-Path $experimentRoot 'artifacts\v1_6_1-physical'
if (Test-Path -LiteralPath $experimentData) { throw 'Earlier attempt exists; no automatic rerun.' }
if (-not (Test-Path -LiteralPath $experimentExe)) { throw 'Build the fixed experiment executable first.' }
$experimentOut = Join-Path $experimentRoot 'artifacts\v1_6_1-run.stdout.log'
$experimentErr = Join-Path $experimentRoot 'artifacts\v1_6_1-run.stderr.log'
if ((Test-Path -LiteralPath $experimentOut) -or (Test-Path -LiteralPath $experimentErr)) { throw 'Run logs already exist; review prior attempt.' }
$experimentProcess = Start-Process -FilePath $experimentExe -ArgumentList '--run-approved-once' -WorkingDirectory $experimentRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput $experimentOut -RedirectStandardError $experimentErr
if (-not $experimentProcess.WaitForExit(30000)) {
    $experimentProcess.Kill() # Only the owned experiment process; executable spawns no children.
    if (-not $experimentProcess.WaitForExit(10000)) { throw 'Owned experiment did not exit after watchdog; no retry.' }
    throw 'Experiment exceeded 30-second watchdog; owned process terminated. Retain artifacts; no retry.'
}
$experimentProcess.Refresh()
if ($experimentProcess.ExitCode -ne 0) { throw "Experiment failed with exit $($experimentProcess.ExitCode); no retry." }
Write-Output 'Owned experiment exited successfully. File retained; no repeat authorized.'
