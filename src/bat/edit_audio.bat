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

$operation = 'edit'
$defaultMode = ''

$script:done=0; $script:skipped=0; $script:failed=0
try {
    Write-Host ('DUB Workbench / ' + $operation + ' / ' + $root)
    Write-Host 'Рабочая папка — каталог BAT. Результаты не перезаписываются.'
function FpsValue([string]$v) {
    $n = 0.0
    if (-not [double]::TryParse($v.Replace(',','.'),[Globalization.NumberStyles]::Number,$invariant,[ref]$n) -or $n -lt 1 -or $n -gt 120) {throw 'FPS: 1–120'}
    return $n.ToString('0.000',$invariant)
}
# Bitrate selection is independent of the FPS ratio and of the input extension.
function FpsValidBitrate([string]$codec,[int]$rate) {
    switch ($codec) {
        'ac3' {return $rate -in @(32,40,48,56,64,80,96,112,128,160,192,224,256,320,384,448,512,576,640)}
        'dts' {return $rate -in @(768,1509,1536)}
        'eac3' {return $rate -ge 32 -and $rate -le 6144}
        'aac' {return $rate -ge 32 -and $rate -le 512}
        default {return $false}
    }
}
function FpsRawAc3Rate([string]$path) {
    $rates=@(32,40,48,56,64,80,96,112,128,160,192,224,256,320,384,448,512,576,640)
    $stream=[IO.File]::OpenRead($path)
    try {
        $header=New-Object byte[] 6
        if ($stream.Read($header,0,6) -ne 6 -or $header[0] -ne 11 -or $header[1] -ne 119 -or ($header[4] -shr 6) -eq 3 -or ($header[5] -shr 3) -gt 8) {return $null}
        $index=($header[4] -band 63) -shr 1
        if ($index -lt $rates.Count) {return $rates[$index]}
    } finally {$stream.Dispose()}
    return $null
}
function FpsSourceRate($file,[string]$codec) {
    if ($codec -eq 'ac3' -and (Ext $file) -eq 'ac3') {
        $rate=FpsRawAc3Rate $file.FullName
        if ($null -ne $rate) {return $rate}
    }
    try {
        $data=Run 'ffprobe' @('-v','error','-select_streams','a','-show_entries','stream=codec_name,bit_rate','-of','json',$file.FullName) -Capture
        $tracks=@((ConvertFrom-Json $data).streams | Where-Object {$_})
    } catch {throw 'Не удалось определить исходный битрейт. Выберите автоматический режим или укажите битрейт вручную.'}
    if ($tracks.Count -ne 1 -or $tracks[0].codec_name -ne $codec) {throw 'Исходный и выходной кодеки различаются. Выберите автоматический битрейт или укажите его вручную.'}
    $bps=0L
    if ([long]::TryParse([string]$tracks[0].bit_rate,[ref]$bps) -and $bps -gt 0) {
        $rate=if ($codec -eq 'dts' -and $bps -ge 1509000 -and $bps -le 1510000) {1509} elseif ($codec -eq 'aac') {[int][math]::Floor(($bps+500)/1000)} elseif ($bps%1000 -eq 0) {[int]($bps/1000)} else {0}
        if (FpsValidBitrate $codec $rate) {return $rate}
    }
    throw 'Не удалось определить исходный битрейт. Выберите автоматический режим или укажите битрейт вручную.'
}
if ($operation -eq 'fps') {
    $from = FpsValue (Ask 'Исходный FPS' '23.976')
    $to = FpsValue (Ask 'Целевой FPS' '24.000')
    if ($from -eq $to) {throw 'FPS совпадают'}
    $format = Choice 'Формат результата' @('auto','flac','wav','ac3','eac3','dts','aac') 'auto'
    $rateMode='source'; $manualRate=0
    if ($format -in @('auto','ac3','eac3','dts','aac')) {
        $modes=if ($format -eq 'auto') {@('source','auto')} else {@('source','auto','manual')}
        $rateMode=Choice 'Битрейт: source = как в оригинале, auto = автоматически, manual = вручную' $modes 'source'
        if ($rateMode -eq 'manual') {
            $defaultRate=switch ($format) {'ac3' {'384'} 'eac3' {'640'} 'dts' {'1509'} 'aac' {'192'}}
            $manualRate=Integer (Ask 'Битрейт, кбит/с' $defaultRate) 32 6144
            if (-not (FpsValidBitrate $format $manualRate)) {throw 'Недопустимый битрейт для выходного кодека'}
        }
    }
    $rows = @(Files $eac (Recursive) | ForEach-Object {
        $ext=if ($format -ne 'auto') {$format} elseif ((Ext $_) -in @('wav','w64','ac3','dts','flac')) {Ext $_} else {'flac'}
        $destinationDir=if ($_.Directory.Parent) {$_.Directory.Parent.FullName} else {$_.DirectoryName}
        Row $_ (Output $_ '_fps' $ext $destinationDir)
    })
    UniqueJobs $rows {param($r) Job $r.file $r.destination {
        param($t,$s)
        $codec=[IO.Path]::GetExtension($t).TrimStart('.').ToLowerInvariant()
        $args=@($r.file.FullName,$t,"-changeTo$to","-$from")
        $rate=$null
        if ($codec -in @('ac3','eac3','dts','aac') -and $rateMode -ne 'auto') {
            $rate=if ($rateMode -eq 'manual') {$manualRate} else {FpsSourceRate $r.file $codec}
            $args += "-$rate"
            Write-Host "eac3to: целевой битрейт $rate кбит/с"
            if ($codec -eq 'aac' -and $rateMode -eq 'source') {Write-Host 'AAC: оценка по среднему битрейту; размер может отличаться.'}
        }
        Eac $args $r.file
        if ($codec -eq 'ac3' -and $null -ne $rate -and (FpsRawAc3Rate $t) -ne $rate) {throw "Выходной AC3 не соответствует выбранному битрейту $rate кбит/с"}
    } }
} else {
    $timestamp = Ask 'Время вставки/вырезки H:MM:SS.mmm' '0:00:01.000'
    if ($timestamp -notmatch '^\d{1,3}:[0-5]\d:[0-5]\d(?:\.\d{3})?$') {throw 'Неверный формат времени'}
    $mode = Choice 'Источник задержки' @('manual','folder') 'manual'
    $rows = @(
        if ($mode -eq 'manual') {
            $ms = Integer (Ask 'Вставка (+) / вырезка (-), мс' '-1000') -3600000 3600000
            if ($ms -eq 0) {throw 'Укажите ненулевой сдвиг'}
            foreach ($f in Files $eac (Recursive)) {
                $ext=if ((Ext $f) -in @('thd','truehd','dtshd','w64')) {'flac'} else {Ext $f}
                Row $f (Output $f '_edited' $ext) $ms
            }
        } else {
            foreach ($dir in Get-ChildItem -LiteralPath $root -Directory) {
                if ($dir.Attributes -band [IO.FileAttributes]::ReparsePoint) {continue}
                $ms = Delay $dir.Name
                if ($null -eq $ms -or $ms -eq 0) {Write-Host "Пропуск папки: $($dir.Name)";continue}
                foreach ($f in Get-ChildItem -LiteralPath $dir.FullName -File) {
                    if ((Ext $f) -notin $eac -or $f.BaseName -match '(-new|_edited)$' -or ($f.Attributes -band [IO.FileAttributes]::ReparsePoint)) {continue}
                    $ext=if ((Ext $f) -in @('thd','truehd','dtshd','w64')) {'flac'} else {Ext $f}
                    Row $f (Output $f '_edited' $ext $root) $ms
                }
            }
        }
    )
    UniqueJobs $rows {param($r) Job $r.file $r.destination {param($t,$s) Eac @($r.file.FullName,$t,"-edit=$timestamp,$(Signed $r.delay)ms") $r.file} }
}

} catch { $script:failed++; Write-Host ('Ошибка: ' + $_) -ForegroundColor Red }
Write-Host "Готово: $script:done | Пропущено: $script:skipped | Ошибок: $script:failed"
if ($script:failed -gt 0) { exit 1 }; exit 0
