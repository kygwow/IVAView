# Building IVA View

The repository root is the Rust workspace. It contains the viewer, the shared image reader in `core/`, and two independently loaded data readers in `arrays/` and `mat73/`. You do not need a separate repository, a MATLAB runtime or a Python environment for the viewer.

## Windows x64

Use PowerShell 7.2 or newer, the x64 MSVC Rust stable toolchain, Visual Studio Build Tools with Desktop development with C++, Windows SDK, CMake and Ninja. Use an ordinary user account.

```powershell
./build.ps1
./IVAView.exe ./docs/examples/spiral.mat
```

The build uses Cargo.lock and downloads the native decoder inputs listed in [codec-deps.ps1](../native/windows/codec-deps.ps1). Downloads are checked against pinned SHA-256 values. A clean build compiles native libraries as well as Rust and can take several minutes. Keep the following together when testing locally.

```text
IVAView.exe
IVAThumb.dll
Codecs/
```

The DLL beside the executable supports optional Explorer TIFF thumbnails. The viewer loads format-specific DLLs from its own Codecs directory. Building only the Rust executable does not install these helpers.

### Windows packages

After building, install Inno Setup 6 (for example with `winget install --id JRSoftware.InnoSetup --scope user`) and run `./packaging/windows.ps1`. Publish `dist/IVA-View-Setup-x64.exe` and `dist/IVA-View-Portable-x64.zip` with the matching version tag. The updater looks for the exact Setup name and GitHub's SHA-256 asset digest. Use `./tools/test-installer.ps1` to exercise install, simulated failure, rollback, upgrade and uninstall with a separate test AppId and isolated registry paths.

## Apple Silicon · experimental

Use a native arm64 terminal on macOS 14 or newer with Xcode Command Line Tools, CMake, Python 3 for build checks, and stable Rust for aarch64-apple-darwin.

```bash
bash build.sh
(cd dist && shasum -a 256 -c IVA-View-macOS-arm64.dmg.sha256)
```

The target is a locally signed disk image. Developer ID signing and notarization are not configured. Verify Finder opening, Quick Look, Metal rendering, display scaling and trackpad navigation on a Mac before considering distribution.

## Linux x86-64

Experimental portable archive. Use current stable Rust, a C/C++ toolchain, CMake, Python 3 and a Vulkan-capable desktop. The [Linux workflow](../.github/workflows/linux.yml) exercises Ubuntu 22.04 with Xvfb and Mesa. Hardware GPU drivers and native Wayland sessions require separate testing.

```bash
sudo apt-get install build-essential cmake pkg-config python3 libwayland-dev libxkbcommon-x11-0 libx11-dev libxi-dev libxrandr-dev libxfixes-dev
bash packaging/linux.sh
tar xzf dist/IVA-View-Linux-x86_64.tar.gz -C dist
./dist/IVAView/iva-view docs/examples/spiral.mat
```

Keep both shared libraries in `Codecs/` next to the executable. The file picker uses the desktop portal. Manual update checks require `/usr/bin/curl`. There is no shell extension or installer. For the format differences, see [Linux formats](FORMATS.md#linux).

## Display scaling checks

After `build.ps1`, run `./tools/verify-dpi.ps1` in PowerShell on Windows. The script starts a hidden viewer for each combination of physical window size and simulated pixels per point. Captures and stderr are written to `target/dpi/`. Inspect the menu, Display grip, workspace, color scale and stack transport. The smoke overrides apply only in capture mode. To test a real DPI transition, move a window between monitors with different desktop scales, then close and reopen it. Check the restored title bar, 100% image scale and pixel probe.

## Reproduce the checks

```powershell
cargo test --release --locked -p iva-view -p iva-core
```

After a Windows build, run `./tools/verify-examples.ps1` on a desktop to open the three bundled samples in seven views. Inspect the captures in `target/example-check/` for clipping, unexpected data and correct XZ scale. This check does not need Python or external samples.

Some integration tests skip their data-dependent checks when fixture directories are unset. To exercise these tests on Windows, first run the full build above. Install [uv](https://docs.astral.sh/uv/) for synthetic fixture generation only, then run the following from the root.

```powershell
uv run --script tools/fixtures/generate.py
$env:IVA_FIXTURES = (Resolve-Path target/fixtures).Path
$env:IVA_MAT_FIXTURES = (Resolve-Path target/mat-fixtures).Path
$env:IVA_ARRAY_FIXTURES = $env:IVA_MAT_FIXTURES
cargo test --release --locked -p iva-view -p iva-core
./tools/verify-codecs.ps1
./native/windows/tests/thumbnail.cmd
```

The last two commands require a Windows desktop. They open generated images, check which codec DLLs are loaded and test thumbnail rendering. They do not require registering a thumbnail provider.

## Before publishing source

Run `python tools/check_source.py` from a Git checkout with Python 3.10 or newer (use `python3` on macOS). This checks the tracked file list, bundled examples and local Markdown links. Inspect the full Git history for private data and credentials separately. The manual workflow in `.github/workflows/check.yml` checks builds without publishing artifacts.

To check the Rust viewer and image reader for Apple Silicon on another host, install the target with `rustup target add aarch64-apple-darwin` and run `cargo check --locked --release --target aarch64-apple-darwin -p iva-view -p iva-core`. This does not link or launch the macOS app, build native extensions or test signing.

## Before a release

- Build from a clean tagged checkout. Check the license, complete third-party notices and corresponding source obligations for the specific package. See [third-party components](../THIRD_PARTY.md).
- Test the final package on a machine without the development environment. Open the bundled examples and representative stacks. Verify file associations and unregistering the Explorer extension.
- Record the exact version, supported platforms, limitations and changes. Sign executables and publish checksums beside the release assets.
- Never include user logs, settings, credentials, local build paths or real research datasets in a package or bug report.
