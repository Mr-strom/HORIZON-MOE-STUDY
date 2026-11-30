$ErrorActionPreference='Stop'
$projectRoot = Split-Path $PSScriptRoot -Parent
New-Item -ItemType Directory -Force (Join-Path $projectRoot 'models'),(Join-Path $projectRoot 'runtimes') | Out-Null
$items = @(
 @{url='https://github.com/ggml-org/llama.cpp/releases/download/b12015/llama-b12015-bin-win-cpu-x64.zip';path=(Join-Path $projectRoot 'runtimes\llama-b12015-bin-win-cpu-x64.zip');size=24574585;sha='f3a0097934526c7c937fbe33b8352ee305aa6605cceef1744427a84686edbc48'},
 @{url='https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/resolve/f86cb2c1fa58255f8052cc32aeede1b7482d4361/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf';path=(Join-Path $projectRoot 'models\qwen2.5-coder-1.5b-instruct-q4_k_m.gguf');size=1117320768;sha='cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046'}
)
foreach($item in $items){
 if (!(Test-Path -LiteralPath $item.path)) {
  Write-Output "Downloading approved artifact: $($item.url)"
  Invoke-WebRequest -Uri $item.url -OutFile ($item.path+'.partial') -TimeoutSec 600
  if((Get-Item -LiteralPath ($item.path+'.partial')).Length -ne $item.size){throw 'Artifact size mismatch'}
  if((Get-FileHash -LiteralPath ($item.path+'.partial') -Algorithm SHA256).Hash.ToLowerInvariant() -ne $item.sha){throw 'Artifact checksum mismatch'}
  Move-Item -LiteralPath ($item.path+'.partial') -Destination $item.path
 }
 if((Get-FileHash -LiteralPath $item.path -Algorithm SHA256).Hash.ToLowerInvariant() -ne $item.sha){throw 'Existing artifact checksum mismatch'}
 Write-Output "SHA-256 verified: $($item.sha)"
}
$destination = Join-Path $projectRoot 'runtimes\llama-b12015'
if(!(Test-Path -LiteralPath $destination)){
 $archive=[IO.Compression.ZipFile]::OpenRead($items[0].path)
 try{foreach($entry in $archive.Entries){$resolved=[IO.Path]::GetFullPath((Join-Path $destination $entry.FullName));if(!$resolved.StartsWith($destination+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)){throw 'Archive path escapes destination'}}}finally{$archive.Dispose()}
 Expand-Archive -LiteralPath $items[0].path -DestinationPath $destination
}
# Keep the optional network RPC backend outside the runtime DLL search folder.
$rpc = Join-Path $destination 'ggml-rpc.dll'
if (Test-Path -LiteralPath $rpc) {
 $disabledRpc = Join-Path $projectRoot 'runtimes\llama-b12015-disabled-rpc'
 New-Item -ItemType Directory -Force $disabledRpc | Out-Null
 Move-Item -LiteralPath $rpc -Destination (Join-Path $disabledRpc 'ggml-rpc.dll')
}
Get-ChildItem -LiteralPath $destination | Select-Object Name,Length
