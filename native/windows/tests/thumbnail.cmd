@echo off
setlocal
cd /d "%~dp0.."
if not defined VS for /f "tokens=*" %%i in ('call "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -property installationPath') do set "VS=%%i"
call "%VS%\Common7\Tools\VsDevCmd.bat" -arch=x64 -host_arch=x64 || exit /b 1
cl /nologo /EHsc /std:c++17 tests\thumbnail.cpp /Fobuild\test-thumb.obj /Febuild\test-thumb.exe /link ole32.lib shlwapi.lib gdi32.lib || exit /b 1
build\test-thumb.exe "%CD%\..\..\IVAThumb.dll" "%CD%\..\..\target\fixtures\contrast.tif" || exit /b 1
if exist "%CD%\..\..\target\fixtures\science\ij0.tif" build\test-thumb.exe "%CD%\..\..\IVAThumb.dll" "%CD%\..\..\target\fixtures\science\ij0.tif" stack
