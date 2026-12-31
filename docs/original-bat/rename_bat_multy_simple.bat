@echo off
chcp 65001 >nul
setlocal enabledelayedexpansion

:: Настройки MKVToolnix
set MKVPROPEDIT_PATH=G:\DUB Software\mkvtoolnix\mkvpropedit.exe

echo ========================================
echo Изменение названий всех звуковых дорожек
echo MKVToolnix (без перепаковки)
echo ========================================
echo.

:: Проверяем наличие mkvpropedit
if not exist "%MKVPROPEDIT_PATH%" (
    echo ОШИБКА: MKVToolnix не найден!
    pause
    exit /b 1
)

:: Счетчики
set success_count=0
set error_count=0
set total_count=0

:: Получаем список MKV файлов
for %%f in (*.mkv) do (
    if exist "%%f" set /a total_count+=1
)

echo Найдено MKV файлов: %total_count%
echo.

if %total_count% equ 0 (
    echo MKV файлы не найдены!
    pause
    exit /b 0
)

set processed=0
for %%f in (*.mkv) do (
    set /a processed+=1
    set "file=%%f"
    
    echo [%processed%/%total_count%] Обработка: !file!
    echo ----------------------------------------
    
    :: Просто последовательно переименовываем каждую дорожку
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a1 --set name="DUB | Blu-ray"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a2 --set name="DUB | Видеосервис/Нева-1"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a3 --set name="MVO | Superbit"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a4 --set name="MVO | Киномания"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a5 --set name="MVO | Jaskier"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a6 --set name="MVO | СТС"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a7 --set name="MVO | ОРТ"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a8 --set name="DVO | НТВ+"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a9 --set name="AVO | А.Гаврилов"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a10 --set name="AVO | Ю.Живов"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a11 --set name="AVO | В.Завгородний"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a12 --set name="AVO | В.Назаров"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a13 --set name="AVO | И.Дольский"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a14 --set name="AVO | Н.Антонов"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a15 --set name="AVO | М.Латышев"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a16 --set name="Хохлы"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a17 --set name="Хохлы2"
    "%MKVPROPEDIT_PATH%" "!file!" --edit track:a18 --set name="Original | Blu-ray"
    
    if !errorlevel! equ 0 (
        echo   УСПЕХ: Все дорожки переименованы
        set /a success_count+=1
    ) else (
        echo   ОШИБКА: проблемы с переименованием
        set /a error_count+=1
    )
    echo.
)

echo ========== РЕЗУЛЬТАТ ==========
echo Успешно обработано: %success_count%
echo Ошибок: %error_count%
echo ===============================
pause