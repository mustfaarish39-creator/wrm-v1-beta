================================================================
  WRM v1 Beta 12 - Windows Replacement Manager / Minimal Shell
  By M Networks Global (Projects Release)
================================================================

1. WHAT'S NEW IN WRM v1 BETA 12
-------------------------------
- Authentic Windows 11 Dark Mica Across ALL Components (Zero Neon):
  Every built-in view and overlay (Desktop, Start Menu, All apps, Quick
  Settings, Dynamic Live Pill, Clipboard History, Task View / Alt+Q Switcher,
  Files, Task Manager, Notepad, Calculator, Sticky Notes, Settings, Photo,
  Paint, and Media Player) uses official Windows 11 Dark Mica (#242424) and
  calm WinUI 3 Fluent accents (#0067c0 / #76b9ed) with crisp 48x48 icons.
- Razor-Sharp 48x48 Desktop Icons & 2-Line Labels (Zero Blur):
  Upgraded PrivateExtractIconsW (48x48), IShellItemImageFactory (48x48),
  native HICON BITMAP sizing, and Lanczos3 downscaling so Desktop icons
  match Windows 11's crisp 48x48 grid across up to 21 desktop shortcuts (3 cols)
  plus Start Menu tiles (32x32) and Taskbar icons (24x24, exact 2:1 scale).
- Full 3rd-Party App Icon Extraction (Win32, .lnk, .url & UWP/Store Apps):
  4-stage icon extractor (IShellItemImageFactory + IShellLinkW + .url +
  shell:AppsFolder) renders real icons on Desktop, Start Menu Pinned Row 3,
  Start Menu 'All apps >', Search results, Switcher & live Taskbar windows.
- Exact Windows 11 Visual Polish (< 50 MB RAM):
  Clean drop-shadow Desktop icon labels (no gray boxes), 48px centered Acrylic
  Taskbar with live running app indicators, Start Menu with %USERNAME% footer,
  3x2 Fluent Quick Settings tile grid, Notification Bell & Show Desktop sliver.
- True Zero-GPU Software Compositing (< 50 MB RAM on all Windows PCs):
  Pure CPU software renderer + 1280x720 capped wallpaper + EmptyWorkingSet trim
  keeps Task Manager RAM strictly under 50 MB without environment flags.
- Automatic Old-Services RAM Shield:
  Installing WRM (Install.bat) or clicking "Stop Old Services (Save RAM)"
  in Settings backs up your PC state (%APPDATA%\WRM\services_backup.json)
  and stops heavy background Windows services & shell hosts so they stop
  consuming RAM while WRM is active:
    * Processes stopped: Widgets, WidgetService, SearchHost,
      StartMenuExperienceHost, ShellExperienceHost
    * Services disabled/manual: DiagTrack, SysMain, WSearch, DoSvc,
      MapsBroker, RetailDemo, WerSvc, Xbox background services
    * Policies: Widgets/News disabled, Cortana & Edge Startup Boost off
  Running Uninstall.bat or "Restore Old Services" puts everything back!
- Floating Glass Islands & Cursor Auto-Hide Dock (Pin or Auto).
- Dynamic Center Pill (1-click OTP copy, Timer, Audio Wave, AI Quota Rings).
- Lazy On-Demand RAM + EmptyWorkingSet idle trim.
- Crash-Guard (--guard / --try / --restore) & Live Window Switcher.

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
  WRM.exe --settings      -> Quick Settings Hub & Service RAM Shield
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
