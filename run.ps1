param(
    [switch]$CoreOnly,
    [switch]$UiOnly
)

$coreExe = "src\Lively\Lively\bin\x64\Debug\net9.0-windows10.0.18362.0\Lively.exe"
$uiExe = "src\Lively\Lively.UI.WinUI\bin\x64\Debug\net9.0-windows10.0.22621.0\Lively.UI.WinUI.exe"

if (-not (Test-Path $coreExe) -or -not (Test-Path $uiExe)) {
    Write-Host "Binarios no encontrados. Ejecutando compilación previa..." -ForegroundColor Yellow
    & .\build.ps1
}

if ($UiOnly) {
    Write-Host "Iniciando Lively UI..." -ForegroundColor Cyan
    Start-Process -FilePath $uiExe
} elseif ($CoreOnly) {
    Write-Host "Iniciando Lively Core..." -ForegroundColor Cyan
    Start-Process -FilePath $coreExe
} else {
    Write-Host "Iniciando Lively Core..." -ForegroundColor Cyan
    Start-Process -FilePath $coreExe
    Start-Sleep -Seconds 1
    Write-Host "Iniciando Lively UI..." -ForegroundColor Cyan
    Start-Process -FilePath $uiExe
}
