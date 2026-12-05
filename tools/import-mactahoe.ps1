# Copies the parts of the MacTahoe themes used by the "macOS Tahoe" mod into the app assets.
# Sources (clone them into third_party/ first):
#   https://github.com/vinceliuice/MacTahoe-icon-theme  (GPL-3.0)
#   https://github.com/vinceliuice/MacTahoe-gtk-theme   (MIT)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$icons = Join-Path $root "third_party\MacTahoe-icon-theme"
$gtk = Join-Path $root "third_party\MacTahoe-gtk-theme"
$dest = Join-Path $root "src\Lively\Lively\assets\macos"

foreach ($p in $icons, $gtk) {
    if (!(Test-Path $p)) { throw "Falta $p. Clona los repositorios de MacTahoe en third_party\ primero." }
}

New-Item -ItemType Directory -Force "$dest\icons\apps", "$dest\icons\status", "$dest\icons\places", "$dest\wallpapers", "$dest\LICENSES" | Out-Null

# App icons (full-colour, scalable).
Copy-Item "$icons\src\apps\scalable\*.svg" "$dest\icons\apps" -Force

# Menu bar / Control Center symbols.
$status = '^(network-wireless-signal-[a-z]+|network-wireless-(offline|disabled)|network-wired(-offline)?|battery-(level-\d+(-charging)?|full(-charging)?)|audio-volume-(high|medium|low|muted)|bluetooth-(active|disabled)|display-brightness|night-light|weather-[a-z-]+)-symbolic\.svg$'
Get-ChildItem "$icons\src\status\symbolic" -File | Where-Object { $_.Name -match $status } | Copy-Item -Destination "$dest\icons\status" -Force
Copy-Item "$icons\src\devices\symbolic\network-wireless-symbolic.svg" "$dest\icons\status" -Force

# Trash (empty/full, light and dark).
Get-ChildItem "$icons\src\places\scalable" -File -Filter "user-trash*.svg" | Copy-Item -Destination "$dest\icons\places" -Force

# Wallpapers (day = light mode, night = dark mode).
Copy-Item "$gtk\wallpaper\MacTahoe-day.jpeg", "$gtk\wallpaper\MacTahoe-night.jpeg" "$dest\wallpapers" -Force

# Licences and credits travel with the assets.
Copy-Item "$icons\COPYING" "$dest\LICENSES\MacTahoe-icon-theme-GPL-3.0.txt" -Force
Copy-Item "$icons\AUTHORS" "$dest\LICENSES\MacTahoe-icon-theme-AUTHORS.txt" -Force -ErrorAction SilentlyContinue
Copy-Item "$gtk\COPYING" "$dest\LICENSES\MacTahoe-gtk-theme-MIT.txt" -Force
@"
Iconos y fondos del mod "macOS Tahoe" de Velvet Desktop:

- MacTahoe icon theme, de Vince Liuice: https://github.com/vinceliuice/MacTahoe-icon-theme
  Licencia GPL-3.0 (ver MacTahoe-icon-theme-GPL-3.0.txt).
- MacTahoe GTK theme (fondos de pantalla), de Vince Liuice: https://github.com/vinceliuice/MacTahoe-gtk-theme
  Licencia MIT (ver MacTahoe-gtk-theme-MIT.txt).

macOS es una marca de Apple Inc. Este mod es un tema inspirado en su diseño y no está afiliado a Apple.
"@ | Set-Content "$dest\LICENSES\README.txt" -Encoding UTF8

$n = (Get-ChildItem "$dest\icons" -Recurse -File).Count
$mb = [math]::Round(((Get-ChildItem $dest -Recurse -File | Measure-Object Length -Sum).Sum / 1MB), 1)
Write-Host "MacTahoe importado: $n iconos, $mb MB en $dest" -ForegroundColor Green
