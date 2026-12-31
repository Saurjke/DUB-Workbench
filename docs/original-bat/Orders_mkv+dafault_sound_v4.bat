@echo off
setlocal enabledelayedexpansion
chcp 65001 >nul

:: Указываем путь к mkvmerge.exe
set "mkvmerge=G:\DUB Software\mkvtoolnix\mkvmerge.exe"

:: Проверяем существование файла
if not exist "%mkvmerge%" (
    echo ОШИБКА: mkvmerge.exe не найден!
    echo Проверьте путь: %mkvmerge%
    pause
    exit /b
)

:: ===== НАСТРОЙКИ =====
:: Управление дорожками по умолчанию
set "default_off=1"     :: Убираем default с этой дорожки
set "default_on=3"      :: Ставим default на эту дорожку

:: Языки дорожек (коды ISO 639-2)
set "lang_0=ja"         :: Видео
set "lang_1=ja"         :: Original (True HD)
set "lang_2=ja"         :: Original (FLAC)
set "lang_3=ru"         :: Anilibria
set "lang_4=ru"         :: JAM
set "lang_5=ru"         :: Suzaku
set "lang_6=ru"         :: Valkrist
set "lang_7=ru"         :: Субтитры

:: Название для дорожки 2 (FLAC)
set "track2_name=Original (FLAC 5.1)"  :: <-- Здесь задайте нужное название
:: =====================

for %%F in (*.mkv) do (
    echo Обработка: %%~nxF
    
    :: Формируем команду
    set "cmd="%mkvmerge%" --ui-language ru --priority lower --output "%%~nF_ordered.mkv""
    
	:: Базовые параметры (разрешение видео)
    set "cmd=!cmd! --display-dimensions 0:1920x1080"
	
	:: Изменяем языки и название дорожки 2
    set "cmd=!cmd! --language 0:!lang_0!"
    set "cmd=!cmd! --language 1:!lang_1!"
    set "cmd=!cmd! --language 2:!lang_2! --track-name "2:!track2_name!""
    set "cmd=!cmd! --language 3:!lang_3!"
    set "cmd=!cmd! --language 4:!lang_4!"
    set "cmd=!cmd! --language 5:!lang_5!"
    set "cmd=!cmd! --language 6:!lang_6!"
    set "cmd=!cmd! --language 7:!lang_7!"
	
	:: Управление default-дорожками
    set "cmd=!cmd! --default-track-flag !default_off!:no"
    set "cmd=!cmd! --default-track-flag !default_on!:yes"
	
	:: Сохраняем оригинальный порядок дорожек
    set "cmd=!cmd! --track-order 0:0,0:1,0:2,0:3,0:4,0:5,0:6,0:7"
	
	:: Исходный файл
    set "cmd=!cmd! "%%F""
    
    :: Выполняем команду (с отладочным выводом)
    echo Выполняю: !cmd!
    !cmd!
    
    if errorlevel 1 (
        echo ОШИБКА при обработке %%~nxF
    ) else (
        echo УСПЕШНО: %%~nF_ordered.mkv
    )
)

:: Финалный вывод (без спецсимволов)
echo.
echo =====================
echo ИТОГОВЫЕ НАСТРОЙКИ:
echo Видео: язык '%lang_0%'
echo Аудио 2: язык '%lang_2%'
echo Название дорожки 2: '%track2_name%'
echo Дорожка по умолчанию: %default_on% (%lang_3%)
echo =====================
pause