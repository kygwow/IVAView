$ErrorActionPreference='Stop'
function Get-SourceTree($file,$folder,$hash,$url) {
    $path="build/$file"
    if(!(Test-Path $path) -or (Get-FileHash $path).Hash -ne $hash){
        curl.exe -fsSL --retry 3 --retry-all-errors $url -o "$path.part"
        if($LASTEXITCODE -or (Get-FileHash "$path.part").Hash -ne $hash){throw "Download or SHA-256 check failed for $file"}
        Move-Item -LiteralPath "$path.part" -Destination $path -Force
    }
    if(!(Test-Path "build/$folder")){
        tar.exe -xf $path -C build
        if($LASTEXITCODE){throw "Unpacking $file failed"}
    }
}
New-Item -Force -ItemType Directory build | Out-Null
Get-SourceTree zlib.tar.gz zlib-1.4 02DD159783677A749C04ADBDD02B55B8A2BCC7E054F51B76B549199A916AD584 https://zlib.net/zlib-1.4.tar.gz
Get-SourceTree LibRaw.tar.gz LibRaw-0.22.3 7EDF96C5B70CFF88980A02AB0FC8AF125CB6A4A377985573C654439D9D02355C https://codeload.github.com/LibRaw/LibRaw/tar.gz/refs/tags/0.22.3
Get-SourceTree openexr.tar.gz openexr-3.5.5 C31D62F76CEC06F738D4521F4062B51977E3CF6FB2644A1D505DE3D291D78E2D https://codeload.github.com/AcademySoftwareFoundation/openexr/tar.gz/refs/tags/v3.5.5
Get-SourceTree imath.tar.gz Imath-3.2.3 E10C12B3F21F45BF08E09D4215D9C7691368D747BEEBD840DE0B6FEFED2DF9F8 https://codeload.github.com/AcademySoftwareFoundation/Imath/tar.gz/refs/tags/v3.2.3
Get-SourceTree vips.zip vips-dev-8.19 93EC360ED025340FC50772A1CF708713C2B2F0031F79AAA56887073EC9CA49E9 https://github.com/libvips/build-win64-mxe/releases/download/v8.19.0/vips-dev-x64-all-8.19.0.zip
Get-SourceTree libde265.tar.gz libde265-1.1.3 554228BD17788C99A7E63B37AB5634722190E6E2BF60C1DCB01CEF328E133905 https://github.com/strukturag/libde265/releases/download/v1.1.3/libde265-1.1.3.tar.gz
Get-SourceTree libheif.tar.gz libheif-1.23.7 F7483E818503EA6224C8863E4A56AC02C7089021A98472C811C12AA19FAF2475 https://github.com/strukturag/libheif/releases/download/v1.23.7/libheif-1.23.7.tar.gz
Get-SourceTree aom.tar.gz libaom-3.15.3 12C01DC731ED7B5A999E28120B45BF58A002BA3435A4BA2CFBC1E084A27C9C04 https://storage.googleapis.com/aom-releases/libaom-3.15.3.tar.gz
Get-SourceTree libwebp.tar.gz libwebp-1.6.0 93A852C2B3EFAFEE3723EFD4636DE855B46F9FE1EFDDD607E1F42F60FC8F2136 https://codeload.github.com/webmproject/libwebp/tar.gz/refs/tags/v1.6.0
Get-SourceTree libjxl.tar.gz libjxl-0.13.0 24D18C9AF2D1F5A17730B3F8D3F70A5C16E5AC303F5D9D5FE9DC00CF7CA82AF2 https://codeload.github.com/libjxl/libjxl/tar.gz/refs/tags/v0.13.0
if(!(Test-Path build/prefix/lib/libzs.lib)){
    cmake -S build/zlib-1.4 -B build/zlib-bin -G Ninja -DCMAKE_BUILD_TYPE=Release "-DCMAKE_INSTALL_PREFIX=$PWD\build\prefix" -DCMAKE_POLICY_DEFAULT_CMP0091=NEW -DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded -DBUILD_SHARED_LIBS=OFF -DZLIB_BUILD_TESTING=OFF -DZLIB_BUILD_SHARED=OFF
    if($LASTEXITCODE){throw 'zlib configure'}
    cmake --build build/zlib-bin --target install --parallel 6
    if($LASTEXITCODE){throw 'zlib build'}
}
if(!(Test-Path build/heprefix/bin/heif.dll) -or !(Test-Path build/heprefix/include/libheif/heif.h)){
$prefix="$PWD\build\heprefix"
$common=@('-G','Ninja','-DCMAKE_BUILD_TYPE=Release',"-DCMAKE_INSTALL_PREFIX=$prefix","-DCMAKE_PREFIX_PATH=$prefix",'-DCMAKE_POLICY_DEFAULT_CMP0091=NEW','-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded','-DBUILD_SHARED_LIBS=ON','-DCMAKE_POLICY_VERSION_MINIMUM=3.5')
cmake -S build/libde265-1.1.3 -B build/de265-bin @common -DENABLE_DECODER=OFF -DENABLE_SDL=OFF
if($LASTEXITCODE){throw 'libde265 configure'}
cmake --build build/de265-bin --target install --parallel 6
if($LASTEXITCODE){throw 'libde265'}
cmake -S build/libheif-1.23.7 -B build/heif-bin @common -DENABLE_PLUGIN_LOADING=OFF -DWITH_EXAMPLES=OFF -DBUILD_TESTING=OFF -DWITH_GDK_PIXBUF=OFF -DWITH_X265=OFF -DWITH_AOM_ENCODER=OFF -DWITH_AOM_DECODER=ON -DWITH_LIBDE265=ON "-DAOM_INCLUDE_DIR=$PWD\build\libaom-3.15.3" "-DAOM_LIBRARY=$PWD\build\vips-dev-8.19\lib\libaom.lib"
if($LASTEXITCODE){throw 'libheif configure'}
cmake --build build/heif-bin --target install --parallel 6
if($LASTEXITCODE){throw 'libheif'}
}
New-Item -Force -ItemType Directory Codecs | Out-Null
Set-Content build/libjxl-0.13.0/lib/include/jxl/jxl_export.h "#define JXL_EXPORT" -Encoding ascii
Set-Content build/libjxl-0.13.0/lib/include/jxl/version.h "#pragma once" -Encoding ascii
$seen=@{}
function Copy-Module([string]$name){
    if($seen[$name]){return}
    $seen[$name]=$true
    $src="build/heprefix/bin/$name"
    if(!(Test-Path -LiteralPath $src)){$src="build/vips-dev-8.19/bin/$name"}
    if(!(Test-Path -LiteralPath $src)){return}
    if(!(Test-Path "Codecs/$name") -or (Get-FileHash $src).Hash -ne (Get-FileHash "Codecs/$name").Hash){
        Copy-Item -LiteralPath $src -Destination Codecs
    }
    $deps=dumpbin.exe /dependents $src
    if($LASTEXITCODE){throw "Cannot inspect dependencies of $name"}
    foreach($line in $deps){if($line -match '^\s+([^\s]+\.dll)\s*$'){Copy-Module $Matches[1]}}
}
foreach($name in 'libwebpdemux-2.dll','librsvg-2-2.dll','libcairo-2.dll','libgobject-2.0-0.dll','libjxl.dll','heif.dll','libraw_r-25.dll'){
    Copy-Module $name
    if(!(Test-Path "Codecs/$name")){throw "Missing runtime $name"}
}

New-Item -Force -ItemType Directory Codecs/Notices | Out-Null
foreach($dir in 'libde265-1.1.3','libheif-1.23.7','libjxl-0.13.0','libwebp-1.6.0','libaom-3.15.3'){
    foreach($file in 'LICENSE','COPYING','PATENTS'){
        if(Test-Path "build/$dir/$file"){Copy-Item "build/$dir/$file" "Codecs/Notices/$dir-$file.txt"}
    }
}
Copy-Item build/zlib-1.4/LICENSE Codecs/Notices/zlib.txt
Copy-Item build/LibRaw-0.22.3/COPYRIGHT Codecs/Notices/LibRaw.txt
Copy-Item build/LibRaw-0.22.3/LICENSE.LGPL Codecs/Notices/LibRaw-LGPL.txt
Copy-Item build/Imath-3.2.3/LICENSE.md Codecs/Notices/Imath.txt
Copy-Item build/openexr-3.5.5/LICENSE.md Codecs/Notices/OpenEXR.txt
Copy-Item build/openexr-3.5.5/PATENTS Codecs/Notices/OpenEXR-patents.txt
Copy-Item build/openexr-3.5.5/external/deflate/COPYING Codecs/Notices/libdeflate.txt
Copy-Item build/openexr-3.5.5/external/OpenJPH/LICENSE Codecs/Notices/OpenJPH.txt
Copy-Item build/openexr-3.5.5/external/zstd/LICENSE Codecs/Notices/zstd.txt
Copy-Item codec-notices/*.txt Codecs/Notices
Copy-Item build/vips-dev-8.19/LICENSE Codecs/Notices/LGPL-2.1.txt
Copy-Item build/vips-dev-8.19/versions.json Codecs/Notices/vips-build-versions.json
Copy-Item codec-deps.ps1 Codecs/Notices/codec-sources.txt
