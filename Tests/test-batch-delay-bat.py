"""Run the generated batch delay BAT's actual PowerShell payload on zero-delay fixtures."""
from pathlib import Path
import tempfile, subprocess, os, shutil
root=Path(__file__).resolve().parents[1]
powershell=shutil.which("powershell.exe") or shutil.which("pwsh")
assert powershell,"Windows PowerShell required"
bat=root/"src/bat/batch_delay.bat"
payload=bat.read_text(encoding="utf8").split("# DUB-PAYLOAD\n",1)[1]
# Supply the normal interactive mode choice in a non-interactive test.
marker="$operation = 'batch_delay'"
assert payload.count(marker)==1
payload=payload.replace(marker,"function Choice { return 'lossless' }\n"+marker)
with tempfile.TemporaryDirectory(prefix="dub-batch-suffix-") as work:
    folder=Path(work)/"+0"
    folder.mkdir()
    for name in ("episode.ac3","episode-new.ac3","episode-new-new.ac3","other-NEW.ac3"):
        (folder/name).write_bytes(name.encode())
    # Existing parent output must be preserved, and parent files are never input.
    existing=Path(work)/"episode-new-new.ac3"
    existing.write_bytes(b"already prepared")
    unrelated=Path(work)/"unrelated-new.ac3"
    unrelated.write_bytes(b"unrelated")
    driver=Path(work)/"test.ps1"
    driver.write_text(payload,encoding="utf-8-sig")
    env=dict(os.environ,DUB_BAT_SELF=str(Path(work)/"batch_delay.bat"))
    for _ in range(2):
        subprocess.run([powershell,"-NoLogo","-NoProfile","-NonInteractive","-ExecutionPolicy","Bypass","-File",str(driver)],env=env,check=True)
        for name in ("episode.ac3","episode-new-new.ac3","other-NEW.ac3"):
            dest=Path(work)/(Path(name).stem+"-new.ac3")
            assert dest.read_bytes()==name.encode(),dest
        assert existing.read_bytes()==b"already prepared"
        assert not (Path(work)/"unrelated-new-new.ac3").exists()
        for name in ("episode.ac3","episode-new.ac3","episode-new-new.ac3","other-NEW.ac3"):
            assert (folder/name).read_bytes()==name.encode()
    print("PASS: generated BAT accepts suffixes, skips root files, preserves existing outputs")
