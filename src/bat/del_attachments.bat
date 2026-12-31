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

$operation = 'attachments'
$defaultMode = ''

$script:done=0; $script:skipped=0; $script:failed=0
try {
    Write-Host ('DUB Workbench / ' + $operation + ' / ' + $root)
    Write-Host 'Рабочая папка — каталог BAT. Результаты не перезаписываются.'
function Mapping([string]$label,[bool]$zero=$false,[string]$default='') {
    $result = [ordered]@{}
    $text = Ask "$label (ID=значение; ID=значение)" $default
    if (-not $text -or $text -eq '-') {return $result}
    foreach ($part in $text.Split(';')) {
        if ($part.Trim() -notmatch '^(\d+)=(.+)$') {throw "Некорректная пара: $part"}
        $id = Integer $Matches[1] 0 2147483647
        $value = $Matches[2].Trim()
        if (-not $zero -and $id -eq 0) {throw 'Номер начинается с 1'}
        if (-not $value -or $result.Contains("$id")) {throw 'Пустое значение или повтор номера'}
        $result.Add("$id",$value)
    }
    return $result
}
$suffix = switch ($operation) {'rename' {'_names'} 'flags' {'_flags'} 'tags' {'_tags'} 'tracks' {'_tracks'} 'clear_tags' {'_no_tags'} 'attachments' {'_no_attachments'} 'crc' {'_no_crc'} }
if ($operation -eq 'rename') {
    $preset = Choice 'Пресет имён' @('manual','single','pair','multi') 'manual'
    $nameDefault = switch ($preset) {
        'single' {'1=MVO, R5'}
        'pair' {'5=AVO | Гаврилов А. | DTS-HD MA | 5.1 | 1909 kbps;6=AVO | Немахов Ю. | DTS-HD MA | 5.1 | 1909 kbps'}
        'multi' {'1=DUB | Blu-ray;2=DUB | Видеосервис/Нева-1;3=MVO | Superbit;4=MVO | Киномания;5=MVO | Jaskier;6=MVO | СТС;7=MVO | ОРТ;8=DVO | НТВ+;9=AVO | А.Гаврилов;10=AVO | Ю.Живов;11=AVO | В.Завгородний;12=AVO | В.Назаров;13=AVO | И.Дольский;14=AVO | Н.Антонов;15=AVO | М.Латышев;18=Original | Blu-ray'}
        default {''}
    }
    $names = Mapping 'Название аудиодорожки (ID из mkvmerge -J, с 0)' $true $nameDefault
    if ($names.Count -eq 0) {throw 'Введите хотя бы одно название'}
} elseif ($operation -eq 'flags') {
    $flags = Mapping 'Default (ID из mkvmerge -J, с 0, 0/1)' $true
    if ($flags.Count -eq 0 -or @($flags.Values | Where-Object {$_ -notin @('0','1')}).Count) {throw 'Укажите флаг 0/1'}
} elseif ($operation -eq 'tags') {
    $tag = Ask 'Encoding settings'
    if (-not $tag) {throw 'Введите значение'}
} elseif ($operation -eq 'tracks') {
    Write-Host 'ID из mkvmerge -J, начиная с 0. Можно указать только нужные параметры.'
    $preset = Choice 'Пресет порядка' @('manual','v2-v5','v6','only') 'manual'
    $orderDefault = switch ($preset) {'v6' {'0,7,2,8,1,5,3,4,6,9,10,11,12,13,14,15'} 'only' {'0,1,3,4,2,5,6'} 'v2-v5' {'0,1,2,3,4,5,6,7'} default {''}}
    $nameDefault = switch ($preset) {'v6' {'7=Original'} 'v2-v5' {'2=Original (FLAC 5.1)'} default {''}}
    $flagDefault = switch ($preset) {'v6' {'8=0;2=1'} 'v2-v5' {'1=0;3=1'} default {''}}
    $languageDefault = if ($preset -eq 'v2-v5') {'0=jpn;1=jpn;2=jpn;3=rus;4=rus;5=rus;6=rus;7=rus'} else {''}
    $sizeDefault = if ($preset -eq 'v2-v5') {'0=1920x1080'} else {''}
    $order = Ask 'Порядок ID через запятую (- без изменения)' $orderDefault
    if ($order -eq '-') {$order = ''}
    $ids = @()
    if ($order) {
        $ids = @($order.Split(',') | ForEach-Object {Integer $_.Trim() 0 2147483647})
        if (@($ids | Select-Object -Unique).Count -ne $ids.Count) {throw 'Повтор ID'}
    }
    $names = Mapping 'Название (- без изменения)' $true $nameDefault
    $flags = Mapping 'Default 0/1 (- без изменения)' $true $flagDefault
    $languages = Mapping 'Язык, например rus (- без изменения)' $true $languageDefault
    $dimensions = Mapping 'Размер, например 1920x1080 (- без изменения)' $true $sizeDefault
    if (@($flags.Values | Where-Object {$_ -notin @('0','1')}).Count) {throw 'Default: 0/1'}
    if (@($dimensions.Values | Where-Object {$_ -notmatch '^[1-9]\d*x[1-9]\d*$'}).Count) {throw 'Размер: ширинаxвысота'}
    if (-not ($ids.Count+$names.Count+$flags.Count+$languages.Count+$dimensions.Count)) {throw 'Нет изменений'}
}
function MetadataArgs($known,$changes) {
    $a = @()
    foreach ($id in $changes.Keys) {
        $matches = @($known | Where-Object {[string]$_.id -eq [string]$id})
        if ($matches.Count -ne 1) {throw "Нет однозначной дорожки ID $id"}
        $track = $matches[0]
        if ($operation -eq 'rename' -and $track.type -ne 'audio') {throw "ID $id не является аудиодорожкой"}
        $number = $track.properties.number
        if (-not $number -or @($known | Where-Object {$_.properties.number -eq $number}).Count -ne 1) {throw "Неоднозначный номер Matroska для ID $id"}
        if ($operation -eq 'rename') {$a += @('--edit',"track:@$number",'--set',"name=$($changes[$id])")}
        else {$a += @('--edit',"track:@$number",'--set',"flag-default=$($changes[$id])")}
    }
    return $a
}
function VerifyMetadata($known,$after,$changes) {
    if ($after.Count -ne $known.Count) {throw 'Количество дорожек изменилось'}
    foreach ($id in $changes.Keys) {
        $track = @($after | Where-Object {[string]$_.id -eq [string]$id})
        if ($track.Count -ne 1) {throw "ID $id не подтверждён"}
        $track = $track[0]
        if ($operation -eq 'rename' -and ([string]$track.properties.track_name -cne [string]$changes[$id] -or $track.type -ne 'audio')) {throw "Имя дорожки ID $id не подтверждено"}
        if ($operation -eq 'flags' -and [bool]$track.properties.default_track -ne ($changes[$id] -eq '1')) {throw "Флаг дорожки ID $id не подтверждён"}
    }
}
$direct = $false
if ($operation -in @('rename','flags')) {
    $direct = (Choice 'Режим: direct изменяет сам исходный файл без копирования; copy создаёт копию' @('direct','copy') 'copy') -eq 'direct'
    if ($direct) {
        foreach ($file in @(Files $mat (Recursive))) {
            try {
                $known = @(Tracks $file)
                $changes = if ($operation -eq 'rename') {$names} else {$flags}
                $a = @($file.FullName) + @(MetadataArgs $known $changes)
                Run 'mkvpropedit' $a -Merge
                VerifyMetadata $known @(Tracks $file) $changes
                $script:done++; Write-Host "Готово: $($file.Name)" -ForegroundColor Green
            } catch { $script:failed++; Write-Host "Ошибка: $($file.Name) — $_" -ForegroundColor Red }
        }
    }
}
if (-not $direct) {
$rows = @(Files $mat (Recursive) | ForEach-Object {Row $_ (Output $_ $suffix (Ext $_))})
UniqueJobs $rows {param($r)
    Job $r.file $r.destination {param($t,$s)
        switch ($operation) {
            'crc' {FF @('-i',$r.file.FullName,'-map','0','-c','copy','-f','matroska','-write_crc32','0',$t)}
            'attachments' {Run 'mkvmerge' @('-o',$t,'--no-attachments',$r.file.FullName) -Merge}
            'clear_tags' {Run 'mkvmerge' @('-o',$t,'--no-global-tags','--no-track-tags','--disable-track-statistics-tags',$r.file.FullName) -Merge}
            'tracks' {
                $known = @(Tracks $r.file | ForEach-Object {[string]$_.id})
                foreach ($id in @($ids) + @($names.Keys) + @($flags.Keys) + @($languages.Keys) + @($dimensions.Keys)) {
                    if ([string]$id -notin $known) {throw "Дорожка ID $id отсутствует"}
                }
                $a = @('-o',$t)
                if ($ids.Count) {$a += @('--track-order',(($ids|ForEach-Object {"0:$_"}) -join ','))}
                foreach ($pair in @(@{flag='--track-name';map=$names},@{flag='--default-track-flag';map=$flags},@{flag='--language';map=$languages},@{flag='--display-dimensions';map=$dimensions})) {
                    foreach ($id in $pair.map.Keys) {$a += @($pair.flag,"${id}:$($pair.map[$id])")}
                }
                Run 'mkvmerge' ($a + $r.file.FullName) -Merge
            }
            default {
                $known = @(Tracks $r.file)
                $extra = @()
                if ($operation -in @('rename','flags')) {
                    $changes = if ($operation -eq 'rename') {$names} else {$flags}
                    $extra = @(MetadataArgs $known $changes)
                }
                [IO.File]::Copy($r.file.FullName,$t,$false)
                $a = @($t) + $extra
                if ($operation -eq 'tags') {
                    if (-not @($known|Where-Object {$_.type -eq 'video'}).Count) {throw 'Нет видео'}
                    $xml = Join-Path $s 'tags.xml'
                    $escaped = [Security.SecurityElement]::Escape($tag)
                    [IO.File]::WriteAllText($xml,"<?xml version='1.0' encoding='UTF-8'?><Tags><Tag><Targets/><Simple><Name>Encoding settings</Name><String>$escaped</String></Simple></Tag></Tags>",(New-Object Text.UTF8Encoding($false)))
                    $a += @('--tags',"track:v1:$xml")
                }
                Run 'mkvpropedit' $a -Merge
                if ($operation -in @('rename','flags')) {VerifyMetadata $known @(Tracks (Get-Item -LiteralPath $t)) $changes}
            }
        }
    }
}
}

} catch { $script:failed++; Write-Host ('Ошибка: ' + $_) -ForegroundColor Red }
Write-Host "Готово: $script:done | Пропущено: $script:skipped | Ошибок: $script:failed"
if ($script:failed -gt 0) { exit 1 }; exit 0
