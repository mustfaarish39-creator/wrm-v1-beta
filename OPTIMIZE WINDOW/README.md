# Windows Game Optimizer (Safe Apply + Full Revert)

A lightweight, **100% transparent**, zero-dependency Windows 10/11 gaming optimization toolkit. No Python, Node, or installer required—just double-click `.cmd` files!

## Files Included
- **`Apply-Optimizations.cmd`** — Applies optimizations after saving your PC's exact original state into `backup_state.json`.
  - **1) Recommended Gaming Preset** *(safe, keeps VBS unchanged)*
  - **2) Full Gaming Preset** *(same + VBS OFF for extra FPS)*
  - **3) Custom Mode** *(pick every tweak Y/N)*
- **`Revert-Optimizations.cmd`** — Reads `backup_state.json` and restores **every single setting** back to how your PC originally was!

## What `Apply-Optimizations.cmd` Optimizes
1. **Power & Gaming:** GPU/Intel Graphics AC → Max Performance, PCIe ASPM AC → Off, Game Mode ON, Game DVR OFF, MMCSS `SystemResponsiveness = 10` & `Tasks\Games` Priority High *(keeps normal desktop & audio smooth, battery settings untouched)*.
2. **UI Snappiness:** Transparency OFF, `MinAnimate = 0`, `MenuShowDelay = 100 ms`.
3. **Optional VBS OFF:** Only in Option 2 or Custom *(keeps BIOS VT-x ON for Android emulators; note WSL2/Docker Desktop need VBS/Hyper-V)*.
4. **Startup & Background Cleanup:** Disables extra startup apps via Windows' official `StartupApproved` keys + disables Phone Link/WhatsApp background running + OneDrive Startup Task *(zero apps uninstalled, zero data touched)*.
5. **Optional Services Trim:** Sets non-essential services (`DiagTrack`, `DoSvc`, `TrkWks`, `lfsvc`, Xbox/Gaming helpers, unused VPNs, updaters, `Spooler`, etc.) to `Manual`/`Disabled`.
6. **Safe Cleanup:** Deletes old (>1 day) non-browser temp files and `SoftwareDistribution\Download` cache.
7. **Safe Pagefile Check:** Ensures `C:\pagefile.sys` is `4096–12288 MB` (4–12 GB) so 8 GB RAM PCs don't get Chrome tab crashes / Low Virtual Memory errors!
8. **Desktop Shortcut:** Creates `Start Gaming.lnk` to quickly close extra background apps before gaming (asks `y/N` before closing Steam, Chrome, or Antigravity).

## Safety Guarantees
- **NEVER** disables Windows Defender
- **NEVER** uninstalls any app or deletes personal/browser/WhatsApp data
- **NEVER** touches `hiberfil.sys` (Sleep/Fast Startup), `EdgeWebView`, audio, GPU, thermal (`esif_uf`/`dptf`), SSD/RAID, or IT-managed (`ManageEngine`) services
- Keeps the original `backup_state.json` intact even if you run Apply more than once

## How to Share
Copy the whole `WindowsGameOptimizer` folder to a friend's PC and tell them to double-click **`Apply-Optimizations.cmd`**. Keep `backup_state.json` inside the same folder so **`Revert-Optimizations.cmd`** can undo everything anytime!
