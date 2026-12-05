<p align="center">
  <img alt="Velvet Desktop" src="resources/VelvetDesktop.png" width="160" />
  <h1 align="center">Velvet Desktop</h1>
  <p align="center">Tu escritorio, a tu manera. Fondos animados, widgets, isla dinámica y escritorios completos de cristal para Windows.</p>
  <p align="center">Creado por <b>Quark Cloud Studios (QCS)</b> · Código abierto bajo <a href="LICENSE">GPL-3.0</a></p>
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Versión" src="https://img.shields.io/github/v/release/WormSlice/VelvetDesktop?style=flat-square&label=versi%C3%B3n&color=C4553A"></a>
  <a href="LICENSE"><img alt="Licencia GPL-3.0" src="https://img.shields.io/badge/licencia-GPL--3.0-1C1D1F?style=flat-square"></a>
  <img alt="Windows 10 y 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-1C1D1F?style=flat-square">
</p>
<p align="center">
  <img alt="C#" src="https://img.shields.io/badge/C%23-1C1D1F?style=flat-square&logo=dotnet&logoColor=white">
  <img alt=".NET 9" src="https://img.shields.io/badge/.NET-9-1C1D1F?style=flat-square&logo=dotnet&logoColor=white">
  <img alt="WPF" src="https://img.shields.io/badge/WPF-1C1D1F?style=flat-square">
  <img alt="WinUI 3" src="https://img.shields.io/badge/WinUI-3-1C1D1F?style=flat-square">
  <img alt="Windows App SDK" src="https://img.shields.io/badge/Windows%20App%20SDK-1C1D1F?style=flat-square">
  <img alt="WebView2" src="https://img.shields.io/badge/WebView2-1C1D1F?style=flat-square">
  <img alt="HTML, CSS y JavaScript" src="https://img.shields.io/badge/HTML%20%C2%B7%20CSS%20%C2%B7%20JavaScript-1C1D1F?style=flat-square&logo=javascript&logoColor=white">
  <img alt="mpv" src="https://img.shields.io/badge/mpv-1C1D1F?style=flat-square&logo=mpv&logoColor=white">
  <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-1C1D1F?style=flat-square">
</p>

<p align="center">
  <img alt="Velvet Desktop: isla dinámica con la música, reloj, calendario, vinilo y clima sobre un fondo del Cervino" src="resources/readme/hero.jpg" width="100%">
</p>

---

## Qué es

Velvet Desktop es una aplicación gratuita y de código abierto para personalizar el escritorio de Windows:

- **Fondos animados**: vídeos, páginas web, imágenes y GIF como fondo de pantalla, también en la pantalla de bloqueo.
- **Widgets**: relojes, clima, música, sistema y más, con efecto de cristal.
- **Isla dinámica**: una isla en el borde superior con lo que suena, notificaciones, volumen y accesos rápidos; reacciona al audio.
- **Capas de personalización**: escritorios completos (barra superior, Dock, lanzador y Centro de control).
- **Mods**: barra de tareas, menú de inicio y Centro de control con diseño propio.

Todo funciona en tu equipo: sin publicidad, sin telemetría y sin programas de terceros.

### Widgets

Más de 50 diseños que se colocan directamente sobre tu fondo: hora en palabras, calendario, clima, relojes del mundo, frases, música y más.

<img alt="Widgets de Velvet Desktop sobre el lago Maligne: hora en palabras, vinilo, relojes del mundo, frase del día, previsión del tiempo y fecha" src="resources/readme/widgets.jpg" width="100%">

Con el tema «Tinta», los widgets se vuelven de tinta negra para fondos claros, como el fondo «Línea» que se incluye con la app:

<img alt="Estilo tinta: fecha espaciada, fecha vertical en japonés y una frase sobre el fondo Línea, con la isla en blanco" src="resources/readme/tinta.jpg" width="100%">

### Isla dinámica

Lo que suena, tus avisos y el volumen, siempre a la vista en el borde superior. A sus lados, cuadritos con tu música, tus apps o una foto.

<img alt="La isla dinámica mostrando un aviso de Velvet Desktop sobre la Duna 45" src="resources/readme/island.jpg" width="100%">

### Fondos animados

Vídeos, páginas web y fondos interactivos como este estanque koi, que se incluye con la app.

<img alt="Fondo animado Estanque koi con la isla, una tarjeta de fecha y el reproductor de vinilo" src="resources/readme/koi.jpg" width="100%">

## Descarga e instalación

Por ahora solo para **Windows 10 (1903 o posterior) y Windows 11 de 64 bits**. La versión para macOS llegará más adelante.

1. Ve a [Releases](../../releases/latest) y descarga `VelvetDesktop_Setup_<versión>_x64.exe`.
2. Ejecútalo. No necesita permisos de administrador (instala para tu usuario).
3. Si a tu equipo le falta Microsoft Edge WebView2 Runtime, el instalador lo descarga de Microsoft.

Si ya tenías instalada la versión anterior (Wallpaperly), el instalador la actualiza en el mismo sitio y conserva tus fondos, widgets y ajustes.

## Compilar desde el código

Requisitos: Windows 10/11 x64, [.NET SDK 9](https://dotnet.microsoft.com/download), el SDK de Windows App (lo trae NuGet) e [Inno Setup 6](https://jrsoftware.org/isinfo.php) para el instalador.

```powershell
# Compilar y ejecutar en modo desarrollo
.\build.ps1
.\run.ps1

# Crear el instalador (sale en src\installer\Output\)
.\tools\build-installer.ps1 -Version 1.0.0
```

El instalador incluye el Visual C++ Redistributable de Microsoft: antes de crearlo, descarga `VC_redist.x64.exe` desde Microsoft y colócalo en `src\installer\VC\` (no se guarda en el repositorio).

Estructura principal:

| Carpeta | Contenido |
|--|--|
| `src/Lively/Lively` | Núcleo (WPF): fondos, isla, Dock, menú de inicio, mods |
| `src/Lively/Lively.UI.WinUI` | Interfaz (WinUI 3) |
| `src/Lively/Lively.Player.*` | Reproductores de fondos (WebView2, mpv, WMF…) |
| `src/installer` | Instalador de Windows (Inno Setup) |
| `website` | Página de presentación |

## Licencia

Velvet Desktop es software libre bajo la **[Licencia Pública General de GNU, versión 3 (GPL-3.0)](LICENSE)**.

Puedes usarlo, estudiarlo, modificarlo y compartirlo. Si distribuyes una versión (modificada o no), debes hacerlo también bajo la GPL-3.0, con su código fuente y conservando los avisos de autoría.

El nombre «Velvet Desktop», su logotipo y el nombre «Quark Cloud Studios» no forman parte de la licencia del código: si publicas una versión modificada, usa otro nombre y otro logotipo.

## Créditos

Velvet Desktop es una obra derivada de **[Lively Wallpaper](https://github.com/rocksdanister/lively)**, de Dani John (rocksdanister) y sus colaboradores, publicado bajo GPL-3.0. Gracias a todo su equipo por hacerlo de código abierto.

Incluye además:

- Iconos [MacTahoe](https://github.com/vinceliuice/MacTahoe-icon-theme) de Vince Liuice (GPL-3.0) y fondos MacTahoe (MIT). Ver `src/Lively/Lively/Assets/macos/LICENSES`.
- Reproductor de vídeo [mpv](https://mpv.io) (GPL/LGPL).
- Fotografías de Wikimedia Commons en los fondos incluidos; cada una indica su autor y licencia.

Fotos de las capturas de este README y de `resources/promo` (bajo [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.es), sin cambios salvo el recorte y los widgets superpuestos): Cervino, de [Roy Egloff](https://commons.wikimedia.org/wiki/File:CH.VS.Zermatt_Sunnegga_Grindjisee_Matterhorn_9034_16x9-R_16K.jpg); lago Maligne, de [Sergey Pesterev](https://commons.wikimedia.org/wiki/File:Sunrise_at_Maligne_lake.jpg); Duna 45, de [Giles Laurent](https://commons.wikimedia.org/wiki/File:006_Dune_45_in_Sossusvlei_at_sunrise_Photo_by_Giles_Laurent.jpg). Esas imágenes se comparten bajo la misma licencia. Se generan con `tools/render-promo.ps1`.

Velvet Desktop no está afiliado a Lively Wallpaper, Microsoft ni WhatsApp. Windows es una marca de Microsoft Corporation; WhatsApp es una marca de WhatsApp LLC.

## Privacidad

Velvet Desktop no recopila datos personales. Consulta [PRIVACY.md](PRIVACY.md).

---

## English

**Velvet Desktop** by Quark Cloud Studios (QCS) is a free, open-source desktop customization app for Windows 10/11 x64: animated wallpapers, widgets, a dynamic island, full glass desktop layers and mods. Download the installer from [Releases](../../releases/latest). macOS support is planned.

It is a fork of [Lively Wallpaper](https://github.com/rocksdanister/lively) by rocksdanister and contributors, and like it is licensed under **GPL-3.0**.
