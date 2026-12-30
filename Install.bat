@echo off
setlocal EnableExtensions
title WRM v1 Beta 13 - Installer & Service RAM Shield

:: Self-elevate to Administrator via UAC
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo Requesting Administrator permissions...
    powershell -NoProfile -ExecutionPolicy Bypass -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b
)

set "SRC_DIR=%~dp0"
set "INSTALL_DIR=C:\Program Files\WRM"
set "DATA_DIR=%APPDATA%\WRM"
set "BACKUP_REG=%DATA_DIR%\registry_backup.reg"

echo ============================================================
echo     WRM v1 Beta 13 (Windows Replacement + Service Shield)
echo ============================================================
echo.

if not exist "%SRC_DIR%WRM.exe" (
    echo [ERROR] WRM.exe was not found next to Install.bat!
    echo Please download WRM-v1-Beta13-win64.zip from M APP BUILDER STORE.
    echo.
    pause
    exit /b 1
)

echo [1/5] Copying WRM.exe and Service Shield scripts to %INSTALL_DIR%...
if not exist "%INSTALL_DIR%" mkdir "%INSTALL_DIR%"
if not exist "%DATA_DIR%" mkdir "%DATA_DIR%"
copy /Y "%SRC_DIR%WRM.exe" "%INSTALL_DIR%\WRM.exe" >nul
if exist "%SRC_DIR%Enable-Service-Shield.ps1" copy /Y "%SRC_DIR%Enable-Service-Shield.ps1" "%INSTALL_DIR%\Enable-Service-Shield.ps1" >nul
if exist "%SRC_DIR%Restore-Service-Shield.ps1" copy /Y "%SRC_DIR%Restore-Service-Shield.ps1" "%INSTALL_DIR%\Restore-Service-Shield.ps1" >nul
if exist "%SRC_DIR%assets\icon.ico" (
    if not exist "%INSTALL_DIR%\assets" mkdir "%INSTALL_DIR%\assets"
    copy /Y "%SRC_DIR%assets\icon.ico" "%INSTALL_DIR%\assets\icon.ico" >nul
)

echo [2/5] Backing up existing Winlogon & file associations to %DATA_DIR%...
if not exist "%BACKUP_REG%" (
    reg export "HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon" "%DATA_DIR%\winlogon_backup.reg" /y >nul 2>&1
    reg export "HKCU\Software\Classes" "%DATA_DIR%\classes_backup.reg" /y >nul 2>&1
    (
        echo Windows Registry Editor Version 5.00
        echo ; WRM v1 Beta 13 backup saved on %DATE% %TIME%
    ) > "%BACKUP_REG%"
)

echo [3/5] Setting per-user Winlogon Shell to WRM.exe...
reg add "HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon" /v Shell /t REG_SZ /d "\"%INSTALL_DIR%\WRM.exe\"" /f >nul

echo [4/5] Registering CLI file associations...
call :assoc_file ".txt"  "WRM.Notepad" "--notepad"
call :assoc_file ".log"  "WRM.Notepad" "--notepad"
call :assoc_file ".md"   "WRM.Notepad" "--notepad"
call :assoc_file ".png"  "WRM.Photo"   "--photo"
call :assoc_file ".jpg"  "WRM.Photo"   "--photo"
call :assoc_file ".jpeg" "WRM.Photo"   "--photo"
call :assoc_file ".webp" "WRM.Photo"   "--photo"
call :assoc_file ".bmp"  "WRM.Photo"   "--photo"
call :assoc_file ".mp3"  "WRM.Play"    "--play"
call :assoc_file ".wav"  "WRM.Play"    "--play"
call :assoc_file ".mp4"  "WRM.Play"    "--play"
call :assoc_file ".mkv"  "WRM.Play"    "--play"

echo [5/5] Enabling WRM Service RAM Shield (stopping heavy old Windows services)...
if exist "%INSTALL_DIR%\Enable-Service-Shield.ps1" (
    powershell -NoProfile -ExecutionPolicy Bypass -File "%INSTALL_DIR%\Enable-Service-Shield.ps1" -Silent
)

echo.
echo ============================================================
echo   WRM v1 Beta 13 installed to: %INSTALL_DIR%\WRM.exe
echo   Old Windows Services backed up ^& stopped to save RAM!
echo   Emergency Recovery Key  : Ctrl + Alt + Shift + E
echo   To restore Explorer ^& Services: Run Uninstall.bat anytime!
echo ============================================================
echo.
set /p RESTART="Sign out now to switch desktop to WRM v1 Beta 13? (Y/N): "
if /I "%RESTART%"=="Y" shutdown /l
pause
exit /b 0

:assoc_file
set "EXT=%~1"
set "PROGID=%~2"
set "FLAG=%~3"
reg add "HKCU\Software\Classes\%EXT%" /ve /t REG_SZ /d "%PROGID%" /f >nul
reg add "HKCU\Software\Classes\%PROGID%\shell\open\command" /ve /t REG_SZ /d "\"%INSTALL_DIR%\WRM.exe\" %FLAG% \"%%1\"" /f >nul
if exist "%INSTALL_DIR%\assets\icon.ico" (
    reg add "HKCU\Software\Classes\%PROGID%\DefaultIcon" /ve /t REG_SZ /d "\"%INSTALL_DIR%\assets\icon.ico\",0" /f >nul
)
exit /b 0
