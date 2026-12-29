# Windows Game Optimizer — Full Revert Tool
# Restores the EXACT original settings saved in backup_state.json
# (or safe Windows defaults if backup_state.json is missing).

$ErrorActionPreference = 'Continue'
$Host.UI.RawUI.WindowTitle = 'Windows Game Optimizer - REVERT'

# Require Administrator (standard Windows UAC prompt)
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host 'Requesting Administrator permission (Windows UAC)...' -ForegroundColor Yellow
    Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    exit
}

$ScriptDir  = Split-Path -Parent $PSCommandPath
$BackupPath = Join-Path $ScriptDir 'backup_state.json'

Clear-Host
Write-Host '==========================================================' -ForegroundColor Yellow
Write-Host '        WINDOWS GAME OPTIMIZER  -  FULL REVERT            ' -ForegroundColor Yellow
Write-Host '==========================================================' -ForegroundColor Yellow

$hasBackup = Test-Path -LiteralPath $BackupPath
$b = $null
if ($hasBackup) {
    $b = Get-Content -LiteralPath $BackupPath -Raw | ConvertFrom-Json
    Write-Host "Found original backup from: $($b.CreatedAt) (PC: $($b.ComputerName))" -ForegroundColor Cyan
} else {
    Write-Host 'No backup_state.json found — will restore standard Windows defaults.' -ForegroundColor DarkYellow
}

$confirm = Read-Host 'Restore all settings back? [Y/n]'
if (-not [string]::IsNullOrWhiteSpace($confirm) -and $confirm -notmatch '^(y|yes)$') {
    Write-Host 'Cancelled. Nothing changed.' -ForegroundColor Yellow
    pause
    exit
}

$Guid = if ($b -and $b.ActivePowerPlanGuid) { $b.ActivePowerPlanGuid } else { (powercfg /getactivescheme) -replace '.*: ([0-9a-f-]+) .*', '$1' }

# 1. Power Plan
Write-Host "`n[1] Restoring Power Plan settings..." -ForegroundColor Cyan
$ig = if ($b -and $null -ne $b.IntelGraphicsAC) { [int]$b.IntelGraphicsAC } else { 1 }
$aspm = if ($b -and $null -ne $b.PcieAspmAC) { [int]$b.PcieAspmAC } else { 2 }
powercfg /setacvalueindex $Guid 44f3beca-a7c0-460e-9df2-bb8b99e0cba6 3619c3f2-afb2-4afc-b0e9-e7fef372de36 $ig 2>$null | Out-Null
powercfg /setacvalueindex $Guid SUB_PCIEXPRESS ASPM $aspm 2>$null | Out-Null
powercfg /setactive $Guid 2>$null | Out-Null
Write-Host "  OK: Intel Graphics AC=$ig, PCIe ASPM AC=$aspm" -ForegroundColor Green

# 2. Game Mode & Game DVR
Write-Host '[2] Restoring Game Mode & Game DVR...' -ForegroundColor Cyan
if ($b -and $null -ne $b.AllowAutoGameMode) { Set-ItemProperty 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowAutoGameMode' -Value ([int]$b.AllowAutoGameMode) -Type DWord -ErrorAction SilentlyContinue }
else { Remove-ItemProperty 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowAutoGameMode' -ErrorAction SilentlyContinue }

if ($b -and $null -ne $b.AutoGameModeEnabled) { Set-ItemProperty 'HKCU:\Software\Microsoft\GameBar' -Name 'AutoGameModeEnabled' -Value ([int]$b.AutoGameModeEnabled) -Type DWord -ErrorAction SilentlyContinue }
else { Remove-ItemProperty 'HKCU:\Software\Microsoft\GameBar' -Name 'AutoGameModeEnabled' -ErrorAction SilentlyContinue }

$gdvrVal = if ($b -and $null -ne $b.GameDVR_Enabled) { [int]$b.GameDVR_Enabled } else { 1 }
Set-ItemProperty 'HKCU:\System\GameConfigStore' -Name 'GameDVR_Enabled' -Value $gdvrVal -Type DWord -ErrorAction SilentlyContinue

if ($b -and $null -ne $b.AppCaptureEnabled) { Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' -Name 'AppCaptureEnabled' -Value ([int]$b.AppCaptureEnabled) -Type DWord -ErrorAction SilentlyContinue }
else { Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' -Name 'AppCaptureEnabled' -ErrorAction SilentlyContinue }

if ($b -and $null -ne $b.HistoricalCaptureEnabled) { Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' -Name 'HistoricalCaptureEnabled' -Value ([int]$b.HistoricalCaptureEnabled) -Type DWord -ErrorAction SilentlyContinue }
else { Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' -Name 'HistoricalCaptureEnabled' -ErrorAction SilentlyContinue }
Write-Host '  OK: Game Mode & Game DVR restored.' -ForegroundColor Green

# 3. Visual Effects & Transparency
Write-Host '[3] Restoring Transparency & animations...' -ForegroundColor Cyan
$trans = if ($b -and $null -ne $b.EnableTransparency) { [int]$b.EnableTransparency } else { 1 }
$minAnim = if ($b -and $null -ne $b.MinAnimate) { [string]$b.MinAnimate } else { '1' }
$msDelay = if ($b -and $null -ne $b.MenuShowDelay) { [string]$b.MenuShowDelay } else { '400' }
Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' -Name 'EnableTransparency' -Value $trans -Type DWord
Set-ItemProperty 'HKCU:\Control Panel\Desktop\WindowMetrics' -Name 'MinAnimate' -Value $minAnim -Type String
Set-ItemProperty 'HKCU:\Control Panel\Desktop' -Name 'MenuShowDelay' -Value $msDelay -Type String
Write-Host "  OK: Transparency=$trans, MinAnimate=$minAnim, MenuShowDelay=$msDelay" -ForegroundColor Green

# 4. MMCSS Priority
Write-Host '[4] Restoring MMCSS Game Priority...' -ForegroundColor Cyan
$mmPath = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile'
$gamesPath = "$mmPath\Tasks\Games"
Set-ItemProperty $mmPath -Name 'SystemResponsiveness' -Value ($(if ($b -and $null -ne $b.SystemResponsiveness) { [int]$b.SystemResponsiveness } else { 20 })) -Type DWord
if (Test-Path $gamesPath) {
    Set-ItemProperty $gamesPath -Name 'Priority' -Value ($(if ($b -and $null -ne $b.GamesPriority) { [int]$b.GamesPriority } else { 2 })) -Type DWord
    Set-ItemProperty $gamesPath -Name 'Scheduling Category' -Value ($(if ($b -and $b.GamesSchedulingCategory) { [string]$b.GamesSchedulingCategory } else { 'Medium' })) -Type String
    Set-ItemProperty $gamesPath -Name 'SFIO Priority' -Value ($(if ($b -and $b.GamesSfioPriority) { [string]$b.GamesSfioPriority } else { 'Normal' })) -Type String
}
Write-Host '  OK: MMCSS restored.' -ForegroundColor Green

# 5. VBS / Hypervisor
Write-Host '[5] Restoring VBS / Hypervisor launch type...' -ForegroundColor Cyan
if ($b -and $null -ne $b.VbsKeyValue) {
    Set-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard' -Name 'EnableVirtualizationBasedSecurity' -Value ([int]$b.VbsKeyValue) -Type DWord
} else {
    Remove-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard' -Name 'EnableVirtualizationBasedSecurity' -ErrorAction SilentlyContinue
}
$hv = if ($b -and $b.HypervisorLaunchType) { [string]$b.HypervisorLaunchType } else { 'auto' }
if ($hv -notin @('auto','off','Auto','Off')) { $hv = 'auto' }
bcdedit /set hypervisorlaunchtype $hv.ToLower() 2>$null | Out-Null
Write-Host "  OK: hypervisorlaunchtype=$hv" -ForegroundColor Green

# 6. Pagefile
Write-Host '[6] Restoring Pagefile setting...' -ForegroundColor Cyan
$cs = Get-CimInstance Win32_ComputerSystem
if ($b) {
    if ($b.AutoManagedPagefile) {
        Set-CimInstance -InputObject $cs -Property @{ AutomaticManagedPagefile = $true } | Out-Null
    } elseif ($b.PagingFiles -and @($b.PagingFiles).Count -gt 0) {
        Set-CimInstance -InputObject $cs -Property @{ AutomaticManagedPagefile = $false } | Out-Null
        Set-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management' -Name 'PagingFiles' -Value ([string[]]@($b.PagingFiles)) -Type MultiString
    }
} else {
    Set-CimInstance -InputObject $cs -Property @{ AutomaticManagedPagefile = $true } | Out-Null
}
Write-Host '  OK: Pagefile setting restored.' -ForegroundColor Green

# 7. Services
Write-Host '[7] Restoring services to original StartType...' -ForegroundColor Cyan
if ($b -and $b.Services) {
    foreach ($sb in $b.Services) {
        $svc = Get-Service -Name $sb.Name -ErrorAction SilentlyContinue
        if (-not $svc) { continue }
        try {
            $mode = if ($sb.StartType -eq 'Automatic') { 'Automatic' } elseif ($sb.StartType -eq 'Disabled') { 'Disabled' } else { 'Manual' }
            Set-Service -Name $sb.Name -StartupType $mode -ErrorAction Stop
            if ($sb.Status -eq 'Running') { Start-Service -Name $sb.Name -ErrorAction SilentlyContinue }
            Write-Host "  - $($sb.Name) -> $mode" -ForegroundColor Green
        } catch {
            Write-Host "  - Skipped $($sb.Name): $($_.Exception.Message)" -ForegroundColor DarkYellow
        }
    }
} else {
    # Fallback safe default restore if backup missing
    foreach ($sn in @('DiagTrack','DoSvc','TrkWks','Spooler','ClickToRunSvc','AdobeARMservice')) {
        if (Get-Service -Name $sn -ErrorAction SilentlyContinue) {
            Set-Service -Name $sn -StartupType Automatic -ErrorAction SilentlyContinue
        }
    }
    Write-Host '  OK: Common Windows services restored to Automatic.' -ForegroundColor Green
}

# 8. Startup entries & Scheduled tasks & Background apps
Write-Host '[8] Restoring Startup entries & background permissions...' -ForegroundColor Cyan
$runApprovalPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
if ($b -and $b.StartupRunEntries) {
    foreach ($entry in $b.StartupRunEntries) {
        if ($entry.HadApprovalKey -and $entry.ApprovalBase64) {
            $bytes = [Convert]::FromBase64String($entry.ApprovalBase64)
            Set-ItemProperty -LiteralPath $runApprovalPath -Name $entry.Name -Value $bytes -Type Binary -ErrorAction SilentlyContinue
        } else {
            Remove-ItemProperty -LiteralPath $runApprovalPath -Name $entry.Name -ErrorAction SilentlyContinue
        }
        Write-Host "  - Restored startup: $($entry.Name)" -ForegroundColor Green
    }
}
if ($b -and $b.ScheduledTasks) {
    foreach ($tk in $b.ScheduledTasks) {
        if ($tk.State -ne 'Disabled') {
            Enable-ScheduledTask -TaskName $tk.TaskName -TaskPath $tk.TaskPath -ErrorAction SilentlyContinue | Out-Null
            Write-Host "  - Re-enabled task: $($tk.TaskName)" -ForegroundColor Green
        }
    }
}
if ($b -and $b.BackgroundApps) {
    foreach ($ba in $b.BackgroundApps) {
        $bk = "HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications\$($ba.PFN)"
        if ($ba.KeyExisted) {
            if ($null -ne $ba.Disabled) { Set-ItemProperty -LiteralPath $bk -Name 'Disabled' -Value ([int]$ba.Disabled) -Type DWord -ErrorAction SilentlyContinue }
            if ($null -ne $ba.DisabledByUser) { Set-ItemProperty -LiteralPath $bk -Name 'DisabledByUser' -Value ([int]$ba.DisabledByUser) -Type DWord -ErrorAction SilentlyContinue }
        } else {
            Remove-Item -LiteralPath $bk -Recurse -Force -ErrorAction SilentlyContinue
        }
        Write-Host "  - Restored background permission: $($ba.PFN)" -ForegroundColor Green
    }
}

# 9. Optional cleanup of Start Gaming shortcut
$lnkPath = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Start Gaming.lnk'
if (Test-Path -LiteralPath $lnkPath) {
    $rm = Read-Host "`nRemove 'Start Gaming.lnk' Desktop shortcut too? [y/N]"
    if ($rm -match '^(y|yes)$') {
        Remove-Item -LiteralPath $lnkPath -Force -ErrorAction SilentlyContinue
        Write-Host '  - Removed Start Gaming.lnk' -ForegroundColor Green
    }
}

Write-Host "`n==========================================================" -ForegroundColor Green
Write-Host '  REVERT COMPLETE! Restart your PC once to finish.' -ForegroundColor Green
Write-Host '==========================================================' -ForegroundColor Green
pause
