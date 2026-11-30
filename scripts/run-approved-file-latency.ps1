# NEW explicit V1.6.4 approval required. No build, retry, file creation or replacement.
$ErrorActionPreference = 'Stop'
$experimentRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$experimentExe = Join-Path $experimentRoot 'target\debug\file_latency.exe'
$experimentReport = Join-Path $experimentRoot 'artifacts\v1_6_4-file-latency'
if (Test-Path -LiteralPath $experimentReport) { throw 'Earlier attempt exists; no automatic rerun.' }
if (-not (Test-Path -LiteralPath $experimentExe)) { throw 'Build the fixed binary separately first.' }
$experimentOut = Join-Path $experimentRoot 'artifacts\v1_6_4-run.stdout.log'
$experimentErr = Join-Path $experimentRoot 'artifacts\v1_6_4-run.stderr.log'
if ((Test-Path -LiteralPath $experimentOut) -or (Test-Path -LiteralPath $experimentErr)) { throw 'Run logs exist; review before any new approval.' }
# The child alone opens the retained file, read-only, after creating its new attempt marker.
$experimentProcess = Start-Process -FilePath $experimentExe -ArgumentList '--run-approved-v1-6-4-once' -WorkingDirectory $experimentRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput $experimentOut -RedirectStandardError $experimentErr
if (-not $experimentProcess.WaitForExit(30000)) {
    $experimentProcess.Kill() # This owned, fixed executable has no child processes.
    if (-not $experimentProcess.WaitForExit(10000)) { throw 'Owned experiment did not exit after watchdog; no retry.' }
    throw '30-second watchdog expired; owned experiment stopped. Retain artifacts; no retry.'
}
$experimentProcess.Refresh()
if ($experimentProcess.ExitCode -ne 0) { throw "Experiment failed with exit $($experimentProcess.ExitCode); no retry." }
Write-Output 'One V1.6.4 experiment completed; data unchanged and retained. No repeat authorized.'
