if ($operation -eq 'folders') {
    $source = (Ask 'Путь к TXT со списком задержек' (Join-Path $root 'folders.txt')).Trim('"')
    if (-not [IO.File]::Exists($source)) {throw 'TXT не найден'}
    $seen = New-Object 'System.Collections.Generic.HashSet[int]'
    # Validate entire list before creating anything. Accept numbered lines as in the older BAT.
    foreach ($line in [IO.File]::ReadAllLines($source)) {
        if (-not $line.Trim()) {continue}
        $value = ($line.Trim() -split '\s+')[-1]
        if ($value -in @('-','—','–')) {continue}
        if ($value -notmatch '^[+-]?\d+(?:ms)?$') {throw "Некорректная строка: $line"}
        $d = Delay $value
        if ($null -eq $d) {throw "Некорректная задержка: $line"}
        [void]$seen.Add($d)
    }
    foreach ($d in $seen) {
        $path = Join-Path $root (Signed $d)
        if ([IO.Directory]::Exists($path) -or [IO.File]::Exists($path)) {$script:skipped++;continue}
        [void][IO.Directory]::CreateDirectory($path)
        $script:done++;Write-Host "Создано: $path" -ForegroundColor Green
    }
} else {
    $rows = @(
        $queue = New-Object 'System.Collections.Generic.Queue[string]'
        $queue.Enqueue($root)
        while ($queue.Count) {
            $dir = $queue.Dequeue()
            if ($dir -ne $root) {
                foreach ($f in Get-ChildItem -LiteralPath $dir -File) {
                    if ($f.BaseName -like '*-new' -and (Ext $f) -in $audio -and -not ($f.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                        Row $f (Join-Path $root $f.Name)
                    }
                }
            }
            foreach ($d in Get-ChildItem -LiteralPath $dir -Directory) {
                if (-not ($d.Attributes -band [IO.FileAttributes]::ReparsePoint) -and $d.Name -notlike '.dub-bat-*') {$queue.Enqueue($d.FullName)}
            }
        }
    )
    if ($rows.Count -gt 0 -and (Choice "Переместить $($rows.Count) файлов -new в корень" @('y','n') 'n') -eq 'y') {
        UniqueJobs $rows {param($r)
            try {
                # Atomic/no-overwrite move on same volume; reparse points excluded.
                if (Test-Path -LiteralPath $r.destination) {$script:skipped++;return}
                [IO.File]::Move($r.file.FullName,$r.destination)
                $script:done++;Write-Host "Перемещено: $($r.destination)" -ForegroundColor Green
            } catch {$script:failed++;Write-Host "Ошибка перемещения: $_" -ForegroundColor Red}
        }
    }
}
