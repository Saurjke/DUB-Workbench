@echo off
setlocal enabledelayedexpansion

REM Укажите путь к mkvpropedit (если он не добавлен в PATH)
set MKVPROPEDIT="G:\DUB Software\mkvtoolnix\mkvpropedit.exe"

REM Переменная с параметрами кодирования
set ENCODING_SETTINGS="HEVC_NVENC / cq=17 / preset=p7 / profile=main10 / level=5 / tier=high / pix_fmt=p010le / rc=vbr / bufsize=20M / tune=hq / bf=5 / b_ref_mode=1 / nonref_p=1 / rc-lookahead=60 / spatial-aq=1 / aq-strength=8 / temporal-aq=1 / qmin=1 / qmax=99 / no-scenecut=0"

REM Цикл по всем MKV-файлам в текущей папке
for %%f in (*.mkv) do (
    echo Обработка файла: %%f
    %MKVPROPEDIT% "%%f" --tags track:v1:encoding_settings.xml
    if errorlevel 1 (
        echo Ошибка при обработке файла: %%f
    ) else (
        echo Метаданные успешно добавлены в файл: %%f
    )
)

echo Все файлы обработаны.
pause