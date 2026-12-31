@echo off
setlocal

:: Проверка аргументов
if "%~1"=="" (
    echo Использование: remove_crc.bat "путь_к_входному_файлу.mkv"
    exit /b 1
)

:: Пути
set "input_file=%~1"
set "output_file=%~dpn1_no_crc%~x1"

:: Вызов mkvmerge
mkvmerge -o "%output_file%" --no-crc32 "%input_file%"

if exist "%output_file%" (
    echo Готово: %output_file%
    :: Опционально: удалить оригинал после успешной обработки
    :: del /F /Q "%input_file%"
) else (
    echo Ошибка: файл не создан
    exit /b 1
)