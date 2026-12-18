# Capture only examples shipped with this repository. Review output before using it in docs.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$exe = (Resolve-Path "$root/IVAView.exe").Path
$out = (New-Item -Force -ItemType Directory "$root/target/example-check").FullName
$cases = @(
    @('array-image',   'mat-photo',       'spiral.mat',        '192 × 192'),
    @('array-matrix',  'mat-keep-matrix', 'spiral.mat',        '192 × 192'),
    @('array-line',    'array-line',      'profile.csv',       '1 × 192'),
    @('array-scatter', 'array-na',        'spiral.mat',        '121 × 2'),
    @('view',          'display',         'orbit-rgb.ome.tif', '320 × 320'),
    @('edit',          'edit',            'orbit-rgb.ome.tif', '320 × 320'),
    @('section',       'physical-xz',     'orbit-rgb.ome.tif', '320 × 7')
)
$before = @($env:IVA_SMOKE, $env:IVA_PANEL, $env:IVA_THEME)
try {
    $env:IVA_THEME = 'dark'
    foreach ($case in $cases) {
        $name, $env:IVA_PANEL, $file, $size = $case
        $env:IVA_SMOKE = "$out/$name.txt"
        $image = "$out/$name.png"
        $start = [DateTime]::UtcNow
        $p = Start-Process $exe -ArgumentList ('"' + "$root/docs/examples/$file" + '"') -WindowStyle Hidden -PassThru -RedirectStandardError "$out/$name.err"
        if (!$p.WaitForExit(60000)) {
            $p.Kill()
            throw "Timeout on $name. See $out/$name.err"
        }
        if ($p.ExitCode) { throw "Capture failed on $name. See $out/$name.err" }
        $title = Get-Content -LiteralPath $env:IVA_SMOKE -Raw
        $png = Get-Item -LiteralPath $image
        if (!$title.Contains($file) -or !$title.Contains($size) -or !$png.Length -or $png.LastWriteTimeUtc -lt $start) {
            throw "Unexpected output for $name"
        }
        Write-Output "$name OK ($size)"
    }
    Write-Output "Inspect screenshots in $out"
} finally {
    $env:IVA_SMOKE, $env:IVA_PANEL, $env:IVA_THEME = $before
}
