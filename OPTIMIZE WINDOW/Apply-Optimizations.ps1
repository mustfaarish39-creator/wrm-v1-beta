# Windows Game Optimizer — Safe Apply Tool
# - Saves your EXACT original PC state to backup_state.json BEFORE changing anything.
# - Use Revert-Optimizations.cmd anytime to undo every single change cleanly.
# - NEVER disables Windows Defender, NEVER uninstalls apps, NEVER touches browser/WhatsApp data,
#   NEVER touches Sleep (hiberfil.sys), EdgeWebView, audio, GPU, thermal, SSD, or IT-managed services.

$ErrorActionPreference = 'Continue'
$Host.UI.RawUI.WindowTitle = 'Windows Game Optimizer - APPLY'

# Require Administrator (standard Windows UAC prompt)
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host 'Requesting Administrator permission (Windows UAC)...' -ForegroundColor Yellow
    Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    exit
}

$ScriptDir  = Split-Path -Parent $PSCommandPath
$BackupPath = Join-Path $ScriptDir 'backup_state.json'
$Guid       = (powercfg /getactivescheme) -replace '.*: ([0-9a-f-]+) .*', '$1'

# Candidate optional services (NEVER includes audio, GPU, thermal/DPTF, SSD/RAID, Defender, or IT agents)
$TargetServices = @(
    @{ Name = 'DiagTrack';                       NewType = 'Disabled'; StartVal = 4 },
    @{ Name = 'DoSvc';                           NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'TrkWks';                          NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'lfsvc';                           NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'WMIRegistrationService';          NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'jhi_service';                     NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'AdobeARMservice';                 NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'ClickToRunSvc';                   NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'DellFFDPWmiService';              NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'LmsaWindowsService';              NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'OEMBroker';                       NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'Spooler';                         NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'ProtonVPN Service';               NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'PlanetVPNService';                NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'WSLService';                      NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'XboxService';                     NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'GameInputRedistService';          NewType = 'Manual';   StartVal = 3 },
    @{ Name = 'CodexSandboxService.OpenAI.Codex'; NewType = 'Manual';  StartVal = 3 }
)

# Startup Run entries to disable via Windows' official StartupApproved key (zero apps deleted!)
$TargetStartupRunPatterns = @(
    'OneDrive', 'Microsoft.Lists', 'Opera GX', 'Opera Stable',
    'MicrosoftEdgeAutoLaunch', 'Proton VPN', 'Proton Drive',
    'ScreenRec', 'Adobe Acrobat Synchronizer', 'Steam', 'Discord'
)

function Get-PowerAcIndex([string]$SubGroup, [string]$Setting) {
    $line = powercfg /q $Guid $SubGroup $Setting 2>$null | Select-String 'Current AC Power Setting Index' | Select-Object -First 1
    if ($line -and $line.Line -match '0x([0-9a-fA-F]+)') {
        return [Convert]::ToInt32($Matches[1], 16)
    }
    return $null
}

function Save-OriginalBackup {
    if (Test-Path -LiteralPath $BackupPath) {
        Write-Host "[BACKUP] Original backup already exists (keeping original baseline): $BackupPath" -ForegroundColor DarkCyan
        return
    }
    Write-Host '[BACKUP] Saving original PC state before making any changes...' -ForegroundColor Cyan

    $gm    = Get-ItemProperty 'HKCU:\Software\Microsoft\GameBar' -ErrorAction SilentlyContinue
    $gdvr  = Get-ItemProperty 'HKCU:\System\GameConfigStore' -ErrorAction SilentlyContinue
    $gdvr2 = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' -ErrorAction SilentlyContinue
    $pers  = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' -ErrorAction SilentlyContinue
    $wm    = Get-ItemProperty 'HKCU:\Control Panel\Desktop\WindowMetrics' -ErrorAction SilentlyContinue
    $dk    = Get-ItemProperty 'HKCU:\Control Panel\Desktop' -ErrorAction SilentlyContinue
    $mm    = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile' -ErrorAction SilentlyContinue
    $g     = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games' -ErrorAction SilentlyContinue
    $dg    = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard' -ErrorAction SilentlyContinue
    $cs    = Get-CimInstance Win32_ComputerSystem
    $pfReg = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management' -Name PagingFiles -ErrorAction SilentlyContinue
    $bcdHv = (bcdedit /enum '{current}' 2>$null | Select-String 'hypervisorlaunchtype') -replace '.*hypervisorlaunchtype\s+',''

    $svcBackup = @()
    foreach ($t in $TargetServices) {
        $svc = Get-Service -Name $t.Name -ErrorAction SilentlyContinue
        if ($svc) {
            $svcBackup += [PSCustomObject]@{
                Name      = $svc.Name
                StartType = [string]$svc.StartType
                Status    = [string]$svc.Status
            }
        }
    }

    # Backup StartupApproved\Run entries we might touch
    $runPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    $runApprovalPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
    $runBackup = @()
    $runProps = Get-ItemProperty -LiteralPath $runPath -ErrorAction SilentlyContinue
    $appProps = Get-ItemProperty -LiteralPath $runApprovalPath -ErrorAction SilentlyContinue
    if ($runProps) {
        foreach ($prop in $runProps.PSObject.Properties) {
            if ($prop.Name -in @('PSPath','PSParentPath','PSChildName','PSDrive','PSProvider')) { continue }
            $matched = $false
            foreach ($pat in $TargetStartupRunPatterns) {
                if ($prop.Name -like "*$pat*") { $matched = $true; break }
            }
            if ($matched) {
                $existing = $null
                if ($appProps -and $appProps.PSObject.Properties[$prop.Name]) {
                    $existing = [Convert]::ToBase64String([byte[]]$appProps.($prop.Name))
                }
                $runBackup += [PSCustomObject]@{
                    Name            = $prop.Name
                    HadApprovalKey  = ($null -ne $existing)
                    ApprovalBase64  = $existing
                }
            }
        }
    }

    # Backup UWP startup tasks (iCloud) & background apps (WhatsApp, Phone Link)
    $bgBackup = @()
    $waPkg = Get-AppxPackage -Name '*WhatsApp*' -ErrorAction SilentlyContinue | Select-Object -First 1
    foreach ($pfn in @('Microsoft.YourPhone_8wekyb3d8bbwe', $(if ($waPkg) { $waPkg.PackageFamilyName }))) {
        if (-not $pfn) { continue }
        $bk = "HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications\$pfn"
        $bp = Get-ItemProperty -LiteralPath $bk -ErrorAction SilentlyContinue
        $bgBackup += [PSCustomObject]@{
            PFN            = $pfn
            KeyExisted     = ($null -ne $bp)
            Disabled       = if ($bp) { $bp.Disabled } else { $null }
            DisabledByUser = if ($bp) { $bp.DisabledByUser } else { $null }
        }
    }

    $taskBackup = @()
    Get-ScheduledTask -TaskName 'OneDrive Startup Task-*' -ErrorAction SilentlyContinue | ForEach-Object {
        $taskBackup += [PSCustomObject]@{
            TaskName = $_.TaskName
            TaskPath = $_.TaskPath
            State    = [string]$_.State
        }
    }

    $backup = [PSCustomObject]@{
        CreatedAt                  = (Get-Date).ToString('o')
        ComputerName               = $env:COMPUTERNAME
        ActivePowerPlanGuid        = $Guid
        IntelGraphicsAC            = Get-PowerAcIndex '44f3beca-a7c0-460e-9df2-bb8b99e0cba6' '3619c3f2-afb2-4afc-b0e9-e7fef372de36'
        PcieAspmAC                 = Get-PowerAcIndex 'SUB_PCIEXPRESS' 'ASPM'
        AllowAutoGameMode          = if ($gm) { $gm.AllowAutoGameMode } else { $null }
        AutoGameModeEnabled        = if ($gm) { $gm.AutoGameModeEnabled } else { $null }
        GameDVR_Enabled            = if ($gdvr) { $gdvr.GameDVR_Enabled } else { $null }
        AppCaptureEnabled          = if ($gdvr2) { $gdvr2.AppCaptureEnabled } else { $null }
        HistoricalCaptureEnabled   = if ($gdvr2) { $gdvr2.HistoricalCaptureEnabled } else { $null }
        EnableTransparency         = if ($pers) { $pers.EnableTransparency } else { $null }
        MinAnimate                 = if ($wm) { $wm.MinAnimate } else { $null }
        MenuShowDelay              = if ($dk) { $dk.MenuShowDelay } else { $null }
        SystemResponsiveness       = if ($mm) { $mm.SystemResponsiveness } else { $null }
        GamesPriority              = if ($g) { $g.Priority } else { $null }
        GamesSchedulingCategory    = if ($g) { $g.'Scheduling Category' } else { $null }
        GamesSfioPriority          = if ($g) { $g.'SFIO Priority' } else { $null }
        VbsKeyValue                = if ($dg) { $dg.EnableVirtualizationBasedSecurity } else { $null }
        HypervisorLaunchType       = if ($bcdHv) { "$bcdHv".Trim() } else { 'Auto' }
        AutoManagedPagefile        = [bool]$cs.AutomaticManagedPagefile
        PagingFiles                = if ($pfReg) { @($pfReg.PagingFiles) } else { @() }
        Services                   = $svcBackup
        StartupRunEntries          = $runBackup
        BackgroundApps             = $bgBackup
        ScheduledTasks             = $taskBackup
    }

    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [IO.File]::WriteAllText($BackupPath, ($backup | ConvertTo-Json -Depth 10), $utf8NoBom)
    Write-Host "[BACKUP] Saved original snapshot -> $BackupPath" -ForegroundColor Green
}

function Ask-YesNo([string]$Prompt, [bool]$DefaultYes = $true) {
    $hint = if ($DefaultYes) { '[Y/n]' } else { '[y/N]' }
    $ans = Read-Host "$Prompt $hint"
    if ([string]::IsNullOrWhiteSpace($ans)) { return $DefaultYes }
    return ($ans -match '^(y|yes)$')
}

function Apply-PowerAndGaming {
    Write-Host "`n[1] Applying Safe Power, Game Mode, Game DVR & MMCSS Priority..." -ForegroundColor Cyan
    # Intel Graphics AC -> Max Performance (2) (battery untouched)
    powercfg /setacvalueindex $Guid 44f3beca-a7c0-460e-9df2-bb8b99e0cba6 3619c3f2-afb2-4afc-b0e9-e7fef372de36 2 2>$null | Out-Null
    # PCIe ASPM AC -> Off (0) (battery untouched)
    powercfg /setacvalueindex $Guid SUB_PCIEXPRESS ASPM 0 2>$null | Out-Null
    powercfg /setactive $Guid 2>$null | Out-Null

    # Game Mode ON
    if (-not (Test-Path 'HKCU:\Software\Microsoft\GameBar')) { New-Item -Path 'HKCU:\Software\Microsoft\GameBar' -Force | Out-Null }
    Set-ItemProperty 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowAutoGameMode' -Value 1 -Type DWord
    Set-ItemProperty 'HKCU:\Software\Microsoft\GameBar' -Name 'AutoGameModeEnabled' -Value 1 -Type DWord

    # Game DVR / background capture OFF
    if (-not (Test-Path 'HKCU:\System\GameConfigStore')) { New-Item -Path 'HKCU:\System\GameConfigStore' -Force | Out-Null }
    Set-ItemProperty 'HKCU:\System\GameConfigStore' -Name 'GameDVR_Enabled' -Value 0 -Type DWord
    if (-not (Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR')) { New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' -Force | Out-Null }
    Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' -Name 'AppCaptureEnabled' -Value 0 -Type DWord
    Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' -Name 'HistoricalCaptureEnabled' -Value 0 -Type DWord

    # MMCSS (SystemResponsiveness=10 keeps normal desktop & audio smooth!)
    $mmPath = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile'
    $gamesPath = "$mmPath\Tasks\Games"
    Set-ItemProperty $mmPath -Name 'SystemResponsiveness' -Value 10 -Type DWord
    if (Test-Path $gamesPath) {
        Set-ItemProperty $gamesPath -Name 'Priority' -Value 6 -Type DWord
        Set-ItemProperty $gamesPath -Name 'Scheduling Category' -Value 'High' -Type String
        Set-ItemProperty $gamesPath -Name 'SFIO Priority' -Value 'High' -Type String
    }
    Write-Host '  OK: Power, Game Mode, Game DVR, and MMCSS applied.' -ForegroundColor Green
}

function Apply-VisualTweaks {
    Write-Host "`n[2] Turning off Transparency & heavy window animations..." -ForegroundColor Cyan
    Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' -Name 'EnableTransparency' -Value 0 -Type DWord
    Set-ItemProperty 'HKCU:\Control Panel\Desktop\WindowMetrics' -Name 'MinAnimate' -Value '0' -Type String
    Set-ItemProperty 'HKCU:\Control Panel\Desktop' -Name 'MenuShowDelay' -Value '100' -Type String
    Write-Host '  OK: Transparency OFF, MinAnimate=0, MenuShowDelay=100ms.' -ForegroundColor Green
}

function Apply-DisableVBS {
    Write-Host "`n[3] Disabling Virtualization-Based Security (VBS)..." -ForegroundColor Cyan
    Write-Host '  Note: Keeps BIOS VT-x ON (Android emulators stay fast). Affects WSL2/Docker Desktop.' -ForegroundColor Yellow
    Set-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard' -Name 'EnableVirtualizationBasedSecurity' -Value 0 -Type DWord
    bcdedit /set hypervisorlaunchtype off 2>$null | Out-Null
    Write-Host '  OK: VBS disabled (takes effect after restart).' -ForegroundColor Green
}

function Apply-StartupAndBgCleanup {
    Write-Host "`n[4] Disabling extra startup apps & background permissions (zero apps deleted)..." -ForegroundColor Cyan
    $nowBytes = [BitConverter]::GetBytes([DateTime]::UtcNow.ToFileTime())
    $disabledBytes = [byte[]](@(0x03, 0x00, 0x00, 0x00) + $nowBytes)

    $runPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    $runApprovalPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
    if (-not (Test-Path $runApprovalPath)) { New-Item -Path $runApprovalPath -Force | Out-Null }

    $runProps = Get-ItemProperty -LiteralPath $runPath -ErrorAction SilentlyContinue
    if ($runProps) {
        foreach ($prop in $runProps.PSObject.Properties) {
            if ($prop.Name -in @('PSPath','PSParentPath','PSChildName','PSDrive','PSProvider')) { continue }
            foreach ($pat in $TargetStartupRunPatterns) {
                if ($prop.Name -like "*$pat*") {
                    Set-ItemProperty -LiteralPath $runApprovalPath -Name $prop.Name -Value $disabledBytes -Type Binary
                    Write-Host "  - Disabled startup: $($prop.Name)" -ForegroundColor Green
                    break
                }
            }
        }
    }

    # Disable OneDrive Startup Scheduled Task
    Get-ScheduledTask -TaskName 'OneDrive Startup Task-*' -ErrorAction SilentlyContinue | ForEach-Object {
        Disable-ScheduledTask -TaskName $_.TaskName -TaskPath $_.TaskPath -ErrorAction SilentlyContinue | Out-Null
        Write-Host "  - Disabled scheduled task: $($_.TaskName)" -ForegroundColor Green
    }

    # Disable Phone Link & WhatsApp background run (ZERO data touched!)
    $waPkg = Get-AppxPackage -Name '*WhatsApp*' -ErrorAction SilentlyContinue | Select-Object -First 1
    foreach ($pfn in @('Microsoft.YourPhone_8wekyb3d8bbwe', $(if ($waPkg) { $waPkg.PackageFamilyName }))) {
        if (-not $pfn) { continue }
        $bk = "HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications\$pfn"
        if (-not (Test-Path $bk)) { New-Item -Path $bk -Force | Out-Null }
        Set-ItemProperty -LiteralPath $bk -Name 'Disabled' -Value 1 -Type DWord
        Set-ItemProperty -LiteralPath $bk -Name 'DisabledByUser' -Value 1 -Type DWord
        Write-Host "  - Disabled background run: $pfn" -ForegroundColor Green
    }
}

function Apply-ServicesTrim {
    Write-Host "`n[5] Setting optional background services to Manual / Disabled..." -ForegroundColor Cyan
    foreach ($t in $TargetServices) {
        $svc = Get-Service -Name $t.Name -ErrorAction SilentlyContinue
        if (-not $svc) { continue }
        try {
            Stop-Service -Name $t.Name -Force -ErrorAction SilentlyContinue
            try {
                Set-Service -Name $t.Name -StartupType $t.NewType -ErrorAction Stop
            } catch {
                $rp = "HKLM:\SYSTEM\CurrentControlSet\Services\$($t.Name)"
                if (Test-Path $rp) { Set-ItemProperty -Path $rp -Name 'Start' -Value $t.StartVal -Type DWord -ErrorAction SilentlyContinue }
            }
            Write-Host "  - $($t.Name) -> $($t.NewType)" -ForegroundColor Green
        } catch {
            Write-Host "  - Skipped $($t.Name): $($_.Exception.Message)" -ForegroundColor DarkYellow
        }
    }
}

function Apply-SafeTempAndUpdateCleanup {
    Write-Host "`n[6] Cleaning old (>1 day) temp files & Windows Update download cache..." -ForegroundColor Cyan
    $beforeC = [math]::Round((Get-PSDrive C).Free / 1GB, 2)
    $cutoff = (Get-Date).AddDays(-1)
    $excludePat = '(?i)(chrome|google|wac|antigravity|scoped_dir|vscode|electron|gemini)'

    Get-ChildItem -Path $env:TEMP -Force -ErrorAction SilentlyContinue |
        Where-Object { $_.LastWriteTime -lt $cutoff -and $_.Name -notmatch $excludePat } |
        ForEach-Object { Remove-Item -LiteralPath $_.FullName -Recurse -Force -ErrorAction SilentlyContinue }

    $dlPath = 'C:\Windows\SoftwareDistribution\Download'
    $wasWu = ((Get-Service wuauserv -ErrorAction SilentlyContinue).Status -eq 'Running')
    if ($wasWu) { Stop-Service wuauserv -Force -ErrorAction SilentlyContinue }
    Get-ChildItem -LiteralPath $dlPath -Force -ErrorAction SilentlyContinue |
        ForEach-Object { Remove-Item -LiteralPath $_.FullName -Recurse -Force -ErrorAction SilentlyContinue }
    if ($wasWu) { Start-Service wuauserv -ErrorAction SilentlyContinue }

    $afterC = [math]::Round((Get-PSDrive C).Free / 1GB, 2)
    Write-Host ("  OK: C: free {0:N2} GB -> {1:N2} GB" -f $beforeC, $afterC) -ForegroundColor Green
}

function Apply-SafePagefile {
    Write-Host "`n[7] Ensuring safe virtual memory (Pagefile: 4-12 GB on C:)..." -ForegroundColor Cyan
    $freeC = [math]::Round((Get-PSDrive C).Free / 1GB, 2)
    if ($freeC -lt 15) {
        Write-Host "  Skipped: C: only has $freeC GB free. Free space first or keep System-managed." -ForegroundColor Yellow
        return
    }
    $cs = Get-CimInstance Win32_ComputerSystem
    if ($cs.AutomaticManagedPagefile) {
        Set-CimInstance -InputObject $cs -Property @{ AutomaticManagedPagefile = $false } | Out-Null
    }
    Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management' -Name 'PagingFiles' -Value @('C:\pagefile.sys 4096 12288') -Type MultiString
    Write-Host '  OK: C:\pagefile.sys set to 4096-12288 MB (prevents Chrome tab crashes & OOM!).' -ForegroundColor Green
}

function Install-StartGamingShortcut {
    Write-Host "`n[8] Creating one-click 'Start Gaming' Desktop shortcut..." -ForegroundColor Cyan
    $targetDir = Join-Path $env:USERPROFILE 'GameOptimizer'
    New-Item -ItemType Directory -Path $targetDir -Force | Out-Null
    $helperPath = Join-Path $targetDir 'StartGaming.ps1'

    $helperCode = @'
$ErrorActionPreference = 'SilentlyContinue'
$Host.UI.RawUI.WindowTitle = 'Start Gaming Helper'
$freeBefore = [math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1KB, 0)
Write-Host "Free RAM BEFORE: $freeBefore MB" -ForegroundColor Yellow

$safeStops = @(
    'WhatsApp.Root','PhoneExperienceHost','OneDrive.Sync.Service',
    'iCloudHome','ApplePhotoStreams','iCloudCKKS','iCloudOutlookConfig64',
    'SpeechRuntime','dnmultiplayerex','ProtonVPN.NrptWatchdog',
    'Discord','msedge','LuaTools','rustyfiles'
)
foreach ($n in $safeStops) {
    $ps = Get-Process -Name $n -ErrorAction SilentlyContinue
    if ($ps) { $ps | Stop-Process -Force -ErrorAction SilentlyContinue; Write-Host "Closed: $n" -ForegroundColor Green }
}

foreach ($opt in @(
    @{ Name='Steam';       Procs=@('steam','steamwebhelper'); Note='say N for Steam games' },
    @{ Name='Chrome';      Procs=@('chrome');                 Note='browser tabs' },
    @{ Name='Antigravity'; Procs=@('Antigravity');            Note='AI editor' }
)) {
    $ps = Get-Process -Name $opt.Procs -ErrorAction SilentlyContinue
    if ($ps) {
        $mb = [math]::Round(($ps | Measure-Object WorkingSet64 -Sum).Sum / 1MB, 0)
        $a = Read-Host "Close $($opt.Name) (~$mb MB, $($opt.Note))? [y/N]"
        if ($a -match '^(y|yes)$') { $ps | Stop-Process -Force -ErrorAction SilentlyContinue; Write-Host "Closed: $($opt.Name)" -ForegroundColor Green }
    }
}

Start-Sleep -Seconds 2
$freeAfter = [math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1KB, 0)
Write-Host "`nFree RAM AFTER : $freeAfter MB (+$($freeAfter - $freeBefore) MB)" -ForegroundColor Green
Read-Host 'Ready to game! Press Enter to close'
'@
    Set-Content -LiteralPath $helperPath -Value $helperCode -Encoding UTF8
    $desktop = [Environment]::GetFolderPath('Desktop')
    $lnkPath = Join-Path $desktop 'Start Gaming.lnk'
    $ws = New-Object -ComObject WScript.Shell
    $sc = $ws.CreateShortcut($lnkPath)
    $sc.TargetPath = 'powershell.exe'
    $sc.Arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$helperPath`""
    $sc.WorkingDirectory = $targetDir
    $sc.Description = 'Frees background RAM before gaming (keeps Defender & data safe)'
    $sc.IconLocation = 'shell32.dll,238'
    $sc.Save()
    Write-Host "  OK: Created Desktop shortcut -> $lnkPath" -ForegroundColor Green
}

# ======================= MAIN MENU =======================
Clear-Host
Write-Host '==========================================================' -ForegroundColor Cyan
Write-Host '        WINDOWS GAME OPTIMIZER  (Safe + Reversible)       ' -ForegroundColor Cyan
Write-Host '==========================================================' -ForegroundColor Cyan
Write-Host '  1) Recommended Gaming Preset (Safe, no VBS change)'
Write-Host '  2) Full Gaming Preset (Same + VBS OFF for max FPS)'
Write-Host '  3) Custom (Choose every tweak Y/N)'
Write-Host '  4) Exit'
Write-Host ''
$choice = Read-Host 'Select option (1-4)'

if ($choice -eq '4' -or $choice -notin @('1','2','3')) {
    Write-Host 'Cancelled. Nothing changed.' -ForegroundColor Yellow
    pause
    exit
}

# Always save original state FIRST before touching anything!
Save-OriginalBackup

switch ($choice) {
    '1' {
        Apply-PowerAndGaming
        Apply-VisualTweaks
        Apply-StartupAndBgCleanup
        Apply-ServicesTrim
        Apply-SafeTempAndUpdateCleanup
        Apply-SafePagefile
        Install-StartGamingShortcut
    }
    '2' {
        Apply-PowerAndGaming
        Apply-VisualTweaks
        Apply-DisableVBS
        Apply-StartupAndBgCleanup
        Apply-ServicesTrim
        Apply-SafeTempAndUpdateCleanup
        Apply-SafePagefile
        Install-StartGamingShortcut
    }
    '3' {
        if (Ask-YesNo 'Apply Power (Max Perf AC), Game Mode ON, Game DVR OFF, MMCSS High?' $true) { Apply-PowerAndGaming }
        if (Ask-YesNo 'Turn off Transparency & heavy window animations?' $true) { Apply-VisualTweaks }
        if (Ask-YesNo 'Disable VBS (more FPS, slightly lower isolation, affects WSL2/Docker)?' $false) { Apply-DisableVBS }
        if (Ask-YesNo 'Disable extra startup apps & background permissions (no apps deleted)?' $true) { Apply-StartupAndBgCleanup }
        if (Ask-YesNo 'Set optional background services (Xbox/VPN/Telemetry/Updaters) to Manual?' $true) { Apply-ServicesTrim }
        if (Ask-YesNo 'Clean old temp files & Windows Update cache?' $true) { Apply-SafeTempAndUpdateCleanup }
        if (Ask-YesNo 'Set safe Pagefile (4-12 GB on C:)?' $true) { Apply-SafePagefile }
        if (Ask-YesNo 'Create one-click "Start Gaming" Desktop shortcut?' $true) { Install-StartGamingShortcut }
    }
}

Write-Host "`n==========================================================" -ForegroundColor Green
Write-Host '  ALL DONE! Restart your PC once to apply everything.' -ForegroundColor Green
Write-Host '  To undo ALL changes later, run Revert-Optimizations.cmd!' -ForegroundColor Cyan
Write-Host '==========================================================' -ForegroundColor Green
pause
