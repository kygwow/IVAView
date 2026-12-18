"""Generate deterministic test images only in the build directory."""
from pathlib import Path

import imagecodecs
import numpy as np
import tifffile
from PIL import Image

folder = Path(__file__).resolve().parents[2] / "target" / "fixtures" / "검증 샘플"
folder.mkdir(parents=True, exist_ok=True)
y, x = np.mgrid[:512, :768]
plane = (x * 60 + y * 10).astype("uint16")
stack = np.stack([plane, plane + 100, plane + 200])
for index, codec in enumerate([None, "lzw", "deflate", "packbits"]):
    tifffile.imwrite(
        folder / f"{index} stack.tif", stack, photometric="minisblack",
        compression=codec, bigtiff=index == 2, rowsperstrip=16,
    )
tifffile.imwrite(folder / "4 tiled.tif", plane, tile=(64, 64), compression="deflate")
(folder / "5 gray.png").write_bytes(imagecodecs.png_encode(plane))
tifffile.imwrite(folder / "6 rgb.tif", np.stack([plane, plane // 2, plane // 4], -1), photometric="rgb")
tifffile.imwrite(folder / "7 ome.ome.tif", stack, metadata={"axes": "ZYX"}, photometric="minisblack")
tifffile.imwrite(folder.parent / "sensor.tif", np.tile(plane, (8, 8))[:3648, :5472])

photos = folder.parent / "photos"
photos.mkdir(exist_ok=True)
Image.fromarray(plane).save(folder.parent / "speed.png")
tifffile.imwrite(folder.parent / "contrast.tif", 30000 + (plane // 100))
photo = Image.new("RGB", (320, 192), (40, 128, 201))
for extension in ("png", "bmp", "gif"):
    photo.save(photos / f"rgb.{extension}")
exif = Image.Exif()
exif[274] = 6
exif[272] = "IVA Test"
exif[306] = "2026:12:16 12:30:00"
photo.save(photos / "rotated.jpg", exif=exif)
