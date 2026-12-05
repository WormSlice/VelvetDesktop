# Renders the README and ad images: real Velvet Desktop scenes (a wallpaper from the local library, the app's own
# widgets engine and Dynamic Island) with headless Microsoft Edge, then frames the ads (resources\promo\source\ad.html).
# Needs the bundled wallpapers installed in %LOCALAPPDATA%\Lively Wallpaper\Library (they ship with the app).
param([string]$Only = "")
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$src = Join-Path $root "resources\promo\source"
$tmp = Join-Path $env:TEMP "velvet-promo"
New-Item -ItemType Directory -Force $tmp, "$root\resources\readme", "$root\resources\promo" | Out-Null
$edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
$lib = "$env:LOCALAPPDATA\Lively Wallpaper\Library\wallpapers"
function Url($path) { ([uri]$path).AbsoluteUri }
function Lib($name, $file = "foto.jpg") { Url (Join-Path $lib "$name\$file") }

function Shot($url, $out, $w, $h, [switch]$Transparent) {
    if (Test-Path $out) { Remove-Item $out }
    $ErrorActionPreference = "Continue"  # Edge logs harmless noise on stderr
    $bg = if ($Transparent) { "--default-background-color=00000000" } else { "--default-background-color=ffffffff" }
    & $edge --headless=new --disable-gpu --hide-scrollbars --mute-audio --no-first-run --user-data-dir="$tmp\edge" `
        --allow-file-access-from-files --force-device-scale-factor=1 "--window-size=$w,$h" --virtual-time-budget=6000 `
        $bg "--screenshot=$out" $url 2>$null | Out-Null
    if (-not (Test-Path $out)) { throw "Edge did not write $out" }
}

# One scene: wallpaper + widgets + island, at w x h.
function Scene($name, $w, $h, $wall, $widgets, $island, $extra = "") {
    $islandPng = ""
    if ($island) {
        $islandPng = "$tmp\$name-island.png"
        Shot ((Url "$src\island.html") + "#" + $island) $islandPng $w 320 -Transparent
        $islandPng = Url $islandPng
    }
    $hash = "wall=" + [uri]::EscapeDataString($wall) + "&w=" + [uri]::EscapeDataString($widgets) + "&island=" + [uri]::EscapeDataString($islandPng) + $extra
    $out = "$tmp\$name.png"
    Shot ((Url "$src\scene.html") + "#" + $hash) $out $w $h
    return $out
}

$dune = Lib "wallpaperly-photo-dune45" "thumbnail.jpg"
$maligne = Lib "wallpaperly-photo-maligne" "thumbnail.jpg"
$matter = Lib "wallpaperly-photo-matterhorn" "thumbnail.jpg"
$player = "state=player&art=" + [uri]::EscapeDataString($dune) + "&photo=" + [uri]::EscapeDataString($maligne)
$mini = "state=mini&art=" + [uri]::EscapeDataString($dune) + "&photo=" + [uri]::EscapeDataString($matter)
$notify = "state=notify&art=" + [uri]::EscapeDataString($dune)
$white = "state=mini&theme=blanco&art=" + [uri]::EscapeDataString((Lib "wallpaperly-photo-sakura-rails" "thumbnail.jpg")) + "&photo=" + [uri]::EscapeDataString((Lib "wallpaperly-line-art"))

# name, size, wallpaper, widgets [key, x, y, scale, {props}], island, credit
$scenes = @(
    @{ n = "hero"; w = 1920; h = 1080; wall = Lib "wallpaperly-photo-matterhorn"; island = $player; credit = "Foto: Roy Egloff, CC BY-SA 4.0"
       widgets = '[["hyprlock",120,330,1.25],["papercard",130,640,1.1],["vinyl",1480,150,1],["calmweather",1640,360,1,{"CityName":"Zermatt"}]]' },
    @{ n = "widgets"; w = 1920; h = 1080; wall = Lib "wallpaperly-photo-maligne"; island = $mini; credit = "Foto: Sergey Pesterev, CC BY-SA 4.0"
       widgets = '[["timewords",110,140,1.15],["vinyl",1450,150,1],["worldclock",1500,520,1],["quote",120,760,1],["dateblock",1250,830,1],["forecast",700,560,1,{"CityName":"Jasper"}]]' },
    @{ n = "island"; w = 1920; h = 1080; wall = Lib "wallpaperly-photo-dune45"; island = $notify; credit = "Foto: Giles Laurent, CC BY-SA 4.0"
       widgets = '[["magazine",130,760,1.2],["calmweather",1620,780,1,{"CityName":"Sossusvlei"}]]'; extra = "&temp=31&sky=Soleado" },
    @{ n = "koi"; w = 1920; h = 1080; wall = (Url "$tmp\koi-wall.png"); island = $mini; credit = "Fondo animado «Estanque koi», incluido en Velvet Desktop"
       widgets = '[["papercard",140,160,1.1],["vinyl",1450,820,1]]' },
    # Ads: square and story
    @{ n = "ad-hero"; w = 1080; h = 1080; wall = Lib "wallpaperly-photo-matterhorn"; island = $player; credit = "Foto: Roy Egloff, CC BY-SA 4.0"
       widgets = '[["hyprlock",70,260,1.1],["vinyl",660,250,0.9]]' },
    @{ n = "ad-widgets"; w = 1080; h = 1080; wall = Lib "wallpaperly-photo-maligne"; island = $mini; credit = "Foto: Sergey Pesterev, CC BY-SA 4.0"
       widgets = '[["timewords",70,130,1],["papercard",760,130,0.95],["vinyl",70,500,0.85],["calmweather",780,440,0.95,{"CityName":"Jasper"}]]' },
    @{ n = "ad-island"; w = 1080; h = 1080; wall = Lib "wallpaperly-photo-dune45"; island = $player; credit = "Foto: Giles Laurent, CC BY-SA 4.0"
       widgets = '[["magazine",70,330,1]]' },
    @{ n = "story"; w = 1080; h = 1920; wall = Lib "wallpaperly-photo-matterhorn"; island = $player; credit = "Foto: Roy Egloff, CC BY-SA 4.0"
       widgets = '[["hyprlock",120,200,1.3],["vinyl",120,560,1],["papercard",120,780,1],["calmweather",350,780,1,{"CityName":"Zermatt"}]]' },
    # Ink style: the app's "Tinta" widget theme and a white island over the light «Línea» wallpaper (original art).
    @{ n = "tinta"; w = 1920; h = 1080; wall = Lib "wallpaperly-line-art"; island = $white; credit = ""
       widgets = '[["spacedday",640,150,1,{"VisualTheme":"Tinta"}],["tategaki",1640,40,1,{"VisualTheme":"Tinta"}],["quote",40,800,1,{"VisualTheme":"Tinta"}]]' },
    @{ n = "ad-tinta"; w = 1080; h = 1080; wall = Lib "wallpaperly-line-art"; island = $white; credit = ""; extra = "&pos=78%25"
       widgets = '[["spacedday",60,170,0.85,{"VisualTheme":"Tinta"}],["tategaki",800,40,0.95,{"VisualTheme":"Tinta"}],["quote",50,560,0.9,{"VisualTheme":"Tinta"}]]' },
    @{ n = "story-tinta"; w = 1080; h = 1920; wall = Lib "wallpaperly-line-art"; island = $white; credit = ""; extra = "&pos=68%25"
       widgets = '[["spacedday",110,250,1,{"VisualTheme":"Tinta"}],["tategaki",790,60,1,{"VisualTheme":"Tinta"}],["quote",70,740,1,{"VisualTheme":"Tinta"}]]' }
)

# The koi pond is an animated web wallpaper of the app: take one frame of it.
if (-not (Test-Path "$tmp\koi-wall.png")) { Shot (Url "$lib\wallpaperly-koi-pond\index.html") "$tmp\koi-wall.png" 1920 1080 }

foreach ($s in $scenes) {
    if ($Only -and $s.n -notlike $Only) { continue }
    Write-Host ">> $($s.n)"
    $img = Scene $s.n $s.w $s.h $s.wall $s.widgets $s.island ($s.extra + "")
    if ($s.n -like "ad-*" -or $s.n -like "story*") {
        $hash = "img=" + [uri]::EscapeDataString((Url $img)) + "&credit=" + [uri]::EscapeDataString($s.credit) + "&kind=" + $s.n
        Shot ((Url "$src\ad.html") + "#" + $hash) "$root\resources\promo\$($s.n).png" $s.w $s.h
    } else {
        # README pictures as JPEG: a tenth of the PNG's weight, so the repo page loads fast.
        Add-Type -AssemblyName System.Drawing
        $bmp = [System.Drawing.Image]::FromFile($img)
        $jpeg = [System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object MimeType -eq "image/jpeg"
        $q = New-Object System.Drawing.Imaging.EncoderParameters 1
        $q.Param[0] = New-Object System.Drawing.Imaging.EncoderParameter ([System.Drawing.Imaging.Encoder]::Quality), 88L
        $bmp.Save("$root\resources\readme\$($s.n).jpg", $jpeg, $q)
        $bmp.Dispose()
    }
}
Write-Host "[OK] resources\readme and resources\promo" -ForegroundColor Green
