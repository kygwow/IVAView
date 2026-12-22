param([Parameter(Mandatory)][string]$Stage, [Parameter(Mandatory)][string]$Output,
      [Parameter(Mandatory)][string]$Version, [switch]$Sandbox, [switch]$FailUpgrade)
$ErrorActionPreference='Stop'
if ($FailUpgrade -and !$Sandbox) { throw 'Fault injection requires sandbox' }
$compiler = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    "$([Environment]::GetFolderPath('ProgramFilesX86'))\Inno Setup 6\ISCC.exe",
    (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source) |
    Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
if (!$compiler) {throw 'Inno Setup 6 required. Run winget install --id JRSoftware.InnoSetup --scope user'}
$flags=@('/Qp',"/DStage=$((Resolve-Path -LiteralPath $Stage).Path)", "/DOutput=$([IO.Path]::GetFullPath($Output))", "/DVersion=$Version")
$inventory=Join-Path (Split-Path $Stage) 'payload.txt'
$base=(Resolve-Path $Stage).Path
Get-ChildItem -LiteralPath $base -Recurse -File | ForEach-Object { $_.FullName.Substring($base.Length+1) } | Set-Content -LiteralPath $inventory -Encoding UTF8
$flags+="/DManifest=$inventory"
if ($Sandbox) {$flags+='/DSandbox'}
if ($FailUpgrade) {$flags+='/DFailUpgrade'}
& $compiler @flags "$PSScriptRoot/view.iss"
if ($LASTEXITCODE) {throw 'Installer compilation failed'}
