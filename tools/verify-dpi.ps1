# Run after build.ps1. IVA_SCREEN is the render size, IVA_DPI the simulated desktop scale.
param([string]$Viewer)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
if (!$Viewer) { $Viewer="$root/target/release/iva-view.exe" }
$dest=(New-Item -Force -Type Directory "$root/target/dpi").FullName
$previous=@($env:IVA_SMOKE,$env:IVA_SCREEN,$env:IVA_DPI,$env:IVA_PANEL)
try {
    foreach ($case in @(
        '960x740 1 context', '960x740 1 settings-light', '960x740 1 dialog-check', '960x700 2 context',
        '800x600 1 settings', '1024x768 1.25 display', '1280x720 1.5 associations',
        '960x700 2 mat-photo', '960x700 2 display', '960x700 2 settings',
        '960x700 2 menu', '960x700 2 help', '1280x800 2 mat-keep-matrix',
        '1366x768 1.25 grid','1920x1080 1.5 mat-keep-matrix', '2560x1440 1.75 display',
        '3840x2160 2 display', '3840x2160 2.5 mat-photo', '3840x2160 3 settings'
    )) {
        $env:IVA_SCREEN,$env:IVA_DPI,$env:IVA_PANEL=$case.Split(' ')
        $file=if ($env:IVA_PANEL.StartsWith('mat-')) {'spiral.mat'} else {'orbit-rgb.ome.tif'}
        $base="$dest/$($case.Replace(' ','-'))"
        $env:IVA_SMOKE="$base.txt"
        $time=[DateTime]::UtcNow
        $p=Start-Process -FilePath $Viewer -WindowStyle Hidden -PassThru -ArgumentList ('"'+$root+'/docs/examples/'+$file+'"') -RedirectStandardError "$base.err"
        if (!$p.WaitForExit(45000)) { $p.Kill(); throw "Timeout: $case" }
        if ($p.ExitCode) { throw "$case failed: $(Get-Content "$base.err" -Tail 6)" }
        $bytes=[IO.File]::ReadAllBytes("$base.png")
        $size=([Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($bytes,16))).ToString()+'x'+[Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($bytes,20))
        if ($size -ne $env:IVA_SCREEN -or (Get-Item "$base.png").LastWriteTimeUtc -lt $time -or !(Get-Content "$base.txt" -Raw).Contains($file)) { throw "$case returned $size or wrong file" }
        "$case OK"
    }
} finally {
    $env:IVA_SMOKE,$env:IVA_SCREEN,$env:IVA_DPI,$env:IVA_PANEL=$previous
}
