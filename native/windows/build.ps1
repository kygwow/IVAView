# The compiler environment stays inside build.cmd, separate from Rust and Python.
$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
# Concurrent builds share the same native staging directory.
$key = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData(
    [Text.Encoding]::UTF8.GetBytes($PSScriptRoot.ToUpperInvariant())))
$mutex = [Threading.Mutex]::new($false, "IVA-codecs-$key")
$held = $false
try {
    try { $held = $mutex.WaitOne() }
    catch [Threading.AbandonedMutexException] { $held = $true }
    $inputs = @(Get-ChildItem -File -Path *.cmd,*.ps1,*.cpp,*.h,*.def,*.txt,exr/*,codec-notices/*)
    $stamp = 'build/codec-inputs.txt'
    $signature = ($inputs | Sort-Object FullName | ForEach-Object {
        "$($_.FullName) $((Get-FileHash -LiteralPath $_.FullName).Hash)"
    }) -join "`n"
    $required = @('IVAThumb.dll','Codecs/IVACodecs.dll','Codecs/IVACamera.dll',
                  'Codecs/IVAPsd.dll','Codecs/IVAExr.dll','Codecs/Notices/zlib.txt')
    if ((Test-Path build/codec-files.txt) -and (Test-Path $stamp) -and ((Get-Content $stamp -Raw) -eq $signature)) {
        $outputs = $required + @(Get-Content build/codec-files.txt)
        $missing = $outputs | Where-Object {!(Test-Path -LiteralPath $_ -PathType Leaf)}
        if (!$missing) {
            Write-Host 'IVA Windows codecs are up to date.'
            return
        }
    }
    & "$PSScriptRoot/build.cmd"
    if ($LASTEXITCODE) { throw "IVA Windows codec build failed ($LASTEXITCODE)" }
    foreach ($file in $required) {
        if (!(Test-Path -LiteralPath $file -PathType Leaf)) {throw "Missing codec output $file"}
    }
    Get-ChildItem -File -Recurse Codecs | ForEach-Object FullName | Set-Content build/codec-files.txt
    Set-Content $stamp -Value $signature -NoNewline
} finally {
    if ($held) { $mutex.ReleaseMutex() }
    $mutex.Dispose()
    Pop-Location
}
