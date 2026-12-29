# WRM v1 Beta 5 — Restore Windows Services & Policies
# Cleanly restores all service StartupTypes and registry policies backed up
# in %APPDATA%\WRM\services_backup.json.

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
$BackupPath = Join-Path $DataDir 'services_backup.json'

if (Test-Path -LiteralPath $BackupPath) {
    $b = Get-Content -LiteralPath $BackupPath -Raw | ConvertFrom-Json
    if ($b.Services) {
        foreach ($s in $b.Services) {
            $svc = Get-Service -Name $s.Name -ErrorAction SilentlyContinue
            if ($svc) {
                $targetType = switch ([string]$s.StartType) {
                    'Automatic' { 'Automatic' }
                    'Disabled'  { 'Disabled' }
                    default     { 'Manual' }
                }
                Set-Service -Name $s.Name -StartupType $targetType -ErrorAction SilentlyContinue
                if ([string]$s.Status -eq 'Running' -and $targetType -ne 'Disabled') {
                    Start-Service -Name $s.Name -ErrorAction SilentlyContinue
                }
                Write-Host ("  -> Restored {0,-18} ({1})" -f $s.Name, $targetType) -ForegroundColor Green
            }
        }
    }
    if ($b.Policies) {
        foreach ($p in $b.Policies) {
            if ($p.Existed -and $null -ne $p.OldValue) {
                if (-not (Test-Path -LiteralPath $p.Path)) {
                    New-Item -Path $p.Path -Force | Out-Null
                }
                Set-ItemProperty -LiteralPath $p.Path -Name $p.Name -Value ([int]$p.OldValue) -Type DWord -ErrorAction SilentlyContinue
            } else {
                Remove-ItemProperty -LiteralPath $p.Path -Name $p.Name -ErrorAction SilentlyContinue
            }
        }
    }
} else {
    foreach ($name in @('SysMain', 'WSearch', 'DiagTrack')) {
        Set-Service -Name $name -StartupType Automatic -ErrorAction SilentlyContinue
        Start-Service -Name $name -ErrorAction SilentlyContinue
    }
    Remove-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Dsh' -Name 'AllowNewsAndInterests' -ErrorAction SilentlyContinue
    Remove-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' -Name 'AllowCortana' -ErrorAction SilentlyContinue
    Remove-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' -Name 'StartupBoostEnabled' -ErrorAction SilentlyContinue
    Remove-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' -Name 'BackgroundModeEnabled' -ErrorAction SilentlyContinue
}

Write-Host '[WRM Shield] Original Windows services and policies restored.' -ForegroundColor Cyan
if (-not $Silent) { pause }
