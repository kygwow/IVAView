"""Exercise the packaged ImageIO ABI without requiring a display or Python packages."""
import ctypes as c
from pathlib import Path
import sys

library = c.CDLL(sys.argv[1])
sample = Path(__file__).resolve().parents[1] / "src" / "icon.png"
pixels = None


@c.CFUNCTYPE(c.c_void_p, c.c_void_p, c.c_uint32, c.c_uint32)
def allocate(_, width, height):
    global pixels
    pixels = (c.c_uint16 * (width * height * 4))()
    return c.addressof(pixels)


read = library.iva_imageio
read.argtypes = [c.c_char_p, c.c_void_p, type(allocate)]
read.restype = c.c_int
if read(bytes(sample), None, allocate) != 1 or not pixels or not any(pixels[3::4]):
    raise SystemExit("ImageIO returned no visible pixels")
if read(bytes(sample.with_suffix(".missing")), None, allocate):
    raise SystemExit("Unexpected ImageIO success for a missing path")
print("ImageIO smoke test OK")

for stem in ("arrays", "mat73"):
    module = c.CDLL(str(Path(sys.argv[1]).with_name(f"libiva_{stem}.dylib")))
    for symbol in ("iva_array_open_v1", "iva_array_read_v1", "iva_array_free_v1"):
        getattr(module, symbol)
    print(f"{stem} ABI OK")
