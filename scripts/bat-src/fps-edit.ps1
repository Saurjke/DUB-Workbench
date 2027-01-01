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
