"""Small, deterministic images for exercising the optional codecs on Windows."""
from pathlib import Path

import imagecodecs
import numpy as np
import pillow_heif
from PIL import Image

folder = Path(__file__).resolve().parents[2] / "target" / "fixtures" / "codec-tests"
folder.mkdir(exist_ok=True)
pillow_heif.register_heif_opener()
base = Image.new("RGBA", (64, 48), (255, 0, 0, 255))
patch = base.copy()
patch.paste((0, 255, 0, 255), (8, 8, 24, 24))
last = patch.copy()
last.paste((0, 0, 255, 255), (36, 10, 48, 32))
for ext in ("gif", "webp", "png", "apng"):
    base.save(folder / ("anim." + ext), format="PNG" if ext=="apng" else ext,
              save_all=True, append_images=[patch,last], duration=[80,240,120],
              loop=2, lossless=True)
alpha = base.copy()
alpha.paste((0, 0, 255, 0), (0, 0, 32, 48))
alpha.putpixel((40, 12), (255, 0, 0, 128))
for ext in ("webp","png"):
    alpha.save(folder / ("alpha." + ext), lossless=True)
base.convert("RGB").save(folder / "red.heic", format="HEIF", quality=95)
base.convert("RGB").save(folder / "red.avif", quality=95)
(folder / "red.jxl").write_bytes(imagecodecs.jpegxl_encode(np.asarray(base.convert("RGB")),lossless=True))
(folder / "alpha.svg").write_text('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 48"><path fill="red" d="M32 0H64V48H32Z"/></svg>')
# Third frame must see the canvas before the second one (restore previous).
for ext in ("gif","png"):
    redo = base.copy()
    redo.paste((0, 0, 255, 255), (36,10,48,32))
    base.save(folder/("restore."+ext), save_all=True, append_images=[patch,redo],
              duration=[80,240,120],loop=0,disposal=[1,3,1] if ext=="gif" else [0,2,0])
