# Run from a clean checkout after build.ps1.
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $stage = New-Item -ItemType Directory -Path "target/portable-$([Guid]::NewGuid())"
    $app = New-Item -ItemType Directory -Path "$stage/IVAView"
    Copy-Item IVAView.exe,IVAThumb.dll,LICENSE,THIRD_PARTY.md,HDF5-LICENSE.txt,packaging/DISTRIBUTION.txt -Destination $app
    Copy-Item Codecs -Destination $app -Recurse
    python tools/bundle_notices.py x86_64-pc-windows-msvc "$app/RUST-NOTICES.txt"
    if ($LASTEXITCODE) { throw "License assembly failed" }
    foreach ($file in 'iva_arrays.dll','iva_mat73.dll','IVACodecs.dll','IVAPsd.dll','IVACamera.dll','IVAExr.dll','Notices/LGPL-2.1.txt') {
        if (!(Test-Path -LiteralPath "$app/Codecs/$file")) { throw "Missing $file" }
    }
    New-Item -ItemType Directory -Force dist | Out-Null
    Compress-Archive -LiteralPath $app.FullName -DestinationPath dist/IVA-View-Windows-x64.zip -Force
} finally { Pop-Location }
