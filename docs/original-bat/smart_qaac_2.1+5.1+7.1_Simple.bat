@echo off
:: Устанавливаем кодировку консоли в UTF-8
chcp 65001 >nul

setlocal enabledelayedexpansion

:: ================= НАСТРОЙКИ QAAC =================
set "QAAC_EXE=G:\DUB Software\qaac\qaac64.exe"
set "FFPROBE_EXE=G:\DUB Software\ffmpeg\bin\ffprobe.exe"
set "OUT_DIR=qaac"

:: Используем ТОЛЬКО стабильный True VBR (-v), который у вас гарантированно работает!
:: Меняем только уровень качества, чтобы многоканал не раздувал размер файла до гигабайт.
set "FLAGS_STEREO=-v 256 --no-optimize"
set "FLAGS_51=-v 192 --no-optimize"
set "FLAGS_71=-v 256 --no-optimize"
:: ==================================================

echo ==================================================
echo Умный Конвертер в Apple AAC (Проверенная структура)
echo ==================================================
echo.

if not exist "%QAAC_EXE%" ( echo ОШИБКА: qaac не найден && pause && exit /b 1 )
if not exist "%FFPROBE_EXE%" ( echo ОШИБКА: ffprobe не найден && pause && exit /b 1 )

set success_count=0
set skip_count=0
set error_count=0
set total_count=0

for %%f in (*.mp3 *.wav *.flac *.m4a *.aac) do (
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

set processed=0
for %%f in (*.mp3 *.wav *.flac *.m4a *.aac) do (
    if exist "%%f" (
        set /a processed+=1
        set "input_file=%%f"
        set "output_file=%OUT_DIR%\%%~nf.m4a"
        
        echo [!processed!/%total_count%] !input_file!
        
        :: Проверяем дубликат и сносим старый 20-байтовый брак, если он остался
        set "need_process=1"
        if exist "!output_file!" (
            for %%I in ("!output_file!") do (
                if %%~zI lss 1024 (
                    del "!output_file!" >nul 2>&1
                ) else (
                    echo   Пропуск: рабочий файл уже существует.
                    set /a skip_count+=1
                    set "need_process=0"
                )
            )
        )
        
        if "!need_process!"=="1" (
            :: Безопасное чтение каналов через файл (чтобы не упал cmd из-за знаков "!")
            set "channels=2"
            "%FFPROBE_EXE%" -v error -select_streams a:0 -show_entries stream=channels -of default=noprint_wrappers=1:noheader=1 "!input_file!" > "%temp%\ch_tmp.txt" 2>nul
            
            if exist "%temp%\ch_tmp.txt" (
                set /p ch_raw=<%temp%\ch_tmp.txt
                del "%temp%\ch_tmp.txt" >nul 2>&1
                set "channels=!ch_raw:channels=!"
            )
            
            :: Подставляем только проверенные флаги True VBR (-v)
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
            
            echo   Обнаружен аудиопоток: !ch_text!
            
            :: Запуск qaac в точности как в вашем обычном скрипте
            "%QAAC_EXE%" !current_flags! -o "!output_file!" "!input_file!"
            
            if !errorlevel! equ 0 (
                echo   Успешно: !output_file!
                set /a success_count+=1
            ) else (
                echo   ОШИБКА: не удалось сконвертировать файл через qaac
                set /a error_count+=1
            )
        )
        echo.
    )
)

echo ========== РЕЗУЛЬТАТ ==========
echo Успешно сконвертировано: %success_count%
echo Пропущено (дубликаты):    %skip_count%
echo Ошибок кодирования:      %error_count%
echo ===============================
pause
