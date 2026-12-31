@echo off
FOR /R %%A IN (*.avi, *.m2ts, *.mp4, *.mov, *.flv, *.wmv, *.webm, *.m4v, *.ts, *.vob, *.mpg, *.mpeg) DO (
    if not exist "%%~dpnA.mkv" (
        "G:\DUB Software\mkvtoolnix\mkvmerge.exe" -o "%%~dpnA.mkv" "%%~dpnxA"
    )
)