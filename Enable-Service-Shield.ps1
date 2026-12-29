# WRM v1 Beta 5 — Automatic Old-Services & Shell RAM Reclaimer
# Safely backs up original service/policy state to %APPDATA%\WRM\services_backup.json
# before stopping heavy background Windows services & shell hosts.
# 100% reversible via Restore-Service-Shield.ps1 or Uninstall.bat.

param(
    [switch]$Silent
)

$ErrorActionPreference = 'Continue'

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    $argList = "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    if ($Silent) { $argList += " -Silent" }
    Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList $argList -Wait
    exit 0
}

$DataDir = Join-Path $env:APPDATA 'WRM'
if (-not (Test-Path -LiteralPath $DataDir)) {
    New-Item -ItemType Directory -Force -Path $DataDir | Out-Null
}
$BackupPath = Join-Path $DataDir 'services_backup.json'

# Safe optional RAM-consuming services (NEVER touches Defender, GPU, Audio, Networking, or Storage)
$TargetServices = @(
    @{ Name = 'DiagTrack';        NewType = 'Disabled' },
    @{ Name = 'dmwappushservice'; NewType = 'Disabled' },
    @{ Name = 'SysMain';          NewType = 'Disabled' },
    @{ Name = 'WSearch';          NewType = 'Disabled' },
    @{ Name = 'MapsBroker';       NewType = 'Disabled' },
    @{ Name = 'RetailDemo';       NewType = 'Disabled' },
    @{ Name = 'WerSvc';           NewType = 'Disabled' },
    @{ Name = 'DoSvc';            NewType = 'Manual'   },
    @{ Name = 'lfsvc';            NewType = 'Manual'   },
    @{ Name = 'TrkWks';           NewType = 'Manual'   },
    @{ Name = 'XblAuthManager';   NewType = 'Manual'   },
    @{ Name = 'XblGameSave';      NewType = 'Manual'   },
    @{ Name = 'XboxNetApiSvc';    NewType = 'Manual'   },
    @{ Name = 'XboxGipSvc';       NewType = 'Manual'   }
)

$PolicyTargets = @(
    @{ Path = 'HKLM:\SOFTWARE\Policies\Microsoft\Dsh';                       Name = 'AllowNewsAndInterests'; Value = 0 },
    @{ Path = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search';    Name = 'AllowCortana';          Value = 0 },
    @{ Path = 'HKLM:\SOFTWARE\Policies\Microsoft\Edge';                      Name = 'StartupBoostEnabled';   Value = 0 },
    @{ Path = 'HKLM:\SOFTWARE\Policies\Microsoft\Edge';                      Name = 'BackgroundModeEnabled'; Value = 0 },
    @{ Path = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search';      Name = 'BingSearchEnabled';     Value = 0 }
)

if (-not (Test-Path -LiteralPath $BackupPath)) {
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

    $polBackup = @()
    foreach ($p in $PolicyTargets) {
        $exists = $false
        $oldVal = $null
        $props = Get-ItemProperty -LiteralPath $p.Path -Name $p.Name -ErrorAction SilentlyContinue
        if ($null -ne $props) {
            $exists = $true
            $oldVal = $props.($p.Name)
        }
        $polBackup += [PSCustomObject]@{
            Path     = $p.Path
            Name     = $p.Name
            Existed  = $exists
            OldValue = $oldVal
        }
    }

    [PSCustomObject]@{
        CreatedAt = (Get-Date).ToString('o')
        Services  = $svcBackup
        Policies  = $polBackup
    } | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $BackupPath -Encoding UTF8
    Write-Host "[WRM Shield] Original service state backed up to $BackupPath" -ForegroundColor Cyan
}

# Stop & reconfigure background services
foreach ($t in $TargetServices) {
    $svc = Get-Service -Name $t.Name -ErrorAction SilentlyContinue
    if ($svc) {
        if ($svc.Status -eq 'Running') {
            Stop-Service -Name $t.Name -Force -ErrorAction SilentlyContinue
        }
        Set-Service -Name $t.Name -StartupType $t.NewType -ErrorAction SilentlyContinue
        Write-Host ("  -> {0,-18} set to {1}" -f $t.Name, $t.NewType) -ForegroundColor Green
    }
}

# Apply Windows Widgets / Edge Preload / Search background RAM policies
foreach ($p in $PolicyTargets) {
    if (-not (Test-Path -LiteralPath $p.Path)) {
        New-Item -Path $p.Path -Force | Out-Null
    }
    Set-ItemProperty -LiteralPath $p.Path -Name $p.Name -Value ([int]$p.Value) -Type DWord -ErrorAction SilentlyContinue
}

# Terminate already-running old shell host bloat so RAM is reclaimed immediately
$ShellBloat = @('Widgets', 'WidgetService', 'SearchHost', 'StartMenuExperienceHost', 'ShellExperienceHost')
foreach ($procName in $ShellBloat) {
    Get-Process -Name $procName -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}

Write-Host '[WRM Shield] Old Windows background services & shell hosts stopped.' -ForegroundColor Cyan
if (-not $Silent) { pause }
