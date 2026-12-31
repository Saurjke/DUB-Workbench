"""Generate autonomous BAT launchers from auditable PowerShell 5.1 source."""
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / 'scripts/bat-src'
OUT = ROOT / 'src/bat'
# Each entry has distinct purpose; each script asks for its own parameters.
OPERATIONS = {
 'batch_delay.bat': ('batch_delay','lossless','delay.ps1'),
 'manual_delay.bat': ('manual_delay','','delay.ps1'),
 'edit_audio.bat': ('edit','','fps-edit.ps1'),
 'change_fps.bat': ('fps','','fps-edit.ps1'),
 'folders.bat': ('folders','','files.ps1'),
 'collect_new.bat': ('collect','','files.ps1'),
 'convert_audio.bat': ('convert_audio','aac','convert.ps1'),
 'remux_container.bat': ('remux','mkv','convert.ps1'),
 'add_metadata.bat': ('tags','','metadata.ps1'),
 'clear_metadata.bat': ('clear_tags','','metadata.ps1'),
 'del_attachments.bat': ('attachments','','metadata.ps1'),
 'remove_crc.bat': ('crc','','metadata.ps1'),
 'rename_tracks.bat': ('rename','','metadata.ps1'),
 'default_flags.bat': ('flags','','metadata.ps1'),
 'order_tracks.bat': ('tracks','','metadata.ps1'),
 'import_audio.bat': ('import','','video.ps1'),
 'encode_video.bat': ('encode','','video.ps1'),
 'remove_audio.bat': ('remove_audio','','video.ps1'),
}
# Avoid cmd delayed expansion and user-derived command strings. The ASCII bootstrap
# reads its own UTF-8 payload after a standalone marker, then exits before cmd sees it.
HEADER = r'''@echo off
setlocal DisableDelayedExpansion
set "DUB_BAT_SELF=%~f0"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -Command "$raw=[IO.File]::ReadAllText($env:DUB_BAT_SELF,[Text.Encoding]::UTF8); $payload=($raw -split '(?m)^# DUB-PAYLOAD\r?$',2)[1]; if(-not $payload){exit 1}; & ([scriptblock]::Create($payload))"
set "DUB_EXIT=%ERRORLEVEL%"
echo.
pause
exit /b %DUB_EXIT%
# DUB-PAYLOAD
'''
def generate():
 OUT.mkdir(exist_ok=True)
 common=(SRC/'common.ps1').read_text(encoding='utf-8')
 for name,(operation,mode,body) in OPERATIONS.items():
  text=HEADER+common+f"\n$operation = '{operation}'\n$defaultMode = '{mode}'\n"
  text+="\n$script:done=0; $script:skipped=0; $script:failed=0\ntry {\n"
  text+="    Write-Host ('DUB Workbench / ' + $operation + ' / ' + $root)\n"
  text+="    Write-Host 'Рабочая папка — каталог BAT. Результаты не перезаписываются.'\n"
  text+=(SRC/body).read_text(encoding='utf-8')
  text+="\n} catch { $script:failed++; Write-Host ('Ошибка: ' + $_) -ForegroundColor Red }\n"
  text+="Write-Host \"Готово: $script:done | Пропущено: $script:skipped | Ошибок: $script:failed\"\nif ($script:failed -gt 0) { exit 1 }; exit 0\n"
  (OUT/name).write_bytes(text.replace('\n','\r\n').encode('utf-8'))
if __name__=='__main__':generate()
