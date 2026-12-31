@echo off
chcp 65001 >nul
setlocal enabledelayedexpansion

echo ========================================
echo   Удаление аудио из видео файлов
echo   FFmpeg путь: C:\ffmpeg
echo ========================================
echo.

:: Устанавливаем путь к FFmpeg
set "FFMPEG_PATH=C:\ffmpeg\bin\ffmpeg.exe"
set "FFPROBE_PATH=C:\ffmpeg\bin\ffprobe.exe"

:: Проверяем наличие FFmpeg
if not exist "%FFMPEG_PATH%" (
    echo ОШИБКА: FFmpeg не найден по пути:
    echo %FFMPEG_PATH%
    echo.
    echo Решения:
    echo 1. Установите FFmpeg в C:\ffmpeg
    echo 2. Скачайте с: https://www.gyan.dev/ffmpeg/builds/
    echo 3. Или измените путь в скрипте
    echo.
    pause
    exit /b 1
)

echo ✓ FFmpeg найден: %FFMPEG_PATH%
echo.

cd /d "%~dp0"
echo Работаю в папке: %CD%
echo.

set /a total=0
set /a processed=0
set /a no_audio=0
set /a errors=0

:: Обрабатываем файлы с пробелами в именах
for /f "delims=" %%f in ('dir /b *.mp4 *.avi *.mkv *.mov *.wmv *.flv *.webm *.mpg *.mpeg 2^>nul') do (
    set /a total+=1
    echo [Файл !total!] "%%f"
    
    :: Проверяем наличие аудио дорожки
    "%FFPROBE_PATH%" -v error -select_streams a -show_entries stream=codec_type -of csv=p=0 "%%f" 2>nul | findstr /i "audio" >nul
    
    if !errorlevel! equ 0 (
        echo   ✓ Аудио найдено, обрабатываю...
        
        :: Создаем новое имя файла
        set "new_name=%%~nf_noaudio%%~xf"
        
        :: Удаляем аудио
        "%FFMPEG_PATH%" -y -hide_banner -i "%%f" -map 0:v -c:v copy -an "!new_name!" 2>nul
        
        if !errorlevel! equ 0 (
            if exist "!new_name!" (
                echo   ✓ Создан: !new_name!
                set /a processed+=1
            ) else (
                echo   ✗ Файл не создан
                set /a errors+=1
            )
        ) else (
            echo   ✗ Ошибка обработки FFmpeg
            set /a errors+=1
        )
    ) else (
        echo   ✗ Аудио не найдено, пропускаю
        set /a no_audio+=1
    )
    echo.
)

echo ========================================
echo СТАТИСТИКА ОБРАБОТКИ:
echo.
echo   Всего найдено файлов: %total%
echo   Успешно обработано: %processed%
echo   Пропущено (без аудио): %no_audio%
echo   Ошибок обработки: %errors%
echo.
echo   Результаты сохранены в текущей папке
echo ========================================
echo.

if %total% equ 0 (
    echo ВНИМАНИЕ: Видео файлы не найдены!
    echo Поддерживаемые форматы: mp4, avi, mkv, mov, wmv, flv, webm, mpg, mpeg
    echo.
)

pause