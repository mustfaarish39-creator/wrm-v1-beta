================================================================
  WRM v1 Beta 13 - Windows Replacement Manager / Minimal Shell
  By M Networks Global (Projects Release)
================================================================

1. WHAT'S NEW IN WRM v1 BETA 13
-------------------------------
- 100% Native Windows 11 Keyboard Shortcuts Preserved:
  Every Windows feature replaced by WRM keeps its original Windows shortcut:
    * Win key / Ctrl + Esc         -> Start Menu
    * Win + S / Win + Q / Win + R  -> Search & Run (plus Alt + Space)
    * Win + E                      -> File Explorer (Files)
    * Ctrl + Shift + Esc           -> Task & Resource Manager
    * Win + I                      -> Quick Settings & Shell Hub
    * Win + A / Win + X            -> Quick Settings Flyout
    * Win + N / Win + W            -> Notifications / Dynamic Live Pill
    * Win + V                      -> Clipboard History
    * Win + . / Win + ;            -> Symbol / Emoji Picker
    * Win + Shift + S / PrintScreen-> Screen Clipper
    * Win + Tab / Ctrl+Alt+Tab     -> Task View & Window Switcher (+ Alt+Q)
    * Win + D / Win + M            -> Show Desktop / Minimize All
    * Win + B / Win + T            -> Focus / Reveal Taskbar
    * Win + Enter                  -> Terminal (PowerShell / cmd)
    * Win + L                      -> Lock Screen (Windows native)
    * Esc                          -> Close active Start / Flyout overlay
- Authentic Windows 11 Dark Mica Across ALL 16 Components (Zero Neon)
  & Razor-Sharp 48x48 Icons (< 50 MB RAM on all Windows 10/11 PCs).
- Automatic Old-Services RAM Shield:
  Installing WRM (Install.bat) or clicking "Stop Old Services (Save RAM)"
  in Settings backs up your PC state (%APPDATA%\WRM\services_backup.json)
  and stops heavy background Windows services & shell hosts.
  Running Uninstall.bat or "Restore Old Services" puts everything back!

2. EMERGENCY RECOVERY (ALWAYS AVAILABLE)
----------------------------------------
Press  Ctrl + Alt + Shift + E  at ANY time to launch
C:\Windows\explorer.exe immediately. You can also run:
  WRM.exe --restore

3. TEST MODE & CLI SUBCOMMANDS
------------------------------
  WRM.exe --try           -> Safe side-by-side preview (zero system changes)
  WRM.exe                 -> Resident Windows 11 Minimal Shell (+ --guard)
  WRM.exe --launcher      -> Search & Launcher (Win / Win+S / Alt+Space)
  WRM.exe --files         -> Tabbed File Manager (Win+E)
  WRM.exe --taskmgr       -> Task & Resource Manager (Ctrl+Shift+Esc)
  WRM.exe --notepad file  -> Tabbed Code & Text Editor
  WRM.exe --calc          -> Scientific Calculator & Focus Timers
  WRM.exe --notes         -> Rich Sticky Notes (%APPDATA%\WRM\notes.json)
  WRM.exe --photo file    -> Fast Gallery & Image Viewer
  WRM.exe --paint file    -> Sketch & Screenshot Annotator
  WRM.exe --play file     -> Media Foundation Player (mfplay.dll)
  WRM.exe --settings      -> Quick Settings Hub & Service RAM Shield (Win+I)
  WRM.exe --restore       -> Instant explorer.exe recovery

4. FULL INSTALL & UNINSTALL
---------------------------
- Double-click Install.bat to install WRM.exe to C:\Program Files\WRM\,
  enable the Old-Services RAM Shield, set Winlogon\Shell, and register
  file associations.
- Double-click Uninstall.bat anytime to restore explorer.exe AND restore
  all backed-up Windows services/policies immediately.

5. INCLUDED BONUS: OPTIMIZE WINDOW
----------------------------------
Open the  OPTIMIZE WINDOW\  folder for gaming/system tuning presets.
