$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$desktopPath = Join-Path $root 'target\debug\horizon-desktop.exe'
$workerPath = Join-Path $root 'target\debug\horizon-inference-worker.exe'
$serverPath = Join-Path $root 'runtimes\llama-b12015\llama-server.exe'
function Local-Path([string]$value) { if($value.StartsWith('\\?\')) { $value.Substring(4) } else { $value } }
$desktop = @(Get-CimInstance Win32_Process -Filter "Name='horizon-desktop.exe'" | Where-Object { (Local-Path $_.ExecutablePath) -eq $desktopPath })
if ($desktop.Count -ne 1) { throw 'Exactly one project Horizon desktop must be running' }
$desktopPid = $desktop[0].ProcessId
$record = [ordered]@{ before=$null; during=@(); after=$null; worker_pid=$null; server_pid=$null; ports=@(); cleanup_confirmed=$false; disk_note='System-wide physical disk rates; not model-attributed bytes or cold SSD throughput.' }
function Measure-System {
 $os = Get-CimInstance Win32_OperatingSystem
 $disk = Get-CimInstance Win32_PerfFormattedData_PerfDisk_PhysicalDisk -Filter "Name='_Total'" -ErrorAction SilentlyContinue
 [ordered]@{utc=[DateTime]::UtcNow.ToString('o'); available_bytes=[uint64]$os.FreePhysicalMemory*1024; physical_disk_read_bytes_per_sec=$disk.DiskReadBytesPersec; physical_disk_write_bytes_per_sec=$disk.DiskWriteBytesPersec}
}
$record.before = Measure-System
Write-Output 'Observer ready; waiting up to 60 seconds for this Horizon desktop worker.'
$deadline = [DateTime]::UtcNow.AddSeconds(60)
$owned = $null
try {
 while ([DateTime]::UtcNow -lt $deadline) {
  $candidate = @(Get-CimInstance Win32_Process -Filter "Name='horizon-inference-worker.exe'" | Where-Object { (Local-Path $_.ExecutablePath) -eq $workerPath -and $_.ParentProcessId -eq $desktopPid })
  if ($candidate.Count -eq 1) { $owned=[Diagnostics.Process]::GetProcessById($candidate[0].ProcessId); $null=$owned.Handle; if((Local-Path $owned.MainModule.FileName) -ne $workerPath){throw 'Worker path changed'}; $record.worker_pid=$owned.Id; break }
  Start-Sleep -Milliseconds 100
 }
 if(!$owned){throw 'No owned inference worker appeared within 60 seconds'}
 $server = $null
 while ([DateTime]::UtcNow -lt $deadline -and !$owned.HasExited) {
  $children = @(Get-CimInstance Win32_Process -Filter "Name='llama-server.exe'" | Where-Object { (Local-Path $_.ExecutablePath) -eq $serverPath -and $_.ParentProcessId -eq $owned.Id })
  if($children.Count -eq 1){
   $connections = @(Get-NetTCPConnection -State Listen -OwningProcess $children[0].ProcessId -ErrorAction SilentlyContinue)
   if($connections.Count -gt 0){$server=$children[0];$record.server_pid=$server.ProcessId;$record.ports=@($connections | Select-Object LocalAddress,LocalPort);break}
  }
  Start-Sleep -Milliseconds 100
 }
 if(!$server){throw 'Observer did not capture the owned server listener before worker exit'}
 $record.during += Measure-System
 $end = [DateTime]::UtcNow.AddSeconds(20)
 while([DateTime]::UtcNow -lt $end){
  $record.during += Measure-System
  $active=@(Get-CimInstance Win32_Process -Filter "Name='horizon-inference-worker.exe' OR Name='llama-server.exe'" | Where-Object { $_.ProcessId -eq $record.worker_pid -or $_.ProcessId -eq $record.server_pid })
  $listeners=@(Get-NetTCPConnection -State Listen -OwningProcess $record.server_pid -ErrorAction SilentlyContinue)
  if($active.Count -eq 0 -and $listeners.Count -eq 0){$record.cleanup_confirmed=$true;break}
  Start-Sleep -Milliseconds 200
 }
 $record.after=Measure-System
} catch {$record.error=$_.Exception.Message} finally {
 if($owned){$owned.Dispose()}
 $record | ConvertTo-Json -Depth 8 | Set-Content -Encoding UTF8 -LiteralPath (Join-Path $root 'artifacts\native-owned-worker-observation.json')
 $record | ConvertTo-Json -Depth 8
}
