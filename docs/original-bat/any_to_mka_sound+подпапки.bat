@echo off
FOR /R %%A IN (*.mp4,*.m4a,*.aac,*.ac3,*.opus,*.eac3,) DO (
    if not exist "%%~dpnA.mka" (
        "G:\DUB Software\mkvtoolnix\mkvmerge.exe" -o "%%~dpnA.mka" "%%~dpnxA"
    )
)