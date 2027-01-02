# Optional Windows PowerShell 5.1+ regression for the embedded BAT payloads.
$ErrorActionPreference = 'Stop'
$project = Split-Path $PSScriptRoot -Parent
$files = @(Get-ChildItem (Join-Path $project 'src\bat') -Filter '*.bat')
if ($files.Count -ne 18) { throw 'Expected 18 BAT files' }
foreach ($f in $files) {
    $text = [IO.File]::ReadAllText($f.FullName,[Text.Encoding]::UTF8)
    $payload = ($text -split '(?m)^# DUB-PAYLOAD\r?$',2)[1]
    $tokens = $null; $errors = $null
    [void][Management.Automation.Language.Parser]::ParseInput($payload,[ref]$tokens,[ref]$errors)
    if ($errors.Count) { throw "$($f.Name): $($errors -join '; ')" }
}
$testRoot = Join-Path ([IO.Path]::GetTempPath()) ('dub-bat-check-' + [guid]::NewGuid())
$oldSelf = $env:DUB_BAT_SELF
try {
    [void][IO.Directory]::CreateDirectory($testRoot)
    $env:DUB_BAT_SELF = Join-Path $testRoot 'fixture.bat'
    . ([scriptblock]::Create([IO.File]::ReadAllText((Join-Path $project 'scripts\bat-src\common.ps1'),[Text.Encoding]::UTF8)))
    if ((Delay '-1027') -ne -1027 -or (Delay '+0008 suffix') -ne 8 -or $null -ne (Delay '3700000') -or $null -ne (Delay 'Source')) {throw 'Delay parsing failed'}
    if ((QuoteArg 'D:\A+B\file.flac') -ne '"D:\A+B\file.flac"') {throw 'eac3to quoting failed'}
    $script:done=0; $script:skipped=0; $script:failed=0
    $list = Join-Path $testRoot 'folders.txt'
    [IO.File]::WriteAllLines($list,@('1) -1027','+0008','+8','-', '0'))
    function Ask([string]$label,[string]$default='') {return $list}
    $operation='folders'
    . ([scriptblock]::Create([IO.File]::ReadAllText((Join-Path $project 'scripts\bat-src\files.ps1'),[Text.Encoding]::UTF8)))
    foreach ($n in @('-1027','+8','+0')) {if (-not [IO.Directory]::Exists((Join-Path $testRoot $n))) {throw "Missing folder $n"}}
    if ($script:done -ne 3) {throw 'Folder deduplication failed'}
    $file=Join-Path $testRoot 'source ! +.flac'
    [IO.File]::WriteAllText($file,'source')
    $f=Get-Item -LiteralPath $file
    $out=Join-Path $testRoot 'result.flac'
    Job $f $out {param($t,$s) [IO.File]::WriteAllText($t,'new')}
    Job $f $out {param($t,$s) [IO.File]::WriteAllText($t,'BAD')}
    if ([IO.File]::ReadAllText($out) -ne 'new' -or [IO.File]::ReadAllText($file) -ne 'source') {throw 'Overwrite protection failed'}
    $out2=Join-Path $testRoot 'failed.flac'
    Job $f $out2 {param($t,$s) [IO.File]::WriteAllText($t,'partial');throw 'simulated failure'}
    if ([IO.File]::Exists($out2) -or @(Get-ChildItem -LiteralPath $testRoot -Directory -Filter '.dub-bat-*').Count) {throw 'Partial publish/cleanup failed'}
    Write-Host 'PASS: all 18 PowerShell payloads parse; delays, folder dedup, staging, no-overwrite and failure cleanup'
} finally {
    $env:DUB_BAT_SELF=$oldSelf
    Remove-Item -LiteralPath $testRoot -Recurse -Force -ErrorAction SilentlyContinue
}
