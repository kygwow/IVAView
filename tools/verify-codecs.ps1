# Run after the viewer build and tools/fixtures/generate.py on Windows.
param([string]$PackagedView)
$ErrorActionPreference='Stop'
$view=Split-Path $PSScriptRoot
$fixtures="$view/target/fixtures"
$bin=if ($PackagedView) {(Resolve-Path -LiteralPath $PackagedView).Path} else {$view}
$previous=@($env:IVA_SMOKE,$env:IVA_PANEL)
$cases=[ordered]@{
    'codec-tests/alpha.png' = ''
    'photos/rotated.jpg' = ''
    'science/ij1.tif' = ''
    'codec-tests/anim.gif' = 'IVACodecs.dll'
    'codec-tests/anim.png' = 'IVACodecs.dll'
    'codec-tests/alpha.webp' = 'IVACodecs.dll libwebpdemux-2.dll'
    'codec-tests/alpha.svg' = 'IVACodecs.dll librsvg-2-2.dll'
    'codec-tests/red.jxl' = 'IVACodecs.dll libjxl.dll'
    'codec-tests/red.heic' = 'heif.dll IVACodecs.dll'
    'codec-tests/red.avif' = 'heif.dll IVACodecs.dll'
    'stills/sensor.dng' = 'IVACamera.dll libraw_r-25.dll'
    'stills/layers.psd' = 'IVAPsd.dll'
    'stills/float.exr' = 'IVAExr.dll'
}
$watch=@('iva_arrays.dll','iva_mat73.dll','IVAThumb.dll') + ($cases.Values -split ' ' | Where-Object {$_})
try {
    $env:IVA_PANEL='display'
    foreach($case in $cases.GetEnumerator()){
        $file=Get-Item -LiteralPath "$fixtures/$($case.Key)"
        $env:IVA_SMOKE="$view/target/load-$($file.Name).txt"
        $p=Start-Process "$bin/IVAView.exe" -ArgumentList ('"'+$file.FullName+'"') -PassThru -WindowStyle Hidden -RedirectStandardError "$env:IVA_SMOKE.err"
        $timer=[Diagnostics.Stopwatch]::StartNew()
        $seen=@{}
        $samples=0
        while(!$p.WaitForExit(30)){
            if($timer.Elapsed.TotalSeconds -gt 60){throw "Timeout: $file"}
            $p.Refresh()
            try { $modules=$p.Modules } catch {if($p.HasExited){break};throw}
            foreach($module in $modules){
                if($module.ModuleName -in $watch) {
                    $seen[$module.ModuleName]=$module.FileName
                }
            }
            if($modules.Count){$samples++}
        }
        if(!$samples -or $p.ExitCode){throw "Failed $file"}
        $title=Get-Content -LiteralPath $env:IVA_SMOKE -Raw
        if(!$title.Contains($file.Name) -or $title -notmatch '\d+ × \d+'){throw "Bad frame: $title"}
        $actual=($seen.Keys | Sort-Object) -join ' '
        if($actual -ne $case.Value){throw "Unexpected DLLs for $file ($actual)"}
        foreach($path in $seen.Values){
            if((Split-Path $path) -ne "$bin\Codecs"){throw "Unexpected module path: $path"}
        }
        "$($case.Key) OK [$actual]"
    }
} finally { $env:IVA_SMOKE,$env:IVA_PANEL=$previous }
