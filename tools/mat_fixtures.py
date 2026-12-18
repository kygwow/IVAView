"""Optional SciPy test files for the Rust MAT reader. No dependency at runtime."""
from pathlib import Path
import numpy as np
from scipy.io import savemat

out = Path(__file__).resolve().parents[1] / "target" / "mat-fixtures"
out.mkdir(exist_ok=True, parents=True)
base = np.arange(120).reshape((2, 3, 4, 5), order="F")
data = {kind: base.astype(kind) for kind in (
    "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64",
    "float32", "float64")}
data["nested"] = {"a": {"b": {"image": np.array([[-2.25, 1, 4.5], [3, 7, 9]])}}}
data["cells"] = np.array([[{"nested": -2}, "Hello"]], dtype=object)
data["logical"] = base > 60
data["exact"] = np.array([[2**63 + 1, 2**63 + 2]], dtype="uint64")
data["signal"] = np.array([[-1.1, np.nan], [3.125, 10]], dtype="float32")
data["records"] = np.array([(base,), (base+1,)], dtype=[("array", object)])
for compressed in (True, False):
    savemat(out / f"array-{int(compressed)}.mat", data, do_compression=compressed)
savemat(out / "metadata.mat", {"name": "sample", "settings": {"offset": -1.25}})
(out / "bad.mat").write_bytes((out / "array-0.mat").read_bytes()[:152])
(out / "hdf.mat").write_bytes(b"MATLAB 7.3 MAT-file".ljust(128, b" "))
