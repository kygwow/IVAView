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

**IVA View** opens 16-bit images, microscopy stacks and multidimensional arrays in one desktop window. Drop a file into the viewer to explore it locally. No MATLAB or Python installation is required.

Click a spot in an image to read its pixel value. With an array open, switch between an image and a table of the same plane, or plot selected rows and columns.

You can [build IVA View from source on Windows x64](#build). Downloadable packages are planned after testing on Apple Silicon hardware.

## Array View

**MAT · NPY · NPZ · HDF5 · CSV · TSV**

The **Array Workspace** lists each variable's name, value, dimensions and data type. Expand MATLAB structs and cells to find nested arrays. Press **M** to hide or reopen the workspace.

| **Image** · See how values vary across a plane | **Matrix** · Compare values in the same plane |
| --- | --- |
| ![Array plane with a color scale](docs/images/array-image.png) | ![Numeric matrix with row and column headers](docs/images/array-matrix.png) |
| **Line** · Follow a signal along a row or column | **Scatter** · Explore the relationship between two variables |
| ![Values plotted against their index](docs/images/array-line.png) | ![Scatter plot with two rows assigned to X and Y](docs/images/array-scatter.png) |

In **Matrix**, drag across cells or click a row or column header. Press **Ctrl+C** to copy the selection into a spreadsheet. Planes with eight or fewer rows or columns open in Matrix by default. You can change the threshold or disable automatic switching in **Settings → Arrays**.

Use **Permute** to choose the horizontal and vertical dimensions, then step through the remaining dimensions. For complex arrays, switch between amplitude, phase, real and imaginary components. The MAT v7.3 and HDF5 readers load the selected plane on demand.

## Image View

Browse everyday photos, 16-bit and floating-point TIFFs, OME-TIFFs and ImageJ stacks. The controls appear over the image when you need them, keeping the image in place.

![Display panel with depth, time, RGB balance and histogram controls](docs/images/view.png)

### Adjust brightness and color

Move the pointer to the right edge to open **Display**. Press **Tab** to pin or unpin the panel. Scientific stacks open with detailed controls. For ordinary photos, choose **Expand**.

If a 16-bit image looks too dark or too bright, press **A** to set the display range automatically. Use the histogram to adjust **Low** and **High** for the intensity range you want to inspect. Changing the display range preserves the original pixel values.

**RGB balance** adjusts the contribution of red, green and blue to the displayed image. For OME-TIFFs with separate fluorescence channels, use **Composite channels** to assign each channel a color and intensity range and view them together.

### Explore depth and time

When the stack provides axis information, select depth **Z**, channel **C** and time **T** independently. To follow changes over time at a particular depth, hold Z fixed and move T.

Choose **Permute** for XY, XZ or YZ sections and their transposed orientations. **Pixels** draws every sample as a square. **Physical** uses the recorded spacing between pixels and planes to put both axes on the same physical scale. If spacing is missing, enter X, Y and Z intervals in micrometres under **Spacing**. Manual values apply only while that file is open.

## Browse files and control the view

| Task | Default controls |
| --- | --- |
| Browse folders | Move to the left edge for the folder tree. Choose **Grid ›** or press **Ctrl+G** to show thumbnails beside it. |
| Switch files | Use **← / →** to change files. Move to the bottom edge or press **T** for thumbnails. Layered thumbnails identify stacks. |
| Navigate a stack | Scroll through planes or press **Space** to play or pause. |
| Zoom and fullscreen | Use **Ctrl+wheel** to zoom, **1** for native scale and **F** to fit. Click the mouse wheel to toggle fullscreen. |
| Manage favorites | Choose **Favorites → + Current** to add a folder. Use **Edit** to rename, reorder or remove shortcuts. |
| Browse a ZIP | Press **Ctrl+O** to open the archive. Pick an image in the top bar or use **← / →**. Only the selected member is extracted to a temporary file. |

Right-click to choose a resampling kernel or transparency background. Press **Ctrl+,** for theme and input settings. Windows loads extended codecs for camera RAW, PSD and EXR on demand. [Supported formats and limits](docs/FORMATS.md)

### Preview TIFFs in Windows Explorer

Enable **Settings → General → Auto contrast for TIFF thumbnails** for contrast-adjusted 16-bit previews. A layered thumbnail identifies TIFFs that Windows recognizes as multi-page.

Windows manages thumbnails and default applications separately. To open files in IVA View with a double-click, register formats in **Settings → File types**, then choose IVA View in Windows default app settings.

## Save the current plane as a PNG

Right-click and choose **Edit & save PNG…**. Drag over the preview to crop, rotate the image in 90° steps, resize or adjust brightness and contrast. Choose **Save PNG copy…** to write a new file.

![Crop, rotation, output dimensions, brightness and contrast controls](docs/images/edit.png)

The PNG captures the current display range, color map and transparency at 8 bits per channel. It omits the remaining planes and scientific metadata. Keep the original file for quantitative analysis and comparisons across planes.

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

[Report a problem](https://github.com/kygwow/IVAView/issues/new/choose) with your OS, build and steps to reproduce it. Check screenshots and [local logs](docs/FORMATS.md#diagnostics-and-updates) for names, paths and unpublished data before sharing. The viewer does not upload reports automatically.

## License

IVA View is licensed under the [Apache License 2.0](LICENSE). [Third-party libraries and codecs](THIRD_PARTY.md) retain their respective licenses. The separate IVA Analysis app is outside this repository.
