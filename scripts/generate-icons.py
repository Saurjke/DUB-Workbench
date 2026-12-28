"""Render the DUB brand mark into anti-aliased, DPI-specific Windows icon frames."""
from pathlib import Path
from io import BytesIO
from struct import pack
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1] / "src-tauri" / "icons"
SIZES = (16,20,24,32,40,48,64,96,128,256)
def render(size):
    scale=12
    n=size*scale
    # Work on an oversampled transparent canvas. The rounded audio glyph stays legible at 16px.
    img=Image.new("RGBA",(n,n),(0,0,0,0))
    draw=ImageDraw.Draw(img)
    def coords(*v):return tuple(round(x*n) for x in v)
    draw.rounded_rectangle(coords(.035,.035,.965,.965),radius=round(.205*n),fill="#55d2b4")
    for x,h in zip((.25,.375,.5,.625,.75),(.23,.44,.65,.39,.20)):
        w=.071 if size>=24 else .078
        draw.rounded_rectangle(coords(x-w/2,.5-h/2,x+w/2,.5+h/2),radius=round(w*n/2),fill="#123b34")
    return img.resize((size,size),Image.Resampling.LANCZOS)

def png_bytes(img):
    buf=BytesIO();img.save(buf,format="PNG",optimize=True);return buf.getvalue()
frames=[(size,png_bytes(render(size))) for size in SIZES]
header=pack("<HHH",0,1,len(frames))
offset=len(header)+16*len(frames)
directory=[]
for size,data in frames:
    directory.append(pack("<BBBBHHII",size%256,size%256,0,0,1,32,len(data),offset))
    offset+=len(data)
(ROOT/"icon.ico").write_bytes(header+b"".join(directory)+b"".join(data for _,data in frames))
(ROOT/"icon.png").write_bytes(frames[-1][1])
