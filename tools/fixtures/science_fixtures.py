"""Deterministic scientific TIFF fixtures, separate from viewer navigation fixtures."""
from pathlib import Path

import numpy as np
import tifffile as tf

root = Path(__file__).resolve().parents[2] / "target" / "fixtures" / "science"
root.mkdir(exist_ok=True)
t, z, c, y, x = np.indices((2, 3, 2, 32, 48))
a = (10000*t + 1000*z + 100*c + y + x).astype('uint16')
channels = dict(Name=["DNA", "GFP"], Color=[-16776961, 16711935])
for axes in ("TZCYX", "TCZYX", "CZTYX"):
    data = a.transpose(["TZCYX".index(axis) for axis in axes])
    tf.imwrite(root / f"{axes}.ome.tif", data, ome=True, photometric="minisblack",
               metadata=dict(axes=axes, Channel=channels), compression="deflate")

xml = """<OME xmlns="http://www.openmicroscopy.org/Schemas/OME/2016-06">
<Image ID="Image:0"><Pixels ID="Pixels:0" DimensionOrder="XYCTZ"
 SizeX="48" SizeY="32" SizeZ="1" SizeC="2" SizeT="2" Type="uint16">
<Channel ID="Channel:0" Name="R"/><Channel ID="Channel:1" Name="G"/>
<TiffData IFD="2" FirstT="0" PlaneCount="2"/>
<TiffData IFD="0" FirstT="1" PlaneCount="2"/>
</Pixels></Image></OME>"""
tf.imwrite(root/"explicit.ome.tif", a[::-1,0].copy().reshape(4,32,48), description=xml,
           photometric="minisblack", metadata=None)
for flat in [False, True]:
    tf.imwrite(root/f"ij{int(flat)}.tif", a, imagej=True, truncate=flat,
               metadata={"axes":"TZCYX"}, byteorder=">" if flat else "<")
floats = a.astype("float32")/8 - 1.25
floats[...,0,0:3] = [np.nan, np.inf, -np.inf]
tf.imwrite(root/"float.ome.tif", floats, ome=True, photometric="minisblack",
           metadata=dict(axes="TZCYX", Channel=channels), tile=(16,16), compression="deflate", predictor=3)
tf.imwrite(root/"float-ij.tif", floats, imagej=True, truncate=True, metadata={"axes":"TZCYX"})
tf.imwrite(root/"float.tif", floats[0,0,0], byteorder=">", rowsperstrip=8)
tf.imwrite(root/"nan.tif", np.full((32,48),np.nan,dtype="float32"))
plane = np.arange(1024*1024, dtype="uint16").reshape(1024,1024)
sample = np.stack([plane + offset for offset in range(9)]).reshape(3,3,1024,1024)
tf.imwrite(root/"speed.ome.tif", sample, ome=True, photometric="minisblack",
           metadata={"axes":"ZCYX","Channel":{"Color":[-16776961,16711935,65535]}})
for path in sorted(root.glob("*.tif")):
    with tf.TiffFile(path) as f:
        print(path.name,len(f.pages),f.series[0].axes,f.series[0].shape)
