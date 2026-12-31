"""FFmpeg CLI smoke tests for the actual media commands used by the BAT payloads.
This is not execution of Windows PowerShell or verification of eac3to/QAAC/NVENC.
"""
from pathlib import Path
import tempfile, subprocess, json, shutil
F=shutil.which("ffmpeg"); P=shutil.which("ffprobe")
if not F or not P: raise SystemExit("FFmpeg/FFprobe are required for this smoke test")
def ff(*args): subprocess.run([F,"-hide_banner","-nostdin","-n","-xerror","-v","error",*map(str,args)],check=True)
def probe(path):
 return json.loads(subprocess.check_output([P,"-v","error","-show_streams","-of","json",str(path)]))["streams"]
with tempfile.TemporaryDirectory() as work:
 d=Path(work); original=d/"source ! +.mkv"
 ff("-f","lavfi","-i","color=size=64x64:rate=25:duration=2","-f","lavfi","-i","sine=frequency=440:sample_rate=48000:duration=2","-c:v","libx264","-c:a","aac",original)
 source=original.read_bytes()
 clean=d/"video.mkv";ff("-i",original,"-map","0","-map","-0:a?","-c","copy",clean)
 assert [s["codec_type"] for s in probe(clean)]==["video"]
 crc=d/"crc.mkv";ff("-i",original,"-map","0","-c","copy","-f","matroska","-write_crc32","0",crc);assert len(probe(crc))==2
 mp4=d/"remux.mp4";ff("-i",original,"-map","0:v?","-map","0:a?","-c","copy","-movflags","+faststart",mp4);assert len(probe(mp4))==2
 for codec,rate in [("aac","200k"),("ac3","192k")]:
  out=d/f"encoded.{codec}";ff("-i",original,"-map","0:a:0","-vn","-sn","-dn","-c:a",codec,"-b:a",rate,out);assert probe(out)[0]["codec_name"]==codec
 for sign,flt in [("plus","adelay=500:all=1"),("minus","atrim=start=0.500,asetpts=PTS-STARTPTS")]:
  out=d/f"{sign}.aac";ff("-i",original,"-map","0:a:0","-vn","-sn","-dn","-af",flt,"-c:a","aac","-b:a","200k",out);assert out.stat().st_size>0
 pcm=d/"input.w64";ff("-i",original,"-map","0:a:0","-vn","-sn","-dn","-c:a","pcm_s24le","-f","w64",pcm);assert probe(pcm)[0]["codec_name"]=="pcm_s24le"
 assert original.read_bytes()==source
 print("PASS: FFmpeg CLI smoke: remove audio, CRC, MP4 remux, AAC/AC3, signed delay, W64 PCM; source unchanged")
