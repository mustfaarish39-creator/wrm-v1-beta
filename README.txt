================================================================
  WRM v1 Beta 3 - Windows Replacement Manager / Minimal Shell
  By M Networks Global (Projects Release)
================================================================

1. WHAT'S NEW IN WRM v1 BETA 3
------------------------------
- Floating Glass Islands & Dynamic Center Pill: wallpaper-tinted frosted
  glass islands (Apps Dock, Dynamic Center Pill, Tray/Clock).
- Cursor Auto-Hide Glass Dock: moves out of sight until your cursor moves
  to the bottom edge of the screen (or click "Pin" to lock it open).
- Smart Lazy RAM & WorkingSet Trim: utilities only allocate memory when
  opened and release memory immediately when closed or when dock hides!
- Dynamic Center Pill: 1-click 2FA/OTP copy, Focus Timer, live Audio
  Waveform, AI Plan Quota Rings (Claude/Codex/AI), & Screen Clip shortcut.
- Live Window Switcher (Alt+Q / Ctrl+Alt+Tab / Dock "Switch").
- Crash-Guard & Safe Try Mode: --try tests side-by-side safely; --guard
  automatically restores Windows taskbar if WRM ever exits unexpectedly.

2. EMERGENCY RECOVERY (ALWAYS AVAILABLE)
----------------------------------------
Press  Ctrl + Alt + Shift + E  at ANY time to launch
C:\Windows\explorer.exe immediately. You can also run:
  WRM.exe --restore

3. TEST MODE & CLI SUBCOMMANDS
------------------------------
  WRM.exe --try           -> Safe side-by-side preview (zero system changes)
  WRM.exe                 -> Resident Floating Glass Dock & Shell (+ --guard)
  WRM.exe --launcher      -> Spotlight command launcher (Alt+Space)
  WRM.exe --files         -> Tabbed File Manager (Win+E)
  WRM.exe --taskmgr       -> Task & Resource Manager (Ctrl+Shift+Esc)
  WRM.exe --notepad file  -> Tabbed Code & Text Editor
  WRM.exe --calc          -> Scientific Calculator & Focus Timers
  WRM.exe --notes         -> Rich Sticky Notes (%APPDATA%\WRM\notes.json)
  WRM.exe --photo file    -> Fast Gallery & Image Viewer
  WRM.exe --paint file    -> Sketch & Screenshot Annotator
  WRM.exe --play file     -> Media Foundation Player (mfplay.dll)
  WRM.exe --settings      -> Quick Settings Hub & .cpl applets
  WRM.exe --restore       -> Instant explorer.exe recovery

4. FULL INSTALL & UNINSTALL
---------------------------
- Double-click Install.bat to install WRM.exe to C:\Program Files\WRM\,
  back up registry keys, set Winlogon\Shell, and register file associations.
- Double-click Uninstall.bat anytime to restore explorer.exe immediately.

5. INCLUDED BONUS: OPTIMIZE WINDOW
----------------------------------
Open the  OPTIMIZE WINDOW\  folder for the Safe + Reversible
Windows Game Optimizer toolkit and OPTIMIZE-WINDOW-GUIDE.md.

6. KEYBOARD SHORTCUTS
---------------------
  Alt + Space          Spotlight Command Launcher
  Alt + Q / Ctrl+Alt+Tab Live Window Switcher
  Win + E              File Manager
  Ctrl + Shift + Esc   Task & Resource Manager
  Win + I              Quick Settings Hub
  Win + V / Win + .    Clipboard History & Symbol Picker
  PrintScreen          Interactive Screen Clipper
  Win + Enter          PowerShell / CMD Terminal
  Ctrl+Alt+Shift+E     EMERGENCY: Launch C:\Windows\explorer.exe
