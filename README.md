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
  <img alt="Rust" src="https://img.shields.io/badge/Rust-1C1D1F?style=flat-square&logo=rust&logoColor=white">
  <img alt="Direct3D 11" src="https://img.shields.io/badge/Direct3D-11-1C1D1F?style=flat-square">
  <img alt="Direct2D y DirectWrite" src="https://img.shields.io/badge/Direct2D%20y%20DirectWrite-1C1D1F?style=flat-square">
  <img alt="HLSL" src="https://img.shields.io/badge/HLSL-1C1D1F?style=flat-square">
  <img alt="Media Foundation" src="https://img.shields.io/badge/Media%20Foundation-1C1D1F?style=flat-square">
  <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-1C1D1F?style=flat-square">
</p>

<p align="center">
  <img alt="Velvet Desktop: fondo de dunas al atardecer con reloj, tiempo, isla dinámica y barra de tareas propia" src="resources/readme/hero.jpg" width="100%">
</p>

---

## Qué es

Velvet Desktop es una aplicación gratuita y de código abierto para personalizar el escritorio de Windows:

- **Fondos animados**: 16 escenas propias que reaccionan al ratón y a la música, además de tus vídeos, GIF, imágenes y programas. También en la pantalla de bloqueo y como salvapantallas.
- **Widgets**: relojes, fechas, música, tiempo, fotos, notas, metas y el estado de tu PC. Piezas sueltas sobre el fondo, sin cajas.
- **Isla dinámica**: lo que suena, tus avisos y el volumen en el borde superior, con burbujas para tus apps, tu música o una foto.
- **Mods**: barra de tareas, menú de inicio y centro de control con diseño propio, Explorador translúcido y animaciones de pantalla.
- **Escritorios completos**: Escritorio Velvet y GlassOS, con barra superior, dock y búsqueda rápida.
- **Conjuntos**: barra, isla, widgets y fondo que combinan, puestos de una vez.

Está escrito entero en Rust, con su propio motor gráfico. No lleva navegador dentro, ni entornos que instalar, ni programas de terceros: dos ejecutables de unos pocos megas. Todo funciona en tu equipo, sin publicidad y sin telemetría.

### Widgets

Se colocan directamente sobre tu fondo, se arrastran, se agrandan por la esquina y con el botón derecho se personalizan.

<img alt="La colección de widgets de Velvet Desktop sobre un fondo de medusas" src="resources/readme/widgets.jpg" width="100%">

### Mods

Cada diseño se ve antes de ponerlo, con la pieza real sobre tu propio fondo. La barra de tareas va en cualquier borde y del color que quieras.

<img alt="La página de la barra de tareas: ocho diseños, color, lado y tamaño" src="resources/readme/mods.jpg" width="100%">

### Centros de control

Quince diseños: de cristal, al estilo de macOS, GNOME y KDE, y como los de un teléfono. Con el color y la opacidad que elijas, de 0 a 100.

<img alt="Seis centros de control: estilo macOS, GNOME, KDE, Android, Galaxy e iPhone" src="resources/readme/centros.jpg" width="100%">

### GlassOS

Barra superior, dock, lanzador, búsqueda, centro de control, avisos con calendario y una vista con todas tus ventanas.

<img alt="GlassOS con el panel de avisos, calendario y tiempo abierto" src="resources/readme/glassos.jpg" width="100%">

### Conjuntos

<img alt="Los ocho conjuntos de Velvet Desktop" src="resources/readme/conjuntos.jpg" width="100%">

## Descarga e instalación

Para **Windows 10 (1903 o posterior) y Windows 11 de 64 bits**.

1. Ve a [Releases](../../releases/latest) y descarga `VelvetDesktop_Setup_<versión>_x64.exe`.
2. Ejecútalo. No necesita permisos de administrador (instala para tu usuario) ni descarga nada más.

Si ya tenías una versión anterior, el instalador la actualiza en el mismo sitio y conserva tus fondos, widgets y ajustes. A partir de ahí, Velvet busca versiones nuevas en este repositorio una vez al día y te avisa; se instalan desde Ajustes, tras comprobar que el archivo es exactamente el publicado aquí.

## Compilar desde el código

Hacen falta [Rust](https://rustup.rs) con las herramientas de C++ de Visual Studio y, solo para el instalador, [Inno Setup 6](https://jrsoftware.org/isinfo.php).

```powershell
cd velvet
cargo run -p velvet-shell      # el escritorio: velvet.exe
cargo run -p velvet-app        # la ventana: velvet-app.exe
cargo test --workspace

# El instalador sale en velvet\target\instalador
.\installer\crear.ps1
```

| Carpeta | Contenido |
|--|--|
| `velvet/gfx` | El motor: ventanas, dibujo, cristal, controles y animaciones |
| `velvet/art` | Escenas animadas y widgets |
| `velvet/core` | Ajustes, biblioteca, mods y datos guardados |
| `velvet/shell` | `velvet.exe`: fondos, barra, menús, isla, widgets y mods |
| `velvet/app` | `velvet-app.exe`: la ventana y la bienvenida |
| `velvet/hlsl` | Compila los sombreadores al construir |
| `velvet/installer` | Instalador de Windows |
| `website` | Página de presentación |

## Licencia

Velvet Desktop es software libre bajo la **[Licencia Pública General de GNU, versión 3 (GPL-3.0)](LICENSE)**.

Puedes usarlo, estudiarlo, modificarlo y compartirlo. Si distribuyes una versión (modificada o no), debes hacerlo también bajo la GPL-3.0, con su código fuente y conservando los avisos de autoría.

El nombre «Velvet Desktop», su logotipo y el nombre «Quark Cloud Studios» no forman parte de la licencia del código: si publicas una versión modificada, usa otro nombre y otro logotipo.

## Créditos

Velvet Desktop es una obra derivada de **[Lively Wallpaper](https://github.com/rocksdanister/lively)**, de Dani John (rocksdanister) y sus colaboradores, publicado bajo GPL-3.0. Gracias a todo su equipo por hacerlo de código abierto.

El efecto de cristal parte de la óptica de [liquid-rust](https://github.com/al1h3n/liquid-rust), de al1h3n (MIT).

Velvet Desktop no está afiliado a Lively Wallpaper ni a Microsoft. Windows es una marca de Microsoft Corporation.

## Privacidad

Velvet Desktop no recopila datos personales. Consulta [PRIVACY.md](PRIVACY.md).

---

## English

**Velvet Desktop** by Quark Cloud Studios (QCS) is a free, open-source desktop customization app for Windows 10/11 x64: animated wallpapers, widgets, a dynamic island, full glass desktops and mods. Written entirely in Rust with its own Direct3D engine: no browser inside, nothing else to install. Download the installer from [Releases](../../releases/latest).

It started as a fork of [Lively Wallpaper](https://github.com/rocksdanister/lively) by rocksdanister and contributors, and like it is licensed under **GPL-3.0**.
