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
