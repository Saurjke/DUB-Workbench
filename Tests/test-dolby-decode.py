"""FFmpeg integration: test real Dolby decoder flags with synthetic test tones."""
import math, shutil, struct, subprocess, tempfile
from pathlib import Path
F = shutil.which("ffmpeg")
if not F:
    raise SystemExit("FFmpeg is required")
def ff(*args):
    return subprocess.check_output([F, "-hide_banner", "-loglevel", "error", "-nostdin", *map(str,args)])
def rms(p, index, level):
    data = ff(f"-drc_scale:{index}", "0", f"-target_level:{index}", level, "-i", p,
              "-map", f"0:{index}", "-c:a", "pcm_f32le", "-f", "f32le", "-")
    samples = [v for (v,) in struct.iter_unpack("<f",data)]
    return math.sqrt(sum(x*x for x in samples)/len(samples))
with tempfile.TemporaryDirectory() as d:
    d = Path(d)
    for codec in ("ac3", "eac3"):
        path = d / (codec + ".mka")
        # First stream is non-Dolby; the decoder options must target the second stream.
        ff("-f","lavfi","-i","sine=frequency=1000:duration=1:sample_rate=48000",
           "-map","0:a","-map","0:a","-c:a:0","flac","-c:a:1",codec,"-dialnorm:a:1","-27",path)
        native = rms(path,1,"0")
        attenuated = rms(path,1,"-31")
        difference = 20*math.log10(attenuated/native)
        assert abs(difference+4)<.05,(codec,difference)
        result = d / (codec+"-decoded.mka")
        ff("-drc_scale:1","0","-target_level:1","-31","-i",path,"-map","0:a","-c:a","flac",result)
        raw_before = ff("-i",path,"-map","0:0","-c:a","pcm_s16le","-f","s16le","-")
        raw_after = ff("-i",result,"-map","0:0","-c:a","pcm_s16le","-f","s16le","-")
        assert raw_before == raw_after, "Non-Dolby track changed"
        copied = d / (codec+"-copy.mka")
        ff("-i",path,"-map","0:a","-c","copy",copied)
        assert ff("-i",path,"-map","0:1","-c","copy","-f",codec,"-") == ff("-i",copied,"-map","0:1","-c","copy","-f",codec,"-")
        print(f"PASS {codec}: DialNorm -27 to target -31 = {difference:.3f} dB; other stream unchanged; copy byte-identical")
    neutral=d/"neutral.ac3"
    ff("-f","lavfi","-i","sine=frequency=1000:duration=1:sample_rate=48000","-c:a","ac3","-dialnorm","-31",neutral)
    assert abs(20*math.log10(rms(neutral,0,"-31")/rms(neutral,0,"0")))<.05
    print("PASS newly encoded AC3 with -31 DialNorm: zero metadata attenuation")
