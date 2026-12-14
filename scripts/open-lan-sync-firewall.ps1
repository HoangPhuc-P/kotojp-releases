<#
.SYNOPSIS
  Open Windows Firewall inbound TCP port 47890 for KotoJP LAN Study Sync (PC <-> Android).
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\scripts\open-lan-sync-firewall.ps1
#>
[CmdletBinding()]
param(
    [int]$Port = 47890
)

$ErrorActionPreference = "Stop"

$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator
)

if (-not $isAdmin) {
    Write-Host "Requesting Administrator privileges (UAC) to add firewall rule for TCP $Port..."
    Start-Process -FilePath "powershell.exe" -ArgumentList @(
        "-NoProfile",
        "-ExecutionPolicy", "Bypass",
        "-File", "`"$PSCommandPath`"",
        "-Port", "$Port"
    ) -Verb RunAs
    exit 0
}

$ruleName = "KotoJP LAN Study Sync (TCP $Port)"
Get-NetFirewallRule -DisplayName $ruleName -ErrorAction SilentlyContinue | Remove-NetFirewallRule -ErrorAction SilentlyContinue
New-NetFirewallRule `
    -DisplayName $ruleName `
    -Direction Inbound `
    -Action Allow `
    -Protocol TCP `
    -LocalPort $Port `
    -Profile Private | Out-Null

Write-Host "[OK] Opened Windows Firewall inbound TCP port $Port on Private networks."
