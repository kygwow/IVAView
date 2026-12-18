# /// script
# dependencies = ["numpy", "tifffile"]
# ///
"""Rebuild the synthetic RGB Z/T dataset with uv run tools/fixtures/rgb_zt.py."""
from pathlib import Path
import numpy as np
import tifffile as tf

# Three strands of point emitters on a slowly rotating torus knot.
# Emitters have a Gaussian axial profile and a faint out-of-focus halo.
N = 320
depths = np.arange(7)
times = np.arange(6)
rgb = np.zeros((len(times), len(depths), N, N, 3), np.float32)
a = np.linspace(0, 2*np.pi, 270, endpoint=False)
for t in times:
    for c, offset in enumerate([0, 2*np.pi/3, 4*np.pi/3]):
        phase = 3*a + 0.36*t
        angle = 2*a + 0.12*t
        r = 90 + 39*np.cos(phase) + 7*np.cos(17*a + offset)
        x = 159.5 + r*np.cos(angle)
        y = 159.5 + r*np.sin(angle)
        z = 3 + 2.85*np.sin(phase) + 0.32*np.sin(17*a + offset)
        intensity = (0.5 + 0.5*np.cos(5*a + offset - 0.3*t))**2
        for i in range(len(a)):
            v, u = int(y[i]), int(x[i])
            j, k = np.mgrid[v-18:v+19, u-18:u+19]
            d2 = (j-y[i])**2 + (k-x[i])**2
            axial = np.exp(-0.5*((depths-z[i])/1.12)**2)
            spot = np.exp(-d2/(2*(1.65 if i%6 else 3.1)**2))
            halo = np.exp(-d2/94)
            rgb[t, :, v-18:v+19, u-18:u+19, c] += (
                (0.19 + intensity[i]) * ((0.045+axial[:,None,None])*spot +
                (0.005+0.079*axial[:,None,None])*halo))
rgb[rgb<0.006] = 0
values = np.rint((1-np.exp(-1.55*rgb))*65535).astype(np.uint16)
path = Path(__file__).resolve().parents[2]/"docs/examples/orbit-rgb.ome.tif"
tf.imwrite(path, values, photometric="rgb", ome=True, compression="deflate",
           metadata={"axes":"TZYXS", "Name":"Orbit (synthetic)", "Channel":{"Name":["RGB"]},
                     # Synthetic sampling in micrometres for orthogonal views.
                     "PhysicalSizeX":0.25, "PhysicalSizeY":0.25, "PhysicalSizeZ":5.0,
                     "UUID":"urn:uuid:46227cb6-d136-45e6-989d-449fc2a779cd"})
with tf.TiffFile(path) as f:
    assert f.series[0].axes=="TZYXS" and len(f.pages)==42
    np.testing.assert_array_equal(f.asarray(),values)
    print(f.series[0], path.stat().st_size)
    print(f.ome_metadata[:950])
