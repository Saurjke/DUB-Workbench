@echo off
chcp 65001 >nul
if not "%~1"=="RUN" (
    cmd /k "%~f0" RUN
    exit /b
)

set "FFMPEG=G:\DUB Software\ffmpeg\bin\ffmpeg.exe"
set "FFPROBE=G:\DUB Software\ffmpeg\bin\ffprobe.exe"
if not exist "%FFMPEG%" set "FFMPEG=ffmpeg"
if not exist "%FFPROBE%" set "FFPROBE=ffprobe"

set "ROOT_DIR=%~dp0"
set "total_folders=0"
set "total_files=0"

echo Рабочая папка: %ROOT_DIR%
echo Физический сдвиг сырых потоков (.aac, .mp3) без перекодирования...
echo [ВАЖНО] Контейнеры .mka и .m4a пропускаются с предупреждением!

for /f "delims=" %%D in ('dir /b /ad "%ROOT_DIR%" 2^>nul') do (
    call :CheckFolder "%%D"
)

echo.
echo Итого:
echo Обработано папок: %total_folders%
echo Обработано файлов: %total_files%
exit /b

:CheckFolder
set "FOLDER_NAME=%~1"
for /f "tokens=1 delims= " %%i in ("%FOLDER_NAME%") do set "DELAY_STR=%%i"

set "SIGN=%DELAY_STR:~0,1%"
set "MS=%DELAY_STR:~1%"

if not "%SIGN%"=="-" if not "%SIGN%"=="+" exit /b
if "%MS%"=="" exit /b

echo %MS%| findstr /r "^[0-9][0-9]*$" >nul
if errorlevel 1 exit /b

set "SRC_DIR=%ROOT_DIR%%FOLDER_NAME%"
set /a "SEC=MS / 1000"
set /a "REM=MS %% 1000"
set "REM_STR=00%REM%"
set "REM_STR=%REM_STR:~-3%"
set "OFFSET=%SEC%.%REM_STR%"

set "folder_files=0"
echo.
echo === Папка "%FOLDER_NAME%" (физический сдвиг %SIGN%%MS% мс / %OFFSET% сек) ===

for /f "delims=" %%C in ('dir /b /a-d "%SRC_DIR%\*.mka" 2^>nul') do (
    echo [ПРОПУСК - MKA] %%C — сначала извлеките аудиодорожку из контейнера ^(mkvextract / gMKVExtractGUI^)!
)
for /f "delims=" %%C in ('dir /b /a-d "%SRC_DIR%\*.m4a" 2^>nul') do (
    echo [ПРОПУСК - M4A] %%C — контейнер M4A не правится бинарно. Перекодируйте через Скрипт 3 или извлеките в .aac!
)

for /f "delims=" %%F in ('dir /b /a-d "%SRC_DIR%\*.aac" "%SRC_DIR%\*.mp3" 2^>nul') do (
    if not exist "%ROOT_DIR%%%~nF-new%%~xF" (
        call :ProcessRaw "%SRC_DIR%\%%F" "%%~nF-new%%~xF" "%%~xF" "%SIGN%" "%OFFSET%"
        set /a "folder_files+=1"
        set /a "total_files+=1"
    ) else (
        echo [ПРОПУСК] "%%~nF-new%%~xF" уже существует в корневой папке.
    )
)

if %folder_files% gtr 0 (
    echo Папка "%FOLDER_NAME%": обработано файлов - %folder_files%
    set /a "total_folders+=1"
)
exit /b

:ProcessRaw
set "IN_FILE=%~1"
set "OUT_NAME=%~2"
set "EXT=%~3"
set "F_SIGN=%~4"
set "F_OFFSET=%~5"
set "OUT_FILE=%ROOT_DIR%%OUT_NAME%"

echo Обработка: %~nx1 -^> %OUT_NAME%

if "%F_SIGN%"=="-" (
    "%FFMPEG%" -hide_banner -loglevel error -y -ss %F_OFFSET% -i "%IN_FILE%" -c:a copy "%OUT_FILE%"
    exit /b
)

if /i "%EXT%"==".aac" call :ConcatSilence "%IN_FILE%" "%OUT_FILE%" "%F_OFFSET%" "aac"
if /i "%EXT%"==".mp3" call :ConcatSilence "%IN_FILE%" "%OUT_FILE%" "%F_OFFSET%" "libmp3lame"
exit /b

:ConcatSilence
set "C_IN=%~1"
set "C_OUT=%~2"
set "C_DUR=%~3"
set "C_CODEC=%~4"

for /f "tokens=1,2 delims=," %%A in ('"%FFPROBE%" -v error -select_streams a:0 -show_entries stream^=sample_rate^,channels -of csv^=p^=0 "%C_IN%"') do (
    set "SR=%%A"
    set "CH=%%B"
)
set "CL=stereo"
if "%CH%"=="1" set "CL=mono"
if "%CH%"=="6" set "CL=5.1"
if "%CH%"=="8" set "CL=7.1"

set "TMP_SIL=%TEMP%\sil_%RANDOM%%~x1"
"%FFMPEG%" -hide_banner -loglevel error -y -f lavfi -i anullsrc=r=%SR%:cl=%CL% -t %C_DUR% -c:a %C_CODEC% -b:a 192k "%TMP_SIL%"
"%FFMPEG%" -hide_banner -loglevel error -y -i "concat:%TMP_SIL%|%C_IN%" -c:a copy "%C_OUT%"
del /q "%TMP_SIL%" 2>nul
exit /b
