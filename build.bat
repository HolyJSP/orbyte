@echo off
setlocal EnableExtensions
title Orbyte build
cd /d "%~dp0"
set "DO=%~1"
if "%DO%"=="" set "DO=build"

if /i "%DO%"=="clean" (
  if exist target rmdir /s /q target
  if exist dist rmdir /s /q dist
  echo Cleaned.
  goto done
)

rem ---- 1. Rust ----
where cargo >nul 2>nul
if errorlevel 1 if exist "%USERPROFILE%\.cargo\bin\cargo.exe" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>nul
if not errorlevel 1 goto have_rust
echo Rust isn't installed. It's needed to build Orbyte.
call :ask "Install Rust now"
if errorlevel 1 goto stopped
winget install --id Rustlang.Rustup -e --accept-package-agreements --accept-source-agreements
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>nul
if errorlevel 1 (
  echo.
  echo Rust didn't finish installing. Get it from https://rustup.rs, then run build.bat again.
  goto failed
)
:have_rust

rem ---- 2. Microsoft C++ build tools ----
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "VC="
if exist "%VSWHERE%" for /f "usebackq delims=" %%i in (`call "%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VC=%%i"
if defined VC goto have_vc
echo Microsoft's C++ build tools aren't installed. They're a free download of a few GB.
call :ask "Install them now"
if errorlevel 1 goto stopped
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --accept-package-agreements --accept-source-agreements --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
set "VC="
if exist "%VSWHERE%" for /f "usebackq delims=" %%i in (`call "%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VC=%%i"
if not defined VC (
  echo.
  echo The build tools didn't finish installing. Restart your PC and run build.bat again.
  goto failed
)
:have_vc

if /i "%DO%"=="key" (
  cargo run -q -p orbyte-core --bin release -- key
  if errorlevel 1 goto failed
  goto done
)

rem ---- Publishing for the first time: where updates will live ----
if /i not "%DO%"=="release" goto have_cfg
if exist release.cfg goto have_cfg
echo Installed copies look for updates on GitHub. Make a public repository there first.
echo Type its name like this: HolyJSP/orbyte
set "REPO="
set /p "REPO=Repository: "
if not defined REPO goto stopped_cfg
cargo run -q -p orbyte-core --bin release -- setup "%REPO%"
if errorlevel 1 goto failed
:have_cfg

rem release.cfg says where updates live and how to sign. See release.example.cfg.
if exist release.cfg for /f "usebackq eol=# tokens=1* delims==" %%a in ("release.cfg") do set "%%a=%%b"

if /i "%DO%"=="test" (
  cargo test -p orbyte-core
  if errorlevel 1 goto failed
  goto done
)

rem ---- 3. Build ----
echo.
echo Building Orbyte. The first time takes several minutes.
tasklist /fi "imagename eq orbyte.exe" 2>nul | find /i "orbyte.exe" >nul
if not errorlevel 1 (
  echo Orbyte is open. Close it first, then run build.bat again.
  goto failed
)
set "CARGO_TARGET_DIR=%CD%\target"
cargo build --release -p orbyte -p orbyte-camera
if errorlevel 1 goto failed

if not exist "dist\Orbyte" mkdir "dist\Orbyte"
copy /y "target\release\orbyte.exe" "dist\Orbyte\" >nul
if errorlevel 1 goto failed
copy /y "target\release\orbyte_camera.dll" "dist\Orbyte\orbyte-camera.dll" >nul
if errorlevel 1 goto failed
copy /y LICENSE "dist\Orbyte\" >nul
copy /y FDK-AAC-NOTICE.txt "dist\Orbyte\" >nul
copy /y README.md "dist\Orbyte\README.txt" >nul
if not exist "dist\Orbyte\docs" mkdir "dist\Orbyte\docs"
copy /y ui\docs\*.md "dist\Orbyte\docs\" >nul

set "VER="
for /f "delims=" %%v in ('cargo run -q -p orbyte-core --bin release -- version') do set "VER=%%v"
if not defined VER goto failed

if /i "%DO%"=="release" if not defined ORBYTE_ZIP_URL (
  echo release.cfg has no ORBYTE_ZIP_URL. See release.example.cfg.
  goto failed
)
if /i "%DO%"=="release" if not defined SIGN_COMMAND echo No SIGN_COMMAND in release.cfg, so Windows will warn people about this program.
if defined SIGN_COMMAND (
  call %SIGN_COMMAND% "%CD%\dist\Orbyte\orbyte.exe"
  if errorlevel 1 goto failed
  call %SIGN_COMMAND% "%CD%\dist\Orbyte\orbyte-camera.dll"
  if errorlevel 1 goto failed
)

rem ---- 4. Zip ----
set "ZIP="
if /i "%DO%"=="zip" set "ZIP=1"
if /i "%DO%"=="release" set "ZIP=1"
if not defined ZIP goto zipped
powershell -NoProfile -Command "Compress-Archive -Path 'dist\Orbyte' -DestinationPath 'dist\Orbyte-windows.zip' -Force"
if errorlevel 1 goto failed
:zipped

rem ---- 5. Installer ----
set "SETUP="
if /i "%DO%"=="installer" set "SETUP=1"
if /i "%DO%"=="release" set "SETUP=1"
if not defined SETUP goto made_setup
set "NSIS=%ProgramFiles(x86)%\NSIS\makensis.exe"
if exist "%NSIS%" goto have_nsis
echo The installer is made with NSIS, a small free tool that isn't on this PC.
call :ask "Install NSIS now"
if errorlevel 1 goto stopped
winget install --id NSIS.NSIS -e --accept-package-agreements --accept-source-agreements
if not exist "%NSIS%" (
  echo NSIS didn't finish installing. Get it from https://nsis.sourceforge.io, then run this again.
  goto failed
)
:have_nsis
"%NSIS%" /V2 /WX "/DVERSION=%VER%" "/DSRC=%CD%\dist\Orbyte" "/DOUT=%CD%\dist\Orbyte-setup.exe" installer\orbyte.nsi
if errorlevel 1 goto failed
if defined SIGN_COMMAND (
  call %SIGN_COMMAND% "%CD%\dist\Orbyte-setup.exe"
  if errorlevel 1 goto failed
)
echo Made dist\Orbyte-setup.exe
:made_setup

if /i not "%DO%"=="release" goto finished
rem ---- 6. Sign the update and publish ----
cargo run -q -p orbyte-core --bin release -- manifest "dist\Orbyte-windows.zip" "%ORBYTE_ZIP_URL%"
if errorlevel 1 goto failed
cargo run -q -p orbyte-core --bin release -- list "dist\Orbyte-setup.exe" "dist\Orbyte-windows.zip"
if errorlevel 1 goto failed
if not defined ORBYTE_REPO (
  echo Upload dist\Orbyte-setup.exe, Orbyte-windows.zip, SHA256SUMS.txt, SHA256SUMS.txt.sig and orbyte-key.txt first, then update.json.
  goto finished
)
echo.
echo Version %VER% is ready for github.com/%ORBYTE_REPO%
where gh >nul 2>nul
if errorlevel 1 goto by_hand
call :ask "Publish it on GitHub now, for everyone"
if errorlevel 1 goto by_hand
gh release create "v%VER%" "dist\Orbyte-setup.exe" "dist\Orbyte-windows.zip" "dist\SHA256SUMS.txt" "dist\SHA256SUMS.txt.sig" "dist\orbyte-key.txt" "dist\update.json" --repo "%ORBYTE_REPO%" --title "Orbyte %VER%" --notes-file "dist\release-page.md"
if errorlevel 1 goto by_hand
echo Published. Installed copies see it the next time they check.
goto finished
:by_hand
echo Make a release with the tag v%VER% on this page and add these six files from the dist folder:
echo   Orbyte-setup.exe, Orbyte-windows.zip, SHA256SUMS.txt, SHA256SUMS.txt.sig, orbyte-key.txt and update.json
echo Paste dist\release-page.md as its description.
echo   https://github.com/%ORBYTE_REPO%/releases/new?tag=v%VER%
:finished
echo.
echo Done. Orbyte is in %CD%\dist\Orbyte
if /i "%DO%"=="run" (
  start "" "dist\Orbyte\orbyte.exe"
  exit /b 0
)
start "" "%CD%\dist\Orbyte"
goto done

:ask
choice /c YN /n /m "%~1? [Y/N] "
if errorlevel 2 exit /b 1
exit /b 0

:stopped
echo Nothing was installed.
goto failed
:stopped_cfg
echo No repository was given.
goto failed
:failed
echo.
echo Orbyte was not built. If you're stuck, copy the text above into the Discord: https://discord.gg/CqbzRCGZBA
pause
exit /b 1
:done
echo.
pause
exit /b 0
