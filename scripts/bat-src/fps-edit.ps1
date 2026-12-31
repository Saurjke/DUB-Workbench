function FpsValue([string]$v) {
    $n = 0.0
    if (-not [double]::TryParse($v.Replace(',','.'),[Globalization.NumberStyles]::Number,$invariant,[ref]$n) -or $n -lt 1 -or $n -gt 120) {throw 'FPS: 1–120'}
    return $n.ToString('0.000',$invariant)
}
if ($operation -eq 'fps') {
    $from = FpsValue (Ask 'Исходный FPS' '23.976')
    $to = FpsValue (Ask 'Целевой FPS' '24.000')
    if ($from -eq $to) {throw 'FPS совпадают'}
    $format = Choice 'Формат результата' @('auto','flac','wav','ac3','eac3','dts','aac') 'auto'
    $rows = @(Files $eac (Recursive) | ForEach-Object {
        $ext=if ($format -ne 'auto') {$format} elseif ((Ext $_) -in @('wav','w64','ac3','dts','flac')) {Ext $_} else {'flac'}
        Row $_ (Output $_ '_fps' $ext)
    })
    UniqueJobs $rows {param($r) Job $r.file $r.destination {param($t,$s) Eac @($r.file.FullName,$t,"-changeTo$to","-$from") $r.file} }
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
