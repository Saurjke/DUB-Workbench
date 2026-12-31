@echo off
setlocal enabledelayedexpansion
chcp 65001 >nul

:: Указываем путь к mkvmerge.exe
set "mkvmerge=G:\DUB Software\mkvtoolnix\mkvmerge.exe"

:: Проверяем существование файла
if not exist "%mkvmerge%" (
    echo ОШИБКА: mkvmerge.exe не найден!
    echo Проверьте путь: %mkvmerge%
    pause
    exit /b
)

:: ===== НАСТРОЙКИ =====
set "default_off=8"     :: Номер дорожки, у которой УБИРАЕМ default
set "default_on=2"      :: Номер дорожки, которой СТАВИМ default
set "track2_name=Original" :: Название для дорожки 7
:: =====================

for %%F in (*.mkv) do (
    :: Проверка существования обработанного файла
    if not exist "%%~nF_ordered.mkv" (
        echo Обработка: %%~nxF
        
        :: Формируем команду
        set "cmd="%mkvmerge%" -o "%%~nF_ordered.mkv""
        set "cmd=!cmd! --track-order 0:0,0:7,0:2,0:8,0:1,0:5,0:3,0:4,0:6,0:9,0:10,0:11,0:12,0:13,0:14,0:15"
        set "cmd=!cmd! --track-name "7:!track2_name!""
        set "cmd=!cmd! --default-track-flag !default_off!:no"
        set "cmd=!cmd! --default-track-flag !default_on!:yes"
        set "cmd=!cmd! "%%F""
        
        :: Выполняем команду
        echo Выполняю: !cmd!
        !cmd!
        
        if errorlevel 1 (
            echo Ошибка при обработке %%~nxF
            if exist "%%~nF_ordered.mkv" del "%%~nF_ordered.mkv"
        ) else (
            echo Успешно создан: %%~nF_ordered.mkv
        )
    ) else (
        echo Файл "%%~nF_ordered.mkv" уже существует, пропускаем...
    )
)

echo.
echo =====================
echo Готово! Изменения:
echo - Default: дорожка !default_on!
echo - Удален default: дорожка !default_off!
echo - Название дорожки 7: '!track2_name!'
echo =====================
pause