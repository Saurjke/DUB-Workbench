"""Run the generated FPS BAT PowerShell payload on synthetic AC3 files.
Set DUB_EAC3TO to the encoder executable (or a test command shim).
The standard BAT launcher uses this same payload; no interactive cmd pause here.
"""
import json, os, shutil, subprocess, tempfile
from pathlib import Path
root=Path(__file__).resolve().parents[1]
ff=os.environ.get("DUB_FFMPEG") or shutil.which("ffmpeg")
probe=os.environ.get("DUB_FFPROBE") or shutil.which("ffprobe")
assert ff and probe and os.environ.get("DUB_EAC3TO"), "Set the installed tool paths"
ps=shutil.which("powershell.exe") or shutil.which("pwsh")
assert ps
for mode,layout,rate,target,fmt in [("source","5.1",384,384,"ac3"),("source","stereo",192,192,"auto"),("manual","5.1",384,448,"ac3"),("auto","5.1",384,640,"ac3")]:
    with tempfile.TemporaryDirectory() as work:
        d=Path(work)/"input"
        d.mkdir()
        source=d/"test.ac3"
        subprocess.run([ff,"-v","error","-f","lavfi","-i",f"anullsrc=r=48000:cl={layout}","-t","2","-c:a","ac3","-b:a",f"{rate}k",str(source)],check=True)
        before=source.read_bytes()
        bat=d/"change_fps.bat"; shutil.copyfile(root/"src/bat/change_fps.bat",bat)
        answers=["24","23.976",fmt,mode]+([str(target)] if mode=="manual" else [])+["n","y"]
        runner=d/"test.ps1"
        runner.write_text("$script:answers=@("+",".join("'"+a+"'" for a in answers)+")\n$script:answerIndex=0\nfunction Read-Host {param([string]$Prompt) if($script:answerIndex -ge $script:answers.Count){throw 'Unexpected prompt'}; $answer=$script:answers[$script:answerIndex]; $script:answerIndex++; return $answer}\n$raw=[IO.File]::ReadAllText($env:DUB_BAT_SELF,[Text.Encoding]::UTF8)\n$payload=($raw -split '(?m)^# DUB-PAYLOAD\\r?$',2)[1]\n& ([scriptblock]::Create($payload))\n",encoding="utf-8-sig")
        env=dict(os.environ,DUB_BAT_SELF=str(bat),DUB_FFMPEG=ff,DUB_FFPROBE=probe,DUB_FPS_TEST_RUNNER=str(runner))
        subprocess.run([ps,"-NoLogo","-NoProfile","-Command","& ([scriptblock]::Create([IO.File]::ReadAllText($env:DUB_FPS_TEST_RUNNER,[Text.Encoding]::UTF8)))"],env=env,check=True)
        result=d.parent/"test_fps.ac3"
        assert not (d/"test_fps.ac3").exists()
        info=json.loads(subprocess.check_output([probe,"-v","error","-show_entries","stream=bit_rate","-of","json",str(result)]))
        assert int(info["streams"][0]["bit_rate"])==target*1000,(mode,info)
        assert before==source.read_bytes()
print("PASS: generated FPS BAT source/manual/automatic bitrate, file protection")
