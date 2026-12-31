@echo off
:: Устанавливаем кодировку консоли в UTF-8
chcp 65001 >nul

setlocal enabledelayedexpansion

:: ================= НАСТРОЙКИ QAAC =================
:: Путь к вашему настроенному исполняемому файлу qaac
set "QAAC_EXE=G:\DUB Software\qaac\qaac64.exe"

:: Параметры: -v 256 (True VBR, максимальное качество Apple AAC), --no-optimize (быстрое сохранение)
set "QAAC_FLAGS=-v 256 --no-optimize"

:: Имя папки для готовых результатов (создастся в текущей директории)
set "OUT_DIR=qaac"
:: ==================================================

echo ========================================
echo Конвертер аудио в Apple AAC (qaac VBR)
echo ========================================
echo.

:: Проверяем наличие qaac по указанному пути
if not exist "%QAAC_EXE%" (
    echo ОШИБКА: Кодек qaac не найден по пути: %QAAC_EXE%
    pause
    exit /b 1
)

:: Счетчики
set success_count=0
set skip_count=0
set error_count=0
set total_count=0

:: Получаем список поддерживаемых аудиофайлов в текущей папке
:: (qaac теперь спокойно скушает и mp3, и flac, и wav благодаря dll)
for %%f in (*.mp3 *.wav *.flac *.m4a *.aac) do (
    if exist "%%f" (
        set /a total_count+=1
    )
)

echo Найдено файлов для обработки: %total_count%
echo Используется кодек: %QAAC_EXE%
echo.

if %total_count% equ 0 (
    echo Файлы для конвертации не найдены!
    pause
    exit /b 0
)

:: Создаем целевую папку для результатов, если её ещё нет
if not exist "%OUT_DIR%" mkdir "%OUT_DIR%"

set processed=0
for %%f in (*.mp3 *.wav *.flac *.m4a *.aac) do (
    if exist "%%f" (
        set /a processed+=1
        set "input_file=%%f"
        set "output_file=%OUT_DIR%\%%~nf.m4a"
        
        echo [!processed!/%total_count%] !input_file!
        
        :: Проверяем, существует ли уже выходной файл в папке qaac
        if exist "!output_file!" (
            echo   Пропуск: выходной файл уже существует в папке %OUT_DIR%
            set /a skip_count+=1
        ) else (
            :: Запуск qaac
            "%QAAC_EXE%" %QAAC_FLAGS% -o "!output_file!" "!input_file!"
            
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
