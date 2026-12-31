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
echo Супер-Конвертер в Apple AAC (Финальная точность каналов)
echo ==================================================
echo.

if not exist "%QAAC_EXE%" ( echo ОШИБКА: qaac не найден && pause && exit /b 1 )
if not exist "%FFMPEG_EXE%" ( echo ОШИБКА: ffmpeg не найден && pause && exit /b 1 )
if not exist "%FFPROBE_EXE%" ( echo ОШИБКА: ffprobe не найден && pause && exit /b 1 )

set success_count=0
set skip_count=0
set error_count=0
set total_count=0

for %%f in (*.mp3 *.wav *.flac *.m4a *.aac *.ac3 *.dts *.ogg *.wma *.mkv *.mp4) do (
    if exist "%%f" set /a total_count+=1
)

echo Найдено файлов для обработки: %total_count%
echo.

if %total_count% equ 0 (
    echo Файлы для конвертации не найдены!
    pause
    exit /b 0
)

if not exist "%OUT_DIR%" mkdir "%OUT_DIR%"
if not exist "%TEMP_DIR%" mkdir "%TEMP_DIR%"

set processed=0
for %%f in (*.mp3 *.wav *.flac *.m4a *.aac *.ac3 *.dts *.ogg *.wma *.mkv *.mp4) do (
    if exist "%%f" (
        set /a processed+=1
        set "input_file=%%f"
        set "output_file=%OUT_DIR%\%%~nf.m4a"
        
        echo [!processed!/%total_count%] !input_file!
        
        set "need_process=1"
        if exist "!output_file!" (
            for %%I in ("!output_file!") do (
                if %%~zI gtr 1024 (
                    echo   Пропуск: рабочий файл уже существует.
                    set /a skip_count+=1
                    set "need_process=0"
                ) else (
                    del "!output_file!" >nul 2>&1
                )
            )
        )
        
        if "!need_process!"=="1" (
            
            :: БРОНЕБОЙНОЕ ОПРЕДЕЛЕНИЕ КАНАЛОВ ИСХОДНИКА ЧЕРЕЗ ТЕКСТОВЫЙ ФАЙЛ
            set "channels=2"
            set "ch_file=%TEMP_DIR%\channels.txt"
            if exist "!ch_file!" del "!ch_file!" >nul 2>&1
            
            :: Сканируем исходный файл напрямую и пишем цифру в текстовик
            "%FFPROBE_EXE%" -v error -select_streams a:0 -show_entries stream=channels -of compact=p=0:nk=1 "!input_file!" > "!ch_file!" 2>nul
            
            :: Читаем цифру из файла
            if exist "!ch_file!" (
                set /p channels_raw=<"!ch_file!"
                del "!ch_file!" >nul 2>&1
                :: Очищаем от возможных пробелов
                set "channels=!channels_raw: =!"
            )
            
            :: Подбираем профиль флагов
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
            
            :: Разворачиваем файл в формат wave64 (-f w64)
            "%FFMPEG_EXE%" -v error -y -i "!input_file!" -vn -f w64 -acodec pcm_s16le "!temp_w64!"
            
            if exist "!temp_w64!" (
                :: Запуск qaac с правильными флагами
                "%QAAC_EXE%" !current_flags! -o "!output_file!" "!temp_w64!"
                
                del "!temp_w64!" >nul 2>&1
                
                if exist "!output_file!" (
                    for %%I in ("!output_file!") do (
                        if %%~zI gtr 1024 (
                            echo   Успешно: !output_file!
                            set /a success_count+=1
                        ) else (
                            echo   ОШИБКА: Файл поврежден или пуст.
                            set /a error_count+=1
                            del "!output_file!" >nul 2>&1
                        )
                    )
                ) else (
                    echo   ОШИБКА: Кодек qaac не создал файл.
                    set /a error_count+=1
                )
            ) else (
                echo   ОШИБКА: FFmpeg не смог декодировать исходный файл.
                set /a error_count+=1
            )
        )
        echo --------------------------------------------------
    )
)

if exist "%TEMP_DIR%" rmdir "%TEMP_DIR%" >nul 2>&1

echo ========== ИТОГОВЫЙ РЕЗУЛЬТАТ ==========
echo Успешно сконвертировано: %success_count%
echo Пропущено (дубликаты):    %skip_count%
echo Ошибок кодирования:      %error_count%
echo ========================================
pause
