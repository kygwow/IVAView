$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
    $env:PATH="$HOME/.cargo/bin;$env:PATH"
    if (!(Get-Command cmake -ErrorAction SilentlyContinue)) {
        $cmake=Get-Item 'C:/Program Files*/Microsoft Visual Studio/*/*/Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin/cmake.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
        if (!$cmake) {throw "Install CMake or Visual Studio C++ CMake tools for static HDF5"}
        $env:PATH="$(Split-Path $cmake.FullName);$env:PATH"
    }
    if (!$env:CMAKE_POLICY_VERSION_MINIMUM) { $env:CMAKE_POLICY_VERSION_MINIMUM="3.5" }
    cargo build --release --locked --workspace
    if ($LASTEXITCODE) {throw "Build failed"}
    $native=(Resolve-Path "$PSScriptRoot/native/windows").Path
    & "$native/build.ps1"
    function Install-IvaCodecs($dest) {
        New-Item -ItemType Directory -Path "$dest/Codecs" -Force | Out-Null
        Copy-Item target/release/iva_arrays.dll "$dest/Codecs/" -Force
        Copy-Item target/release/iva_mat73.dll "$dest/Codecs/" -Force
        Copy-Item HDF5-LICENSE.txt "$dest/Codecs/" -Force
        Copy-Item "$native/Codecs/*" "$dest/Codecs/" -Recurse -Force
        Copy-Item "$native/THIRD-PARTY.txt" "$dest/Codecs/" -Force
    }
    foreach ($dir in 'target/release',$PSScriptRoot) {
        Copy-Item "$native/IVAThumb.dll" "$dir/" -Force
    }
    Install-IvaCodecs 'target/release'
    Install-IvaCodecs $PSScriptRoot
    Copy-Item target/release/iva-view.exe IVAView.exe -Force
} finally {Pop-Location}
