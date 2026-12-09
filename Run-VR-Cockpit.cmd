@echo off
setlocal
pushd "%~dp0" || exit /b 1
bin\rift-cockpit.exe
set "result=%errorlevel%"
pause
popd
exit /b %result%
