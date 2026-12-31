@echo off
FOR %%A IN (*.aac, *.mp3, *.wav, *.flac, *.ac3, *.dts, *.m4a, *.ogg) DO (
    "G:\DUB Software\eac3to\eac3to.exe" "%%~dpnA%%~xA" "%%~dpnA-new%%~xA" +1000ms -keepdialnorm
)