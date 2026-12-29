@echo off
setlocal
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
echo DUB Workbench v0.3.30 - Windows x64 build

where cargo.exe >nul 2>&1 || (echo ERROR: Rust/Cargo not found. & goto failed)

where npm.cmd >nul 2>&1
if errorlevel 1 (
  if not exist "dist\index.html" (echo ERROR: Node.js/npm or prebuilt dist required. & goto failed)
  if not exist "dist\assets\*.js" (echo ERROR: Prebuilt frontend assets missing. & goto failed)
  echo Node.js/npm not found. Using packaged prebuilt frontend.
  goto rust
)

echo [1/4] Installing locked frontend dependencies...
call npm.cmd ci
if errorlevel 1 goto failed

echo [2/4] Typecheck and production frontend...
call npm.cmd run build
if errorlevel 1 goto failed

:rust
pushd src-tauri
echo [3/4] Rust tests...
cargo test --locked --release --lib --features custom-protocol --target x86_64-pc-windows-msvc
if errorlevel 1 (
  popd
  goto failed
)

echo [4/4] Building Windows release...
cargo build --locked --release --features custom-protocol --target x86_64-pc-windows-msvc
if errorlevel 1 (
  popd
  goto failed
)
popd
if not exist "release-v0.3.30" mkdir "release-v0.3.30"
copy /Y "src-tauri\target\x86_64-pc-windows-msvc\release\dub-workbench.exe" "release-v0.3.30\dub-workbench.exe" >nul
if errorlevel 1 goto failed
echo.
echo SUCCESS: "%CD%\release-v0.3.30\dub-workbench.exe"
pause
exit /b 0

:failed
echo.
echo BUILD FAILED. Read the error above. No new release has been published.
pause
exit /b 1
