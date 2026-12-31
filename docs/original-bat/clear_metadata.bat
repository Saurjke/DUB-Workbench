@echo off
setlocal enabledelayedexpansion

REM Укажите путь к mkvpropedit
set MKVPROPEDIT="G:\DUB Software\mkvtoolnix\mkvpropedit.exe"

REM Цикл по всем MKV-файлам в текущей папке
for %%f in (*.mkv) do (
    echo Обработка файла: %%f

    REM Удаление тегов из видеопотока
    %MKVPROPEDIT% "%%f" --tags track:v1:
    if errorlevel 1 (
        echo Ошибка при удалении тегов видеопотока из файла: %%f
    ) else (
        echo Теги видеопотока успешно удалены из файла: %%f
    )

    REM Удаление тегов из контейнера (General)
    %MKVPROPEDIT% "%%f" --tags all:
    if errorlevel 1 (
        echo Ошибка при удалении тегов контейнера из файла: %%f
    ) else (
        echo Теги контейнера успешно удалены из файла: %%f
    )
)

echo Все файлы обработаны.
pause