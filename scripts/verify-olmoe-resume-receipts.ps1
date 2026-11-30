param([Parameter(Mandatory)][string]$RunDir)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$revision='e26cdcd7368f20a8d5eb5926e07242ac69844819'
$expected=[long]4213512736;$initial=[long]101425393;$cap=[long]4112152879
$digest='52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002'
$partialDigest='64108ccc14c39c6a6a40327f5095ee281119f33ef01439cbfa380395a07469e6'
$RunDir=[IO.Path]::GetFullPath($RunDir)
if(-not $RunDir.StartsWith([IO.Path]::GetFullPath((Join-Path $root 'artifacts/olmoe-acquisition/')),[StringComparison]::OrdinalIgnoreCase)){throw 'Receipt directory outside acquisition root'}
$receipt=Get-Content -Raw -LiteralPath (Join-Path $RunDir 'download-receipt.json')|ConvertFrom-Json
$result=Get-Content -Raw -LiteralPath (Join-Path $RunDir 'resume-result.json')|ConvertFrom-Json
$metadata=Get-Content -Raw -LiteralPath (Join-Path $RunDir 'local-metadata-inspection.json')|ConvertFrom-Json
$authorization=Get-Content -Raw -LiteralPath (Join-Path $RunDir 'authorization.json')|ConvertFrom-Json
$events=@(Get-Content -LiteralPath (Join-Path $RunDir 'journal.jsonl')|ForEach-Object {$_|ConvertFrom-Json})
$commits=@($events|Where-Object event -eq interval_committed)
$reservations=@($events|Where-Object event -eq interval_reserved)
$headers=@($events|Where-Object event -eq http_headers)
$bodyHeaders=@($headers|Where-Object status -eq 206)
$redirectHeaders=@($headers|Where-Object status -eq 302)
$httpStarts=@($events|Where-Object event -eq http_start)
$offset=$initial;$newBytes=[long]0
foreach($commit in $commits){if([long]$commit.start -ne $offset -or [long]$commit.end-[long]$commit.start+1 -ne [long]$commit.body_bytes -or [long]$commit.confirmed_offset -ne [long]$commit.end+1 -or [long]$commit.body_bytes -gt 16777216 -or $commit.sha256 -notmatch '^[a-f0-9]{64}$'){throw 'Committed range continuity/size/hash-receipt failure'};$offset=[long]$commit.confirmed_offset;$newBytes+=[long]$commit.body_bytes}
$reservationTotal=[long]0
foreach($r in $reservations){if($r.source -ne $receipt.source -or $r.revision -ne $revision -or [long]$r.reserved_bytes -ne [long]$r.end-[long]$r.start+1){throw 'Source/reservation mismatch'};$reservationTotal+=[long]$r.reserved_bytes;$matched=@($bodyHeaders|Where-Object id -eq $r.id);if($matched.Count -ne 1 -or [long]$matched[0].content_length -ne [long]$r.reserved_bytes -or $matched[0].content_range -ne "bytes $($r.start)-$($r.end)/$expected"){throw 'Response interval audit failed'}}
$overlaps=@($events|Where-Object event -eq overlap_verified)
if($commits.Count -ne 246 -or $reservations.Count -ne 247 -or $overlaps.Count -ne 1 -or $overlaps[0].body_bytes -ne 65536 -or $overlaps[0].start -ne 101359857 -or $overlaps[0].end -ne 101425392 -or $offset -ne $expected -or $newBytes -ne 4112087343 -or $reservationTotal -ne $cap){throw 'Range count/byte/overlap audit failed'}
if($headers.Count -ne 494 -or $httpStarts.Count -ne 494 -or $bodyHeaders.Count -ne 247 -or $redirectHeaders.Count -ne 247 -or @($events|Where-Object event -eq stopped).Count -ne 0 -or $result.body_bytes -ne $cap -or $result.conservative_charge -ne $cap -or $result.uncertain_inflight_reservation -ne 0 -or $result.verdict -ne 'PASS' -or $receipt.automatic_retries -ne 0){throw 'Terminal transfer accounting audit failed'}
if($metadata.verdict -ne 'PASS' -or $metadata.revision -ne $revision -or $metadata.metadata_region_bytes -ne 1782304 -or $metadata.descriptors_match_pinned -ne 195 -or $metadata.inference -or $metadata.tensor_payload_read_for_inspection -or $receipt.revision -ne $revision -or $receipt.sha256 -ne $digest){throw 'Final integrity/metadata receipt mismatch'}
$destination=Join-Path $root 'models/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf'
if($receipt.destination -ne $destination -or (Get-Item -LiteralPath $destination).Length -ne $expected -or (Get-FileHash -Algorithm SHA256 -LiteralPath $destination).Hash.ToLower() -ne $digest){throw 'Promoted file integrity audit failed'}
$original=$authorization.original
if((Get-Item -LiteralPath $original).Length -ne $initial -or (Get-FileHash -Algorithm SHA256 -LiteralPath $original).Hash.ToLower() -ne $partialDigest){throw 'Original partial changed'}
$previousJournal=Join-Path $root 'artifacts/olmoe-acquisition/recovery-7ab59c509b954642938fd8dfbaa460d7/journal.jsonl'
if((Get-FileHash -Algorithm SHA256 -LiteralPath $previousJournal).Hash.ToLower() -ne $events[0].previous_journal_sha256){throw 'Previous journal changed'}
$advertisedRedirectBodies=[long]0;foreach($h in $redirectHeaders){$advertisedRedirectBodies+=[long]$h.content_length}
$audit=[ordered]@{verdict='PASS';revision=$revision;destination=$destination;complete_bytes=$expected;complete_sha256=$digest;metadata_descriptors_match=195;metadata_bytes_read=1782304;new_missing_bytes=$newBytes;new_overlap_bytes=65536;new_verified_range_body_bytes=$cap;new_conservative_charge=$cap;uncertain_inflight_range_reservation=0;logical_ranges=247;http_requests=494;redirects=247;retries=0;redirect_body_reads_by_script=0;redirect_advertised_body_lengths_total=$advertisedRedirectBodies;transport_prefetch_or_automatic_drain='not measured; distinct from application-consumed range bodies';local_staging_bytes_written=$expected;original_partial_bytes=$initial;original_partial_sha256=$partialDigest;original_partial_unchanged=$true;previous_journal_unchanged=$true;previous_checkpoint_attempts=@(@{confirmed_application_body_bytes=0;conservative_charge=$expected},@{confirmed_application_body_bytes=$initial;conservative_charge=$expected});all_attempts_confirmed_checkpoint_body_bytes=($initial+$cap);all_attempts_conservative_checkpoint_charge=($expected+$expected+$cap);previous_identity_api_body_bytes=4800;all_attempts_confirmed_body_bytes_including_previous_api=($initial+$cap+4800);seconds=$result.seconds;inference=$false;utc=[DateTime]::UtcNow.ToString('o')}
$bytes=[Text.Encoding]::UTF8.GetBytes(($audit|ConvertTo-Json -Depth 8));$target=Join-Path $RunDir 'final-audit.json';$f=[IO.FileStream]::new($target,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read);try{$f.Write($bytes);$f.Flush($true)}finally{$f.Dispose()}
$audit|ConvertTo-Json -Depth 8
