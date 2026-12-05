param(
    [string]$Version = "1.0.0"
)

# Builds the Velvet Desktop installer: self-contained Release publish into src\installer\Stage, then Inno Setup.
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$src = Join-Path $root "src\Lively"
$installer = Join-Path $root "src\installer"
$stage = Join-Path $installer "Stage"
$dotnet = if (Test-Path "D:\dotnet\dotnet.exe") { "D:\dotnet\dotnet.exe" } else { "dotnet" }
$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe") |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 (ISCC.exe) no esta instalado." }

function Step($msg) { Write-Host "`n>> $msg" -ForegroundColor Yellow }
function Run($exe, [string[]]$arguments) {
    & $exe @arguments
    if ($LASTEXITCODE -ne 0) { throw "Fallo: $exe $($arguments -join ' ')" }
}

# The staged files are rebuilt from scratch every time.
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Path $stage | Out-Null

Step "Publicando Core (self-contained)"
Run $dotnet @("publish", "$src\Lively\Lively.csproj", "-c", "Release", "-p:Platform=x64", "-r", "win-x64", "--self-contained", "true", "-p:Version=$Version", "-o", $stage)

Step "Publicando UI WinUI (self-contained)"
Run $dotnet @("publish", "$src\Lively.UI.WinUI\Lively.UI.WinUI.csproj", "-c", "Release", "-p:Platform=x64", "-r", "win-x64", "--self-contained", "true", "-p:PublishProfile=", "-p:Version=$Version", "-o", "$stage\plugins\UI")

Step "Compilando reproductor WebView2, WMF y Watchdog"
Run $dotnet @("build", "$src\Lively.Player.WebView2\Lively.Player.WebView2.csproj", "-c", "Release", "-p:Platform=x64", "-o", "$stage\plugins\webview2")
Run $dotnet @("build", "$src\Lively.Player.Wmf\Lively.Player.Wmf.csproj", "-c", "Release", "-o", "$stage\plugins\wmf")
Copy-Item "$stage\plugins\wmf\Lively.Player.Wmf.exe" "$stage\plugins\wmf\Lively.PlayerWmf.exe" -Force
Run $dotnet @("build", "$src\Lively.Utility.Watchdog\Lively.Utility.Watchdog.csproj", "-c", "Release", "-o", "$stage\plugins\Watchdog")
Copy-Item "$stage\plugins\Watchdog\Lively.Utility.Watchdog.exe" "$stage\plugins\Watchdog\Lively.Watchdog.exe" -Force

Step "Copiando mpv y widgets"
$mpv = Join-Path $root "plugins_extra\mpv"
if (Test-Path $mpv) { Copy-Item $mpv "$stage\plugins\mpv" -Recurse -Force }
$widgets = Join-Path $src "Lively\assets\web_widgets"
if (Test-Path $widgets) {
    New-Item -ItemType Directory -Path "$stage\assets\web_widgets" -Force | Out-Null
    Copy-Item "$widgets\*" "$stage\assets\web_widgets" -Recurse -Force
}
# Build leftovers that do not belong in an install.
# Third-party tools are never shipped (an old local Plugins folder may still hold one).
if (Test-Path "$stage\plugins\TranslucentTB") { Remove-Item "$stage\plugins\TranslucentTB" -Recurse -Force }
Get-ChildItem $stage -Recurse -Include *.pdb -File | Remove-Item -Force

Step "Compilando instalador"
Run $iscc @("/Q", "/DMyAppVersion=$Version", "$installer\VelvetDesktop_x64.iss")

$out = Get-ChildItem "$installer\Output" -Filter "VelvetDesktop_Setup_$($Version)_x64.exe" | Select-Object -First 1
Write-Host "`n[OK] Instalador: $($out.FullName) ($([Math]::Round($out.Length / 1MB, 1)) MB)" -ForegroundColor Green
