<p align="center"><img src="src/icon.png" width="88" alt="IVA View"></p>
<h1 align="center">IVA View</h1>
<p align="center"><strong>A standalone desktop viewer for scientific images and multidimensional arrays</strong></p>
<p align="center">
  <a href="#array-view">Array View</a> ·
  <a href="#image-view">Image View</a> ·
  <a href="LICENSE">Apache 2.0</a> ·
  <a href="#build">Build</a> ·
  <a href="docs/FORMATS.md">Formats</a> ·
  <a href="README.ko.md">한국어</a>
</p>

**Find a pattern in an array, then check the numbers behind it.** Drop a file into IVA View to explore slices, inspect values or plot a signal. No MATLAB, Python or companion app is required to run the viewer.

**Pre-release testing** · Source builds have been tested on Windows x64. Downloadable packages are planned after we verify Finder integration, Metal rendering and DMG installation on Apple Silicon.

## Array View

Open **MAT · NPY · NPZ · HDF5 · CSV · TSV** files without starting MATLAB or Python. Press **M** to browse variables, select an array and choose how to read it.

| Image · Explore a slice in color | Matrix · Read the same slice as numbers |
| --- | --- |
| ![First slice of a synthetic spiral with a color scale](docs/images/array-image.png) | ![Original integer values from the same intensity slice](docs/images/array-matrix.png) |
| **Line · Follow a signal across one row** | **Scatter · Map pairs of coordinates** |
| ![Normalized intensity profile across the first slice](docs/images/array-line.png) | ![121 pairs of X and Y coordinates from a two-row array](docs/images/array-scatter.png) |

**Try the synthetic examples** · [spiral.mat](docs/examples/spiral.mat) · [profile.csv](docs/examples/profile.csv)

1. Open `spiral.mat` and select `intensity`. Step through the 192 × 192 × 5 array in **Image**, then switch to **Matrix** to copy a row, column or rectangular selection.
2. Open `profile.csv` in **Line** to see a normalized row from the first slice. Back in the MAT file, select `na_design` and choose **Scatter** to use its two rows as X and Y.

Browse nested MATLAB structs and cells, permute axes or switch between amplitude, phase, real and imaginary components. For large MAT v7.3 and HDF5 datasets, View reads the selected slice on demand. [Formats and limits](docs/FORMATS.md)

## Image View

**[Try the RGB + Z + T stack](docs/examples/orbit-rgb.ome.tif)** · 320 × 320 · 16 bits per color · 7 depths × 6 time points. The synthetic Orbit example opens in color. Press **Tab** and move **Z** to focus on different strands. Hold Z fixed and move **T** to see the pattern rotate. The wheel steps through all 42 planes. Choose **Display → Permute** for XZ or YZ sections at the same time point. Compare **Pixels** and **Physical** in XZ using the synthetic spacing of 0.25 × 0.25 × 5 µm. Edit the values under **Spacing**. Click the wheel to toggle fullscreen.

![IVA View displaying a synthetic three-channel OME-TIFF with additive color and a histogram](docs/images/view.png)

*Three channels of a synthetic OME-TIFF in IVA View. Toggle a channel or change its display range without rewriting the source pixels.*

Hover at the right edge to open **Display**. Press **Tab** to pin or unpin it. Scientific stacks and arrays open with detailed controls. For an ordinary RGB photo, choose **Expand** for RGB balance, histogram, range and metadata. Drag the right edge, bottom edge or corner of **Array Workspace** to resize it. Panels float over the image so the point you are inspecting stays in place.

| Task | Default controls |
| --- | --- |
| Browse folders | Move to the left edge. Select **Grid ›** to browse thumbnails beside the tree. Press **Ctrl+G** to toggle the grid. Move with the arrow keys and open with **Enter** or a double-click. Use **Favorites → + Current** to bookmark the folder and **Edit** to rename, reorder or remove shortcuts. |
| Navigate files and stacks | Use **← / →** to change files. Move to the bottom edge or press **T** for thumbnails. Layered thumbnails mark stacks. Scroll through planes or press **Space** to play. |
| Inspect 16-bit and floating-point TIFFs | Press **A** for automatic contrast and click a pixel to read its value. Press **1** for native scale or **F** to fit. |
| Explore OME-TIFF and ImageJ stacks | Step through planes. For compatible OME-TIFFs, navigate Z, C and T and combine channels with individual colors and display ranges. |
| Browse a ZIP | Drop the archive or open it with **Ctrl+O**. Pick an image in the top bar or use **← / →**. Only the selected member is extracted to a temporary file. |
| Preview camera RAW | On Windows, thumbnails use embedded previews when available. The main view shows the image developed with LibRaw. |

**Windows Explorer previews** work independently of default app selection. Enable **Settings → General → Auto contrast for TIFF thumbnails** for contrast-adjusted 16-bit previews and layered thumbnails for TIFFs that Windows recognizes as multi-page. To set a default viewer, register formats in **Settings → File types**, then choose the app in Windows.

### Save the current plane as PNG

Right-click **Edit & save PNG…**. Drag on the preview to crop, rotate in 90° steps, resize or adjust brightness and contrast. **Save PNG copy…** writes a new 8-bit-per-channel PNG with the current display range, color map and transparency. The copy omits original numeric precision, other planes and scientific metadata.

![Crop, resize and tone controls on a synthetic 16-bit test image](docs/images/edit.png)

Right-click to choose a resampling kernel or transparency background. Press **Ctrl+,** for theme and input settings. Extended codecs and array modules load on demand. [Controls, formats and limits](docs/FORMATS.md)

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

**Settings → About → Check for updates** checks the latest public [release](https://github.com/kygwow/IVAView/releases) on request. There are no automatic checks, downloads or installations.

## License

IVA View is licensed under the [Apache License 2.0](LICENSE). [Third-party libraries and codecs](THIRD_PARTY.md) retain their respective licenses. The separate IVA Analysis app is outside this repository.
