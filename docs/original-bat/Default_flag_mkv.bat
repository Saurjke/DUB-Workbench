@echo off
setlocal enabledelayedexpansion
chcp 65001 >nul

:: Указываем путь к mkvpropedit.exe
set "mkvpropedit=G:\DUB Software\mkvtoolnix\mkvpropedit.exe"

:: Проверяем существование файла
if not exist "%mkvpropedit%" (
    echo ОШИБКА: mkvpropedit.exe не найден!
    echo Проверьте путь: %mkvpropedit%
    pause
    exit /b
)

:: ===== НАСТРОЙКИ =====
set "default_off=12"     :: Номер дорожки, у которой УБИРАЕМ default
set "default_on=2"       :: Номер дорожки, которой СТАВИМ default
:: =====================

for %%F in (*.mkv) do (
    echo Обработка: %%~nxF
    
    :: Изменяем default-флаги ПРЯМО В ИСХОДНОМ ФАЙЛЕ
    "%mkvpropedit%" "%%F" --edit track:%default_off% --set flag-default=0 --edit track:%default_on% --set flag-default=1
    
    if errorlevel 1 (
        echo Ошибка при обработке %%~nxF
    ) else (
        echo Успешно изменен: %%~nxF
    )
    echo.
)

echo =====================
echo Готово! Изменения:
echo - Default: дорожка !default_on!
echo - Удален default: дорожка !default_off!
echo - Файлы изменены на месте (без создания копий)
echo =====================
pause