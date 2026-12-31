FOR /R %%A IN (*.mp4, *.ts) DO (
    "G:\DUB Software\mkvtoolnix\mkvmerge.exe" -o "%%~dpnA.mkv" "%%~dpnxA"
    )