@echo off
rem Rebuilds bin\rift-cockpit.exe. Run from an x64 Visual Studio Developer Command Prompt.
setlocal
pushd "%~dp0.." || exit /b 1
if not exist build mkdir build
cl /nologo /std:c11 /O2 /W3 /Ivendor\include src\headset\main.c src\headset\frame.c src\headset\graphics.c src\cockpit.c src\seated_view.c vendor\x64\lib\openxr_loader.lib d3d11.lib dxgi.lib dxguid.lib d3dcompiler.lib /Fo:build\ /Fe:bin\rift-cockpit.exe
set "result=%errorlevel%"
popd
exit /b %result%
