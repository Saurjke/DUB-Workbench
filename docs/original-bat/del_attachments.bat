@echo off
chcp 65001 >nul
setlocal enabledelayedexpansion

set MKVTOOLNIX_PATH=G:\DUB Software\mkvtoolnix

echo ===============================================
echo    Скрипт удаления вложений из MKV файлов
echo    Создает копии с префиксом -new
echo ===============================================
echo.

set /a count=0
set /a errors=0

for %%F in (*.mkv) do (
    echo Обработка: %%F
    
    REM Создаем имя для нового файла
    set "new_file=%%~nF-new%%~xF"
    
    REM Проверяем, не существует ли уже файл с таким именем
    if exist "!new_file!" (
        echo ❌ Файл !new_file! уже существует, пропускаем
        set /a errors+=1
        echo.
        goto :next_file
    )
    
    REM Удаляем все вложения и создаем новый файл
    "%MKVTOOLNIX_PATH%\mkvmerge.exe" -o "!new_file!" --no-attachments "%%F"
    
    if !errorlevel! equ 0 (
        if exist "!new_file!" (
            echo ✅ Создан новый файл: !new_file!
            set /a count+=1
        ) else (
            echo ❌ Новый файл не создан
            set /a errors+=1
        )
    ) else (
        echo ❌ Ошибка обработки
        set /a errors+=1
        REM Удаляем частично созданный файл
        if exist "!new_file!" del "!new_file!"
    )
    
    :next_file
    echo.
)

echo ===============================================
echo СТАТИСТИКА:
echo Успешно обработано: %count%
echo Ошибок: %errors%
echo ===============================================
echo.
echo Оригинальные файлы остались без изменений.
echo Новые файлы созданы с префиксом '-new'
echo.
pause