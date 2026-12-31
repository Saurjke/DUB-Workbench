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
