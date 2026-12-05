<p align="center">
  <img alt="Velvet Desktop" src="resources/VelvetDesktop.png" width="160" />
  <h1 align="center">Velvet Desktop</h1>
  <p align="center">Tu escritorio, a tu manera. Fondos animados, widgets, isla dinámica y escritorios completos de cristal para Windows.</p>
  <p align="center">Creado por <b>Quark Cloud Studios (QCS)</b> · Código abierto bajo <a href="LICENSE">GPL-3.0</a></p>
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

Velvet Desktop no está afiliado a Lively Wallpaper, Microsoft ni WhatsApp. Windows es una marca de Microsoft Corporation; WhatsApp es una marca de WhatsApp LLC.

## Privacidad

Velvet Desktop no recopila datos personales. Consulta [PRIVACY.md](PRIVACY.md).

---

## English

**Velvet Desktop** by Quark Cloud Studios (QCS) is a free, open-source desktop customization app for Windows 10/11 x64: animated wallpapers, widgets, a dynamic island, full glass desktop layers and mods. Download the installer from [Releases](../../releases/latest). macOS support is planned.

It is a fork of [Lively Wallpaper](https://github.com/rocksdanister/lively) by rocksdanister and contributors, and like it is licensed under **GPL-3.0**.
