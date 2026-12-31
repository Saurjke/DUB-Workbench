@echo off
:: Устанавливаем кодировку консоли в UTF-8
chcp 65001 >nul

setlocal enabledelayedexpansion

:: Переменные для статистики
set "total_folders=0"
set "total_files=0"

:: Получаем список всех подпапок в текущей папке
FOR /D %%D IN (*) DO (
    :: Извлекаем значение задержки из названия папки (всё до первого пробела или конца строки)
    set "folder_name=%%D"
    for /f "tokens=1 delims= " %%i in ("!folder_name!") do set "delay=%%i"

    :: Переходим в папку
    pushd "%%D"

    :: Счётчики для текущей папки
    set "folder_files=0"

    :: Обрабатываем все аудиофайлы в папке (используем dir для корректного чтения имен с !)
    for /f "delims=" %%A in ('dir /b /a-d *.eac3 *.aac *.mp3 *.wav *.flac *.ac3 *.dts *.m4a *.ogg 2^>nul') do (
        :: Проверяем, не был ли файл уже обработан
        if not exist "%%~nA-new%%~xA" (
            :: Обрабатываем файл (используем call для корректной передачи имен)
            call :process_file "%%A" "%%~nA-new%%~xA" !delay!
            
            :: Увеличиваем счётчики
            set /a "folder_files+=1"
            set /a "total_files+=1"
        )
    )

    :: Возвращаемся обратно
    popd

    :: Выводим статистику по текущей папке
    if !folder_files! gtr 0 (
        echo Папка "%%D": обработано файлов - !folder_files!
        set /a "total_folders+=1"
    )
)

:: Перемещаем все файлы с суффиксом -new в папку со скриптом
FOR /D %%D IN (*) DO (
    pushd "%%D"
    for /f "delims=" %%F in ('dir /b /a-d *-new.* 2^>nul') do (
        move "%%F" "..\"
        echo Файл "%%F" перемещён в папку со скриптом.
    )
    popd
)

:: Итоговая статистика
echo.
echo Итого:
echo Обработано папок: !total_folders!
echo Обработано файлов: !total_files!

:: Ожидание нажатия клавиши
pause
exit /b

:process_file
setlocal
"G:\DUB Software\eac3to\eac3to.exe" "%~1" "%~2" %~3ms -keepdialnorm
endlocal
exit /b