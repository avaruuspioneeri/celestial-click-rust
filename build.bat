@echo off
setlocal
cd /d "%~dp0"
where rustc >nul 2>&1
if errorlevel 1 goto no_rust

where link.exe >nul 2>&1
if not errorlevel 1 goto msvc

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if exist "%VSWHERE%" (
    for /f "usebackq delims=" %%V in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do (
        if exist "%%V\VC\Auxiliary\Build\vcvars64.bat" call "%%V\VC\Auxiliary\Build\vcvars64.bat" >nul
    )
)
where link.exe >nul 2>&1
if not errorlevel 1 goto msvc

where rustup >nul 2>&1
if errorlevel 1 goto no_linker
rustup toolchain list | findstr /B /C:"stable-x86_64-pc-windows-gnu" >nul
if errorlevel 1 goto no_linker
echo Building with the installed GNU Rust toolchain...
rustup run stable-x86_64-pc-windows-gnu rustc --edition=2021 -O src\main.rs -o CelestialClickerRust.exe
exit /b %errorlevel%

:msvc
rustc --edition=2021 -O src\main.rs -o CelestialClickerRust.exe
exit /b %errorlevel%

:no_rust
echo Install Rust for Windows, then run this script again.
exit /b 1

:no_linker
echo Rust compiled the source, but the MSVC linker is missing.
echo Install Visual Studio Build Tools with "Desktop development with C++".
echo Alternatively, install the GNU Rust toolchain using:
echo     rustup toolchain install stable-x86_64-pc-windows-gnu
echo Then run this script again.
exit /b 1
