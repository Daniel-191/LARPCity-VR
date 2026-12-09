@echo off
rem Checks that the Rift S is visible to OpenXR and that LarpCity/VISE files are where we expect.
rem Writes rift-report.txt next to this script. Drag a custom runner "bin" folder onto it if needed.
setlocal
pushd "%~dp0" || exit /b 1
set "runner=%LOCALAPPDATA%\CNF-Larp-Community\bin"
if not "%~1"=="" set "runner=%~1"
>rift-report.txt echo LarpCity Rift S foundation 0.1
for %%F in (larp.exe vise.log scripts\lib\menu_bridge.luau) do (
  if exist "%runner%\%%F" (>>rift-report.txt echo Found %%F) else (>>rift-report.txt echo Missing %%F)
)
if exist "%runner%\larp.exe" powershell -NoProfile -Command "(Get-Item -LiteralPath (Join-Path $env:runner 'larp.exe')).VersionInfo | Select-Object FileVersion,ProductVersion | Format-List" >>rift-report.txt
..\bin\rift-probe.exe >>rift-report.txt 2>&1
set "result=%errorlevel%"
type rift-report.txt
echo Report saved beside this script as rift-report.txt.
pause
popd
exit /b %result%
