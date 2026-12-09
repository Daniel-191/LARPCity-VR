@echo off
rem Rebuilds bin\rift-probe.exe. Run from an x64 Visual Studio Developer Command Prompt.
setlocal
pushd "%~dp0.." || exit /b 1
if not exist build mkdir build
cl /nologo /O2 /W3 /Ivendor\include src\probe.c vendor\x64\lib\openxr_loader.lib /Fo:build\ /Fe:bin\rift-probe.exe
set "result=%errorlevel%"
popd
exit /b %result%
