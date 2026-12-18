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

Open a 16-bit image, step through a microscope stack, or inspect a MATLAB array as an image, matrix or plot. IVA View runs locally without MATLAB, Python or a companion app.

**Available from source** · [Build on Windows x64](docs/BUILD.md) to try the viewer. There is no installer yet. Apple Silicon support is experimental. Native Mac testing is planned before binary releases.

## Array View

Open **MAT · NPY · NPZ · HDF5 · CSV · TSV** files without starting MATLAB or Python. Press **M** to browse variables, select an array and choose how to read it. Drag the lower-right corner to resize the workspace.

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

[Open the Orbit example](docs/examples/orbit-rgb.ome.tif) · 16-bit RGB · 320 × 320 · 7 depths × 6 time points

![Orbit in IVA View with depth, time, RGB balance and a histogram](docs/images/view.png)

1. Press **Tab** to pin **Display**. Move **Z** to focus on different strands and **T** to rotate the pattern. Adjust **RGB balance** without changing the source data.
2. Choose **Permute → XZ** and switch from **Pixels** to **Physical**. The synthetic voxel spacing is 0.25 × 0.25 × 5 µm, so one Z step appears 20 times taller than one X step. Use **Spacing** to enter missing values.
3. Hover at the right edge to reopen **Display**. Choose **Expand** for detailed controls on ordinary photos. Drag the lower grip to resize the panel. Click the mouse wheel to toggle fullscreen.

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

[Build and test guide](docs/BUILD.md) · [Third-party components](THIRD_PARTY.md) · [Lab website](https://iilab.io/)

**Settings → About → Check for updates** checks the latest public [release](https://github.com/kygwow/IVAView/releases) on request. There are no automatic checks, downloads or installations.

## Feedback and privacy

[Report a problem](https://github.com/kygwow/IVAView/issues/new/choose) with your OS, build and steps to reproduce it. Use a synthetic example if you can. Check screenshots and [local logs](docs/FORMATS.md#diagnostics-and-updates) for names, paths and unpublished data before sharing. The viewer does not upload reports automatically.

## License

IVA View is licensed under the [Apache License 2.0](LICENSE). [Third-party libraries and codecs](THIRD_PARTY.md) retain their respective licenses. The separate IVA Analysis app is outside this repository.
