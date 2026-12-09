@echo off
rem Asks the running staged runner to save its next presented frame (a file named "now" in the
rem capture folder; the runner deletes it and writes frame-<n>.png at half size).
setlocal
pushd "%~dp0" || exit /b 1
if not exist captures\current.txt (echo Start the game with Start-EyeOffset.ps1 first.& popd & exit /b 1)
set /p folder=<captures\current.txt
type nul > "%folder%\now"
echo Capture requested in %folder%.
popd
