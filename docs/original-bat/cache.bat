@echo off
chcp 65001 >nul
setlocal enabledelayedexpansion

echo ===================================================
echo Сброс кэша иконок и эскизов Windows 11
echo ===================================================
echo.

echo Закрытие процесса Проводника...
taskkill /f /im explorer.exe
timeout /t 2 /nobreak > nul

echo.
echo Удаление файлов кэша иконок и эскизов...
cd /d %userprofile%\AppData\Local\Microsoft\Windows\Explorer
del /f /q iconcache*.db
del /f /q thumbcache*.db

echo.
echo Удаление старого файла IconCache.db...
cd /d %userprofile%\AppData\Local
del /f /q IconCache.db

echo.
echo Запуск Проводника...
start explorer.exe

echo.
echo Готово! Кэш успешно очищен.
pause
