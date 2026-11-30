# Synthetic memory-only fixture. No model paths, network, or real-weight inputs.
$ErrorActionPreference='Stop'
$ffnRoot=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$ffnExe=Join-Path $ffnRoot 'target\debug\ffn_study.exe'
$ffnOut=Join-Path $ffnRoot 'artifacts\v1_8_5-ffn-final.json'
$ffnErr=Join-Path $ffnRoot 'artifacts\v1_8_5-ffn-final.stderr.log'
if((Test-Path -LiteralPath $ffnOut) -or (Test-Path -LiteralPath $ffnErr)){throw 'Preserved evidence exists; no overwrite.'}
$ffnProcess=Start-Process -FilePath $ffnExe -WorkingDirectory $ffnRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput $ffnOut -RedirectStandardError $ffnErr
if(-not $ffnProcess.WaitForExit(30000)){
    $ffnProcess.Kill()
    if(-not $ffnProcess.WaitForExit(10000)){throw 'Owned fixture did not exit.'}
    throw 'Fixture timeout; retain evidence; no retry.'
}
$ffnProcess.Refresh()
if($ffnProcess.ExitCode -ne 0){throw "Synthetic FFN failed: $($ffnProcess.ExitCode)"}
if((Get-Item -LiteralPath $ffnOut).Length -gt 1048576){throw 'Report cap exceeded.'}
Write-Output 'Synthetic mixed FFN completed; no real weights requested.'
