@echo off
setlocal
pushd "%~dp0" || exit /b 1
cl /nologo /O2 /W3 /Ivendor\include src\probe.c vendor\x64\lib\openxr_loader.lib /Fe:bin\rift-probe.exe
set "result=%errorlevel%"
popd
exit /b %result%
