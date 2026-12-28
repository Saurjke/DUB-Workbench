@echo off
setlocal DisableDelayedExpansion
rem DUB Workbench - safe rewrite of supplied remove_audio.bat.
rem Usage: remove_audio.bat ["input file or folder"] ["output file for single input"]
rem No parameters: scan the folder where this BAT is located.
rem Configure FFMPEG and FFPROBE as absolute paths or leave them on PATH.
set "FFMPEG=ffmpeg.exe"
set "FFPROBE=ffprobe.exe"
"%FFMPEG%" -version >nul 2>&1 || exit /b 2
"%FFPROBE%" -version >nul 2>&1 || exit /b 2
set "SRC=%~1"
if not defined SRC set "SRC=%~dp0"
if not exist "%SRC%" exit /b 2
set /a TOTAL=0, DONE=0, SKIPPED=0, ERRORS=0
set "OUT_OVERRIDE=%~2"
if exist "%SRC%\NUL" goto folder
set "IN=%SRC%"
call :process
goto summary
:folder
set "OUT_OVERRIDE="
for %%F in ("%SRC%\*.mp4" "%SRC%\*.avi" "%SRC%\*.mkv" "%SRC%\*.mov" "%SRC%\*.wmv" "%SRC%\*.flv" "%SRC%\*.webm" "%SRC%\*.mpg" "%SRC%\*.mpeg" "%SRC%\*.m4v" "%SRC%\*.ts" "%SRC%\*.m2ts") do if exist "%%~fF" (
 set "IN=%%~fF"
 call :process
)
goto summary
:process
set /a TOTAL+=1
for %%A in ("%IN%") do set "STEM=%%~nA"
if /i "%STEM:~-9%"=="_no_audio" goto skip
if /i "%STEM:~-8%"=="_noaudio" goto skip
for %%A in ("%IN%") do set "OUT=%%~dpnA_no_audio%%~xA"
if defined OUT_OVERRIDE set "OUT=%OUT_OVERRIDE%"
if exist "%OUT%" goto skip
set "PROBE=%TEMP%\dub-audio-%RANDOM%-%RANDOM%.txt"
"%FFPROBE%" -v error -select_streams a -show_entries stream=index -of csv=p=0 "%IN%" > "%PROBE%"
if errorlevel 1 goto probe_error
for %%A in ("%PROBE%") do if %%~zA equ 0 goto noaudio
del "%PROBE%"
rem Default: only video. To keep other streams use -map 0 -map -0:a? -c copy.
"%FFMPEG%" -n -hide_banner -nostdin -i "%IN%" -map 0:v -c:v copy -an "%OUT%"
if errorlevel 1 goto error
set /a DONE+=1
exit /b 0
:noaudio
del "%PROBE%"
:skip
set /a SKIPPED+=1
exit /b 0
:probe_error
del "%PROBE%"
:error
set /a ERRORS+=1
exit /b 1
:summary
echo Total: %TOTAL%  Created: %DONE%  Skipped: %SKIPPED%  Errors: %ERRORS%
if %ERRORS% gtr 0 exit /b 1
exit /b 0
