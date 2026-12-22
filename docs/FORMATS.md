# IVA View · working with arrays and images

## One slice, four views

Open [spiral.mat](examples/spiral.mat) in the desktop app. The sample contains a synthetic 16-bit signal, a normalized intensity profile, two rows of coordinates and a nested metadata structure. It contains no measured data. Press **M** to show the array workspace.

| View | Example | Controls |
| --- | --- | --- |
| Image | Select `intensity` and move through the five planes. | Set the row and column dimensions under Permute. Choose Z and any higher indices, then press Tab to change the visible range. |
| Matrix | Stay on the same plane to read its integer samples. | Drag across cells or click a row or column index. Ctrl+C copies tab-separated values with no headers. |
| Line | Select `profile` or open [profile.csv](examples/profile.csv). | Choose rows or columns as series. Use an index for X or choose an explicit X series. |
| Scatter | Select `na_design`. | The two rows contain 121 pairs of coordinates. Enable equal axes to keep distances comparable. |

The CSV contains the normalized profile of row 97 (MATLAB indexing) of the first synthetic plane. Multiplying by 60,000 and rounding reproduces that row of `intensity`. The point cloud is a separate synthetic example.

By default, a plane with either dimension at most eight elements opens in Matrix. Change the threshold or disable automatic switching in **Settings → Arrays**. Choosing a view explicitly keeps it selected while moving between variables in the file.

MATLAB dimension labels start at 1. Y selects rows and X selects columns. For example, choosing Y=3, X=2, Z=1 corresponds to `permute(A,[3 2 1])`. Pixel coordinates in the inspector start at 0. Complex arrays support amplitude, phase in radians, real and imaginary components.

## Data readers

| File family | Scope |
| --- | --- |
| MATLAB Level 5 | Compressed and uncompressed numeric arrays, logicals, nested structs and cells. Includes signed and unsigned integers, single and double precision. |
| MATLAB v7.3 | HDF5-backed arrays with MATLAB dimension order. Requests one plane at a time. No MATLAB runtime. |
| HDF5 | Numeric datasets in groups. The `.hdf` suffix is accepted for HDF5 files only. |
| NumPy | NPY and stored or deflated NPZ. C and Fortran order, both byte orders. No Python object or pickle loading. Each decompressed array is limited to 512 MiB. |
| CSV and TSV | Rectangular UTF-8 numeric tables, optional header. Empty fields and NA represent missing values. Input and decoded numeric data are each limited to 512 MiB. |

MAT v4, MATLAB sparse matrices and external links are unsupported. Plots can subsample series longer than 16,384 points. Check Matrix before interpreting narrow peaks.

## Image navigation

Hover at the right edge for **Display**. Arrays, files with scientific axes, stacks without animation timing, 16-bit images and floating-point images default to the expanded panel. Use **Expand** or **Compact** to override the choice for the current file.

For color images, each RGB multiplier ranges from 0 to 200%. The same balance applies across Z and T and resets to 100% when opening another file. It affects the rendered image, clipboard image and PNG export. Pixel probes and histograms retain their original values. Independent acquisition channels still have separate composite controls.

The expanded **Display** panel has a height grip at the bottom. Drag it to resize or double-click to restore automatic height.

For uniform stacks with multiple Z slices, choose **Display → Permute**. The first letter is horizontal and the second vertical. XY and YX step through Z, XZ and ZX through Y, YZ and ZY through X. The viewer remembers each slice position and keeps C and T independent. Sections default to square pixels. XZ and YZ read the required row or column from every Z plane at the selected time, so uncached stacks may take longer. Timed animations use their original playback order.

Drag the right or bottom handle of **Array Workspace** to resize one dimension, or the corner for both. Double-click a handle to restore its default size.

**Pixels** shows square samples. **Physical** uses the two displayed axes of the voxel spacing. For example, in XZ with X = 0.25 µm and Z = 5 µm, each sample is 20 times taller than it is wide. Use **Spacing** to inspect or edit X, Y and Z in micrometres. **Reset** restores the values from the file. Missing or invalid values on a displayed axis leave the view in pixels with a warning. Manual values apply to the current file only. This is display geometry only. Probes, clipboard and PNG export use the original pixel grid.

IVA View reads OME PhysicalSizeX/Y/Z with their length units and ImageJ spacing and unit with TIFF X/Y resolution. Plain TIFF resolution requires an explicit length unit. Check that resolution describes sample spacing before using it for microscopy. Print resolution may be unrelated.

[Orbit](examples/orbit-rgb.ome.tif) is a synthetic 16-bit RGB OME-TIFF. One TIFF page contains one interleaved RGB plane. IVA View exposes Z and T for this layout (one OME Channel with three samples per pixel). The example has six time points with seven depths each. Pages 1 and 8 show the same depth at different times. Use **Tab** to change either axis independently. Rebuild it with `uv run tools/fixtures/rgb_zt.py`.

Opening a file or requesting a plane shows a centered indicator after 160 ms. During cold start the viewer uses a small logo and three dots until it can draw the full overlay.

Move to the left edge for folders and the bottom edge for thumbnails. Right-click to choose a resampling kernel, change display settings or configure shortcuts.

| Default control | Action |
| --- | --- |
| Tab | Pin or unpin Display |
| Middle click | Toggle fullscreen (default) |
| A | Auto-range the current plane |
| Left / Right | Previous / next file |
| Wheel | Zoom a single image or step through stack frames |
| Ctrl + wheel or pinch | Zoom around the pointer |
| Drag / double-click | Pan / toggle full screen |
| F / 1 | Fit / native pixel scale |

Press **Ctrl+G** or select **Grid ›** in the folder tree to expand the current folder on its right. Pick a folder to browse it without opening its first file. Use the arrow keys or **Home** and **End** to move the focus ring without opening files. A check mark identifies the open image. Press **Enter** to open the focused image. Click a thumbnail to load it, double-click to return to the viewer or use **‹ Grid** to collapse the pane. **Esc** dismisses the expanded view. The bottom thumbnail strip is hidden while the grid is open.

Drag the bottom edge to adjust height, the right edge to change width or the lower-right corner to change both. Drag the inner divider to adjust the split. Double-click a handle to reset it. Sizes are saved between sessions.

Expand **Favorites** inside the folder tree. **+ Current** adds the selected folder. **Edit** lets you rename, reorder or remove shortcuts without changing folders on disk.

The bottom strip draws layered thumbnails for stacks. Windows Explorer has a separate, optional TIFF provider under **Settings → General**. It marks multi-page files reported by Windows Imaging Component. File associations alone do not enable this provider. Cached Explorer thumbnails may retain an earlier appearance.

Open a ZIP by dropping it on IVA View or using the file picker. Choose a member in the top bar or use previous/next file controls. Stored and Deflate-compressed images are supported. Nested folders are included. Each selected image is decoded via a temporary file, with a limit of 512 MiB per uncompressed image and 100,000 archive entries. Encrypted members and nested archives are unsupported. ZIP is excluded from registered image extensions.

Right-click **Edit & save PNG…** to edit a copy of the current frame. Drag in the preview to crop. Rotation preserves the selected region. The editor uses the displayed range, gamma, palette and orientation, excluding clipping warnings and overlays. It exports RGBA PNG with 8 bits per channel, preserving transparency. Lanczos resizing is applied at export. Use a new filename. Scientific metadata, other planes and original numeric precision are not included.

Common formats include PNG, JPEG, BMP, ICO and TIFF. Compatible OME-TIFF stacks expose Z, C and T axes and channel compositing. The viewer also reads ImageJ stacks and floating-point TIFFs.

Windows builds include optional decoders for GIF, WebP, APNG, SVG, HEIC, AVIF, JPEG XL, camera RAW, PSD and EXR. RAW displays a developed image and PSD displays a merged composite. On macOS, several formats depend on system ImageIO support. Rendered colors are for inspection. Check the source data for quantitative results.

## Linux

The x86-64 build uses portable readers for TIFF stacks, PNG, JPEG, BMP, ICO, GIF, WebP, APNG, SVG and EXR. Keep the bundled array libraries beside the viewer in `Codecs/`. Camera RAW, JPEG XL, HEIC/HEIF, AVIF and PSD decoding are unavailable on Linux. See [build and launch instructions](BUILD.md#linux-x86-64).

## Windows integration

Move the application to its final folder before registering file types. In **Settings → File types**, register the desired extensions, then select the default application in Windows. Registration alone does not override user defaults. Unregister the optional Explorer thumbnail provider before moving the files.

## Uninstall

For the Windows installer, use **Settings → About → Uninstall IVA View** or Windows Installed apps. Settings and favorites are kept unless you opt to remove them. Only View is uninstalled. Keep the parent folder if it contains an older copy or IVA Analysis.

For Windows Portable, first choose a replacement default app for any associated files in Windows Settings. In IVA View, open **Settings → File types → None → Remove registration**. If enabled, clear **Settings → General → Auto contrast for TIFF thumbnails** to unregister the Explorer provider. Close IVA View and delete the extracted application folder. If Explorer still holds the DLL, sign out and back in before deleting the folder.

On macOS, optionally choose **Settings → About → Reset settings and quit** before moving IVA View.app to the Trash. On Linux, run **bash desktop.sh remove** if you previously used **bash desktop.sh install**, then remove the extracted folder. Removing either app leaves per-user settings and [local logs](../PRIVACY.md) in your profile.

## Diagnostics and updates

In **Settings → About**, use **Open local logs** to inspect recent sessions or disable **Record local logs on next launch**. Folder navigation records session-specific identifiers and directory depth. Diagnostic messages can still contain sensitive details. Check logs and screenshots before sharing them. The viewer does not submit reports automatically.

**Settings → About → Check for updates** checks the latest 50 public GitHub releases on request. Stable releases are the default. Enable **Include beta releases** for previews. Windows Setup users can download an available installer, verify it against the GitHub SHA-256 digest and choose **Install and restart**. Close other viewer windows first. If no verified setup is offered, use GitHub Releases. Portable, Linux and macOS users replace their packages manually. No scheduled checks, background installation or uploads.
