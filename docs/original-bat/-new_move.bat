@echo off
setlocal enabledelayedexpansion

:: Переменная для подсчёта перемещённых файлов
set "moved_files=0"

:: Перебираем все подпапки
FOR /D %%D IN (*) DO (
    :: Переходим в текущую подпапку
    pushd "%%D"

    :: Ищем файлы с суффиксом -new и перемещаем их
    FOR %%F IN (*-new.*) DO (
        move "%%F" "..\"
        echo Файл "%%F" перемещён в папку со скриптом.
        set /a "moved_files+=1"
    )

    :: Возвращаемся обратно
    popd
)

:: Итоговый отчёт
echo.
echo Итого:
echo Перемещено файлов: !moved_files!