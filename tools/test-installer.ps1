# Exercises the same Inno code with a separate AppId, paths and HKCU subtree.
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$homeDir="$env:LOCALAPPDATA\IVAViewLifecycleTest"
$reg='HKCU:\Software\IVAViewLifecycleTest'
$app="$homeDir\View"
$work=New-Item -ItemType Directory "$root\target\installer-test-$([guid]::NewGuid())"
$stage=New-Item -ItemType Directory "$work\stage"
if ((Test-Path -LiteralPath $homeDir) -or (Test-Path -LiteralPath $reg)) {throw 'Sandbox occupied'}
function Assert-IvaTest($condition,$label) {if (!$condition){throw $label}; Write-Host "$label OK"}
function Invoke-IvaTest($path,$name,$expectSuccess=$true) {
    $mode=if ($name -eq 'upgrade') {'/IVAUPDATE=1'} else {'/IVAUPDATE=0'}
    $p=Start-Process -FilePath $path -WindowStyle Hidden -Wait -PassThru -ArgumentList @($mode,'/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART',"/LOG=""$work\$name.log""")
    Assert-IvaTest (($p.ExitCode -eq 0) -eq $expectSuccess) "$name exit $($p.ExitCode)"
}
function Build-IvaTest($version,[switch]$FailUpgrade){
    if ($version -eq '0.3') {
        # A tiny GUI probe records the same restart argument as the real viewer.
        '#![windows_subsystem="windows"]
fn main() {
    assert_eq!(std::env::args().nth(1).as_deref(),Some("--iva-restarted"));
    std::fs::write("restarted.txt","ok").unwrap();
}' | Set-Content "$work/probe.rs" -Encoding utf8NoBOM
        rustc "$work/probe.rs" -o "$stage/IVAView.exe"
        if ($LASTEXITCODE) {throw 'Probe build failed'}
    } else {
        Set-Content -LiteralPath "$stage\IVAView.exe" -Value $version -NoNewline
    }
    Set-Content -LiteralPath "$stage\IVAThumb.dll" -Value $version -NoNewline
    & "$root\packaging\installer.ps1" -Stage $stage -Output $work -Version $version -Sandbox -FailUpgrade:$FailUpgrade | Out-Null
}
$setup="$work\IVA-View-Setup-x64.exe"
$analysis=New-Item -ItemType Directory "$homeDir\IVA Analysis"
Set-Content "$analysis\IVAAnalysis.exe" 'keep'
$cmd="$reg\Software\Classes\IVA.View.Rust.Image\shell\open\command"
$other="$reg\Software\Classes\Luma16.Image\shell\open\command"
$thumb="$reg\Software\Classes\CLSID\{76042778-7292-4256-B837-3D4EB60420B9}\InprocServer32"
New-Item -Path $cmd -Force -Value ('"'+$homeDir+'\IVAView.exe" "%1"') | Out-Null
New-Item -Path $other -Force -Value 'other' | Out-Null
New-Item -Path $thumb -Force -Value "$homeDir\IVAThumb.dll" | Out-Null
Build-IvaTest '0.1'
Invoke-IvaTest $setup 'install'
Assert-IvaTest ((Get-Item $cmd).GetValue('') -eq ('"'+$app+'\IVAView.exe" "%1"')) 'handler migration'
Assert-IvaTest ((Get-Item $thumb).GetValue('') -eq "$app\IVAThumb.dll") 'thumbnail migration'
Set-Content "$app\user.txt" 'keep'
Build-IvaTest '0.2' -FailUpgrade
Invoke-IvaTest $setup 'fail' $false
Assert-IvaTest ((Get-Content "$app\IVAView.exe" -Raw) -eq '0.1' -and (Get-Content "$app\IVAThumb.dll" -Raw) -eq '0.1') 'rollback'
Build-IvaTest '0.3'
Invoke-IvaTest $setup 'upgrade'
Assert-IvaTest ((Get-FileHash "$app\IVAView.exe").Hash -eq (Get-FileHash "$stage\IVAView.exe").Hash) 'upgrade'
Assert-IvaTest ((Get-Content "$app\restarted.txt" -Raw) -eq 'ok') 'restart'
Remove-Item -LiteralPath "$app\restarted.txt"
Invoke-IvaTest "$app\unins000.exe" 'uninstall'
Assert-IvaTest (!(Test-Path $cmd) -and !(Test-Path $thumb) -and !(Test-Path "$app\IVAView.exe")) 'owned items removed'
Assert-IvaTest (((Get-Item $other).GetValue('') -eq 'other') -and (Test-Path "$app\user.txt") -and (Test-Path "$analysis\IVAAnalysis.exe")) 'other installation, user file and Analysis retained'
Remove-Item -LiteralPath "$app\user.txt","$analysis\IVAAnalysis.exe"
foreach ($dir in @($app,$analysis.FullName,$homeDir)) {if (!(Get-ChildItem -LiteralPath $dir -Force)) {Remove-Item -LiteralPath $dir}}
Remove-Item -LiteralPath 'HKCU:\Software\IVAViewLifecycleTest' -Recurse
