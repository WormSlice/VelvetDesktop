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

# Configurar plugins en el Core
$coreDir = Join-Path $PSScriptRoot "src\Lively\Lively\bin\$Platform\$Configuration\net9.0-windows10.0.18362.0"
$pluginsDir = Join-Path $coreDir "plugins"
if (!(Test-Path $pluginsDir)) { New-Item -ItemType Directory -Path $pluginsDir -Force | Out-Null }

# 1. UI WinUI
$uiDir = (Resolve-Path (Join-Path $PSScriptRoot "src\Lively\Lively.UI.WinUI\bin\$Platform\$Configuration\net9.0-windows10.0.22621.0")).Path
$pluginUiDir = Join-Path $pluginsDir "UI"
if (!(Test-Path $pluginUiDir)) {
    New-Item -ItemType Junction -Path $pluginUiDir -Target $uiDir | Out-Null
}

# 2. MPV Video Player
$mpvExtra = Join-Path $PSScriptRoot "plugins_extra\mpv"
$pluginMpvDir = Join-Path $pluginsDir "mpv"
if ((Test-Path $mpvExtra) -and !(Test-Path $pluginMpvDir)) {
    Copy-Item "$mpvExtra" "$pluginMpvDir" -Recurse -Force
}

# 3. WebView2 Web Player
$wv2Dir = Join-Path $PSScriptRoot "src\Lively\Lively.Player.WebView2\bin\$Platform\$Configuration\net472"
if (Test-Path $wv2Dir) {
    $wv2Full = (Resolve-Path $wv2Dir).Path
    $pluginWv2 = Join-Path $pluginsDir "webview2"
    if (!(Test-Path $pluginWv2)) {
        New-Item -ItemType Junction -Path $pluginWv2 -Target $wv2Full | Out-Null
    }
}

# 4. WMF Media Foundation Player
$wmfDir = Join-Path $PSScriptRoot "src\Lively\Lively.Player.Wmf\bin\$Configuration\net472"
if (Test-Path $wmfDir) {
    $pluginWmf = Join-Path $pluginsDir "wmf"
    if (!(Test-Path $pluginWmf)) {
        New-Item -ItemType Directory -Path $pluginWmf -Force | Out-Null
        Copy-Item "$wmfDir\*" "$pluginWmf" -Recurse -Force
        if (Test-Path (Join-Path $pluginWmf "Lively.Player.Wmf.exe")) {
            Copy-Item (Join-Path $pluginWmf "Lively.Player.Wmf.exe") (Join-Path $pluginWmf "Lively.PlayerWmf.exe") -Force
        }
    }
}

Write-Host "`n[OK] Compilacion y plugins configurados con exito!" -ForegroundColor Green
