@echo off
setlocal EnableExtensions
title WRM v1 Beta - Uninstaller & Recovery

:: Self-elevate to Administrator via UAC
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo Requesting Administrator permissions...
    powershell -NoProfile -ExecutionPolicy Bypass -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b
)

set "INSTALL_DIR=C:\Program Files\WRM"
set "DATA_DIR=%APPDATA%\WRM"

echo ============================================================
echo        WRM v1 Beta - Uninstaller & Desktop Recovery
echo ============================================================
echo.

echo [1/4] Stopping WRM.exe if running...
taskkill /F /IM WRM.exe >nul 2>&1

echo [2/4] Restoring Windows explorer.exe Shell...
reg delete "HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon" /v Shell /f >nul 2>&1
if exist "%DATA_DIR%\winlogon_backup.reg" (
    reg import "%DATA_DIR%\winlogon_backup.reg" >nul 2>&1
)

echo [3/4] Restoring backed-up file associations...
for %%P in (WRM.Notepad WRM.Photo WRM.Play) do (
    reg delete "HKCU\Software\Classes\%%P" /f >nul 2>&1
)
if exist "%DATA_DIR%\classes_backup.reg" (
    reg import "%DATA_DIR%\classes_backup.reg" >nul 2>&1
)

echo [4/4] Removing %INSTALL_DIR% and restarting explorer.exe...
if exist "%INSTALL_DIR%" rmdir /S /Q "%INSTALL_DIR%"
start "" "C:\Windows\explorer.exe"

echo.
echo ============================================================
echo   DONE! Stock Windows explorer.exe has been restored.
echo   Your user notes/settings remain safe in: %DATA_DIR%
echo ============================================================
echo.
pause
exit /b 0
