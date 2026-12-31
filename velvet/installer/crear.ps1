# Compila Velvet Desktop y crea su instalador en velvet\target\instalador.
$ErrorActionPreference = "Stop"
$velvet = Split-Path $PSScriptRoot -Parent
$version = (Select-String -Path "$velvet\Cargo.toml" -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe") |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Falta Inno Setup 6 (ISCC.exe)." }
Push-Location $velvet
try {
    cargo build --release -p velvet-shell -p velvet-app --bins
    if ($LASTEXITCODE -ne 0) { throw "No compila." }
    & $iscc /Q "/DMyAppVersion=$version" "$PSScriptRoot\VelvetDesktop_x64.iss"
    if ($LASTEXITCODE -ne 0) { throw "No se pudo crear el instalador." }
} finally { Pop-Location }
Get-Item "$velvet\target\instalador\VelvetDesktop_Setup_$($version)_x64.exe" | Select-Object FullName, Length
