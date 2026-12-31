@echo off
setlocal enabledelayedexpansion
chcp 65001 >nul

:: Указываем путь к mkvmerge.exe
:: (Замените на актуальный путь при необходимости)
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
set "default_off=1"     :: Убираем default с этой дорожки (1 = Original)
set "default_on=3"      :: Ставим default на эту дорожку (3 = Anilibria)

:: Языки дорожек (коды ISO 639-2: ru, ja, en и т.д.)
set "lang_0=ja"         :: Видео
set "lang_1=ja"         :: Original (True HD)
set "lang_2=ja"         :: Original (FLAC)
set "lang_3=ru"         :: Anilibria
set "lang_4=ru"         :: JAM
set "lang_5=ru"         :: Suzaku
set "lang_6=ru"         :: Valkrist
set "lang_7=ru"         :: Субтитры

:: Название для дорожки 2 (можно использовать любые символы)
:: Примеры:
::   set "track2_name=Original (FLAC 5.1)"
::   set "track2_name=Японский звук [Hi-Res]"
set "track2_name=Original (FLAC 5.1)"
:: =====================

for %%F in (*.mkv) do (
    echo Обработка: %%~nxF
    
    :: Формируем временный файл для команды
    set "temp_cmd=%temp%\mkv_cmd.txt"
    
    (
        echo --ui-language ru
        echo --priority lower
        echo --output "%%~nF_ordered.mkv"
        
        :: Базовые параметры видео
        echo --display-dimensions 0:1920x1080
        
        :: Языки дорожек
        echo --language 0:!lang_0!
        echo --language 1:!lang_1!
        echo --language 2:!lang_2!
        
        :: Особое внимание - название дорожки 2
        echo --track-name 2:"!track2_name!"
        
        :: Остальные языки
        echo --language 3:!lang_3!
        echo --language 4:!lang_4!
        echo --language 5:!lang_5!
        echo --language 6:!lang_6!
        echo --language 7:!lang_7!
        
        :: Управление default-дорожками
        echo --default-track-flag !default_off!:no
        echo --default-track-flag !default_on!:yes
        
        :: Порядок дорожек (0:0 = видео, 0:1 = аудио 1 и т.д.)
        echo --track-order 0:0,0:1,0:2,0:3,0:4,0:5,0:6,0:7
        
        :: Исходный файл
        echo "%%F"
    ) > "!temp_cmd!"
    
    :: Выполняем команду через временный файл
    echo Выполняю обработку...
    type "!temp_cmd!" | "%mkvmerge%"
    
    if errorlevel 1 (
        echo ОШИБКА при обработке %%~nxF
    ) else (
        echo УСПЕШНО создан: %%~nF_ordered.mkv
    )
    
    :: Удаляем временный файл
    del "!temp_cmd!" >nul 2>&1
)

echo.
echo =====================
echo Готово! Основные изменения:
echo - Видеодорожка: язык '%lang_0%'
echo - Аудиодорожка 2: язык '%lang_2%'
echo - Название дорожки 2: '%track2_name%'
echo - Дорожка по умолчанию: %default_on% (%lang_3%)
echo =====================
pause