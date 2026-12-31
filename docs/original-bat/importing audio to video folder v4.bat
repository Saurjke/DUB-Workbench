@echo off
echo Введите название расширения в котором находится озвучка. Нажмите Enter. (Это обычно MKA, M4A, AC3) 
set /p audio-extension=
echo Введите название папки в которой находится озвучка. Нажмите Enter.
set /p folder-one=
echo Введите название подпапки в которой находится озвучка, либо нажмите Enter
set /p folder-two=


#mka
for %%f in (*.mkv,*.mp4,*.hevc,*.avi,*.h264) do "G:\DUB Software\mkvtoolnix\mkvmerge.exe" --output "Completed\%%~nf.mkv" --default-track 0:yes --forced-track 0:no --language 0:rus ( "%folder-one%\%folder-two%\%folder-three%\%%~nf.%audio-extension%" ) --default-track 0:yes --forced-track 0:no --language 0:jpn ( "%%f" ) --title "%%~nf" --track-order 1:0,0:0 --disable-track-statistics-tags --no-global-tags

for %%f in (*.mkv,*.mp4,*.hevc,*.avi,*.h264) do "G:\DUB Software\mkvtoolnix\mkvmerge.exe" --output "Completed\%%~nf.mkv" --default-track 0:yes --forced-track 0:no --language 0:rus ( "%folder-one%\%folder-two%\%%~nf.%audio-extension%" ) --default-track 0:yes --forced-track 0:no --language 0:jpn ( "%%f" ) --title "%%~nf" --track-order 1:0,0:0 --disable-track-statistics-tags --no-global-tags
