param([Parameter(Mandatory)][string]$RunDir)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$path=Join-Path $root 'models/OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf'
$expected=[long]4213512736;$cap=1782304;$directoryEnd=1782293
$receipt=Get-Content -Raw -LiteralPath (Join-Path $RunDir 'download-receipt.json')|ConvertFrom-Json
if($receipt.destination -ne $path -or [long]$receipt.bytes -ne $expected -or $receipt.sha256 -ne '52cab60d1dbc2158c3865647fb39cf8435545e9407e5f63ad75ea5767ebeb002'){throw 'Download receipt not verified for exact source'}
$manifestPath=Join-Path $root 'artifacts/v2_0a/full-weight-manifest.json'
if((Get-FileHash -LiteralPath $manifestPath -Algorithm SHA256).Hash.ToLower() -ne 'e0b1964e644c29ece99dad259f917cc670c1dbfc635be8724dc42d59f96b5c73'){throw 'Pinned manifest changed'}
$manifest=Get-Content -Raw -LiteralPath $manifestPath|ConvertFrom-Json
$file=[IO.FileStream]::new($path,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read,65536,[IO.FileOptions]::SequentialScan)
try{
 if($file.Length -ne $expected){throw 'Checkpoint length changed'}
 $prefix=[byte[]]::new($cap);$at=0
 while($at -lt $cap){$n=$file.Read($prefix,$at,$cap-$at);if($n -lt 1){throw 'Truncated metadata region'};$at+=$n}
 $hash=[Security.Cryptography.IncrementalHash]::CreateHash([Security.Cryptography.HashAlgorithmName]::SHA256)
 try{$hash.AppendData($prefix,0,$directoryEnd);$metadataSha=[Convert]::ToHexString($hash.GetHashAndReset()).ToLower()}finally{$hash.Dispose()}
 if($metadataSha -ne 'e863edabac8cd61e089349735a5bb66293c0059c0db1a598bfb0c629059ff3a9'){throw 'Exact metadata-prefix hash mismatch'}
 $memory=[IO.MemoryStream]::new($prefix,$false);$utf8=[Text.UTF8Encoding]::new($false,$true);$reader=[IO.BinaryReader]::new($memory,$utf8,$true)
 function Need([long]$n){if($n -lt 0 -or $n -gt $cap-$memory.Position){throw 'Metadata buffer boundary exceeded'}}
 function U32 {Need 4;return $reader.ReadUInt32()}
 function U64 {Need 8;return $reader.ReadUInt64()}
 function Skip([long]$n){Need $n;$memory.Position+=$n}
 function Read-GgufString([bool]$Keep){$n=U64;if($n -gt 1048576){throw 'String allocation limit'};Need ([long]$n);if($Keep){return $utf8.GetString($reader.ReadBytes([int]$n))};Skip ([long]$n)}
 function Read-GgufValue([uint32]$kind){
  switch($kind){
   0 {Need 1;return $reader.ReadByte()};1 {Need 1;return $reader.ReadSByte()};2 {Need 2;return $reader.ReadUInt16()};3 {Need 2;return $reader.ReadInt16()};4 {return (U32)};5 {Need 4;return $reader.ReadInt32()};6 {Need 4;return $reader.ReadSingle()};7 {Need 1;$b=$reader.ReadByte();if($b -gt 1){throw 'Invalid bool'};return $b};8 {return (Read-GgufString $true)}
   9 {$sub=U32;$count=U64;if($count -gt 100000 -or $sub -eq 9){throw 'Array bound/nesting'};if($sub -eq 8){for($i=[long]0;$i -lt $count;$i++){Read-GgufString $false}}else{$sizes=@{0=1;1=1;2=2;3=2;4=4;5=4;6=4;7=1;10=8;11=8;12=8};if(-not $sizes.ContainsKey([int]$sub)){throw 'Unknown array type'};Skip ([long]$count*[long]$sizes[[int]$sub])};return @{element_type=$sub;count=$count;contents_not_retained=$true}}
   10 {return (U64)};11 {Need 8;return $reader.ReadInt64()};12 {Need 8;return $reader.ReadDouble()};default {throw 'Unsupported GGUF metadata type'}
  }
 }
 try{
  Need 24;if([Text.Encoding]::ASCII.GetString($reader.ReadBytes(4)) -ne 'GGUF'){throw 'Magic mismatch'}
  $version=U32;$tensors=U64;$fields=U64;if($version -ne 3 -or $tensors -ne 195 -or $fields -ne 39){throw 'Header counts/version mismatch'}
  $metadata=[ordered]@{}
  for($i=0;$i -lt $fields;$i++){$key=Read-GgufString $true;$kind=U32;if($metadata.Contains($key)){throw 'Duplicate metadata key'};if($key -eq 'tokenizer.chat_template' -and $kind -eq 8){$n=U64;Skip ([long]$n);$value=@{string_bytes=$n;contents_not_retained=$true}}else{$value=Read-GgufValue $kind};$metadata[$key]=@{type=$kind;value=$value}}
  $descriptors=[Collections.Generic.List[object]]::new()
  for($i=0;$i -lt $tensors;$i++){
   $name=Read-GgufString $true;$nd=U32;if($nd -lt 1 -or $nd -gt 4){throw 'Tensor rank bound'};$dims=[Collections.Generic.List[long]]::new();$product=[Numerics.BigInteger]::One
   for($d=0;$d -lt $nd;$d++){$dim=U64;if($dim -lt 1 -or $dim -gt 16777216){throw 'Tensor dimension bound'};$dims.Add([long]$dim);$product*=[Numerics.BigInteger]$dim}
   $type=U32;$relative=U64;$layout=switch($type){0 {@(1,4)};12 {@(256,144)};14 {@(256,210)};default {throw 'Unsupported checkpoint tensor type'}}
   if($dims[0]%$layout[0]){throw 'Quantization block misalignment'}
   $bytesBig=($product*[Numerics.BigInteger]$layout[1])/[Numerics.BigInteger]$layout[0];if($bytesBig -gt $expected){throw 'Tensor size overflow/bound'};$bytes=[long]$bytesBig
   if($relative%32 -or $relative -gt $expected-$cap-$bytes){throw 'Tensor file range/alignment mismatch'};$absolute=[long]$relative+$cap
   $pinned=$manifest.all_ranges[$i]
   if($pinned.name -ne $name -or $pinned.type_code -ne $type -or ($pinned.dims -join ',') -ne ($dims -join ',') -or [long]$pinned.relative_offset -ne $relative -or [long]$pinned.absolute_offset -ne $absolute -or [long]$pinned.bytes -ne $bytes){throw "Pinned descriptor mismatch: $name"}
   $descriptors.Add(@{name=$name;type=$pinned.type;dims=$dims.ToArray();relative_offset=$relative;absolute_offset=$absolute;bytes=$bytes})
  }
  if($memory.Position -ne $directoryEnd -or [long]([Math]::Ceiling($memory.Position/32.0)*32) -ne $cap){throw 'Directory end/data-base mismatch'}
  $end=[long]$cap;foreach($t in ($descriptors|Sort-Object absolute_offset)){if($t.absolute_offset -lt $end){throw 'Overlapping tensors'};$end=[long]$t.absolute_offset+[long]$t.bytes}
  if($metadata['general.architecture'].value -ne 'olmoe' -or $metadata['tokenizer.ggml.model'].value -ne 'gpt2' -or $metadata['tokenizer.ggml.pre'].value -ne 'olmo' -or $metadata['tokenizer.ggml.tokens'].value.count -ne 50304 -or $metadata['tokenizer.ggml.merges'].value.count -ne 50009){throw 'Architecture/tokenizer metadata mismatch'}
  $result=[ordered]@{verdict='PASS';path=$path;file_bytes=$expected;full_sha256=$receipt.sha256;revision=$receipt.revision;metadata_region_bytes=$cap;metadata_directory_bytes=$directoryEnd;metadata_sha256=$metadataSha;version=$version;tensor_count=$tensors;metadata_count=$fields;alignment=32;data_offset=$cap;descriptors_match_pinned=195;tokenizer_strings_retained=$false;metadata=$metadata;tensors=$descriptors;inference=$false;tensor_payload_read_for_inspection=$false}
  $out=[Text.Encoding]::UTF8.GetBytes(($result|ConvertTo-Json -Depth 10));if($out.Length -gt 2097152){throw 'Metadata receipt bound'};$target=Join-Path $RunDir 'local-metadata-inspection.json';$f=[IO.FileStream]::new($target,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read);try{$f.Write($out);$f.Flush($true)}finally{$f.Dispose()}
  Write-Output "METADATA_PASS GGUF=$version tensors=$tensors fields=$fields tokenizer=gpt2/olmo vocabulary=50304 matched=195 bytes_read=$cap"
 }finally{$reader.Dispose();$memory.Dispose()}
}finally{$file.Dispose()}
