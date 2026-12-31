@echo off
:: Устанавливаем кодировку консоли в UTF-8
chcp 65001 >nul

setlocal enabledelayedexpansion

:: ================= НАСТРОЙКИ ПУТЕЙ =================
set "QAAC_EXE=G:\DUB Software\qaac\qaac64.exe"
set "FFMPEG_EXE=G:\DUB Software\ffmpeg\bin\ffmpeg.exe"
set "FFPROBE_EXE=G:\DUB Software\ffmpeg\bin\ffprobe.exe"
set "OUT_DIR=qaac"
set "TEMP_DIR=qaac_temp"

:: Проверенные, стабильные флаги True VBR (-v)
set "FLAGS_STEREO=-v 256 --no-optimize"
set "FLAGS_51=-v 192 --no-optimize"
set "FLAGS_71=-v 256 --no-optimize"
:: ==================================================

echo ==================================================
echo Супер-Конвертер в Apple AAC (Обновленный Lossless)
echo ==================================================
powershell -Command "Write-Host '[РЕКОМЕНДУЕМЫЕ] Исходники без потерь (Lossless / Идеал):' -ForegroundColor Green"
echo   - WAV, FLAC, DTS, DTSHD, THD (TrueHD)
echo.
powershell -Command "Write-Host '[ДОПУСТИМЫЕ] Повторное кодирование (Lossy / Сжатые):' -ForegroundColor Yellow"
echo   - AC3, MP3, M4A, AAC, OGG, WMA, MKV, MP4
echo ==================================================
echo.

if not exist "%QAAC_EXE%" ( powershell -Command "Write-Host 'ОШИБКА: qaac не найден' -ForegroundColor Red" && pause && exit /b 1 )
if not exist "%FFMPEG_EXE%" ( powershell -Command "Write-Host 'ОШИБКА: ffmpeg не найден' -ForegroundColor Red" && pause && exit /b 1 )
if not exist "%FFPROBE_EXE%" ( powershell -Command "Write-Host 'ОШИБКА: ffprobe не найден' -ForegroundColor Red" && pause && exit /b 1 )

set success_count=0
set skip_count=0
set error_count=0
set total_count=0

:: --- ПОДСЧЕТ ФАЙЛОВ С НОВОЙ ГРУППИРОВКОЙ ---
for %%f in (*.wav *.flac *.dts *.dtshd *.thd) do (
    if exist "%%f" set /a total_count+=1
)
for %%f in (*.ac3 *.mp3 *.m4a *.aac *.ogg *.wma *.mkv *.mp4) do (
    if exist "%%f" set /a total_count+=1
)

echo Найдено файлов для обработки: !total_count!
echo.

if !total_count! equ 0 (
    echo Файлы для конвертации не найдены!
    pause
    exit /b 0
)

if not exist "%OUT_DIR%" mkdir "%OUT_DIR%"
if not exist "%TEMP_DIR%" mkdir "%TEMP_DIR%"

set processed=0

:: --- ЕДИНЫЙ ЦИКЛ ОБРАБОТКИ ВСЕХ ОЧЕРЕДЕЙ ---
for %%f in (
    *.wav *.flac *.dts *.dtshd *.thd
    *.ac3 *.mp3 *.m4a *.aac *.ogg *.wma *.mkv *.mp4
) do (
    if exist "%%f" (
        set /a processed+=1
        set "input_file=%%f"
        set "input_ext=%%~xf"
        set "output_file=%OUT_DIR%\%%~nf.m4a"
        
        powershell -Command "Write-Host '[!processed!/!total_count!]' -NoNewline -ForegroundColor Cyan; Write-Host ' %%f' -ForegroundColor White"
        
        :: Логика определения типа кодирования на основе расширения
        set "is_lossless=0"
        if /i "!input_ext!"==".wav" set "is_lossless=1"
        if /i "!input_ext!"==".flac" set "is_lossless=1"
        if /i "!input_ext!"==".dts" set "is_lossless=1"
        if /i "!input_ext!"==".dtshd" set "is_lossless=1"
        if /i "!input_ext!"==".thd" set "is_lossless=1"
        
        if "!is_lossless!"=="1" (
            powershell -Command "Write-Host '  [ТИП]: Качественное кодирование из Lossless/Мастер-потока.' -ForegroundColor Green"
        ) else (
            powershell -Command "Write-Host '  [ВНИМАНИЕ]: Повторное сжатие (Lossy -> Lossy). Возможно микро-ухудшение звука.' -ForegroundColor Yellow"
        )
        
        :: Проверяем дубликат
        set "need_process=1"
        if exist "!output_file!" (
            for %%I in ("!output_file!") do (
                if %%~zI gtr 1024 (
                    powershell -Command "Write-Host '  Пропуск: рабочий файл уже существует.' -ForegroundColor Yellow"
                    set /a skip_count+=1
                    set "need_process=0"
                ) else (
                    del "!output_file!" >nul 2>&1
                )
            )
        )
        
        if "!need_process!"=="1" (
            
            :: Точное определение каналов оригинала
            set "channels=2"
            set "ch_file=%TEMP_DIR%\channels.txt"
            if exist "!ch_file!" del "!ch_file!" >nul 2>&1
            
            "%FFPROBE_EXE%" -v error -select_streams a:0 -show_entries stream=channels -of compact=p=0:nk=1 "!input_file!" > "!ch_file!" 2>nul
            
            if exist "!ch_file!" (
                set /p channels_raw=<"!ch_file!"
                del "!ch_file!" >nul 2>&1
                set "channels=!channels_raw: =!"
            )
            
            set "current_flags=%FLAGS_STEREO%"
            set "ch_text=Стерео (2.0)"
            
            if "!channels!"=="6" (
                set "current_flags=%FLAGS_51%"
                set "ch_text=Многоканальный (5.1)"
            )
            if "!channels!"=="8" (
                set "current_flags=%FLAGS_71%"
                set "ch_text=Многоканальный (7.1)"
            )
            if "!channels!"=="1" (
                set "ch_text=Моно (1.0)"
            )
            
            echo   Обнаружен аудиопоток: !ch_text! (Каналов: !channels!)
            echo   Декодирование в локальный 64-битный поток...
            
            set "temp_w64=%TEMP_DIR%\temp_decode.w64"
            if exist "!temp_w64!" del "!temp_w64!" >nul 2>&1
            
            :: Разворачиваем файл в формат wave64
            "%FFMPEG_EXE%" -v error -y -i "!input_file!" -vn -f w64 -acodec pcm_s16le "!temp_w64!"
            
            if exist "!temp_w64!" (
                :: Запуск qaac с отображением процентов
                "%QAAC_EXE%" !current_flags! -o "!output_file!" "!temp_w64!"
                
                del "!temp_w64!" >nul 2>&1
                
                if exist "!output_file!" (
                    for %%I in ("!output_file!") do (
                        if %%~zI gtr 1024 (
                            powershell -Command "Write-Host '  Успешно: !output_file!' -ForegroundColor Green"
                            set /a success_count+=1
                        ) else (
                            powershell -Command "Write-Host '  ОШИБКА: Файл поврежден или пуст.' -ForegroundColor Red"
                            set /a error_count+=1
                            del "!output_file!" >nul 2>&1
                        )
                    )
                ) else (
                    powershell -Command "Write-Host '  ОШИБКА: Кодек qaac не создал файл.' -ForegroundColor Red"
                    set /a error_count+=1
                )
            ) else (
                powershell -Command "Write-Host '  ОШИБКА: FFmpeg не смог декодировать исходный файл.' -ForegroundColor Red"
                set /a error_count+=1
            )
        )
        echo --------------------------------------------------
    )
)

if exist "%TEMP_DIR%" rmdir "%TEMP_DIR%" >nul 2>&1

echo.
echo ========== ИТОГОВЫЙ РЕЗУЛЬТАТ ==========
powershell -Command "Write-Host 'Успешно сконвертировано: %success_count%' -ForegroundColor Green"
powershell -Command "Write-Host 'Пропущено (дубликаты):    %skip_count%' -ForegroundColor Yellow"
powershell -Command "Write-Host 'Ошибок кодирования:      %error_count%' -ForegroundColor Red"
echo ========================================
pause
