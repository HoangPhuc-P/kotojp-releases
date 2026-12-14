<#
.SYNOPSIS
  Generate a local PKCS12 Android release keystore for KotoJP and write gitignored keystore.properties.
.EXAMPLE
  .\scripts\generate-android-keystore.ps1
#>
[CmdletBinding()]
param(
    [string]$KeystoreRelPath = "keystore/kotojp-release.jks",
    [string]$Alias = "kotojp",
    [string]$DName = "CN=KotoJP, OU=Mobile, O=KotoJP, L=Ho Chi Minh, C=VN",
    [int]$ValidityDays = 10000
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$AndroidDir = Join-Path $RepoRoot "appandroid-kt"
$KeystorePath = Join-Path $AndroidDir $KeystoreRelPath
$PropsPath = Join-Path $AndroidDir "keystore.properties"

if (Test-Path $KeystorePath) {
    Write-Error "Keystore already exists at $KeystorePath. Refusing to overwrite."
}

$Keytool = Get-Command keytool -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (-not $Keytool) {
    $Jdk21Keytool = "C:\Program Files\Android\openjdk\jdk-21.0.8\bin\keytool.exe"
    if (Test-Path $Jdk21Keytool) { $Keytool = $Jdk21Keytool }
}
if (-not $Keytool) {
    Write-Error "keytool not found on PATH or in Android OpenJDK."
}

$rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
$bytes = New-Object byte[] 24
$rng.GetBytes($bytes)
$Password = [Convert]::ToBase64String($bytes) -replace '[+/=]', 'x'

New-Item -ItemType Directory -Force -Path (Split-Path -Parent $KeystorePath) | Out-Null

& $Keytool -genkeypair -v `
    -keystore $KeystorePath `
    -storetype PKCS12 `
    -storepass $Password `
    -alias $Alias `
    -keypass $Password `
    -keyalg RSA `
    -keysize 4096 `
    -validity $ValidityDays `
    -dname $DName

if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$propsContent = @"
storeFile=$KeystoreRelPath
storePassword=$Password
keyAlias=$Alias
keyPassword=$Password
"@
[System.IO.File]::WriteAllText($PropsPath, $propsContent, (New-Object System.Text.UTF8Encoding $false))

Write-Host ""
Write-Host "Release keystore created at: $KeystorePath"
Write-Host "Properties written to:     $PropsPath (gitignored — keep a secure backup!)"
Write-Host ""
& $Keytool -list -v -keystore $KeystorePath -storepass $Password -alias $Alias | Select-String "SHA1:|SHA256:"
