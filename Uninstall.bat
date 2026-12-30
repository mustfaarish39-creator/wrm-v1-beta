@echo off
setlocal EnableExtensions
title WRM v1 Beta 13 - Uninstaller & Full Recovery

:: Self-elevate to Administrator via UAC
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo Requesting Administrator permissions...
    powershell -NoProfile -ExecutionPolicy Bypass -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b
)

set "INSTALL_DIR=C:\Program Files\WRM"
set "DATA_DIR=%APPDATA%\WRM"
set "SRC_DIR=%~dp0"

echo ============================================================
echo    WRM v1 Beta 13 - Uninstaller & Full Desktop Recovery
echo ============================================================
echo.

echo [1/5] Stopping WRM.exe if running...
taskkill /F /IM WRM.exe >nul 2>&1

echo [2/5] Restoring Windows explorer.exe Shell...
reg delete "HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon" /v Shell /f >nul 2>&1
if exist "%DATA_DIR%\winlogon_backup.reg" (
    reg import "%DATA_DIR%\winlogon_backup.reg" >nul 2>&1
)

echo [3/5] Restoring backed-up file associations...
for %%P in (WRM.Notepad WRM.Photo WRM.Play) do (
    reg delete "HKCU\Software\Classes\%%P" /f >nul 2>&1
)
if exist "%DATA_DIR%\classes_backup.reg" (
    reg import "%DATA_DIR%\classes_backup.reg" >nul 2>&1
)

echo [4/5] Restoring backed-up Windows services & policies...
if exist "%INSTALL_DIR%\Restore-Service-Shield.ps1" (
    powershell -NoProfile -ExecutionPolicy Bypass -File "%INSTALL_DIR%\Restore-Service-Shield.ps1" -Silent
) else if exist "%SRC_DIR%Restore-Service-Shield.ps1" (
    powershell -NoProfile -ExecutionPolicy Bypass -File "%SRC_DIR%Restore-Service-Shield.ps1" -Silent
)

echo [5/5] Removing %INSTALL_DIR% and restarting explorer.exe...
if exist "%INSTALL_DIR%" rmdir /S /Q "%INSTALL_DIR%"
start "" "C:\Windows\explorer.exe"

echo.
echo ============================================================
echo   DONE! Stock Windows explorer.exe & services restored.
echo   Your user notes/settings remain safe in: %DATA_DIR%
echo ============================================================
echo.
pause
exit /b 0
