@echo off
rem One double-click Phase 3 search. LarpCity must be in free roam with the car parked;
rem leave the mouse alone while it runs (about a minute). It turns the camera itself.
rem LarpCity runs as administrator, so Windows asks for the same rights first.
setlocal
net session >nul 2>&1 && goto elevated
powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
exit /b
:elevated
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Find-Camera.ps1"
pause
