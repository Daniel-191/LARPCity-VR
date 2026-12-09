@echo off
rem Read-only search of the running larp.exe for the camera in your newest VISE camera sample.
rem LarpCity runs as administrator, so this asks Windows for the same rights before reading.
rem Extra options pass through, e.g. Scan-Camera.cmd --sample 2 --vectors
rem Output: camscan-last.txt and camscan-candidates.txt beside this file.
setlocal
net session >nul 2>&1 && goto elevated
if "%~1"=="" (
    powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
) else (
    powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -ArgumentList '%*' -Verb RunAs"
)
exit /b
:elevated
pushd "%~dp0" || exit /b 1
if not exist target\release\larp-camscan.exe (echo Build it first: cargo build --release in %~dp0& popd & pause & exit /b 1)
target\release\larp-camscan.exe scan %* > camscan-last.txt 2>&1
set "result=%errorlevel%"
type camscan-last.txt
popd
pause
exit /b %result%
