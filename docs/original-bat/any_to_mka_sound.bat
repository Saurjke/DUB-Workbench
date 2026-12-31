@echo off
FOR %%A IN (*.eac3,*.mp4,*.m4a,*.aac,*.ac3,*.opus) DO (
    if not exist "%%~dpnA.mka" (
        "G:\DUB Software\mkvtoolnix\mkvmerge.exe" -o "%%~dpnA.mka" "%%~dpnxA"
    )
)