function Shift($f,[int]$ms,[string]$mode,[string]$temp,[string]$stage) {
    $ext = Ext $f
    if ($ms -eq 0 -and $mode -notin @('qaac','ac3')) { [IO.File]::Copy($f.FullName,$temp,$false); return }
    if ($mode -eq 'qaac' -or ($mode -in @('manual','recode') -and $ext -eq 'm4a')) { if (@(Probe $f).Count -ne 1) {throw 'QAAC: требуется одна аудиодорожка'}; QAAC $f $temp $stage 'tvbr' 256 90 $ms; return }
    if ($mode -in @('native','lossless','manual') -and $ext -in $native) { Eac @($f.FullName,$temp,"$(Signed $ms)ms") $f; return }
    if ($mode -in @('packet','lossless')) {
        if ($ext -notin @('aac','mp3')) { throw 'Потоковый режим: только AAC/MP3' }
        if ($ms -gt 0) { throw 'Добавление тишины без перекодирования требует покадровой валидации DUB Workbench. В BAT используйте режим recode, если допустимо перекодирование.' }
        $tracks = @(Probe $f)
        if ($tracks.Count -ne 1 -or $tracks[0].codec_name -ne $ext) { throw 'Требуется один сырой AAC/MP3 поток' }
        if ($ext -eq 'aac' -and $tracks[0].profile -ne 'LC') { throw 'Поддерживается только AAC-LC' }
        $seconds = ([math]::Abs($ms)/1000.0).ToString('0.000',$invariant)
        FF @('-ss',$seconds,'-i',$f.FullName,'-map','0:a:0','-vn','-sn','-dn','-c:a','copy',$temp)
        return
    }
    if ($mode -eq 'native') { throw 'Формат не поддерживается eac3to в этом режиме' }
    $tracks = @(Probe $f)
    if ($tracks.Count -ne 1) { throw 'Требуется одна аудиодорожка; скрытая потеря дорожек отключена' }
    $codec = if ($mode -eq 'ac3') { 'ac3' } else { switch ($ext) {'aac' {'aac'} 'mp3' {'libmp3lame'} 'mka' {'flac'} 'opus' {'libopus'} 'ogg' {switch ($tracks[0].codec_name) {'opus' {'libopus'} 'vorbis' {'libvorbis'} default {throw 'Неподдерживаемый OGG-кодек'}}} default {throw 'Формат не поддерживается режимом recode'}} }
    $q = switch ($codec) {
        'libmp3lame' { @('-q:a','0') }
        'libvorbis' { @('-q:a','8') }
        'ac3' { $ch=[int]$tracks[0].channels; if ($ch -lt 1 -or $ch -gt 6) {throw 'AC3: 1–6 каналов'}; if ($ch -eq 1) {@('-b:a','192k')} elseif ($ch -eq 2) {@('-b:a','384k')} else {@('-b:a','640k')} }
        'flac' { @() }
        default { @('-b:a','256k') }
    }
    FFDecode $f (@('-i',$f.FullName,'-map','0:a:0','-vn','-sn','-dn') + @(ShiftFilter $ms) + @('-c:a',$codec) + @($q) + @($temp))
}
if ($operation -eq 'manual_delay') {
    $ms = Integer (Ask 'Задержка, мс (+/-)' '+1000') -3600000 3600000
    $rows = @(Files ($native + @('aac','mp3','mka','m4a','ogg','opus')) (Recursive) | ForEach-Object { Row $_ (Output $_ '-new' (Ext $_)) $ms })
    UniqueJobs $rows { param($r) Job $r.file $r.destination {param($t,$s) Shift $r.file $r.delay 'manual' $t $s} }
} else {
    $mode = Choice 'Режим обработки' @('lossless','native','packet','recode','qaac','ac3') $defaultMode
    if ($mode -in @('lossless','packet')) { Write-Host 'AAC/MP3: только отрицательная задержка, stream copy по границам пакетов; не строгая проверка кадров. Положительная — DUB Workbench или recode.' -ForegroundColor Yellow }
    $formats = switch ($mode) { 'native' {$native} 'packet' {@('aac','mp3')} 'lossless' {$native + @('aac','mp3')} 'recode' {@('aac','mp3','mka','m4a','ogg','opus')} default {$audio} }
    $rows = @(
        foreach ($dir in Get-ChildItem -LiteralPath $root -Directory) {
            if (($dir.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {continue}
            $d = Delay $dir.Name
            if ($null -eq $d) { Write-Host "Пропущена папка без задержки: $($dir.Name)" -ForegroundColor Yellow; continue }
            foreach ($f in Get-ChildItem -LiteralPath $dir.FullName -File) {
                if ((Ext $f) -notin $formats -or ($f.Attributes -band [IO.FileAttributes]::ReparsePoint)) {continue}
                $ext = if ($mode -eq 'qaac') {'m4a'} elseif ($mode -eq 'ac3') {'ac3'} else {Ext $f}
                Row $f (Output $f '-new' $ext $root) $d
            }
        }
    )
    UniqueJobs $rows { param($r) Job $r.file $r.destination {param($t,$s) Shift $r.file $r.delay $mode $t $s} }
}
