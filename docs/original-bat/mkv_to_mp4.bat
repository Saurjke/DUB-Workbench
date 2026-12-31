FOR /R %%A IN (*.mkv) DO (
    "G:\DUB Software\mkvtoolnix\mkvmerge.exe" -o "%%~dpnA.mp4" "%%~dpnxA"
    )