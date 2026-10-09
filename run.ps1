param(
    [switch]$CoreOnly,
    [switch]$UiOnly
)

$baseDir = if ($PSScriptRoot) { $PSScriptRoot } else { "D:\MyLileWallpaper" }
$coreExe = Join-Path $baseDir "src\Lively\Lively\bin\x64\Debug\net9.0-windows10.0.18362.0\Lively.exe"
$uiExe = Join-Path $baseDir "src\Lively\Lively.UI.WinUI\bin\x64\Debug\net9.0-windows10.0.22621.0\Lively.UI.WinUI.exe"

if (-not (Test-Path $coreExe) -or -not (Test-Path $uiExe)) {
    Write-Host "Binarios no encontrados en $baseDir. Ejecutando build.ps1..." -ForegroundColor Yellow
    & (Join-Path $baseDir "build.ps1")
}

if ($UiOnly) {
    Write-Host "Iniciando Lively UI..." -ForegroundColor Cyan
    Start-Process -FilePath $uiExe -WorkingDirectory (Split-Path $uiExe)
} elseif ($CoreOnly) {
    Write-Host "Iniciando Lively Core..." -ForegroundColor Cyan
    Start-Process -FilePath $coreExe -WorkingDirectory (Split-Path $coreExe)
} else {
    Write-Host "Iniciando Lively Core (servicio en segundo plano)..." -ForegroundColor Cyan
    Start-Process -FilePath $coreExe -WorkingDirectory (Split-Path $coreExe)
    Start-Sleep -Seconds 3
    Write-Host "Iniciando Lively UI (interfaz gráfica)..." -ForegroundColor Cyan
    Start-Process -FilePath $uiExe -WorkingDirectory (Split-Path $uiExe)
}

Write-Host "`n[OK] Lively Wallpaper iniciado correctamente." -ForegroundColor Green
