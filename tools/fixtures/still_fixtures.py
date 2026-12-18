"""Generate camera mosaic, merged Photoshop and HDR fixtures locally."""
from pathlib import Path
import struct

import numpy as np
import OpenEXR as exr
from psd_tools import PSDImage
from psd_tools.compression import compress
from psd_tools.constants import Compression
from psd_tools.api.layers import PixelLayer
from PIL import Image
import tifffile

dest = Path(__file__).resolve().parents[2] / "target" / "fixtures" / "stills"
dest.mkdir(exist_ok=True)
# Actual CFA mosaic with DNG tags. No JPEG thumbnail to fall back to.
y,x = np.indices((256,384))
sensor = ((x+2*y)*4 + 256).astype("<u2")
sensor[1::2,1::2] //= 2
tags = [
    (271, "s", 0, "IVA", False), (272, "s", 0, "Test sensor", False),
    (33421, "H", 2, (2,2), False), (33422, "B", 4, (0,1,1,2), False),
    (50706, "B", 4, (1,4,0,0), False), (50707, "B", 4, (1,1,0,0), False),
    (50708, "s", 0, "IVA Test Camera", False),
    (50714, "H", 1, 64, False), (50717, "I", 1, 4095, False),
    (50721, "2i", 9, tuple(n for v in np.eye(3).flatten() for n in (int(v),1)), False),
    (50728, "2I", 3, (1,1,1,1,1,1), False), (50778, "H", 1, 21, False),
]
tifffile.imwrite(dest/"sensor.dng",sensor,photometric=32803,extratags=tags,metadata=None)

psd = PSDImage.new("RGB",(64,48),color=(220,0,0))
PixelLayer.frompil(Image.new("RGB",(64,48),(220,0,0)),psd,name="base")
PixelLayer.frompil(Image.new("RGB",(16,12),(0,205,0)),psd,name="patch",left=12,top=8)
psd.save(dest/"layers.psd")

def write_psd(name, pixels, depth, mode, method):
    count,h,w = pixels.shape
    header=struct.pack(">4sH6xHIIHHIIIH",b"8BPS",1,count,h,w,depth,mode,0,0,0,method)
    (dest/name).write_bytes(header+compress(pixels.tobytes(),Compression(method),w,h*count,depth))

gray = np.arange(48*64).reshape(1,48,64)
for method in range(4):
    write_psd(f"gray{method}.psd",gray.astype(">u2"),16,1,method)
write_psd("float.psd",((gray-100)/8).astype(">f4"),32,1,3)
write_psd("cyan.psd",np.broadcast_to(np.array([0,255,255,255],np.uint8)[:,None,None],(4,48,64)),8,4,1)

for name, dtype in (("half",np.float16),("float",np.float32)):
    rgb = np.empty((48,64,3),dtype)
    rgb[:] = [-0.125,0.25,4.5]
    rgb[0,0,2] = 10.25
    exr.File({"compression":exr.ZIP_COMPRESSION},{"RGB":rgb}).write(str(dest/f"{name}.exr"))
rgba=np.zeros((48,64,4),np.float32)
rgba[:]=[.25,.125,0,.5]
exr.File({},{"RGBA":rgba}).write(str(dest/"alpha.exr"))
exr.File({},{"Z":(gray[0]/2).astype(np.float32)}).write(str(dest/"depth.exr"))
for ext in ("dng","psd","exr"):
    (dest/f"bad.{ext}").write_bytes(b"truncated")
