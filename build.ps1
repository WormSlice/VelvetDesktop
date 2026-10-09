param(
    [string]$Configuration = "Debug",
    [string]$Platform = "x64"
)

$dotnet = "D:\dotnet\dotnet.exe"
if (-not (Test-Path $dotnet)) {
    $dotnet = "dotnet"
}

Write-Host "=========================================" -ForegroundColor Cyan
Write-Host " Compilando Lively Wallpaper ($Configuration|$Platform)" -ForegroundColor Cyan
Write-Host "=========================================" -ForegroundColor Cyan

# Compilar UI WinUI
Write-Host "`n>> Compilando Lively.UI.WinUI..." -ForegroundColor Yellow
& $dotnet build src/Lively/Lively.UI.WinUI/Lively.UI.WinUI.csproj -c $Configuration -p:Platform=$Platform
if ($LASTEXITCODE -ne 0) {
    Write-Error "Fallo en compilacion de Lively.UI.WinUI"
    exit $LASTEXITCODE
}

# Compilar Core Lively
Write-Host "`n>> Compilando Lively Core..." -ForegroundColor Yellow
& $dotnet build src/Lively/Lively/Lively.csproj -c $Configuration -p:Platform=$Platform
if ($LASTEXITCODE -ne 0) {
    Write-Error "Fallo en compilacion de Lively Core"
    exit $LASTEXITCODE
}

# Configurar junction de UI dentro de plugins/UI del Core
$coreDir = "src\Lively\Lively\bin\$Platform\$Configuration\net9.0-windows10.0.18362.0"
$uiDir = (Resolve-Path "src\Lively\Lively.UI.WinUI\bin\$Platform\$Configuration\net9.0-windows10.0.22621.0").Path
$pluginsDir = Join-Path $coreDir "plugins"
if (!(Test-Path $pluginsDir)) { New-Item -ItemType Directory -Path $pluginsDir -Force | Out-Null }
$pluginUiDir = Join-Path $pluginsDir "UI"
if (!(Test-Path $pluginUiDir)) {
    New-Item -ItemType Junction -Path $pluginUiDir -Target $uiDir | Out-Null
}

Write-Host "`n[OK] Compilacion completada con exito!" -ForegroundColor Green
