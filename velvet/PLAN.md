# Velvet Desktop 2.0: migración a Rust

Decisiones (31-12-2026):
- Todo nativo en Rust. **Nada web**, ni siquiera bajo demanda (sin WebView2, CEF, Tauri ni Electron).
- WhatsApp, asistente IA y fondos HTML/URL quedan fuera hasta decidir algo nativo.
- La ventana de la app también usa nuestro motor (no Slint): menos peso y vistas previas reales.
- Los datos siguen en `%LOCALAPPDATA%\Lively Wallpaper` con las mismas claves. `VELVET_DATA` apunta a otra carpeta en pruebas.
- Nunca inyectar código en Explorer. Solo APIs públicas.
- La versión C# (rama `respaldo-csharp`, 1.2.2) sigue instalada hasta que la persona pruebe esta.

Estructura:
- `gfx`: motor (D3D11, Direct2D, DirectWrite, composición, cristal, interfaz inmediata, ventanas).
- `core`: datos y configuración. `cargo run -p velvet-core --example dump` muestra lo que entiende de una carpeta.
- `art`: fondos animados por GPU y widgets (los usan el escritorio y la app).
- `shell`: `velvet.exe`, todo lo que vive en el escritorio.
- `app`: `velvet-app.exe`, la ventana. Habla con `velvet.exe` por la tubería `core::PIPE`.

Cómo revisar sin tocar la pantalla: cada pieza se dibuja a PNG en `out/` con los ejemplos `preview`.

## Estado
(hecho = [x], falta = [ ], fuera por decisión = [-])

### Motor
- [x] Formas, texto, iconos, sombras, cristal sobre el fondo, trazos SVG, contornos de letras
- [x] Resortes, interfaz inmediata, ventanas compuestas, bucle que duerme si nada cambia
- [x] Lectura/guardado de imágenes

### Datos
- [x] Settings.json, desktop_mods.json, island.json, WallpaperLayout.json, performance_mode.json, biblioteca

### Fondos
- [ ] Enganche detrás de los iconos (Progman/WorkerW, escritorio elevado de 24H2)
- [ ] Imagen, vídeo (Media Foundation), GIF, programa (.exe, Unity, Godot)
- [ ] 16 fondos animados propios por GPU
- [ ] Varios monitores: por pantalla, extendido, duplicado. Escalado. Volumen
- [ ] Reglas de pausa: foco, pantalla completa, batería, ahorro, escritorio remoto, reglas por app, modo optimizado
- [ ] Fondo de pantalla de bloqueo (mezcla y widgets) y de escritorio automático
- [ ] Salvapantallas (inactividad, bloqueo, fundido, gracia)
- [ ] Profundidad con MiDaS
- [-] HTML/URL

### Barra de tareas
- [ ] Diseños nuevos, color a elegir, borde, alineación, reloj al inicio
- [ ] Apps ancladas y abiertas, menús, lista de ventanas, reordenar, arrastrar
- [ ] Bandeja: red, volumen, batería, reloj, iconos ocultos, mostrar escritorio
- [ ] Ocultar y devolver la barra de Windows (también tras un fallo)

### Mods
- [ ] Menú de inicio (6 diseños) con búsqueda de apps, archivos y ajustes
- [ ] Centro de control (9 diseños)
- [ ] Isla dinámica: música, avisos, volumen, temporizador, archivos, burbujas
- [ ] Escritorio Velvet y GlassOS
- [ ] Explorador translúcido, animaciones de pantalla, siempre visible, guía de atajos, mantener encendido
- [ ] Conjuntos por color
- [-] Asistente IA, WhatsApp

### Widgets
- [ ] Colección nueva sin cajas, colocación, edición, bloqueo

### App
- [ ] Biblioteca, añadir, personalizar, pantallas, widgets, mods, isla, ajustes, actualizaciones, acerca de, bienvenida

### Entrega
- [ ] Actualización desde GitHub Releases, instalador, inicio con Windows, icono de bandeja, línea de comandos
- [ ] Prueba en el escritorio real con la persona
