@echo off
:: Устанавливаем кодировку консоли в UTF-8
chcp 65001 >nul

setlocal enabledelayedexpansion

:: Фиксированные параметры (можно менять)
set "EDIT_PARAMS=0:00:01.000"  :: Фиксированная часть параметра -edit
set "AUDIO_TOOL=G:\DUB Software\eac3to\eac3to.exe"

:: Переменные для статистики
set "total_folders=0"
set "total_files=0"

:: Получаем список всех подпапок в текущей папке
FOR /D %%D IN (*) DO (
    :: Извлекаем значение из названия папки (формат: +0120 или -0120)
    set "folder_name=%%D"
    set "delay=!folder_name:~0,5!"

    :: Переходим в папку
    pushd "%%D"

    :: Счётчики для текущей папки
    set "folder_files=0"

    :: Обрабатываем все аудиофайлы в папке
    FOR %%A IN (*.aac, *.mp3, *.wav, *.flac, *.ac3, *.dts, *.m4a, *.ogg) DO (
        :: Проверяем, не был ли файл уже обработан
        if not exist "%%~dpnA-edit%%~xA" (
            :: Обрабатываем файл с новыми параметрами
            "!AUDIO_TOOL!" "%%~dpnA%%~xA" "%%~dpnA-edit%%~xA" -edit=!EDIT_PARAMS!,!delay!ms -keepdialnorm
            
            :: Увеличиваем счётчики
            if !errorlevel! equ 0 (
                set /a "folder_files+=1"
                set /a "total_files+=1"
            ) else (
                echo Ошибка обработки: %%A
            )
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

:: Перемещаем все файлы с суффиксом -edit в папку со скриптом
FOR /D %%D IN (*) DO (
    pushd "%%D"
    FOR %%F IN (*-edit.*) DO (
        move "%%F" "..\"
        echo Файл "%%F" перемещён в папку со скриптом.
    )
    popd
)

:: Итоговая статистика
echo.
echo ====================
echo ИТОГО:
echo Обработано папок: !total_folders!
echo Обработано файлов: !total_files!
echo ====================
pause