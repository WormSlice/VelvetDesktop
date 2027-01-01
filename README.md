<p align="center">
  <img alt="Velvet Desktop" src="resources/VelvetDesktop.png" width="160" />
  <h1 align="center">Velvet Desktop</h1>
  <p align="center">Tu escritorio, a tu manera. Fondos animados, widgets, isla dinámica y escritorios completos de cristal para Windows.</p>
  <p align="center">Creado por <b>Quark Cloud Studios (QCS)</b> con <a href="LICENSE">todos los derechos reservados</a></p>
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Versión" src="https://img.shields.io/github/v/release/WormSlice/VelvetDesktop?style=flat-square&label=versi%C3%B3n&color=C4553A"></a>
  <a href="LICENSE"><img alt="Licencia: todos los derechos reservados" src="https://img.shields.io/badge/licencia-todos%20los%20derechos%20reservados-1C1D1F?style=flat-square"></a>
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
  <img alt="Velvet Desktop: fondo de tinta con reloj, tiempo, tocadiscos, isla dinámica y barra de tareas propia" src="resources/readme/hero.jpg" width="100%">
</p>

---

## Qué es

Velvet Desktop es una aplicación gratuita, con el código a la vista, para personalizar el escritorio de Windows:

- **Fondos animados**: 16 escenas propias que reaccionan al ratón y a la música, además de tus vídeos, GIF, imágenes y programas. También en la pantalla de bloqueo y como salvapantallas.
- **Widgets**: relojes, fechas, música, tiempo, fotos, notas, metas y el estado de tu PC. Piezas sueltas sobre el fondo, sin cajas.
- **Isla dinámica**: lo que suena, tus avisos y el volumen en el borde superior, con burbujas para tus apps, tu música o una foto.
- **Mods**: barra de tareas, menú de inicio y centro de control con diseño propio, Explorador translúcido y animaciones de pantalla.
- **Escritorios completos**: Escritorio Velvet y GlassOS, con barra superior, dock y búsqueda rápida.
- **Temas completos**: barra, isla, widgets y menús que combinan, puestos de una vez.
- **Menú del escritorio**: con el clic derecho cambias de fondo, de tema y de widgets sin abrir la aplicación.

Está escrito entero en Rust, con su propio motor gráfico. No lleva navegador dentro, ni entornos que instalar, ni programas de terceros: dos ejecutables de unos pocos megas. Todo funciona en tu equipo, sin publicidad y sin telemetría.

### Widgets

Se colocan directamente sobre tu fondo, se arrastran, se agrandan por la esquina y con el botón derecho se personalizan.

<img alt="Relojes, fechas, tiempo, música y notas de Velvet Desktop sobre nueve fondos" src="resources/readme/widgets.jpg" width="100%">

### Mods

Cada diseño se ve antes de ponerlo, con la pieza real sobre tu propio fondo. La barra de tareas va en cualquier borde y del color que quieras.

<img alt="Los ocho diseños de la barra de tareas, cada uno de un color" src="resources/readme/mods.jpg" width="100%">

### Centros de control

Quince diseños: de cristal, al estilo de macOS, GNOME y KDE, y como los de un teléfono. Con el color y la opacidad que elijas, de 0 a 100.

<img alt="Seis centros de control: estilo macOS, GNOME, KDE, Android, Galaxy e iPhone" src="resources/readme/centros.jpg" width="100%">

### GlassOS

Barra superior, dock, lanzador, búsqueda, centro de control, avisos con calendario y una vista con todas tus ventanas.

<img alt="GlassOS con la barra superior, el dock y el centro de control abierto" src="resources/readme/glassos.jpg" width="100%">

### Temas completos

<img alt="Los ocho temas de Velvet Desktop" src="resources/readme/conjuntos.jpg" width="100%">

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

## Autor

Creado por **IngeDuvan** para Quark Cloud Studios (QCS).

## Licencia

© 2026 Quark Cloud Studios (QCS). **Todos los derechos reservados.** El código está a la vista, pero no es software libre: se rige por la **[Licencia de Código Visible de Velvet Desktop](LICENSE)**.

| Puedes | No puedes, sin permiso escrito |
|--|--|
| Usar Velvet Desktop gratis | Vender Velvet Desktop o un fork, ni ganar dinero con ellos |
| Leer y revisar el código | Usar partes del código o de los dibujos en otro producto |
| Descargarlo y compilarlo para ti | Repartir el instalador, o programas compilados de un fork |
| Crear forks y publicar su código gratis, con otro nombre, los avisos de autoría y esta misma licencia | Quitar los avisos de autoría o cambiar la licencia |

Las versiones 1.x, basadas en [Lively Wallpaper](https://github.com/rocksdanister/lively), se publicaron bajo la GPL-3.0 y la conservan. La 2.0 está escrita de nuevo.

El efecto de cristal parte de la óptica de [liquid-rust](https://github.com/al1h3n/liquid-rust), de al1h3n (MIT). Las licencias de las bibliotecas que usa están en [TERCEROS.txt](velvet/licenses/TERCEROS.txt).

Velvet Desktop no está afiliado a Microsoft. Windows es una marca de Microsoft Corporation.

## Privacidad

Velvet Desktop no recopila datos personales. Consulta [PRIVACY.md](PRIVACY.md).

---

## English

**Velvet Desktop** by Quark Cloud Studios (QCS) is a free, source-available desktop customization app for Windows 10/11 x64: animated wallpapers, widgets, a dynamic island, full glass desktops and mods. Written entirely in Rust with its own Direct3D engine: no browser inside, nothing else to install. Download the installer from [Releases](../../releases/latest).

© 2026 Quark Cloud Studios. **All rights reserved.** You may read, review, download and fork the code free of charge, but not sell it, monetise it or reuse it in other products. See [LICENSE](LICENSE) (Spanish, with an English summary). Versions 1.x, based on [Lively Wallpaper](https://github.com/rocksdanister/lively), remain under GPL-3.0.
