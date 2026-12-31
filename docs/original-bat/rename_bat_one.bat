@echo off
chcp 65001 >nul
setlocal enabledelayedexpansion

:: Настройки MKVToolnix
set MKVPROPEDIT_PATH=G:\DUB Software\mkvtoolnix\mkvpropedit.exe
set TRACK_ID=1
set NEW_NAME="MVO, R5"

echo ========================================
echo Изменение названия звуковой дорожки
echo MKVToolnix (без перепаковки)
echo ========================================
echo Новый заголовок: %NEW_NAME%
echo ID дорожки: %TRACK_ID%
echo ========================================
echo.

:: Проверяем наличие mkvpropedit
if not exist "%MKVPROPEDIT_PATH%" (
    echo ОШИБКА: MKVToolnix не найден!
    echo Установите MKVToolnix в C:\MKVToolnix\
    pause
    exit /b 1
)

:: Счетчики
set success_count=0
set error_count=0
set total_count=0

:: Получаем список MKV файлов
for %%f in (*.mkv *.mka *.mks *.mk3d) do (
    if exist "%%f" (
        set /a total_count+=1
    )
)

echo Найдено MKV файлов: %total_count%
echo.

if %total_count% equ 0 (
    echo MKV файлы не найдены!
    pause
    exit /b 0
)

set processed=0
for %%f in (*.mkv *.mka *.mks *.mk3d) do (
    if exist "%%f" (
        set /a processed+=1
        set "input_file=%%f"
        
        echo [%processed%/%total_count%] Обработка: !input_file!
        
        :: Изменяем название дорожки без перепаковки
        "%MKVPROPEDIT_PATH%" "!input_file!" --edit track:a%TRACK_ID% --set name=%NEW_NAME%
        
        if !errorlevel! equ 0 (
            echo   Успешно: заголовок дорожки !TRACK_ID! изменен на %NEW_NAME%
            set /a success_count+=1
        ) else (
            echo   ОШИБКА: не удалось изменить заголовок
            set /a error_count+=1
        )
        echo.
    )
)

echo ========== РЕЗУЛЬТАТ ==========
echo Успешно обработано: %success_count%
echo Ошибок: %error_count%
echo ===============================
pause