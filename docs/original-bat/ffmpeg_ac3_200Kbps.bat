@echo off
:: Устанавливаем кодировку консоли в UTF-8
chcp 65001 >nul

setlocal enabledelayedexpansion

:: Параметры конвертации
set OUTPUT_FORMAT=ac3
set BITRATE=200k
set CODEC=ac3
set FFMPEG_PATH=G:\DUB Software\ffmpeg\bin\ffmpeg.exe

echo ========================================
echo Конвертер аудио в AC3 200kbps
echo ========================================
echo.

:: Проверяем наличие ffmpeg по указанному пути
if not exist "%FFMPEG_PATH%" (
    echo ОШИБКА: FFmpeg не найден по пути: %FFMPEG_PATH%
    echo Убедитесь, что ffmpeg установлен в G:\DUB Software\ffmpeg\bin\
    pause
    exit /b 1
)

:: Счетчики
set success_count=0
set skip_count=0
set error_count=0
set total_count=0

:: Получаем список поддерживаемых аудио файлов
for %%f in (*.mp3 *.wav *.flac *.m4a *.aac *.ogg *.wma *.aiff *.ape *.opus *.mp4 *.mkv *.avi *.mov) do (
    if exist "%%f" (
        set /a total_count+=1
    )
)

echo Найдено файлов для обработки: %total_count%
echo Используется FFmpeg: %FFMPEG_PATH%
echo.

if %total_count% equ 0 (
    echo Файлы для конвертации не найдены!
    pause
    exit /b 0
)

set processed=0
for %%f in (*.mp3 *.wav *.flac *.m4a *.aac *.ogg *.wma *.aiff *.ape *.opus *.mp4 *.mkv *.avi *.mov) do (
    if exist "%%f" (
        set /a processed+=1
        set "input_file=%%f"
        set "output_file=%%~nf.!OUTPUT_FORMAT!"
        
        echo [%processed%/%total_count%] !input_file!
        
        :: Пропускаем если входной файл уже в целевом формате
        if /i "%%~xf" == ".!OUTPUT_FORMAT!" (
            echo   Пропуск: уже в целевом формате
            set /a skip_count+=1
        ) else (
            :: Проверяем существует ли уже выходной файл
            if exist "!output_file!" (
                echo   Пропуск: выходной файл уже существует
                set /a skip_count+=1
            ) else (
                "%FFMPEG_PATH%" -i "!input_file!" -c:a !CODEC! -b:a !BITRATE! -y "!output_file!"
                
                if !errorlevel! equ 0 (
                    echo   Успешно: !output_file!
                    set /a success_count+=1
                ) else (
                    echo   ОШИБКА: не удалось сконвертировать
                    set /a error_count+=1
                )
            )
        )
        echo.
    )
)

echo ========== РЕЗУЛЬТАТ ==========
echo Успешно: %success_count%
echo Пропущено: %skip_count%
echo Ошибок: %error_count%
echo ===============================
pause