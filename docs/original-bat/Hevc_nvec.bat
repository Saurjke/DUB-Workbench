@echo off
chcp 65001 >nul
cd /d "%~dp0"

set "FFMPEG=G:\DUB Software\ffmpeg\bin\ffmpeg.exe"
set "INPUT="

for %%F in (*.mkv) do (
    echo "%%~nF" | findstr /i "_h264_max" >nul
    if errorlevel 1 (
        set "INPUT=%%~fF"
        set "OUTPUT=%%~dpnF_h264_max.mkv"
        goto :found
    )
)

echo В папке не найден исходный .mkv файл!
pause
exit /b

:found
echo Найден файл: "%INPUT%"
"%FFMPEG%" -i "%INPUT%" ^
  -map 0 ^
  -c:v h264_nvenc ^
  -preset p7 ^
  -tune hq ^
  -rc vbr ^
  -cq 16 ^
  -b:v 0 ^
  -multipass fullres ^
  -rc-lookahead 32 ^
  -g 240 ^
  -bf 3 ^
  -b_ref_mode middle ^
  -spatial-aq 1 ^
  -aq-strength 12 ^
  -temporal-aq 1 ^
  -profile:v high ^
  -level 4.1 ^
  -pix_fmt yuv420p ^
  -c:a copy ^
  -c:s copy ^
  -c:d copy ^
  "%OUTPUT%"

echo.
echo Готово! Файл сохранен как: "%OUTPUT%"
pause
