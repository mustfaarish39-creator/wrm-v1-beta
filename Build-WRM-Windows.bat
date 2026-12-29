@echo off
setlocal EnableExtensions
title Build WRM v1 Beta (Windows x64)

echo ============================================================
echo     Building WRM v1 Beta (Rust + Slint, +crt-static)
echo ============================================================
echo.

where cargo >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Rust/Cargo not found. Install from https://rustup.rs/
    pause
    exit /b 1
)

rustup target add x86_64-pc-windows-msvc >nul 2>&1
cargo build --release --target x86_64-pc-windows-msvc
if %errorlevel% neq 0 (
    echo [ERROR] Build failed. Check compiler output above.
    pause
    exit /b 1
)

if not exist "dist\bundle" mkdir "dist\bundle"
copy /Y "target\x86_64-pc-windows-msvc\release\WRM.exe" "WRM.exe" >nul
copy /Y "WRM.exe" "dist\bundle\WRM.exe" >nul
copy /Y "Install.bat" "dist\bundle\" >nul
copy /Y "Uninstall.bat" "dist\bundle\" >nul
copy /Y "README.txt" "dist\bundle\" >nul
copy /Y "store_manifest.json" "dist\bundle\" >nul
xcopy /E /I /Y "assets" "dist\bundle\assets" >nul
if exist "OPTIMIZE WINDOW" xcopy /E /I /Y "OPTIMIZE WINDOW" "dist\bundle\OPTIMIZE WINDOW" >nul

powershell -NoProfile -Command "Compress-Archive -Path 'dist\bundle\*' -DestinationPath 'dist\WRM-v1-Beta-win64.zip' -Force"
echo.
echo [SUCCESS] Built WRM.exe and dist\WRM-v1-Beta-win64.zip!
pause
