@echo off
rem Builds the cockpit, probe and C regressions into build\ with MSVC (bin\ is left untouched),
rem then runs the C, Node and Rust tests. Needs Visual Studio with the C++ x64 tools.
setlocal
pushd "%~dp0.." || exit /b 1
set "vswhere=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq delims=" %%I in (`"%vswhere%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "vs=%%I"
if not defined vs (echo Visual Studio C++ x64 tools not found.& popd & exit /b 1)
call "%vs%\VC\Auxiliary\Build\vcvars64.bat" >nul || (popd & exit /b 1)
if not exist build mkdir build
cl /nologo /std:c11 /O2 /W3 /Ivendor\include src\headset\main.c src\headset\frame.c src\headset\graphics.c src\cockpit.c src\seated_view.c vendor\x64\lib\openxr_loader.lib d3d11.lib dxgi.lib dxguid.lib d3dcompiler.lib /Fo:build\ /Fe:build\rift-cockpit.exe || goto fail
cl /nologo /O2 /W3 /Ivendor\include src\probe.c vendor\x64\lib\openxr_loader.lib /Fo:build\ /Fe:build\rift-probe.exe || goto fail
cl /nologo /std:c11 /W3 /Ivendor\include src\headset\frame.c src\cockpit.c src\seated_view.c tests\headset_frame_test.c /Fo:build\ /Fe:build\headset_frame_test.exe || goto fail
build\headset_frame_test.exe || goto fail
cl /nologo /std:c11 /W3 /Ivendor\include /Isrc src\cockpit.c src\seated_view.c tests\cockpit_test.c /Fo:build\ /Fe:build\cockpit_test.exe || goto fail
build\cockpit_test.exe || goto fail
cl /nologo /std:c11 /W3 /Ivendor\include /Isrc src\seated_view.c tests\seated_test.c /Fo:build\ /Fe:build\seated_test.exe || goto fail
build\seated_test.exe || goto fail
node tests\desktop_test.cjs || goto fail
cargo test --release --manifest-path runner\probe\Cargo.toml || goto fail
cargo test --release --manifest-path runner\camscan\Cargo.toml || goto fail
echo All Windows build checks passed.
popd
exit /b 0
:fail
echo A build or test step failed.
popd
exit /b 1
