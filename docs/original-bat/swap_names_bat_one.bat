@echo off
chcp 65001 >nul
setlocal enabledelayedexpansion

:: Настройки MKVToolNix
set "MKVPROPEDIT_PATH=G:\DUB Software\mkvtoolnix\mkvpropedit.exe"

:: Порядковые номера АУДИОдорожек (без учета видео) и их новые имена
set "AUDIO_TRACK_1=5"
set "NEW_NAME_1=AVO | Гаврилов А. | DTS-HD MA | 5.1 | 1909 kbps"

set "AUDIO_TRACK_2=6"
set "NEW_NAME_2=AVO | Немахов Ю. | DTS-HD MA | 5.1 | 1909 kbps"

echo ========================================
echo Обмен названий звуковых дорожек (MKVToolNix)
echo ========================================
echo Аудиодорожка #%AUDIO_TRACK_1% -^> "%NEW_NAME_1%"
echo Аудиодорожка #%AUDIO_TRACK_2% -^> "%NEW_NAME_2%"
echo ========================================
echo.

:: Проверяем наличие mkvpropedit
if not exist "%MKVPROPEDIT_PATH%" (
    echo ОШИБКА: mkvpropedit.exe не найден по пути:
    echo %MKVPROPEDIT_PATH%
    pause
    exit /b 1
)

:: Счетчики
set success_count=0
set error_count=0
set total_count=0

:: Подсчет файлов
for %%f in (*.mkv *.mka *.mks *.mk3d) do (
    if exist "%%f" set /a total_count+=1
)

echo Найдено файлов: %total_count%
echo.

if %total_count% equ 0 (
    echo Файлы не найдены!
    pause
    exit /b 0
)

set processed=0
for %%f in (*.mkv *.mka *.mks *.mk3d) do (
    if exist "%%f" (
        set /a processed+=1
        set "input_file=%%f"
        
        echo [!processed!/%total_count%] Обработка: !input_file!
        
        :: Меняем названия обеих дорожек за один запуск
        "%MKVPROPEDIT_PATH%" "!input_file!" ^
            --edit track:a%AUDIO_TRACK_1% --set "name=%NEW_NAME_1%" ^
            --edit track:a%AUDIO_TRACK_2% --set "name=%NEW_NAME_2%"
        
        if !errorlevel! equ 0 (
            echo   Успешно: названия дорожек обновлены.
            set /a success_count+=1
        ) else (
            echo   ОШИБКА: не удалось изменить заголовки.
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
