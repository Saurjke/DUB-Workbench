@echo off
:: Устанавливаем кодировку консоли в UTF-8
chcp 65001 >nul
setlocal enabledelayedexpansion

echo Конвертация аудио 24.000 -> 23.976 fps
echo ======================================
echo.

set "EAC3TO=G:\DUB Software\eac3to\eac3to.exe"

if not exist "%EAC3TO%" (
    echo ОШИБКА: eac3to.exe не найден!
    pause
    exit /b
)

set count=0

:: Сначала получим ТОЛЬКО оригинальные файлы (без _23.976 в имени)
for /f "delims=" %%f in ('dir /b *.dts *.ac3 *.eac3 *.thd *.flac *.wav *.mp3 *.aac *.m4a *.ogg *.opus 2^>nul') do (
    set "filename=%%f"
    
    :: Проверяем, содержит ли имя "_23.976" (уже обработан)
    echo !filename! | findstr /i "_23.976fps" >nul
    if errorlevel 1 (
        echo.
        echo Обработка: !filename!
        set /a count+=1
        
        :: Ключевое изменение здесь: -changeTo23.976 -24.000
        "%EAC3TO%" "!filename!" "%%~nf_23976%%~xf" -changeTo23.976 -24.000
        
        if errorlevel 1 (
            echo [ОШИБКА] Код: !errorlevel!
        ) else (
            echo [УСПЕХ] Создан: %%~nf_23976%%~xf
        )
    )
)

echo.
echo ======================================
if %count% equ 0 (
    echo Файлы не найдены!
) else (
    echo Готово! Обработано файлов: %count%
)
pause