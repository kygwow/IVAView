"""Deterministic numeric and malformed array fixtures. No user data."""
from pathlib import Path
import h5py
import numpy as np

out = Path(__file__).resolve().parents[1] / "target" / "mat-fixtures"
out.mkdir(parents=True, exist_ok=True)
a = np.arange(24).reshape(2, 3, 4) - 7
z = (a + 4j).astype("complex64")
np.save(out / "c.npy", a.astype(">i2"))
np.save(out / "f.npy", np.asfortranarray(a.astype("<f4")))
np.save(out / "scalar.npy", np.array(42.25))
np.save(out / "one.npy", np.arange(100, dtype=np.uint16))
np.savez_compressed(out / "multi.npz", phase=z, coordinates=a, exact=np.array([2**63+1, 2**63+2], dtype=np.uint64), ignored=np.array(["text"]))
np.savez(out / "plain.npz", a=a)
np.save(out / "object.npy", np.array([None], dtype=object))
(out / "bad.npy").write_bytes((out / "c.npy").read_bytes()[:-3])
(out / "values.csv").write_text('"a,b",b,c\n1,2,3\n4,,6\n', encoding="utf8")
(out / "values.tsv").write_text("1\t2\t3\n4\t5\t6\n", encoding="utf8")
(out / "ragged.csv").write_text("1,2\n3,4,5\n", encoding="utf8")
t = np.linspace(0, 6*np.pi, 260)
np.savetxt(out / "wave.csv", np.stack([np.sin(t)]).T, delimiter=",", header="signal", comments="")
with h5py.File(out / "nested.h5", "w") as f:
    f.attrs["title"] = "experiment"
    g = f.create_group("camera")
    g.attrs["NA"] = 0.25
    g["data"] = a
    g["data"].attrs["units"] = "counts"
    g["vector"] = np.arange(9)
    g["z"] = z
with h5py.File(out / "sparse.hdf5", "w") as f:
    d = f.create_dataset("stack", (256, 512, 4096), chunks=(128,128,1), dtype="f4")
    d[3, 7, 4095] = 14.5
