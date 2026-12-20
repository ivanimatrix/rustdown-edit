# Genera el instalador NSIS y la versión portable ZIP para Windows.
# Uso: pwsh -File packaging/windows/package.ps1 -Version 0.1.1
param(
    [Parameter(Mandatory = $true)]
    [string]$Version
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $Root

$Exe = Join-Path $Root "target\release\rustdown-edit.exe"
if (-not (Test-Path $Exe)) {
    throw "No se encontró $Exe; ejecuta antes 'cargo build --release'."
}
$Icon = Join-Path $Root "assets\icon.ico"
if (-not (Test-Path $Icon)) {
    throw "No se encontró $Icon."
}

$Dist = Join-Path $Root "dist"
New-Item -ItemType Directory -Force -Path $Dist | Out-Null

# Versión portable ZIP
$Zip = Join-Path $Dist "rustdown-edit-$Version-windows-x86_64.zip"
$Files = @($Exe, $Icon, (Join-Path $Root "README.md"), (Join-Path $Root "CHANGELOG.md"), (Join-Path $Root "LICENSE")) |
    Where-Object { Test-Path $_ }
Compress-Archive -Path $Files -DestinationPath $Zip -Force

# Instalador NSIS
$Makensis = (Get-Command makensis.exe -ErrorAction SilentlyContinue).Source
if (-not $Makensis) {
    $Candidates = @(
        "${env:ProgramFiles(x86)}\NSIS\makensis.exe",
        "$env:ProgramFiles\NSIS\makensis.exe"
    )
    $Makensis = $Candidates | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
}
if (-not $Makensis) {
    throw "No se encontró makensis.exe. Instala NSIS (por ejemplo: choco install nsis -y)."
}

$Setup = Join-Path $Dist "rustdown-edit-$Version-windows-x86_64-setup.exe"
$Script = Join-Path $Root "packaging\windows\installer.nsi"
& $Makensis "/DAPP_VERSION=$Version" "/DSOURCE_EXE=$Exe" "/DICON_ICO=$Icon" "/DOUTFILE=$Setup" $Script
if ($LASTEXITCODE -ne 0) {
    throw "makensis falló con código $LASTEXITCODE."
}

Write-Host "Paquetes creados:"
Write-Host "  $Zip"
Write-Host "  $Setup"
