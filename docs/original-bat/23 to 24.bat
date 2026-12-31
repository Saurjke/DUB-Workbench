@echo off
chcp 1251 >nul

echo Конвертация аудио 23.976 -> 24 fps
echo ==================================
echo.

set "EAC3TO=G:\DUB Software\eac3to\eac3to.exe"

if not exist "%EAC3TO%" (
    echo ОШИБКА: eac3to.exe не найден!
    echo Проверьте путь: %EAC3TO%
    pause
    exit /b
)

echo Выберите действие:
echo 1 - Только DTS
echo 2 - AC3/EAC3
echo 3 - Все форматы (по умолчанию)
echo 4 - Только lossless (FLAC, WAV, DTS-HD)
echo.
set /p choice="Ваш выбор [1-4]: "

:: Очистка экрана
cls
echo Конвертация аудио 23.976 -> 24 fps
echo ==================================
echo.

set count=0

if "%choice%"=="1" (
    echo Режим: Только DTS
    echo.
    for %%f in (*.dts *.DTS *.dtshd *.DTSHD *.dtsma *.DTSMA) do (
        call :process "%%f"
    )
) else if "%choice%"=="2" (
    echo Режим: AC3/EAC3
    echo.
    for %%f in (*.ac3 *.AC3 *.eac3 *.EAC3) do (
        call :process "%%f"
    )
) else if "%choice%"=="4" (
    echo Режим: Только lossless
    echo.
    for %%f in (*.flac *.FLAC *.wav *.WAV *.dtshd *.DTSHD *.dtsma *.DTSMA *.thd *.THD *.mlp *.MLP) do (
        call :process "%%f"
    )
) else (
    echo Режим: Все форматы
    echo.
    for %%f in (*.dts *.DTS *.ac3 *.AC3 *.eac3 *.EAC3 *.thd *.THD *.mlp *.MLP *.flac *.FLAC *.wav *.WAV *.mp3 *.MP3 *.aac *.AAC *.m4a *.M4A *.wma *.WMA *.ogg *.OGG *.opus *.OPUS) do (
        call :process "%%f"
    )
)

echo.
echo ==================================
if %count% equ 0 (
    echo Файлы не найдены!
) else (
    echo Готово! Обработано файлов: %count%
)
pause
exit /b

:process
set "file=%~1"
set "name=%~n1"
set "ext=%~x1"

echo Обработка: %file%
set /a count+=1

"%EAC3TO%" "%file%" "%name%_24fps%ext%" -changeTo24.000 -23.976

if errorlevel 1 (
    echo [ОШИБКА] Код: %errorlevel%
) else (
    echo [УСПЕХ] Создан: %name%_24fps%ext%
)
echo.
goto :eof