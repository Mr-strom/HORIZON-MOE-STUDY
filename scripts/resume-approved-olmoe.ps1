param([Parameter(Mandatory)][string]$RunDir)
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'horizon-resume-bounds.ps1')
$root=Split-Path $PSScriptRoot -Parent
$revision='e26cdcd7368f20a8d5eb5926e07242ac69844819';$name='OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf'
$total=[long]4213512736;$initial=[long]101425393;$overlap=[long]65536;$cap=[long]4112152879
$digest='52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002'
$partialDigest='64108ccc14c39c6a6a40327f5095ee281119f33ef01439cbfa380395a07469e6'
$source="https://huggingface.co/tensorblock/OLMoE-1B-7B-0924-Instruct-GGUF/resolve/$revision/$name"
$original=Join-Path $root "models/.$name.partial.827ec75fd37444529a25960640ed13a3"
$destination=Join-Path $root "models/$name"
$previous=Join-Path $root 'artifacts/olmoe-acquisition/recovery-7ab59c509b954642938fd8dfbaa460d7'
$RunDir=[IO.Path]::GetFullPath($RunDir)
if(-not $RunDir.StartsWith([IO.Path]::GetFullPath((Join-Path $root 'artifacts/olmoe-acquisition/')),[StringComparison]::OrdinalIgnoreCase) -or (Test-Path -LiteralPath $RunDir)){throw 'New acquisition receipt directory required'}
if(Test-Path -LiteralPath $destination){throw 'Destination exists; no overwrite'}
New-Item -ItemType Directory -Path $RunDir | Out-Null
function Save-New($path,$value){$bytes=[Text.Encoding]::UTF8.GetBytes(($value|ConvertTo-Json -Depth 10));$f=[IO.FileStream]::new($path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read);try{$f.Write($bytes);$f.Flush($true)}finally{$f.Dispose()}}
function Journal($value){$value.utc=[DateTime]::UtcNow.ToString('o');$bytes=[Text.Encoding]::UTF8.GetBytes(($value|ConvertTo-Json -Depth 8 -Compress)+"`n");$f=[IO.FileStream]::new((Join-Path $RunDir 'journal.jsonl'),[IO.FileMode]::Append,[IO.FileAccess]::Write,[IO.FileShare]::Read);try{$f.Write($bytes);$f.Flush($true)}finally{$f.Dispose()}}
$timer=[Diagnostics.Stopwatch]::StartNew();$consumed=[long]0;$charged=[long]0;$confirmed=$initial;$reserved=[long]0;$activeRead=[long]0;$requests=0;$logical=0;$committed=0;$staging=$null;$file=$null;$client=$null;$handler=$null;$deadline=$null;$response=$null;$overlapPassed=$false;$promoted=$false
try{
 $old=Get-Content -Raw -LiteralPath (Join-Path $previous 'acquisition-result.json')|ConvertFrom-Json
 $events=@(Get-Content -LiteralPath (Join-Path $previous 'journal.jsonl')|ForEach-Object {$_|ConvertFrom-Json})
 $origins=@($events|Where-Object {$_.event -eq 'request_reserved' -and $_.host -eq 'huggingface.co' -and $_.path -eq ([Uri]$source).AbsolutePath -and $_.revision -eq $revision})
 $headers=@($events|Where-Object {$_.event -eq 'response_headers' -and $_.status -eq 200 -and $_.length -eq $total})
 $failures=@($events|Where-Object {$_.event -eq 'failed' -and $_.temporary -eq $original -and $_.file_bytes_written -eq $initial -and $_.body_bytes_consumed -eq $initial})
 if($origins.Count -ne 1 -or $headers.Count -ne 1 -or $failures.Count -ne 1 -or $old.partial_path -ne $original -or $old.partial_sha256 -ne $partialDigest -or $old.body_bytes_consumed_by_application -ne $initial -or $old.local_bytes_written -ne $initial -or $old.source -ne $source){throw 'Original contiguous full-response prefix provenance not established'}
 $input=[IO.FileStream]::new($original,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read,1048576,[IO.FileOptions]::SequentialScan)
 try{
  if($input.Length -ne $initial){throw 'Original partial length mismatch'}
  $sha=[Security.Cryptography.SHA256]::Create();try{$actual=[Convert]::ToHexString($sha.ComputeHash($input)).ToLower()}finally{$sha.Dispose()};if($actual -ne $partialDigest){throw 'Original partial hash mismatch'}
  $free=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($destination)).AvailableFreeSpace;if($free -lt ($total+16777216+1073741824)){throw 'Insufficient disk space and reserve'}
  $staging=Join-Path (Split-Path $destination -Parent) ('.'+$name+'.resume.'+[Guid]::NewGuid().ToString('N'))
  $file=[IO.FileStream]::new($staging,[IO.FileMode]::CreateNew,[IO.FileAccess]::ReadWrite,[IO.FileShare]::Read,1048576,[IO.FileOptions]::SequentialScan)
  $input.Position=0;$input.CopyTo($file,1048576);$file.Flush($true)
 }finally{$input.Dispose()}
 if($file.Length -ne $initial){throw 'Staged copy length mismatch'};$file.Position=0;$sha=[Security.Cryptography.SHA256]::Create();try{$copyHash=[Convert]::ToHexString($sha.ComputeHash($file)).ToLower()}finally{$sha.Dispose()};if($copyHash -ne $partialDigest){throw 'Staged copy hash mismatch'}
 Save-New (Join-Path $RunDir 'authorization.json') @{source=$source;revision=$revision;expected_bytes=$total;expected_sha256=$digest;original=$original;original_hash=$actual;staging=$staging;initial_bytes=$initial;remaining_bytes=($total-$initial);overlap_bytes=$overlap;session_body_cap=$cap;max_interval_bytes=16777216;max_logical_requests=247;max_http_requests=988;no_retries=$true;free_disk_bytes=$free;prior_attempts_unchanged=$true}
 Journal @{event='verified_prefix_copy';confirmed_offset=$confirmed;sha256=$copyHash;contiguous_origin='pinned full-file HTTP200, exact total Content-Length, sequential writes from zero, previous durable failure receipt';previous_journal_sha256=(Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $previous 'journal.jsonl')).Hash.ToLower()}
 $handler=[Net.Http.HttpClientHandler]::new();$handler.AllowAutoRedirect=$false;$handler.AutomaticDecompression=[Net.DecompressionMethods]::None;$handler.UseCookies=$false;$handler.MaxResponseHeadersLength=64
 $client=[Net.Http.HttpClient]::new($handler);$client.Timeout=[Threading.Timeout]::InfiniteTimeSpan;$client.DefaultRequestHeaders.AcceptEncoding.ParseAdd('identity');$client.DefaultRequestHeaders.UserAgent.ParseAdd('Horizon-approved-checkpoint-range-resume/1')
 $deadline=[Threading.CancellationTokenSource]::new([TimeSpan]::FromHours(2))
 $allowed=@('huggingface.co','cas-bridge.xethub.hf.co','cdn-lfs.huggingface.co','cdn-lfs-us-1.huggingface.co','cdn-lfs.hf.co','us.aws.cdn.hf.co')
 $buffer=[byte[]]::new(16777216)
 while($confirmed -lt $total){
  $probe=-not $overlapPassed
  $interval=if($probe){@{start=($initial-$overlap);end=($initial-1);length=$overlap}}else{Get-HorizonResumeInterval $confirmed $total}
  $reserved=[long]$interval.length;$activeRead=[long]0
  if($reserved -gt $cap-$charged){throw 'Cumulative reservation ceiling exceeded'}
  $charged+=$reserved;$logical++;if($logical -gt 247){throw 'Logical request limit exceeded'}
  Journal @{event='interval_reserved';id=$logical;start=$interval.start;end=$interval.end;reserved_bytes=$reserved;cumulative_charge=$charged;confirmed_offset=$confirmed;source=$source;revision=$revision;uncertain_policy='full interval reservation until complete receipt'}
  $url=[Uri]$source
  try{
   for($hop=0;$hop -lt 4;$hop++){
    if($url.Scheme -ne 'https' -or $url.Host -notin $allowed -or $url.Port -ne 443 -or $url.UserInfo -or $url.Fragment){throw 'Unsafe redirect/source'}
    $requests++;if($requests -gt 988){throw 'HTTP request ceiling exceeded'}
    Journal @{event='http_start';id=$logical;hop=$hop;host=$url.Host;path=$url.AbsolutePath;range_start=$interval.start;range_end=$interval.end;body_reservation_shared_with_interval=$true}
    $request=[Net.Http.HttpRequestMessage]::new([Net.Http.HttpMethod]::Get,$url);$request.Headers.Range=[Net.Http.Headers.RangeHeaderValue]::new([long]$interval.start,[long]$interval.end)
    $timeout=[Threading.CancellationTokenSource]::CreateLinkedTokenSource($deadline.Token);$timeout.CancelAfter(60000)
    try{$response=$client.SendAsync($request,[Net.Http.HttpCompletionOption]::ResponseHeadersRead,$timeout.Token).GetAwaiter().GetResult()}finally{$request.Dispose();$timeout.Dispose()}
    $status=[int]$response.StatusCode
    Journal @{event='http_headers';id=$logical;hop=$hop;host=$url.Host;status=$status;content_length=$response.Content.Headers.ContentLength;content_range=[string]$response.Content.Headers.ContentRange}
    foreach($pair in @(@('X-Repo-Commit',$revision),@('X-Linked-Size',[string]$total),@('X-Linked-Etag',$digest))){if($response.Headers.Contains($pair[0]) -and ($response.Headers.GetValues($pair[0]) -join '').Trim('"') -ne $pair[1]){throw 'Pinned response source identity mismatch'}}
    if($status -in @(301,302,303,307,308)){
     if($hop -eq 3 -or -not $response.Headers.Location){throw 'Redirect limit/missing location'}
     $next=[Uri]::new($url,$response.Headers.Location);if($next.Scheme -ne 'https' -or $next.Host -notin $allowed -or $next.Port -ne 443 -or $next.UserInfo -or $next.Fragment){throw 'Unexpected redirect'}
     Journal @{event='redirect';id=$logical;to_host=$next.Host;body_consumed=0;signed_query_not_logged=$true};$url=$next;$response.Dispose();$response=$null;continue
    }
    Assert-HorizonRangeResponse $status $response.Content.Headers.ContentLength $response.Content.Headers.ContentRange $interval.start $interval.end $total $response.Content.Headers.ContentEncoding.Count
    $stream=$response.Content.ReadAsStream()
    try{
     while($activeRead -lt $reserved){$readLimit=[int][Math]::Min([long]1048576,($reserved-$activeRead));$timeout=[Threading.CancellationTokenSource]::CreateLinkedTokenSource($deadline.Token);$timeout.CancelAfter(60000);try{$n=$stream.ReadAsync($buffer,[int]$activeRead,$readLimit,$timeout.Token).GetAwaiter().GetResult()}finally{$timeout.Dispose()};if($n -le 0 -or $n -gt $readLimit){throw 'Short or invalid range body'};$activeRead+=[long]$n;$consumed+=[long]$n;if($consumed -gt $cap){throw 'Body ceiling exceeded'}}
    }finally{$stream.Dispose()}
    break
   }
   if($activeRead -ne $reserved){throw 'Incomplete range; no commit'}
   $hash=[Security.Cryptography.IncrementalHash]::CreateHash([Security.Cryptography.HashAlgorithmName]::SHA256);try{$hash.AppendData($buffer,0,[int]$reserved);$rangeHash=[Convert]::ToHexString($hash.GetHashAndReset()).ToLower()}finally{$hash.Dispose()}
   if($probe){$file.Position=[long]$interval.start;$local=[byte[]]::new([int]$overlap);$file.ReadExactly($local,0,$local.Length);for($i=0;$i -lt $overlap;$i++){if($local[$i] -ne $buffer[$i]){throw 'Remote overlap differs from verified local prefix'}};$overlapPassed=$true;Journal @{event='overlap_verified';start=$interval.start;end=$interval.end;body_bytes=$activeRead;sha256=$rangeHash;confirmed_offset=$confirmed}}
   else{
    if($file.Length -ne $confirmed){throw 'Staging length differs from last committed offset'}
    $file.Position=$confirmed;$file.Write($buffer,0,[int]$reserved);$file.Flush($true)
    if($file.Position -ne $interval.end+1 -or $file.Length -ne $interval.end+1){throw 'Committed file offset mismatch'}
    $confirmed=[long]($interval.end+1);$committed++
    Journal @{event='interval_committed';id=$logical;start=$interval.start;end=$interval.end;body_bytes=$activeRead;sha256=$rangeHash;confirmed_offset=$confirmed;cumulative_consumed=$consumed}
    Write-Output "COMMITTED $confirmed / $total interval=$committed"
   }
   $reserved=[long]0;$activeRead=[long]0
  }finally{if($response){$response.Dispose();$response=$null}}
 }
 $file.Flush($true);$file.Position=0;$sha=[Security.Cryptography.SHA256]::Create();try{$fullHash=[Convert]::ToHexString($sha.ComputeHash($file)).ToLower()}finally{$sha.Dispose()};if($file.Length -ne $total -or $fullHash -ne $digest){throw 'Complete checkpoint size/SHA256 mismatch'}
 $file.Dispose();$file=$null;if(Test-Path -LiteralPath $destination){throw 'Destination appeared; no overwrite'};[IO.File]::Move($staging,$destination,$false);$promoted=$true
 Save-New (Join-Path $RunDir 'download-receipt.json') @{source=$source;revision=$revision;destination=$destination;bytes=$total;sha256=$fullHash;published_lfs_sha256=$digest;new_body_bytes=$consumed;http_requests=$requests;logical_requests=$logical;automatic_retries=0;original_partial_preserved=$true;metadata_inspection='pending';inference=$false}
 & (Join-Path $PSScriptRoot 'inspect-acquired-olmoe.ps1') -RunDir $RunDir
 Save-New (Join-Path $RunDir 'resume-result.json') @{verdict='PASS';confirmed_bytes=$confirmed;body_bytes=$consumed;conservative_charge=$charged;uncertain_inflight_reservation=0;requests=$requests;committed_intervals=$committed;destination=$destination;sha256=$fullHash;original_partial=$original;seconds=$timer.Elapsed.TotalSeconds;inference=$false}
 Write-Output "RESUME_PASS bytes=$confirmed new_body=$consumed sha256=$fullHash run=$RunDir"
}catch{
 $failure=$_.Exception.Message
 if($file){try{$file.Flush($true)}catch{};$length=$file.Length;$file.Dispose();$file=$null}else{$length=if($staging -and (Test-Path -LiteralPath $staging)){(Get-Item -LiteralPath $staging).Length}else{0}}
 $verdict=if($committed -gt 0){'PARTIAL'}else{'BLOCKED'}
 $result=@{verdict=$verdict;error=$failure;confirmed_bytes=$confirmed;staged_file_length=$length;durable_next_offset=$confirmed;body_bytes_consumed=$consumed;cumulative_conservative_charge=$charged;uncertain_inflight_reservation=$reserved;confirmed_inflight_reads=$activeRead;transport_prefetch='unknown; bounded by reserved interval, never charged zero';logical_requests=$logical;http_requests=$requests;committed_intervals=$committed;overlap_verified=$overlapPassed;staging=$staging;original_partial=$original;original_unchanged=$true;destination=$destination;promoted=$promoted;seconds=$timer.Elapsed.TotalSeconds;no_retries=$true;inference=$false}
 Journal (@{event='stopped'}+$result);Save-New (Join-Path $RunDir 'resume-result.json') $result
 Write-Output "$verdict confirmed=$confirmed consumed=$consumed error=$failure run=$RunDir"
 throw
}finally{if($file){$file.Dispose()};if($response){$response.Dispose()};if($deadline){$deadline.Dispose()};if($client){$client.Dispose()};if($handler){$handler.Dispose()}}
