@echo off
setlocal
pushd "%~dp0bin" || exit /b 1
hello_xr.exe -g D3D11
set "result=%errorlevel%"
pause
popd
exit /b %result%
