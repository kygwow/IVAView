@echo off
setlocal
cd /d "%~dp0"
if not defined VS for /f "tokens=*" %%i in ('call "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -property installationPath') do set "VS=%%i"
call "%VS%\Common7\Tools\VsDevCmd.bat" -arch=x64 -host_arch=x64 || exit /b 1
set "VSLANG=1033"
pwsh.exe -NoProfile -ExecutionPolicy Bypass -File codec-deps.ps1 || exit /b 1
set "FLAGS=/nologo /utf-8 /EHsc /O2 /MT /std:c++17 /DUNICODE /D_UNICODE /Ibuild\prefix\include"
set "LIBS=/LIBPATH:build\prefix\lib libzs.lib user32.lib gdi32.lib shell32.lib ole32.lib windowscodecs.lib comdlg32.lib shlwapi.lib advapi32.lib uuid.lib dwmapi.lib comctl32.lib"
cmake -S exr -B build/exr-cmake -G Ninja -DCMAKE_BUILD_TYPE=Release || exit /b 1
cmake --build build/exr-cmake --target IVAExr --parallel 6 || exit /b 1
lib /nologo /machine:x64 /def:build\vips-dev-8.19\lib\libraw_r.def /out:build\raw.lib || exit /b 1
cl %FLAGS% /LD /Ibuild\LibRaw-0.22.3 camera.cpp /Fobuild\camera.obj /FeCodecs\IVACamera.dll /link /IMPLIB:build\camera.lib build\raw.lib %LIBS% || exit /b 1
cl %FLAGS% /LD photoshop.cpp /Fobuild\psd.obj /FeCodecs\IVAPsd.dll /link /IMPLIB:build\psd.lib %LIBS% || exit /b 1
cl %FLAGS% /LD /Ibuild\libjxl-0.13.0\lib\include /Ibuild\libwebp-1.6.0\src /Ibuild\heprefix\include codecs.cpp /Fobuild\codecs.obj /FeCodecs\IVACodecs.dll /link /IMPLIB:build\codecs.lib %LIBS% || exit /b 1
cl %FLAGS% /LD thumbnail.cpp /Fobuild\thumbnail.obj /FeIVAThumb.dll /link /DEF:thumbnail.def /IMPLIB:build\thumb.lib %LIBS% || exit /b 1
