if ($operation -eq 'encode') {
    $preset = Choice 'Пресет NVENC' @('h264_max','h264_balanced','hevc_main10','hevc_balanced') 'h264_max'
    $hevc = $preset.StartsWith('hevc')
    $balanced = $preset.EndsWith('balanced')
    $defaultCq = if ($balanced) {'18'} elseif ($hevc) {'15'} else {'16'}
    $cq = Integer (Ask 'CQ' $defaultCq) 1 51
    $format = Choice 'Контейнер результата' @('mkv','mp4') 'mkv'
    $suffix = if ($hevc) {'_hevc'} else {'_h264'}
    $codec = if ($hevc) {'hevc_nvenc'} else {'h264_nvenc'}
    $p = if ($balanced) {'p5'} else {'p7'}
    $mp = if ($balanced) {'qres'} else {'fullres'}
    $look = if ($balanced) {'20'} else {'32'}
    $bf = if ($hevc) {'4'} else {'3'}
    $aq = if ($hevc) {'6'} else {'12'}
    $profile = if ($hevc) {'main10'} else {'high'}
    $pix = if ($hevc) {'p010le'} else {'yuv420p'}
    $extra = if ($hevc) {@('-tier','high')} else {@('-level','4.1')}
    $mapping = if ($format -eq 'mp4') {@('-map','0:v','-map','0:a?')} else {@('-map','0')}
    $rows = @(Files $video (Recursive)|ForEach-Object {Row $_ (Output $_ $suffix $format)})
    UniqueJobs $rows {param($r) Job $r.file $r.destination {param($t,$s)
        FF (@('-i',$r.file.FullName) + $mapping + @('-c','copy','-c:v',$codec,'-preset',$p,'-tune','hq','-rc','vbr','-cq',"$cq",'-b:v','0','-multipass',$mp,'-rc-lookahead',$look,'-g','240','-bf',$bf,'-b_ref_mode','middle','-spatial-aq','1','-aq-strength',$aq,'-temporal-aq','1','-profile:v',$profile,'-pix_fmt',$pix) + $extra + @($t))
    }}
} elseif ($operation -eq 'remove_audio') {
    $format = Choice 'Контейнер' @('source','mkv') 'source'
    $keep = (Choice 'Сохранить субтитры и остальные потоки' @('y','n') 'y') -eq 'y'
    $rows = @(Files $video (Recursive)|ForEach-Object { $ext=if ($format -eq 'source') {Ext $_} else {'mkv'}; Row $_ (Output $_ '_no_audio' $ext)})
    UniqueJobs $rows {param($r)
        try { if (@(Probe $r.file).Count -eq 0) {$script:skipped++;Write-Host "Нет аудио: $($r.file.Name)";return} } catch {$script:failed++;Write-Host "Ошибка FFprobe: $_" -ForegroundColor Red;return}
        Job $r.file $r.destination {param($t,$s)
            $mapping = if ($keep) {@('-map','0','-map','-0:a?','-c','copy')} else {@('-map','0:v','-c:v','copy','-an')}
            FF (@('-i',$r.file.FullName) + $mapping + @($t))
        }
    }
} else {
    $folder = (Ask 'Папка внешнего аудио').Trim('"')
    if (-not [IO.Directory]::Exists($folder)) {throw 'Папка аудио не найдена'}
    $ext = Choice 'Расширение аудио' $audio 'flac'
    $lang = Ask 'Язык внешнего аудио' 'rus'
    $videoLang = Ask 'Язык видео (пусто — не менять)'
    $rows = @(Files $video (Recursive)|ForEach-Object {Row $_ (Output $_ '_mux' 'mkv')})
    UniqueJobs $rows {param($r) Job $r.file $r.destination {param($t,$s)
        $external = Get-Item -LiteralPath (Join-Path $folder ($r.file.BaseName + '.' + $ext)) -ErrorAction Stop
        if ($external.PSIsContainer -or $external.FullName -eq $r.file.FullName) {throw 'Некорректное внешнее аудио'}
        $original = @(Tracks $r.file)
        $first = @(Tracks $external | Where-Object {$_.type -eq 'audio'} | Select-Object -First 1)
        if (-not $first.Count) {throw 'Нет внешней аудиодорожки'}
        $id = $first[0].id
        $order = @($original|Where-Object {$_.type -eq 'video'}|ForEach-Object {"0:$($_.id)"})
        $order += "1:$id"
        $order += @($original|Where-Object {$_.type -ne 'video'}|ForEach-Object {"0:$($_.id)"})
        $a = @('-o',$t,'--track-order',($order -join ','),'--disable-track-statistics-tags','--no-global-tags')
        foreach ($track in $original) {
            if ($track.type -eq 'audio') {$a += @('--default-track-flag',"$($track.id):no")}
            if ($track.type -eq 'video' -and $videoLang) {$a += @('--language',"$($track.id):$videoLang")}
        }
        $a += @($r.file.FullName,'--audio-tracks',"$id",'--no-video','--no-subtitles','--no-attachments','--no-chapters','--no-global-tags','--language',"${id}:$lang",'--default-track-flag',"${id}:yes",$external.FullName)
        Run 'mkvmerge' $a -Merge
    }}
}
