@echo off
setlocal DisableDelayedExpansion
set "DUB_BAT_SELF=%~f0"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -Command "$raw=[IO.File]::ReadAllText($env:DUB_BAT_SELF,[Text.Encoding]::UTF8); $payload=($raw -split '(?m)^# DUB-PAYLOAD\r?$',2)[1]; if(-not $payload){exit 1}; & ([scriptblock]::Create($payload))"
set "DUB_EXIT=%ERRORLEVEL%"
echo.
pause
exit /b %DUB_EXIT%
# DUB-PAYLOAD
# DUB Workbench: self-contained Windows PowerShell 5.1+ implementation.
# No source is replaced. A private staging directory is used for each output.
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetDirectoryName($env:DUB_BAT_SELF)
$tools = @{}
$audio = @('wav','w64','flac','ac3','eac3','dts','aac','m4a','mp3','ogg','opus','thd','truehd','dtshd','mka')
$native = @('wav','w64','flac','ac3','eac3','dts')
$eac = $native + @('aac','thd','truehd','dtshd')
$video = @('mkv','mp4','m4v','mov','ts','m2ts','avi','webm','mpg','mpeg','wmv','vob','flv')
$mat = @('mkv','mka','mks','mk3d')
$invariant = [Globalization.CultureInfo]::InvariantCulture
function Ask([string]$label,[string]$default='') {
    $value = Read-Host "$label [$default]"
    if ([string]::IsNullOrWhiteSpace($value)) { return $default }
    return $value.Trim()
}
function Choice([string]$label,[string[]]$values,[string]$default) {
    $value = Ask "$label ($($values -join '/'))" $default
    if ($value -notin $values) { throw "Недопустимый вариант: $value" }
    return $value.ToLowerInvariant()
}
function Integer([string]$value,[int]$min,[int]$max) {
    $n = 0
    if (-not [int]::TryParse($value,[ref]$n) -or $n -lt $min -or $n -gt $max) { throw "Допустимый диапазон: $min..$max" }
    return $n
}
function Delay([string]$value) {
    if ($value.Trim() -notmatch '^([+-]?\d+)(?:ms)?(?:$|[\s_])') { return $null }
    $n = 0
    if (-not [int]::TryParse($Matches[1],[ref]$n) -or [math]::Abs([long]$n) -gt 3600000) { return $null }
    return $n
}
function Signed([int]$n) { if ($n -ge 0) { return "+$n" }; return "$n" }
function Ext($file) { return $file.Extension.TrimStart('.').ToLowerInvariant() }
function Tool([string]$name) {
    if ($tools.ContainsKey($name)) { return $tools[$name] }
    $exe = "$name.exe"
    $custom = [Environment]::GetEnvironmentVariable(('DUB_' + $name.ToUpperInvariant()))
    $candidates = @($custom)
    if ($name -eq 'ffprobe' -and $tools.ContainsKey('ffmpeg')) { $candidates += Join-Path ([IO.Path]::GetDirectoryName($tools['ffmpeg'])) $exe }
    $sub = switch ($name) {'ffmpeg' {'ffmpeg\bin'} 'ffprobe' {'ffmpeg\bin'} 'mkvmerge' {'mkvtoolnix'} 'mkvpropedit' {'mkvtoolnix'} 'qaac64' {'qaac'} default {$name}}
    $candidates += "G:\DUB Software\$sub\$exe"
    $cmd = Get-Command $exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($cmd) { $candidates += $cmd.Source }
    foreach ($candidate in $candidates) {
        if ($candidate -and [IO.File]::Exists($candidate)) { $tools[$name] = [IO.Path]::GetFullPath($candidate); return $tools[$name] }
    }
    $path = (Ask "Полный путь к $exe").Trim('"')
    if (-not [IO.Path]::IsPathRooted($path) -or -not [IO.File]::Exists($path) -or [IO.Path]::GetExtension($path) -ne '.exe') { throw "Утилита не найдена: $exe" }
    $tools[$name] = $path; return $path
}
# Quote every argument, including '+' in eac3to paths. No cmd.exe shell interpolation.
function QuoteArg([string]$value) {
    return '"' + ($value -replace '(\\*)"', '$1$1\"' -replace '(\\+)$', '$1$1') + '"'
}
function Run([string]$name,[string[]]$argv,[switch]$Capture,[switch]$Merge) {
    $info = New-Object Diagnostics.ProcessStartInfo
    $info.FileName = Tool $name
    $info.Arguments = ($argv | ForEach-Object { QuoteArg $_ }) -join ' '
    $info.UseShellExecute = $false
    $info.RedirectStandardOutput = [bool]$Capture
    if ($Capture) { $info.StandardOutputEncoding = [Text.Encoding]::UTF8 }
    $p = [Diagnostics.Process]::Start($info)
    if (-not $p) { throw "Не удалось запустить $name" }
    try {
        $text = if ($Capture) { $p.StandardOutput.ReadToEnd() } else { '' }
        $p.WaitForExit()
        if ($p.ExitCode -ne 0 -and -not ($Merge -and $p.ExitCode -eq 1)) { throw "$name завершился с кодом $($p.ExitCode)" }
        if ($p.ExitCode -eq 1 -and $Merge) { Write-Host 'MKVToolNix: завершено с предупреждением' -ForegroundColor Yellow }
        if ($Capture) { return $text }
    } finally { $p.Dispose() }
}
function FF([string[]]$argv) {
    Run 'ffmpeg' (@('-hide_banner','-nostdin','-n','-xerror') + $argv)
}
function Probe($file) {
    $raw = Run 'ffprobe' @('-v','error','-select_streams','a','-show_entries','stream=index,channels,codec_name,sample_rate,profile,sample_fmt,bits_per_sample,bits_per_raw_sample','-of','json',$file.FullName) -Capture
    return @((ConvertFrom-Json $raw).streams | Where-Object {$_})
}
# Like Workbench: preserve metadata separately from optional decode gain/DRC.
$script:dolbyKeep = $null
$script:dolbyApply = $null
$script:dolbyDrc = $null
function DolbyDecodePreferences {
    if ($null -eq $script:dolbyApply) {
        $script:dolbyApply = (Choice 'Применять DialNorm (громкость) при декодировании' @('y','n') 'n') -eq 'y'
        $script:dolbyDrc = (Choice 'Применять Dolby DRC (динамическая компрессия)' @('y','n') 'n') -eq 'y'
    }
}
function FFDecode($file,[string[]]$argv) {
    $tracks = @(Probe $file)
    if ($tracks.Count -eq 0) {throw 'Нет аудиодорожки'}
    $track = $tracks[0]
    $prefix = @()
    if ($track.codec_name -in @('ac3','eac3','truehd')) {
        DolbyDecodePreferences
        if ($track.codec_name -eq 'truehd' -and $script:dolbyApply) {throw 'FFmpeg: применение DialNorm для TrueHD не поддерживается. Используйте eac3to 4.01+ или отключите применение.'}
        if ($track.codec_name -in @('ac3','eac3')) {
            $drc = if ($script:dolbyDrc) {'1'} else {'0'}
            $dn = if ($script:dolbyApply) {'-31'} else {'0'}
            $prefix = @("-drc_scale:$($track.index)",$drc,"-target_level:$($track.index)",$dn)
        }
    }
    if ([Array]::IndexOf($argv,'-c:a') -ge 0 -and $argv[([Array]::IndexOf($argv,'-c:a') + 1)] -eq 'ac3') { $argv = @($argv[0..($argv.Count-2)]) + @('-dialnorm','-31',$argv[-1]) }
    if ($prefix.Count) { Write-Host "Dolby: $($prefix -join ' ')" }
    FF ($prefix + $argv)
}
function Tracks($file) {
    $raw = Run 'mkvmerge' @('-J',$file.FullName) -Capture
    return @((ConvertFrom-Json $raw).tracks | Where-Object {$_})
}
function Files([string[]]$extensions,[bool]$recursive=$false) {
    # Only skip outputs of this operation, not valid inputs of other tools.
    $suffix = switch ($operation) {
        'manual_delay' {'-new$'} 'edit' {'_edited$'} 'fps' {'_fps$'}
        'convert_audio' {'_converted$'} 'remove_audio' {'_no_audio$'}
        'clear_tags' {'_no_tags$'} 'attachments' {'_no_attachments$'}
        'crc' {'_no_crc$'} 'rename' {'_names$'} 'flags' {'_flags$'}
        'tracks' {'_tracks$'} 'tags' {'_tags$'} 'import' {'_mux$'}
        'encode' {'_(h264|hevc)$'} default {''}
    }
    # Never traverse reparse-point directories or private staging folders.
    $queue = New-Object 'System.Collections.Generic.Queue[string]'
    $queue.Enqueue($root)
    while ($queue.Count) {
        $dir = $queue.Dequeue()
        foreach ($f in Get-ChildItem -LiteralPath $dir -File) {
            if (($f.Attributes -band [IO.FileAttributes]::ReparsePoint) -eq 0 -and (Ext $f) -in $extensions -and (-not $suffix -or $f.BaseName -notmatch $suffix)) { $f }
        }
        if ($recursive) {
            foreach ($d in Get-ChildItem -LiteralPath $dir -Directory) {
                if (($d.Attributes -band [IO.FileAttributes]::ReparsePoint) -eq 0 -and $d.Name -notlike '.dub-bat-*') { $queue.Enqueue($d.FullName) }
            }
        }
    }
}
function Output($f,[string]$suffix,[string]$extension,[string]$dir='') {
    if (-not $dir) { $dir = $f.DirectoryName }
    return [IO.Path]::Combine($dir, $f.BaseName + $suffix + '.' + $extension)
}
function Job($file,[string]$destination,[scriptblock]$action) {
    if ([IO.File]::Exists($destination) -or [IO.Directory]::Exists($destination)) {
        Write-Host "Пропуск: уже существует $destination" -ForegroundColor Yellow
        $script:skipped++; return
    }
    $stage = $null
    try {
        $stage = [IO.Path]::Combine([IO.Path]::GetDirectoryName($destination), '.dub-bat-' + [guid]::NewGuid().ToString('N'))
        [void][IO.Directory]::CreateDirectory($stage)
        $temp = [IO.Path]::Combine($stage,'result' + [IO.Path]::GetExtension($destination))
        & $action $temp $stage
        if (-not [IO.File]::Exists($temp) -or (Get-Item -LiteralPath $temp).Length -le 0) { throw 'Пустой или отсутствующий результат' }
        [IO.File]::SetAttributes($temp, [IO.FileAttributes]::Normal)
        # File.Move never overwrites an existing destination, even if it appeared during processing.
        [IO.File]::Move($temp,$destination)
        Write-Host "Готово: $destination" -ForegroundColor Green
        $script:done++
    } catch { $script:failed++; Write-Host "Ошибка: $($file.Name) — $_" -ForegroundColor Red }
    finally { if ($stage -and [IO.Directory]::Exists($stage)) { Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue } }
}
function Eac([string[]]$argv,$file) {
    $codec = Ext $file
    # Use actual codec when FFprobe is already available; never require it for eac3to.
    if (-not $tools.ContainsKey('ffprobe')) {
        $probeCmd = Get-Command 'ffprobe.exe' -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        $probeCandidates = @($env:DUB_FFPROBE,'G:\DUB Software\ffmpeg\bin\ffprobe.exe')
        if ($env:DUB_FFMPEG) { $probeCandidates += Join-Path ([IO.Path]::GetDirectoryName($env:DUB_FFMPEG)) 'ffprobe.exe' }
        if ($probeCmd) { $probeCandidates += $probeCmd.Source }
        foreach ($candidate in $probeCandidates) {
            if ($candidate -and [IO.File]::Exists($candidate)) { $tools['ffprobe'] = $candidate; break }
        }
    }
    if ($tools.ContainsKey('ffprobe')) {
        try {
            $tracks = @(Probe $file)
            if ($tracks.Count -eq 1 -and $tracks[0].codec_name) { $codec = $tracks[0].codec_name }
        } catch { Write-Host 'FFprobe: используется расширение исходного файла.' -ForegroundColor Yellow }
    }
    if ($codec -in @('ac3','eac3','thd','truehd')) {
        $pcm = [IO.Path]::GetExtension($argv[1]).TrimStart('.').ToLowerInvariant() -in @('flac','wav','w64','rf64')
        if ($pcm) {
            DolbyDecodePreferences
            if ($script:dolbyApply) { $argv += '-applyDialnorm' }
            if ($script:dolbyDrc -and $codec -in @('ac3','eac3')) { $argv += '-allowDrc' }
        } else {
            if ($null -eq $script:dolbyKeep) { $script:dolbyKeep = (Choice 'Сохранить исходный DialNorm (n = нейтральный -31 dB)' @('y','n') 'y') -eq 'y' }
            if ($script:dolbyKeep) { $argv += '-keepdialnorm' }
        }
        Write-Host "Dolby: $($argv -join ' ')"
    }
    Run 'eac3to' ($argv + '-progressnumbers')
}
function Recursive { return (Choice 'Включая подпапки' @('y','n') 'n') -eq 'y' }
function UniqueJobs($rows,[scriptblock]$process) {
    # Preflight duplicate outputs, not just first-writer wins.
    $grouped = @($rows | Group-Object -Property destination)
    foreach ($group in $grouped) {
        if ($group.Count -gt 1) { $script:failed += $group.Count; Write-Host "Конфликт имён: $($group.Name)" -ForegroundColor Red; continue }
        $row = $group.Group[0]
        & $process $row
    }
}
function Row($file,[string]$destination,$delay=$null) {
    return [pscustomobject]@{file=$file;destination=$destination;delay=$delay}
}
function ShiftFilter([int]$ms) {
    if ($ms -gt 0) { return @('-af',"adelay=${ms}:all=1") }
    if ($ms -lt 0) { $seconds = ([math]::Abs($ms)/1000.0).ToString('0.000',$invariant); return @('-af',"atrim=start=$seconds,asetpts=PTS-STARTPTS") }
    return @()
}
function QualityArgs([string]$format,[string]$mode,[int]$rate,[int]$quality,[int]$channels) {
    if ($channels -lt 1 -or $channels -gt 8 -or ($format -eq 'ac3' -and $channels -gt 6)) { throw 'Неподдерживаемое число каналов; автоматическое сведение отключено' }
    if ($mode -eq 'vbr') { return @('-q:a',"$quality") }
    if ($mode -in @('smart','hq')) {
        $rates = if ($format -eq 'aac') { if ($mode -eq 'hq') { @(192,384,512) } else { @(128,256,384) } } else { if ($mode -eq 'hq') { @(256,640) } else { @(192,448) } }
        $i = if ($channels -le 2) {0} elseif ($channels -le 6) {1} else {2}
        $rate = $rates[$i]
    }
    return @('-b:a',"${rate}k")
}
function QAAC($file,[string]$temp,[string]$stage,[string]$mode,[int]$rate,[int]$quality,[int]$ms=0) {
    $tracks = @(Probe $file)
    if ($tracks.Count -eq 0) { throw 'Нет аудиодорожки' }
    $ch = [int]$tracks[0].channels
    if ($ch -lt 1 -or $ch -gt 8) { throw 'QAAC: только 1–8 каналов' }
    $flag = '--cvbr'
    if ($mode -eq 'tvbr') { $flag = '--tvbr'; $rate = $quality }
    elseif ($mode -in @('smart','hq')) { $rate = if ($ch -le 2) {256} elseif ($ch -le 6) {if ($mode -eq 'hq') {384} else {192}} else {if ($mode -eq 'hq') {512} else {256}} }
    # PowerShell 5.1 pipes corrupt binary stdout; use a private W64 PCM intermediate.
    $pcm = Join-Path $stage 'input.w64'
    FFDecode $file (@('-i',$file.FullName,'-map','0:a:0','-vn','-sn','-dn') + @(ShiftFilter $ms) + @('-c:a','pcm_s24le','-f','w64',$pcm))
    Run 'qaac64' @($flag,"$rate",'--quality','2',$pcm,'-o',$temp)
}

$operation = 'convert_audio'
$defaultMode = 'aac'

$script:done=0; $script:skipped=0; $script:failed=0
try {
    Write-Host ('DUB Workbench / ' + $operation + ' / ' + $root)
    Write-Host 'Рабочая папка — каталог BAT. Результаты не перезаписываются.'
if ($operation -eq 'convert_audio') {
    $format = Choice 'Формат результата' @('aac','ac3','qaac','qaac_he','qaac_alac') $defaultMode
    $mode = if ($format -eq 'qaac_alac') {'lossless'} elseif ($format -eq 'qaac_he') {Choice 'HE-AAC' @('cvbr','abr','cbr') 'cvbr'} elseif ($format -eq 'qaac') {Choice 'QAAC' @('tvbr','cvbr','abr','cbr','smart','hq') 'tvbr'} elseif ($format -eq 'aac') {Choice 'AAC' @('cbr','vbr','smart','hq') 'cbr'} else {Choice 'AC3' @('cbr','smart','hq') 'cbr'}
    $rate = 200; $quality = 2
    if ($mode -in @('cvbr','abr','cbr')) {
        $rate = if ($format -eq 'ac3') {Integer (Ask 'Битрейт, кбит/с' '192') 32 640} elseif ($format -like 'qaac*') {Integer (Ask 'Битрейт, кбит/с' $(if ($format -eq 'qaac_he') {'96'} else {'256'})) 32 768} else {Integer (Ask 'Битрейт, кбит/с' '200') 32 1024}
        if ($format -eq 'ac3' -and $rate -notin @(32,40,48,56,64,80,96,112,128,160,192,224,256,320,384,448,512,576,640)) {throw 'Недопустимый битрейт AC3'}
    } elseif ($mode -eq 'tvbr') {$quality = Integer (Ask 'TVBR' '90') 0 127}
    elseif ($mode -eq 'vbr') {$quality = Integer (Ask 'Качество AAC' '2') 1 5}
    $ext = if ($format -eq 'qaac_alac') {Choice 'Формат файла' @('m4a','caf') 'm4a'} elseif ($format -like 'qaac*') {Choice 'Формат файла' @('m4a','aac','caf') 'm4a'} elseif ($format -eq 'aac') {Choice 'Формат файла' @('aac','m4a') 'aac'} else {'ac3'}
    if ($ext -eq 'caf') {Write-Host 'CAF: возможна потеря последних сэмплов при декодировании FFmpeg. Для обычного муксинга используйте M4A.' -ForegroundColor Yellow}
    $formats = $audio + $video
    if ($format -eq 'aac') {$formats += @('wma','aiff','aif','ape')}
    $rows = @(Files $formats (Recursive) | ForEach-Object {Row $_ (Output $_ '_converted' $ext)})
    UniqueJobs $rows {param($r)
        Job $r.file $r.destination {param($t,$s)
            if ($format -like 'qaac*') {
                $tracks = @(Probe $r.file)
                if ($tracks.Count -eq 0) {throw 'Нет аудиодорожки'}
                $pcm = Join-Path $s 'input.w64'
                $pcmCodec = 'pcm_s24le'
                if ($format -eq 'qaac_alac') {
                    $bits = 0
                    if (-not [int]::TryParse([string]$tracks[0].bits_per_raw_sample,[ref]$bits) -or $bits -le 0) {[void][int]::TryParse([string]$tracks[0].bits_per_sample,[ref]$bits)}
                    if ($bits -le 0) {$bits=if ($tracks[0].sample_fmt -in @('u8','u8p','s16','s16p')) {16} else {32}}
                    $pcmCodec = if ($bits -le 16) {'pcm_s16le'} elseif ($bits -le 24) {'pcm_s24le'} else {'pcm_s32le'}
                }
                FFDecode $r.file @('-i',$r.file.FullName,'-map','0:a:0','-vn','-sn','-dn','-c:a',$pcmCodec,'-f','w64',$pcm)
                $args = @()
                if ($format -eq 'qaac_alac') {$args += @('--alac','--rate','keep')} else {
                    if ($format -eq 'qaac_he') {$args += '--he'}
                    $ch = [int]$tracks[0].channels
                    $flag = '--cvbr'; $value = $rate
                    if ($mode -eq 'tvbr') {$flag='--tvbr';$value=$quality}
                    elseif ($mode -in @('abr','cbr')) {$flag="--$mode"}
                    elseif ($mode -in @('smart','hq')) {$value=if ($ch -le 2) {256} elseif ($ch -le 6) {if ($mode -eq 'hq') {384} else {192}} else {if ($mode -eq 'hq') {512} else {256}}}
                    $args += @($flag,"$value",'--quality','2')
                }
                if ($ext -eq 'aac') {$args += '--adts'} elseif ($ext -eq 'caf') {$args += '--caf'}
                Run 'qaac64' ($args + @($pcm,'-o',$t)); return
            }
            $tracks = @(Probe $r.file)
            if ($tracks.Count -eq 0) {throw 'Нет аудиодорожки'}
            FFDecode $r.file (@('-i',$r.file.FullName,'-map','0:a:0','-vn','-sn','-dn','-c:a',$format) + @(QualityArgs $format $mode $rate $quality ([int]$tracks[0].channels)) + @($t))
        }
    }
} else {
    $format = Choice 'Контейнер результата' @('mkv','mka','mp4','m4a','aac') $defaultMode
    $formats = if ($format -eq 'mp4') {$video} else {$audio + $video}
    $rows = @(Files $formats (Recursive) | Where-Object {if ($format -in @('m4a','aac')) {$_.BaseName -notmatch '_converted$'} else {(Ext $_) -ne $format}} | ForEach-Object {Row $_ (Output $_ $(if ($format -in @('m4a','aac')) {'_converted'} else {''}) $format)})
    UniqueJobs $rows {param($r)
        Job $r.file $r.destination {param($t,$s)
            if ($format -eq 'mp4') {FF @('-i',$r.file.FullName,'-map','0:v?','-map','0:a?','-c','copy','-movflags','+faststart',$t);return}
            if ($format -in @('m4a','aac')) {
                $tracks = @(Probe $r.file)
                if ($tracks.Count -eq 0 -or ($tracks[0].codec_name -ne 'aac' -and -not ($format -eq 'm4a' -and $tracks[0].codec_name -eq 'alac'))) {throw 'Несовместимый кодек первой аудиодорожки'}
                FF @('-i',$r.file.FullName,'-map','0:a:0','-vn','-sn','-dn','-c:a','copy',$t);return
            }
            $a = @('-o',$t)
            if ($format -eq 'mka') {$a += @('--no-video','--no-subtitles','--no-attachments','--no-buttons')}
            Run 'mkvmerge' ($a + $r.file.FullName) -Merge
        }
    }
}

} catch { $script:failed++; Write-Host ('Ошибка: ' + $_) -ForegroundColor Red }
Write-Host "Готово: $script:done | Пропущено: $script:skipped | Ошибок: $script:failed"
if ($script:failed -gt 0) { exit 1 }; exit 0
