@echo off
rem Runs Khronos's hello_xr sample: a quick "does my headset work with OpenXR at all" test.
setlocal
pushd "%~dp0..\bin" || exit /b 1
hello_xr.exe -g D3D11
set "result=%errorlevel%"
pause
popd
exit /b %result%
