# Run from a clean checkout after build.ps1.
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $stage = New-Item -ItemType Directory -Path "target/portable-$([Guid]::NewGuid())"
    $app = New-Item -ItemType Directory -Path "$stage/IVAView"
    Copy-Item IVAView.exe,IVAThumb.dll,LICENSE,PRIVACY.md,THIRD_PARTY.md,HDF5-LICENSE.txt,packaging/DISTRIBUTION.txt -Destination $app
    $manifest = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Cannot read the viewer version' }
    $viewer = @($manifest.packages | Where-Object { $_.name -eq 'iva-view' })
    $info = (Get-Item -LiteralPath "$app/IVAView.exe").VersionInfo
    if ($viewer.Count -ne 1 -or $info.ProductName -cne 'IVA View' -or
        $info.ProductVersion -cne $viewer[0].version) {
        throw "Unexpected IVAView.exe metadata: $($info.ProductName) $($info.ProductVersion)"
    }
    Copy-Item Codecs -Destination $app -Recurse
    python tools/bundle_notices.py x86_64-pc-windows-msvc "$app/RUST-NOTICES.txt"
    if ($LASTEXITCODE) { throw "License assembly failed" }
    foreach ($file in 'iva_arrays.dll','iva_mat73.dll','IVACodecs.dll','IVAPsd.dll','IVACamera.dll','IVAExr.dll','Notices/LGPL-2.1.txt') {
        if (!(Test-Path -LiteralPath "$app/Codecs/$file")) { throw "Missing $file" }
    }
    New-Item -ItemType Directory -Force dist | Out-Null
    Compress-Archive -LiteralPath $app.FullName -DestinationPath dist/IVA-View-Portable-x64.zip -Force
    & "$PSScriptRoot/installer.ps1" -Stage $app.FullName -Output "$pwd/dist" -Version $viewer[0].version
} finally { Pop-Location }
