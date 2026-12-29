# OPTIMIZE WINDOW — Safe & Reversible Windows 10/11 Optimizer

**OPTIMIZE WINDOW** is a lightweight, 100% transparent, zero-dependency Windows 10/11 gaming and RAM optimization toolkit bundled alongside **WRM v1 Beta** inside the **Projects** section of **M APP BUILDER STORE**.

It requires **no Python, Node.js, Rust, or installer** — just extract the folder and double-click the `.cmd` scripts.

---

## What's Inside This Folder
- **`Apply-Optimizations.cmd`** — Main one-click launcher (auto-requests Administrator UAC). Saves your PC's exact original state into `backup_state.json` **before** changing anything.
- **`Apply-Optimizations.ps1`** — Transparent PowerShell script powering the optimizer menu.
- **`Revert-Optimizations.cmd`** — One-click undo launcher. Reads `backup_state.json` and restores **every single setting** back to original.
- **`Revert-Optimizations.ps1`** — Transparent PowerShell revert script.
- **`README.md`** — Original toolkit summary.
- **`OPTIMIZE-WINDOW-GUIDE.md`** — This complete step-by-step guide.

---

## Step-by-Step Guide

### 1. Extract the Folder
Extract `OPTIMIZE-WINDOW.zip` (or open the `OPTIMIZE WINDOW\` folder inside `WRM-v1-Beta-win64.zip`) to a permanent place such as `Desktop\OPTIMIZE WINDOW\` or `Documents\OPTIMIZE WINDOW\`.
> **Important:** Keep `backup_state.json` inside the **same folder** after applying tweaks so `Revert-Optimizations.cmd` can undo every change cleanly anytime.

### 2. Run `Apply-Optimizations.cmd`
1. Double-click **`Apply-Optimizations.cmd`**.
2. Click **Yes** when Windows shows the standard Administrator (UAC) prompt.
3. Choose one of the presets from the menu:
   - **`1) Recommended Gaming Preset`** *(Safest default — boosts performance while leaving VBS untouched)*
   - **`2) Full Gaming Preset`** *(Same optimizations + disables VBS for extra gaming FPS; note WSL2/Docker Desktop require VBS/Hyper-V)*
   - **`3) Custom Mode`** *(Pick every individual tweak Y/N)*
   - **`4) Exit`**
4. Restart your PC once after completion so every power, UI, and service change takes full effect.

### 3. Optional: Use the Desktop `Start Gaming` Shortcut
After applying, check your Desktop for **`Start Gaming.lnk`**. Run it before gaming to free up extra background RAM (it always asks `y/N` before closing Steam, Chrome, or Antigravity).

### 4. Undo Everything Anytime (`Revert-Optimizations.cmd`)
1. Open the same **`OPTIMIZE WINDOW`** folder (containing `backup_state.json`).
2. Double-click **`Revert-Optimizations.cmd`** and accept the UAC prompt.
3. Restart your PC once — every modified setting returns to your exact original state.

---

## What It Optimizes
1. **Power & Gaming:** Sets GPU/Intel Graphics AC power to Max Performance, PCIe ASPM AC to Off, enables Game Mode, disables Game DVR, tunes MMCSS `SystemResponsiveness = 10` and `Tasks\Games` Priority High (battery settings remain untouched).
2. **UI Snappiness:** Disables window transparency, sets `MinAnimate = 0`, and lowers `MenuShowDelay` to `100 ms`.
3. **Optional VBS OFF:** Only in Option `2` or Custom mode (keeps BIOS VT-x enabled for Android emulators).
4. **Startup & Background Cleanup:** Uses Windows' official `StartupApproved` keys to trim extra startup apps and background running for Phone Link / WhatsApp / OneDrive — zero apps uninstalled, zero data deleted.
5. **Optional Non-Essential Services Trim:** Switches optional services (telemetry, delivery optimization, Xbox helpers, unused updaters, `Spooler`, etc.) to `Manual`/`Disabled`.
6. **Safe Temp Cleanup:** Clears old (>1 day) non-browser temp files and `SoftwareDistribution\Download` cache.
7. **Safe Pagefile Sizing:** Checks `C:\pagefile.sys` is `4096–12288 MB` (4–12 GB) to prevent Chrome tab crashes or Low Virtual Memory warnings on 8 GB RAM PCs.

---

## Built-In Safety Guarantees
- **NEVER** disables Windows Defender
- **NEVER** uninstalls apps or deletes personal, browser, or WhatsApp data
- **NEVER** touches `hiberfil.sys` (Sleep/Fast Startup), `EdgeWebView`, audio, GPU, thermal (`esif_uf` / `dptf`), SSD/RAID, or IT-managed (`ManageEngine`) services
- Always preserves your **original** `backup_state.json` even if you run Apply more than once

---

## Best Combined With WRM v1 Beta
- Run **`OPTIMIZE WINDOW`** first to trim Windows background services, startup apps, and power/UI overhead.
- Pair it with **`WRM v1 Beta`** (`explorer.exe` replacement) to keep resident shell RAM low and fast — and remember **`Ctrl + Alt + Shift + E`** launches `C:\Windows\explorer.exe` instantly anytime!
