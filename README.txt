================================================================
  WRM v1 Beta - Windows Replacement Manager / Minimal Shell
  By M Networks Global (Projects Release)
================================================================

1. WHAT IS WRM v1 BETA?
-----------------------
WRM is a lightweight, portable Windows 10/11 desktop shell and
built-in utility suite written in Rust + Slint (zero Chromium /
Electron bloat). It targets < 70 MB idle RAM for the resident
shell and 80-150 MB active with multiple utilities open.

2. EMERGENCY RECOVERY (ALWAYS AVAILABLE)
----------------------------------------
Press  Ctrl + Alt + Shift + E  at ANY time to launch
C:\Windows\explorer.exe immediately. You can never be locked out
of your Windows desktop.

3. TEST MODE (Safe, No System Changes)
--------------------------------------
Double-click WRM.exe (or run from PowerShell/CMD with flags):
  WRM.exe                 -> Resident glass taskbar & shell
  WRM.exe --launcher      -> Spotlight command launcher (Alt+Space)
  WRM.exe --files         -> Tabbed File Manager (Win+E)
  WRM.exe --taskmgr       -> Task & Resource Manager (Ctrl+Shift+Esc)
  WRM.exe --notepad file  -> Tabbed Code & Text Editor
  WRM.exe --calc          -> Scientific Calculator & Timers
  WRM.exe --notes         -> Rich Sticky Notes (%APPDATA%\WRM\notes.json)
  WRM.exe --photo file    -> Fast Gallery & Image Viewer
  WRM.exe --paint file    -> Sketch & Screenshot Annotator
  WRM.exe --play file     -> Media Foundation Player (mfplay.dll)
  WRM.exe --settings      -> Quick Settings Hub & .cpl applets

4. FULL INSTALL (Replace explorer.exe Shell)
--------------------------------------------
- If this bundle does not yet contain WRM.exe (source release):
  Run Build-WRM-Windows.bat on a Windows PC with Rust installed,
  OR push this folder to GitHub to build via the included workflow
  (.github/workflows/build-windows.yml).
- Once WRM.exe is in this folder, double-click Install.bat:
  * Copies WRM.exe to C:\Program Files\WRM\
  * Backs up registry keys to %APPDATA%\WRM\
  * Sets per-user Winlogon Shell -> WRM.exe
  * Registers file associations (.txt .log .md .png .jpg .jpeg
    .webp .bmp .mp3 .wav .mp4 .mkv)
  * Prompts to sign out to activate WRM v1 Beta.

5. UNINSTALL & INSTANT RESTORE
------------------------------
Double-click Uninstall.bat anytime to restore explorer.exe,
restore your backed-up registry keys, delete C:\Program Files\WRM\,
and restart the stock Windows desktop immediately.

6. INCLUDED BONUS: OPTIMIZE WINDOW
----------------------------------
Open the  OPTIMIZE WINDOW\  folder for the Safe + Reversible
Windows Game Optimizer toolkit and full step-by-step guide
(OPTIMIZE-WINDOW-GUIDE.md).

7. KEYBOARD SHORTCUTS
---------------------
  Alt + Space          Spotlight Command Launcher
  Win + E              File Manager
  Ctrl + Shift + Esc   Task & Resource Manager
  Win + I              Quick Settings Hub
  Win + V              Clipboard History (50 items / 15 MB cap)
  Win + .              Symbol & Emoji Picker
  PrintScreen          Interactive Screen Clipper
  Win + Enter          PowerShell / CMD Terminal
  Ctrl+Alt+Shift+E     EMERGENCY: Launch C:\Windows\explorer.exe

8. PORTABILITY & DATA
---------------------
- Zero hardcoded user paths.
- Uses std::env::current_exe() + %APPDATA%\WRM\ for all data.
- Statically links MSVC CRT (+crt-static) in release builds.
