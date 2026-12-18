<p align="center"><img src="src/icon.png" width="88" alt="IVA View"></p>
<h1 align="center">IVA View</h1>
<p align="center"><strong>A standalone desktop viewer for scientific images and multidimensional arrays</strong></p>
<p align="center">
  <a href="#array-view">Array View</a> ·
  <a href="#image-view">Image View</a> ·
  <a href="#build">Build</a> ·
  <a href="docs/FORMATS.md">Formats</a> ·
  <a href="README.ko.md">한국어</a>
</p>

**Find a pattern in an array, then check the numbers behind it.** Drop a file into IVA View to explore slices, inspect values or plot a signal. No MATLAB, Python or companion app is required to run the viewer.

Windows x64 is the primary build target. Apple Silicon support is experimental. See the [license](LICENSE) before use.

## Array View

Open **MAT · NPY · NPZ · HDF5 · CSV · TSV** files without starting MATLAB or Python. Press **M** to browse variables, select an array and choose how to read it.

| Image · Explore a slice in color | Matrix · Read the same slice as numbers |
| --- | --- |
| ![First slice of a synthetic spiral with a color scale](docs/images/array-image.png) | ![Original integer values from the same intensity slice](docs/images/array-matrix.png) |
| **Line · Follow a signal across one row** | **Scatter · Map pairs of coordinates** |
| ![Normalized intensity profile across the first slice](docs/images/array-line.png) | ![121 pairs of X and Y coordinates from a two-row array](docs/images/array-scatter.png) |

**Try the synthetic examples** · [spiral.mat](https://github.com/kygwow/IVAView/raw/refs/heads/main/docs/examples/spiral.mat) · [profile.csv](https://github.com/kygwow/IVAView/raw/refs/heads/main/docs/examples/profile.csv)

1. Open `spiral.mat` and select `intensity`. Step through the 192 × 192 × 5 array in **Image**, then switch to **Matrix** to copy a row, column or rectangular selection.
2. Open `profile.csv` in **Line** to see a normalized row from the first slice. Back in the MAT file, select `na_design` and choose **Scatter** to use its two rows as X and Y.

Browse nested MATLAB structs and cells, permute axes or switch between amplitude, phase, real and imaginary components. For large MAT v7.3 and HDF5 datasets, View reads the selected slice on demand. [Formats and limits](docs/FORMATS.md)

## Image View

![IVA View displaying a synthetic three-channel OME-TIFF with additive color and a histogram](docs/images/view.png)

*Three channels of a synthetic OME-TIFF in IVA View. Toggle a channel or change its display range without rewriting the source pixels.*

Open an image from your file manager. Press **Tab** for the histogram, display range and metadata. Move to the left edge to browse folders or the bottom edge to see neighboring files. Panels float over the image so the feature you were looking at stays in place.

Open a ZIP with **Ctrl+O** or drop it on the viewer. Select a member in the ZIP bar, or use the usual previous/next file controls. Right-click **Edit & save PNG…** to crop, rotate, adjust brightness and contrast, and resize the displayed frame. Save a new 8-bit PNG copy.

| When you have… | Try this |
| --- | --- |
| A dim 16-bit or floating-point TIFF | Adjust the visible intensity range and inspect individual pixel values. |
| An OME-TIFF or ImageJ stack | Step through planes. For compatible OME stacks, navigate Z, C and T and combine color channels. |

Right-click for display and resampling options. Press **A** for automatic contrast, **1** for native pixels or **F** to fit. Optional codecs load when their formats are opened. [Controls and data formats](docs/FORMATS.md)

## Build

On Windows x64, install stable Rust (MSVC), Visual Studio Desktop development with C++, the Windows SDK, CMake, Ninja and PowerShell 7.

```powershell
git clone https://github.com/kygwow/IVAView.git
Set-Location IVAView
./build.ps1
./IVAView.exe
```

The first build downloads and verifies external codec archives. Keep `Codecs/` and `IVAThumb.dll` beside the executable. The optional **IVA Analysis** command works only with a separately installed companion.

On Apple Silicon, use `bash build.sh`. Native testing of Finder integration, Metal rendering and DMG packaging is pending.

[Build and test guide](docs/BUILD.md) · [Third-party components](THIRD_PARTY.md) · [Report a bug](https://github.com/kygwow/IVAView/issues) · [Lab website](https://iilab.io/)

Use **Settings → About → Check for updates** or visit [Releases](https://github.com/kygwow/IVAView/releases) for updates. If no package is listed, build from source as shown above. IVA View does not automatically download updates.
