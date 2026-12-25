<p align="center"><img src="src/icon.png" width="64" alt="IVA View"></p>
<h1 align="center">IVA View</h1>
<p align="center"><strong>A fast image viewer for everyday photos, microscopy stacks and multidimensional arrays</strong></p>
<p align="center">
  <a href="https://github.com/kygwow/IVAView/releases">Download</a> ·
  <a href="#image-view">Image View</a> ·
  <a href="#scientific-images">Scientific Images</a> ·
  <a href="#array-view">Array View</a> ·
  <a href="docs/GUIDE.ko.md">User guide (한국어)</a> ·
  <a href="docs/FORMATS.md">Formats</a> ·
  <a href="#build">Build</a> ·
  <a href="README.ko.md">한국어</a>
</p>

## Image View

**Windows file associations** — Right-click → **Settings… → File types**. Register extensions, then use **Windows defaults…** to choose IVA View as the default app.

Open a photo and use **← / →** to flip through the folder. Scroll to zoom in on a detail or click the mouse wheel to go fullscreen. Move the pointer to an edge to bring up controls without shifting the image.

<p align="center"><img src="docs/images/photo.png" width="360" alt="Landscape photo with the compact Display panel"></p>

- **Left edge** · Pick a folder and press **Ctrl+G** to browse its thumbnail grid.
- **Bottom edge** · Scan the filmstrip and jump to another photo in the folder.
- **Right edge** · Switch between native size and fit in **Display**. Press **Tab** to pin the panel or choose **Expand** for brightness and color controls.

Browse JPEG, PNG, BMP, GIF, WebP and other formats, including images inside ZIP archives. On Windows, extended codecs for camera RAW, PSD and EXR load only when needed.

## Scientific Images

If a 16-bit or floating-point TIFF looks dark, press **A** to set the display range automatically. Use the histogram in **Display** to narrow the range between **Low** and **High** and reveal subtle differences. Click a pixel to read its original value at any contrast setting.

<p align="center"><img src="docs/images/view.png" width="360" alt="Depth, time, RGB balance and histogram for a microscopy stack"></p>

Scroll through **OME-TIFF and ImageJ stacks** or press **Space** to play. When axis metadata is available, select depth **Z**, channel **C** and time **T** independently. Adjust RGB balance for color images or combine separate OME-TIFF fluorescence channels with individual colors and intensity ranges.

Choose **Permute** for XY, XZ or YZ sections. **Pixels** draws square samples. **Physical** uses the recorded spacing between pixels and planes to show both axes at the same physical scale. Enter missing X, Y and Z intervals in micrometres under **Spacing**.

## Array View

Open **MAT, NPY, NPZ, HDF5, CSV and TSV** files without running MATLAB or Python. Press **M** to browse variables. Find a feature in an image, check its values in the same plane as a matrix, or plot selected rows and columns.

| Image | Matrix | Line | Scatter |
| --- | --- | --- | --- |
| <img src="docs/images/array-image.png" width="164" alt="Slice with color scale"> | <img src="docs/images/array-matrix.png" width="164" alt="Numeric cells"> | <img src="docs/images/array-line.png" width="164" alt="Line plot"> | <img src="docs/images/array-scatter.png" width="164" alt="Scatter plot"> |

In **Matrix**, drag across cells or click a row or column header and press **Ctrl+C** to copy the values. Expand nested MATLAB structs and cells, or switch between amplitude, phase, real and imaginary components of complex arrays. MAT v7.3 and HDF5 readers load the selected plane on demand.

We plan to release **IVA Analysis** separately for image analysis. IVA View runs independently.

<details>
<summary>Quick edits and settings</summary>

Right-click and choose **Edit & save PNG…** to crop, rotate, resize or adjust brightness and contrast. Save the current plane as an 8-bit-per-channel PNG. Press **Ctrl+,** for themes, input mappings, Windows file associations and TIFF thumbnails.

</details>

## Build

<details>
<summary>Build instructions for Windows and macOS</summary>

On Windows x64, install stable Rust (MSVC), Visual Studio Desktop development with C++, the Windows SDK, CMake, Ninja and PowerShell 7.

```powershell
git clone https://github.com/kygwow/IVAView.git
Set-Location IVAView
./build.ps1
./IVAView.exe
```

The first build downloads and verifies external codec archives. Keep `Codecs/` and `IVAThumb.dll` beside the executable. The optional **IVA Analysis** command works only with a separately installed companion.

For Apple Silicon, run `bash build.sh`. For Linux x86-64, run `bash packaging/linux.sh`. Both builds are experimental. See the [Linux requirements](docs/BUILD.md#linux-x86-64) before building.

[Build and test guide](docs/BUILD.md) · [Third-party components](THIRD_PARTY.md) · [Lab website](https://iilab.io/)

</details>

## Feedback and privacy

[Code signing policy](CODE_SIGNING.md) · [Privacy policy](PRIVACY.md) · [Downloads](https://github.com/kygwow/IVAView/releases) · [Uninstall](docs/FORMATS.md#uninstall)

[Report a problem](https://github.com/kygwow/IVAView/issues/new/choose) with your OS, build and steps to reproduce it. Check screenshots and [local logs](docs/FORMATS.md#diagnostics-and-updates) for names, paths and unpublished data before sharing. The viewer does not upload reports automatically.

## License

IVA View is licensed under the [Apache License 2.0](LICENSE). [Third-party libraries and codecs](THIRD_PARTY.md) retain their respective licenses.

[IVA Design 0.2 · A+ Satin](DESIGN.md)
