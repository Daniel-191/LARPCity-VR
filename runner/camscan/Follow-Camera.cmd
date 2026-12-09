@echo off
rem After Scan-Camera.cmd: move the in-game camera, sample it again in VISE, then run this.
rem It re-reads only the saved candidates (read-only) and keeps those that moved to the new sample.
rem Extra options pass through, e.g. Follow-Camera.cmd --sample 3
rem Output: camscan-last.txt beside this file; camscan-candidates.txt is narrowed down.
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
target\release\larp-camscan.exe follow %* > camscan-last.txt 2>&1
set "result=%errorlevel%"
type camscan-last.txt
popd
pause
exit /b %result%
