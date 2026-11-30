param([Parameter(Mandatory)][ValidateSet('Verify','Download')][string]$Mode,[Parameter(Mandatory)][string]$RunDir)
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'horizon-acquisition-bounds.ps1')
$revision='e26cdcd7368f20a8d5eb5926e07242ac69844819'
$name='OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf'
$expected=[long]4213512736
$digest='52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002'
$source="https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/$revision/$name"
$root=Split-Path $PSScriptRoot -Parent
$destination=Join-Path $root "models/$name"
$RunDir=[IO.Path]::GetFullPath($RunDir)
if(-not $RunDir.StartsWith([IO.Path]::GetFullPath((Join-Path $root 'artifacts/olmoe-acquisition/')),[StringComparison]::OrdinalIgnoreCase)){throw 'Receipt directory outside acquisition root'}
if(Test-Path -LiteralPath $destination){throw 'Destination already exists; no overwrite'}
function Save-New($path,$value){$bytes=[Text.Encoding]::UTF8.GetBytes(($value|ConvertTo-Json -Depth 12));$f=[IO.FileStream]::new($path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read);try{$f.Write($bytes);$f.Flush($true)}finally{$f.Dispose()}}
function Journal($value){$bytes=[Text.Encoding]::UTF8.GetBytes(($value|ConvertTo-Json -Depth 8 -Compress)+"`n");$f=[IO.FileStream]::new((Join-Path $RunDir 'journal.jsonl'),[IO.FileMode]::Append,[IO.FileAccess]::Write,[IO.FileShare]::Read);try{$f.Write($bytes);$f.Flush($true)}finally{$f.Dispose()}}
$handler=[Net.Http.HttpClientHandler]::new();$handler.AllowAutoRedirect=$false;$handler.AutomaticDecompression=[Net.DecompressionMethods]::None;$handler.UseCookies=$false
$client=[Net.Http.HttpClient]::new($handler);$client.Timeout=[Threading.Timeout]::InfiniteTimeSpan
$client.DefaultRequestHeaders.UserAgent.ParseAdd('Horizon-approved-checkpoint-acquisition/1')
$client.DefaultRequestHeaders.AcceptEncoding.ParseAdd('identity')
$deadline=[Threading.CancellationTokenSource]::new([TimeSpan]::FromHours(2))
$allowed=@('huggingface.co','cas-bridge.xethub.hf.co','cdn-lfs.huggingface.co','cdn-lfs-us-1.huggingface.co','cdn-lfs.hf.co','us.aws.cdn.hf.co')
function Request($url,$id,$reservation){
 $uri=[Uri]$url;if($uri.Scheme -ne 'https' -or $uri.Host -notin $allowed -or $uri.Port -ne 443 -or $uri.UserInfo -or $uri.Fragment){throw 'Unsafe source/redirect'}
 Journal @{event='request_reserved';id=$id;host=$uri.Host;path=$uri.AbsolutePath;revision=$revision;reserved_body_bytes=$reservation;utc=[DateTime]::UtcNow.ToString('o');uncertain_charge='full reservation'}
 $request=[Net.Http.HttpRequestMessage]::new([Net.Http.HttpMethod]::Get,$uri)
 try{$response=$client.SendAsync($request,[Net.Http.HttpCompletionOption]::ResponseHeadersRead,$deadline.Token).GetAwaiter().GetResult()}finally{$request.Dispose()}
 Journal @{event='response_headers';id=$id;status=[int]$response.StatusCode;length=$response.Content.Headers.ContentLength;host=$uri.Host}
 return $response
}
function Read-Chunk($stream,$buffer,$count){$timeout=[Threading.CancellationTokenSource]::CreateLinkedTokenSource($deadline.Token);$timeout.CancelAfter(60000);try{return $stream.ReadAsync($buffer,0,$count,$timeout.Token).GetAwaiter().GetResult()}finally{$timeout.Dispose()}}
try {
 if($Mode -eq 'Verify'){
  if(Test-Path -LiteralPath $RunDir){throw 'Run receipt directory already exists'}
  New-Item -ItemType Directory -Path $RunDir | Out-Null
  $api="https://huggingface.co/api/models/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/revision/${revision}?blobs=true"
  $response=Request $api 'identity' 1048576
  try{
   if([int]$response.StatusCode -ne 200 -or $response.Content.Headers.ContentEncoding.Count){throw 'Identity response not plain 200'}
   $stream=$response.Content.ReadAsStream();$memory=[IO.MemoryStream]::new();$buffer=[byte[]]::new(16384);$used=0
   try{while($true){$n=Read-Chunk $stream $buffer ([Math]::Min($buffer.Length,1048577-$used));if($n -eq 0){break};$used+=$n;if($used -gt 1048576){throw 'Identity response cap exceeded'};$memory.Write($buffer,0,$n)};$bytes=$memory.ToArray()}finally{$stream.Dispose();$memory.Dispose()}
   Journal @{event='request_complete';id='identity';body_bytes=$used}
   $model=[Text.Encoding]::UTF8.GetString($bytes)|ConvertFrom-Json
   $files=@($model.siblings|Where-Object rfilename -eq $name)
   if($model.sha -ne $revision -or $files.Count -ne 1 -or [long]$files[0].size -ne $expected -or [long]$files[0].lfs.size -ne $expected -or $files[0].lfs.sha256 -ne $digest){throw 'Pinned revision/file/LFS identity mismatch'}
   $free=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($destination)).AvailableFreeSpace
   if($free -lt ($expected+1073741824)){throw 'Insufficient SSD space for checkpoint and 1 GiB reserve'}
   Save-New (Join-Path $RunDir 'identity-api.json') $model
   Save-New (Join-Path $RunDir 'verified-source.json') @{revision=$revision;file=$name;source=$source;destination=$destination;expected_bytes=$expected;sha256=$digest;identity_api_body_bytes=$used;free_disk_bytes=$free;verified_utc=[DateTime]::UtcNow.ToString('o')}
   Write-Output "SOURCE_VERIFIED bytes=$expected sha256=$digest free_disk_bytes=$free run=$RunDir"
  }finally{$response.Dispose()}
 }else{
  $verified=Get-Content -Raw -LiteralPath (Join-Path $RunDir 'verified-source.json')|ConvertFrom-Json
  if($verified.revision -ne $revision -or $verified.sha256 -ne $digest -or [long]$verified.expected_bytes -ne $expected -or $verified.destination -ne $destination){throw 'Verified source record mismatch'}
  Save-New (Join-Path $RunDir 'download-started.json') @{source=$source;reserved_body_bytes=$expected;no_retries=$true;utc=[DateTime]::UtcNow.ToString('o')}
  $free=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($destination)).AvailableFreeSpace;if($free -lt ($expected+1073741824)){throw 'SSD space guard failed'}
  $temporary=Join-Path (Split-Path $destination -Parent) ('.'+$name+'.partial.'+[Guid]::NewGuid().ToString('N'))
  $file=[IO.FileStream]::new($temporary,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None,1048576,[IO.FileOptions]::SequentialScan)
  $hash=[Security.Cryptography.IncrementalHash]::CreateHash([Security.Cryptography.HashAlgorithmName]::SHA256)
  $used=[long]0;$consumed=[long]0;$url=$source;$requests=0;$response=$null
  try{
   for($hop=0;$hop -lt 4;$hop++){
    $requests++;$response=Request $url "checkpoint-$hop" $expected
    if($response.Headers.Contains('X-Repo-Commit') -and ($response.Headers.GetValues('X-Repo-Commit') -join '') -ne $revision){throw 'Pinned response revision mismatch'}
    if($response.Headers.Contains('X-Linked-Size') -and [long]($response.Headers.GetValues('X-Linked-Size') -join '') -ne $expected){throw 'Pinned linked size mismatch'}
    if($response.Headers.Contains('X-Linked-Etag') -and ($response.Headers.GetValues('X-Linked-Etag') -join '').Trim('"') -ne $digest){throw 'Pinned linked digest mismatch'}
    $status=[int]$response.StatusCode
    if($status -in @(301,302,303,307,308)){
     if($hop -eq 3 -or -not $response.Headers.Location){throw 'Redirect limit/missing location'}
     $next=[Uri]::new([Uri]$url,$response.Headers.Location);if($next.Scheme -ne 'https' -or $next.Host -notin $allowed -or $next.Port -ne 443 -or $next.UserInfo -or $next.Fragment){throw 'Unsafe redirect'}
     Journal @{event='redirect';id="checkpoint-$hop";to_host=$next.Host;body_bytes=0;body_consumed=$false}
     $url=$next.AbsoluteUri;$response.Dispose();$response=$null;continue
    }
    if($status -ne 200 -or $response.Content.Headers.ContentLength -ne $expected -or $response.Content.Headers.ContentEncoding.Count -or $response.Content.Headers.ContentRange){throw 'Expected exact full-file 200/length/identity encoding'}
    if($hop -eq 0 -and $response.Headers.Contains('X-Repo-Commit') -and ($response.Headers.GetValues('X-Repo-Commit') -join '') -ne $revision){throw 'Response revision mismatch'}
    $stream=$response.Content.ReadAsStream();$buffer=[byte[]]::new(1048576);$last=[long]0
    try{while($used -lt $expected){if($file.Position -ne $used){throw 'Unexpected output offset'};$limit=Get-HorizonAcquisitionChunk ($expected-$consumed) $buffer.Length;$n=Read-Chunk $stream $buffer $limit;if($n -eq 0){throw 'Incomplete checkpoint body'};if($n -lt 0 -or $n -gt $limit){throw 'Unexpected stream byte count'};$consumed+=[long]$n;$file.Write($buffer,0,$n);$hash.AppendData($buffer,0,$n);$used+=[long]$n;if($file.Position -ne $used -or $used -gt $expected){throw 'Output offset/byte limit mismatch'};if($used-$last -ge 67108864){$file.Flush($true);Journal @{event='progress';body_bytes=$consumed;file_bytes_written=$used;temporary=$temporary};Write-Output "PROGRESS $used / $expected";$last=$used}}}finally{$stream.Dispose()}
    break
   }
   if($used -ne $expected){throw 'No complete checkpoint response'}
   $file.Flush($true);$file.Dispose();$file=$null
   $received=[Convert]::ToHexString($hash.GetHashAndReset()).ToLower();if($received -ne $digest){throw 'Downloaded SHA256 conflicts with published LFS identity'}
   $local=[IO.FileStream]::new($temporary,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read,1048576,[IO.FileOptions]::SequentialScan)
   try{if($local.Length -ne $expected){throw 'Local length changed'};$sha=[Security.Cryptography.SHA256]::Create();try{$local_digest=[Convert]::ToHexString($sha.ComputeHash($local)).ToLower()}finally{$sha.Dispose()}}finally{$local.Dispose()}
   if($local_digest -ne $digest){throw 'Local complete-file integrity mismatch'}
   if(Test-Path -LiteralPath $destination){throw 'Destination appeared; no overwrite'}
   [IO.File]::Move($temporary,$destination,$false)
   Journal @{event='download_complete';body_bytes=$used;sha256=$local_digest;http_requests=$requests;destination=$destination}
   Save-New (Join-Path $RunDir 'download-receipt.json') @{source=$source;revision=$revision;destination=$destination;bytes=$used;sha256=$local_digest;published_lfs_sha256=$digest;http_requests=$requests;automatic_retries=0;buffer_bytes=1048576;inference=$false;metadata_inspection='pending';utc=[DateTime]::UtcNow.ToString('o')}
   Write-Output "DOWNLOAD_VERIFIED bytes=$used sha256=$local_digest destination=$destination"
  }catch{$failure=$_.Exception.Message;$flush='not-open';if($file){try{$file.Flush($true);$flush='completed'}catch{$flush='failed: '+$_.Exception.Message}finally{$file.Dispose();$file=$null}};Journal @{event='failed';body_bytes_consumed=$consumed;file_bytes_written=$used;conservative_charge=$expected;temporary=$temporary;partial_flush=$flush;error=$failure};throw}finally{if($file){$file.Dispose()};$hash.Dispose();if($response){$response.Dispose()}}
 }
}finally{$deadline.Dispose();$client.Dispose();$handler.Dispose()}
