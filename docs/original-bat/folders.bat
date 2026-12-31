@echo off
chcp 65001 >nul

if not exist "folders.txt" (
    echo Создайте файл folders.txt с именами папок
    pause
    exit /b
)

for /f "delims=" %%a in ('type "folders.txt" ^| findstr "^[0-9]*[)]* [+-][0-9][0-9][0-9][0-9]"') do (
    for /f "tokens=2" %%b in ("%%a") do (
        mkdir "%%b" 2>nul && echo Создана папка: %%b || echo Ошибка: не удалось создать "%%b"
    )
)

echo Готово!
pause