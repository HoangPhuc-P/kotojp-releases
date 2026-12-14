<#
.SYNOPSIS
  Sign the KotoJP Windows executable/installer with signtool.exe (or create a local test code-signing cert).
.EXAMPLE
  .\scripts\sign-windows.ps1 -CreateTestCert
  .\scripts\sign-windows.ps1 -TargetExe "apppc-rs\src-tauri\target\release\nihongo-desktop.exe" -PfxPath "cert.pfx" -PfxPassword "secret"
#>
[CmdletBinding()]
param(
    [switch]$CreateTestCert,
    [string]$CertSubject = "CN=KotoJP Local Dev",
    [string]$TargetExe = "apppc-rs\src-tauri\target\release\nihongo-desktop.exe",
    [string]$PfxPath,
    [string]$PfxPassword,
    [string]$TimestampUrl = "http://timestamp.digicert.com"
)

$ErrorActionPreference = "Stop"

if ($CreateTestCert) {
    $cert = New-SelfSignedCertificate `
        -Type CodeSigningCert `
        -Subject $CertSubject `
        -CertStoreLocation "Cert:\CurrentUser\My" `
        -NotAfter (Get-Date).AddYears(3)
    Write-Host "Created self-signed CodeSigning certificate:"
    Write-Host "  Subject:    $($cert.Subject)"
    Write-Host "  Thumbprint: $($cert.Thumbprint)"
    Write-Host "Use this thumbprint in tauri.conf.json > bundle.windows.certificateThumbprint or signtool /sha1."
    exit 0
}

$SignTool = Get-Command signtool.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (-not $SignTool) {
    $SignTool = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
}
if (-not $SignTool) {
    Write-Error "signtool.exe not found. Install Windows 10/11 SDK."
}

if (-not (Test-Path $TargetExe)) {
    Write-Error "Target binary not found: $TargetExe"
}

$args = @("sign", "/fd", "SHA256", "/tr", $TimestampUrl, "/td", "SHA256")
if ($PfxPath) {
    $args += @("/f", $PfxPath)
    if ($PfxPassword) { $args += @("/p", $PfxPassword) }
} else {
    $args += @("/a")
}
$args += $TargetExe

& $SignTool @args
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

& $SignTool verify /pa $TargetExe
