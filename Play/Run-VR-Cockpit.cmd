@echo off
rem Starts the standalone VR cockpit in your headset (needs the Meta/Oculus app running).
setlocal
pushd "%~dp0" || exit /b 1
..\bin\rift-cockpit.exe
set "result=%errorlevel%"
pause
popd
exit /b %result%
