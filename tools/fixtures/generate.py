# /// script
# requires-python = ">=3.13,<3.14"
# dependencies = ["scipy", "h5py", "hdf5storage", "numpy", "tifffile", "pillow", "imagecodecs", "pillow-heif", "OpenEXR", "psd-tools"]
# ///
"""Run with uv run --script generate.py. These dependencies are test-only."""
from pathlib import Path
from runpy import run_path

for name in ("fixtures", "science_fixtures", "codec_fixtures", "still_fixtures"):
    run_path(str(Path(__file__).with_name(name + ".py")))

for name in ("mat_fixtures", "mat73_fixtures", "array_fixtures"):
    run_path(str(Path(__file__).resolve().parents[1] / (name + ".py")))
