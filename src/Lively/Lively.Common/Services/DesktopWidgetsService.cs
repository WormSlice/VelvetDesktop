using Lively.Models;
using Newtonsoft.Json;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;

namespace Lively.Common.Services
{
    public class DesktopWidgetsService
    {
        private static readonly string WidgetsConfigPath =
            Path.Combine(Constants.CommonPaths.AppDataDir, "desktop_widgets.json");

        private static readonly string ModsConfigPath =
            Path.Combine(Constants.CommonPaths.AppDataDir, "desktop_mods.json");

        public static event EventHandler WidgetsChanged;
        public static event EventHandler ModsChanged;

        public static List<DesktopWidgetModel> GetDefaultInstalledWidgets()
        {
            return
            [
                // Typographic widgets: no box, the type is the design.
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.spacedday",
                    Name = "Día Espaciado",
                    Category = "Tipografía",
                    Description = "Día de la semana enorme y espaciado, fecha completa y hora. Sin caja: brilla con letras Liquid Glass o invertidas.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Letras Liquid Glass",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 520,
                    PosY = 160,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.greeting",
                    Name = "Saludo del Día",
                    Category = "Tipografía",
                    Description = "Buenos días / tardes / noches entre dos líneas, el día en letra geométrica, fecha y hora.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Letras Invertidas",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 860,
                    PosY = 200,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.nowplaying",
                    Name = "Música en Reproducción",
                    Category = "Música",
                    Description = "Canción y artista que suenan en cualquier app, barra de progreso y controles anterior / pausa / siguiente.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FF8A1E",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 520,
                    PosY = 520,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.weatherorb",
                    Name = "Clima Orbe",
                    Category = "Clima",
                    Description = "Sol en un orbe de color con nubes según el tiempo, ciudad y temperatura actual.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFC400",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 420,
                    PosY = 700,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.recyclebin",
                    Name = "Papelera",
                    Category = "Sistema",
                    Description = "Archivos y espacio ocupado en la papelera de reciclaje; haz clic para abrirla.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FF8A1E",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 900,
                    PosY = 700,
                    GlassBlur = 50
                },

                // Popular modern-desktop designs.
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.analog",
                    Name = "Reloj Analógico",
                    Category = "Relojes",
                    Description = "Esfera minimalista con marcas finas, manecillas blancas y segundero de color.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE917",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#2F8CFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 1180,
                    PosY = 120,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.monthcal",
                    Name = "Calendario del Mes",
                    Category = "Calendario",
                    Description = "El mes completo con el día de hoy resaltado en un círculo de color, estilo iOS.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE787",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Liquid Glass (iOS 27)",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#2F8CFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 1200,
                    PosY = 420,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.dotmatrix",
                    Name = "Reloj de Puntos",
                    Category = "Relojes",
                    Description = "Hora en una matriz de puntos con el día debajo; tipografía propia de puntos.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE916",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FF3B30",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 160,
                    PosY = 160,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.rings",
                    Name = "Anillos del Sistema",
                    Category = "Sistema",
                    Description = "Uso de CPU, RAM y batería en anillos concéntricos que se llenan en tiempo real.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE9D9",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#2F8CFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 160,
                    PosY = 480,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.quote",
                    Name = "Frase del Día",
                    Category = "Inspiración",
                    Description = "Una cita distinta cada día en tipografía editorial.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8BD",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 620,
                    PosY = 760,
                    GlassBlur = 50
                },

                // Game-style widgets: blocky pixel lettering (our own 5x7 font).
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.pixelclock",
                    Name = "Reloj Pixel",
                    Category = "Juegos",
                    Description = "Hora en letras de bloques pixeladas, el día del año y un sol que cruza el cielo.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE7FC",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFD84A",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 640,
                    PosY = 120,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.hearts",
                    Name = "Corazones y Experiencia",
                    Category = "Juegos",
                    Description = "La batería como corazones pixelados y una barra de experiencia que se llena con el día.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uEB51",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FF2D3C",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 600,
                    PosY = 860,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.arcade",
                    Name = "Máquina Arcade",
                    Category = "Juegos",
                    Description = "Pantalla de récord retro: la hora como puntuación, 1UP y INSERT COIN parpadeando.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE7FC",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FF2ECC",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 1100,
                    PosY = 760,
                    GlassBlur = 50
                },

                // 3. iOS APP FOLDER (Liquid Glass)
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.ios.appfolder",
                    Name = "Carpeta de aplicaciones",
                    Category = "Escritorio",
                    Description = "Tus apps a mano en una carpeta limpia: iconos grandes, nombres cortos y un toque para abrirlas. Elige las apps y el título.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8B7",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Liquid Glass",
                    FolderTitle = "Aplicaciones",
                    Rating = 5.0,
                    Downloads = "72.4k",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 480,
                    PosY = 220,
                    GlassBlur = 50
                },

                // 4. RELOJ DIGITAL MINIMALISTA
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.clock",
                    Name = "Reloj Digital Minimalista",
                    Category = "Relojes",
                    Description = "Tipografía editorial elegante con día de la semana superior, hora y fecha completa con soporte para tema Liquid Glass o Flotante.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE823",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Letras Liquid Glass",
                    Rating = 5.0,
                    Downloads = "65.1k",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 100,
                    PosY = 80,
                    GlassBlur = 50
                },

                // 5. DUAL BAR MINIMAL CLOCK
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.dualbar",
                    Name = "Dual Bar Clock",
                    Category = "Relojes",
                    Description = "Reloj de doble bloque numérico minimalista con divisor vertical y fecha sincronizada.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE823",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Letras Invertidas",
                    Rating = 4.9,
                    Downloads = "42.0k",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 100,
                    PosY = 260,
                    GlassBlur = 50
                },

                // 6. PILL CAPSULES WEATHER & CLOCK
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.pills",
                    Name = "Pill Capsules Weather & Clock",
                    Category = "Relojes",
                    Description = "Cápsula de cristal líquido con hora en vivo, estado del tiempo y temperatura en formato horizontal compacto.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE953",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Liquid Glass",
                    Rating = 4.9,
                    Downloads = "38.5k",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 100,
                    PosY = 480,
                    GlassBlur = 50
                },

                // 7. TODAY IS EDITORIAL HERO
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.geoday",
                    Name = "Día Futurista",
                    Category = "Tipografía",
                    Description = "El día en nuestras letras geométricas (la A sin travesaño, la M en doble pico), muy espaciado, con la fecha y la hora debajo.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 400,
                    PosY = 140,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.geovert",
                    Name = "Día Vertical",
                    Category = "Tipografía",
                    Description = "Las letras del día una debajo de otra y la fecha corriendo en vertical junto a una línea fina.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 80,
                    PosY = 120,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.tategaki",
                    Name = "Tategaki",
                    Category = "Tipografía",
                    Description = "Escritura japonesa vertical: el día en kanji con letra Mincho, la fecha y la hora en columnas y un sello rojo.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#D23B2E",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 1300,
                    PosY = 80,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.magazine",
                    Name = "Revista",
                    Category = "Tipografía",
                    Description = "El día en una serif cursiva de revista sobre el número del día enorme en contorno, con mes, año y hora.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 200,
                    PosY = 420,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.handwrite",
                    Name = "Manuscrita",
                    Category = "Tipografía",
                    Description = "Un saludo escrito a mano con una pincelada, el día y la hora en letra fina.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 520,
                    PosY = 420,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.condensed",
                    Name = "Hora Condensada",
                    Category = "Tipografía",
                    Description = "Las horas sobre los minutos, enormes y estrechas, con el día subiendo por el lado.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 900,
                    PosY = 380,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.outlineday",
                    Name = "Día en Contorno",
                    Category = "Tipografía",
                    Description = "El día gigante solo en contorno y la hora sólida cruzándolo por la mitad.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 300,
                    PosY = 640,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.timewords",
                    Name = "Hora en Palabras",
                    Category = "Tipografía",
                    Description = "La hora escrita: «son las / nueve / y cincuenta y dos / de la noche», con pesos distintos.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 1200,
                    PosY = 420,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.papercard",
                    Name = "Tarjeta de papel",
                    Category = "Tipografía",
                    Description = "El número del día en una serif grande sobre papel cálido, el día de la semana espaciado y la hora en monoespaciada con acento terracota.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 90,
                    PosY = 90,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.blocks",
                    Name = "Bloques",
                    Category = "Reloj",
                    Description = "La hora y los minutos en bloques sólidos de pizarra y arcilla, con el día en una pestaña mostaza.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 120,
                    PosY = 120,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.calmweather",
                    Name = "Clima sereno",
                    Category = "Información",
                    Description = "La temperatura grande y ligera, el cielo en palabras y el lugar, sobre un gris verdoso profundo.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 160,
                    PosY = 160,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.vinyl",
                    Name = "Vinilo",
                    Category = "Música",
                    Description = "Un disco que gira mientras suena tu música, con la portada en la etiqueta, el título en serif y controles discretos.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 200,
                    PosY = 200,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.dayruler",
                    Name = "Regla del día",
                    Category = "Información",
                    Description = "Las 24 horas como una regla con la hora actual marcada y cuánto queda del día.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 240,
                    PosY = 240,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.serifweek",
                    Name = "Semana serif",
                    Category = "Calendario",
                    Description = "El mes en una serif cursiva y la semana con el día de hoy en un círculo arena.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 280,
                    PosY = 280,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.monoline",
                    Name = "Línea",
                    Category = "Tipografía",
                    Description = "Una sola línea monoespaciada con el día, la fecha y la hora, y cuánto del día ha pasado debajo.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 80,
                    PosY = 40,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.bilingual",
                    Name = "Doble Idioma",
                    Category = "Tipografía",
                    Description = "El día en kanji enorme y tenue detrás, y encima el día en nuestras letras geométricas.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 700,
                    PosY = 160,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.dateblock",
                    Name = "Fecha en Bloque",
                    Category = "Tipografía",
                    Description = "El número del día enorme y, junto a una línea, el mes, el día y la hora apilados.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 120,
                    PosY = 300,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.textring",
                    Name = "Círculo de Fecha",
                    Category = "Tipografía",
                    Description = "La fecha escrita alrededor de un anillo que gira despacio, con la hora en el centro.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 1300,
                    PosY = 600,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.geogreet",
                    Name = "Saludo Futurista",
                    Category = "Tipografía",
                    Description = "Línea, saludo, el día corto en letras geométricas gruesas, fecha, hora y otra línea, en vertical.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FFFFFF",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 1400,
                    PosY = 240,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.aesthmonth",
                    Name = "Mes Estético",
                    Category = "Tipografía",
                    Description = "El mes en letras de estilo japonés con relieve, el día, la hora dicha con palabras y cuánto del día ha pasado.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE787",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FF8A1E",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 420,
                    PosY = 120,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.pastelday",
                    Name = "Fecha Rosa",
                    Category = "Estético",
                    Description = "Ficha rosa empolvado con el mes en letra cursiva, el número del día grande y el día de la semana.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#C18A7C",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 80,
                    PosY = 120,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.lovelyday",
                    Name = "Frase Bonita",
                    Category = "Estético",
                    Description = "Tarjeta clara con una ramita dibujada y una frase amable que cambia cada día.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#A9AD94",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 80,
                    PosY = 340,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.pastelclock",
                    Name = "Reloj Pastel",
                    Category = "Estético",
                    Description = "La hora en una letra serif suave sobre una ficha color arena, con la fecha en versalitas.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#DCC7B5",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 300,
                    PosY = 120,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.animesky",
                    Name = "Cielo Anime",
                    Category = "Anime",
                    Description = "El cielo de la hora estilo anime: amanecer, día, atardecer o noche con estrellas, nubes que pasan, colinas, la hora y un saludo en japonés.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#4B9BE6",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 520,
                    PosY = 120,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.sakura",
                    Name = "Sakura",
                    Category = "Anime",
                    Description = "Pétalos de cerezo cayendo sobre una tarjeta nocturna, con una rama en flor, la hora y la fecha en japonés.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#F6B7C8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 520,
                    PosY = 340,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.mangapanel",
                    Name = "Viñeta Manga",
                    Category = "Anime",
                    Description = "Una viñeta de manga con tramado y líneas de velocidad; la hora va gritada en un bocadillo y una onomatopeya en japonés.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#E0303C",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 880,
                    PosY = 120,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.nekoclock",
                    Name = "Gato Neko",
                    Category = "Anime",
                    Description = "Un gatito sentado sobre el reloj que parpadea y mueve la cola; de noche se duerme.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#F5D36B",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 880,
                    PosY = 360,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.musiccard",
                    Name = "Tarjeta Musical",
                    Category = "Música",
                    Description = "Tarjeta clara con la carátula, el título, el artista y los botones para pausar o cambiar de canción.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D6",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FF8A1E",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 560,
                    PosY = 380,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.topviz",
                    Name = "Barras de Audio",
                    Category = "Música",
                    Description = "Barras que cuelgan del borde de arriba y se mueven con el sonido real de tu PC.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE9D9",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FF8A1E",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 160,
                    PosY = 0,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.musicmini",
                    Name = "Canción Mínima",
                    Category = "Música",
                    Description = "Un disco que gira, el artista en letras de estilo japonés y el título de la canción. Para una esquina.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D6",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FF8A1E",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 40,
                    PosY = 720,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.powermini",
                    Name = "Energía Mínima",
                    Category = "Productividad",
                    Description = "Tres iconos pequeños para suspender, apagar y reiniciar (piden un segundo clic).",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE7E8",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#FF8A1E",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 1460,
                    PosY = 640,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.riceprofile",
                    Name = "Perfil",
                    Category = "Rice",
                    Description = "Tu foto de cuenta, un saludo, tu nombre y el tiempo que lleva encendido el PC, en la paleta que elijas.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE77B",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#CBA6F7",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 60,
                    PosY = 80,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.neofetch",
                    Name = "Neofetch",
                    Category = "Rice",
                    Description = "Tu PC descrito como en la terminal de Linux: sistema, equipo, CPU, GPU, memoria, disco y pantalla, con la paleta de colores debajo.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE756",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#CBA6F7",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 60,
                    PosY = 240,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.ricegauges",
                    Name = "Medidores",
                    Category = "Rice",
                    Description = "CPU, RAM, disco y batería en anillos de colores que se mueven en vivo.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE9D9",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#CBA6F7",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 520,
                    PosY = 80,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.riceplayer",
                    Name = "Reproductor Rice",
                    Category = "Rice",
                    Description = "La canción que suena con su carátula, barra de progreso y botones para pausar o cambiar de canción.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8D6",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#CBA6F7",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 520,
                    PosY = 260,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.hyprlock",
                    Name = "Reloj de Bloqueo",
                    Category = "Rice",
                    Description = "Reloj enorme de pantalla de bloqueo, con la fecha y un saludo.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE121",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#CBA6F7",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 600,
                    PosY = 420,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.ricepower",
                    Name = "Menú de Energía",
                    Category = "Rice",
                    Description = "Bloquear, suspender, reiniciar y apagar. Suspender, reiniciar y apagar piden un segundo clic para evitar sustos.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE7E8",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#CBA6F7",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 60,
                    PosY = 560,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.worldclock",
                    Name = "Reloj Mundial",
                    Category = "Relojes",
                    Description = "Tu hora y la de Nueva York, Madrid y Tokio, con la diferencia de horas y si allí ya es mañana.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE12B",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 140,
                    PosY = 160,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.yearprogress",
                    Name = "Progreso del Año",
                    Category = "Productividad",
                    Description = "Cuánto llevas del día, la semana, el mes y el año, en barras que avanzan solas.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE9D2",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 140,
                    PosY = 420,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.pomodoro",
                    Name = "Pomodoro",
                    Category = "Productividad",
                    Description = "Temporizador de concentración: 25 minutos de enfoque y 5 de descanso. Pulsa ▶ para empezar o pausar y ↺ para reiniciar.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE916",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 520,
                    PosY = 160,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.forecast",
                    Name = "Pronóstico 5 Días",
                    Category = "Clima",
                    Description = "El tiempo de hoy y de los próximos cuatro días con máximas y mínimas, para tu zona o la ciudad que elijas.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE9CA",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 520,
                    PosY = 420,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.moonphase",
                    Name = "Fase Lunar",
                    Category = "Clima",
                    Description = "La luna de esta noche dibujada con su fase real, cuánto está iluminada y cuándo será luna llena.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE708",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 900,
                    PosY = 160,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.countdown",
                    Name = "Cuenta Atrás",
                    Category = "Tipografía",
                    Description = "Los días que faltan para Navidad o Año Nuevo, con las horas y minutos que quedan.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE916",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 900,
                    PosY = 420,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.weekstrip",
                    Name = "Semana",
                    Category = "Productividad",
                    Description = "La semana de lunes a domingo con sus fechas y el día de hoy resaltado.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE787",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Minimalista / Sencillo",
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 140,
                    PosY = 640,
                    GlassBlur = 50
                },
                new DesktopWidgetModel
                {
                    Id = "wallpaperly.widget.todayis",
                    Name = "Today is Editorial Hero",
                    Category = "Relojes",
                    Description = "Bloque tipográfico editorial suizo 'Today is' con badges numéricos para horas y minutos y día de la semana destacado.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE787",
                    IsInstalled = true,
                    IsActive = false,
                    VisualTheme = "Letras Liquid Glass",
                    Rating = 5.0,
                    Downloads = "51.2k",
                    AccentColor = "#38BDF8",
                    Scale = 1.0,
                    Opacity = 1.0,
                    PosX = 100,
                    PosY = 620,
                    GlassBlur = 50
                },
                .. PackWidgets()
            ];
        }

        // The pack of everyday widgets (web_widgets/pack.js): key, name, category, icon, description.
        private static readonly (string Key, string Name, string Category, string Glyph, string Description)[] Pack =
        [
            ("todo", "Tareas", "Productividad", "", "Lista de pendientes: escribe y pulsa Enter, márcalas al terminar y borra las hechas de una vez."),
            ("stickynote", "Nota Adhesiva", "Productividad", "", "Una nota de papel en la que escribes directamente; cuatro colores para elegir."),
            ("habits", "Hábitos de la Semana", "Productividad", "", "Tres hábitos con los siete días de la semana para marcar y la racha de cada uno."),
            ("timer", "Temporizador", "Productividad", "", "Elige los minutos y arranca; suena y parpadea cuando llega a cero."),
            ("stopwatch", "Cronómetro", "Productividad", "", "Cronómetro con centésimas y vueltas."),
            ("dayplan", "Agenda del Día", "Productividad", "", "Las horas de alrededor con lo que planeaste para cada una y una línea que marca el ahora."),
            ("deadline", "Fecha Límite", "Productividad", "", "Cuenta los días que faltan para tu entrega o evento, con una barra de progreso."),
            ("workday", "Jornada Laboral", "Productividad", "", "Cuánto llevas de tu horario de trabajo y cuánto te queda; tú pones la entrada y la salida."),
            ("kanban", "Tablero Kanban", "Productividad", "", "Por hacer, haciendo y hecho: tarjetas que avanzas de columna con una flecha."),
            ("routine", "Rutina Diaria", "Productividad", "", "La misma lista cada día, que se desmarca sola por la mañana, con el progreso en un anillo."),
            ("meeting", "Próxima Reunión", "Productividad", "", "Nombre, hora y enlace de tu reunión; cuenta atrás, avisa cinco minutos antes y te une con un clic."),
            ("counter", "Contador", "Productividad", "", "Cuenta vasos, repeticiones, páginas o lo que quieras con más y menos."),
            ("intention", "Intención del Día", "Productividad", "", "Una frase grande que guía tu día; cada día empieza una nueva."),
            ("reminders", "Recordatorios", "Productividad", "", "Un texto y una hora: a esa hora suena y se ilumina."),
            ("goals", "Metas del Mes", "Productividad", "", "Tres metas con su porcentaje de avance; cada mes vuelven a empezar."),
            ("matrix", "Matriz de Prioridades", "Productividad", "", "Matriz de Eisenhower: hacer ya, planificar, delegar y eliminar."),
            ("quicklinks", "Accesos Web", "Accesos rápidos", "", "Gmail, YouTube, Drive, Calendario, WhatsApp, Maps, Outlook y Netflix a un clic."),
            ("launcher", "Apps de Windows", "Accesos rápidos", "", "Explorador, Calculadora, Bloc de notas, Terminal, Recortes, Administrador de tareas, Paint y Ajustes."),
            ("websearch", "Buscador Web", "Accesos rápidos", "", "Busca en Google, YouTube, Wikipedia o Maps sin abrir antes el navegador."),
            ("winsettings", "Ajustes Rápidos", "Accesos rápidos", "", "Wi-Fi, Bluetooth, pantalla, sonido, energía, Windows Update, apps y personalización."),
            ("places", "Mis Carpetas", "Accesos rápidos", "", "Descargas, Documentos, Escritorio, Imágenes, Música, Vídeos, Este equipo y Papelera."),
            ("aitools", "Asistentes de IA", "Accesos rápidos", "", "ChatGPT, Claude, Gemini, Copilot, Perplexity y DeepL a un clic."),
            ("cpugraph", "Gráfica de CPU", "Sistema", "", "Uso del procesador en vivo con la gráfica del último minuto y el nombre de tu CPU."),
            ("ramgraph", "Gráfica de Memoria", "Sistema", "", "Memoria usada y libre en GB, con su gráfica del último minuto."),
            ("diskspace", "Espacio en Disco", "Sistema", "", "Cuánto te queda libre en el disco del sistema; se pone en rojo cuando está casi lleno."),
            ("netspeed", "Velocidad de Red", "Sistema", "", "Bajada y subida en vivo con sus gráficas."),
            ("batterypro", "Batería", "Sistema", "", "Batería grande con el porcentaje, si está cargando y el tiempo que queda."),
            ("uptime", "Tiempo Encendido", "Sistema", "", "Cuánto lleva encendido el PC y desde cuándo; te avisa si conviene reiniciar."),
            ("statusbar", "Barra de Estado", "Sistema", "", "CPU, RAM, disco, red y batería en una sola tira."),
            ("mypc", "Mi PC", "Sistema", "", "Windows, procesador, gráfica, RAM, pantalla y disco de tu equipo de un vistazo."),
            ("ping", "Estado de Internet", "Sistema", "", "Si hay conexión y cuánto tarda (ping), con su gráfica; ideal antes de jugar o de una videollamada."),
            ("speedo", "Velocímetro de CPU", "Sistema", "", "Indicador de aguja para el uso del procesador, con la memoria debajo."),
            ("ramtiles", "Memoria en Bloques", "Sistema", "", "Cincuenta bloques que se encienden según la memoria usada; amarillos y rojos cuando aprieta."),
            ("batterylog", "Historial de Batería", "Sistema", "", "Gráfica de la batería de las últimas dos horas."),
            ("retromon", "Monitor Retro", "Sistema", "", "CPU y RAM dibujadas en una pantalla verde de fósforo, como un osciloscopio."),
            ("pchealth", "Salud del PC", "Sistema", "", "Una nota de 0 a 100 y consejos claros cuando el disco, la memoria o la batería necesitan atención."),
            ("suntimes", "Amanecer y Atardecer", "Clima", "", "El arco del sol con la hora de salida y puesta y cuánta luz queda."),
            ("rainhours", "Lluvia por Horas", "Clima", "", "Probabilidad de lluvia de las próximas 12 horas en barras."),
            ("temphours", "Temperatura del Día", "Clima", "", "Curva de temperatura de las próximas 24 horas con la mínima y la máxima."),
            ("uv", "Índice UV", "Clima", "", "Índice ultravioleta actual y máximo del día, con consejo de protección."),
            ("airquality", "Calidad del Aire", "Clima", "", "Índice de calidad del aire con partículas PM2.5 y PM10."),
            ("feelslike", "Sensación Térmica", "Clima", "", "Cómo se siente la temperatura, con humedad, viento y lluvia."),
            ("wind", "Viento", "Clima", "", "Brújula con la dirección del viento, su velocidad y la escala de Beaufort."),
            ("weatherhero", "Clima Grande", "Clima", "", "Tarjeta grande cuyo color cambia con el cielo: despejado, nublado, lluvia o noche."),
            ("weekbars", "Pronóstico de 7 Días", "Clima", "", "Siete días con mínima, máxima, lluvia y una barra de rango para cada uno."),
            ("goldenhour", "Hora Dorada", "Clima", "", "Hora azul y hora dorada de hoy para tus fotos, y cuánto falta para la próxima."),
            ("seasons", "Estación del Año", "Clima", "", "En qué estación estás, cuánto ha avanzado y cuándo empieza la siguiente."),
            ("umbrella", "¿Llevo Paraguas?", "Clima", "", "Sí o no, según la lluvia prevista para lo que queda del día."),
            ("flipclock", "Reloj de Paletas", "Relojes", "", "Reloj de tarjetas que giran al cambiar cada número."),
            ("binaryclock", "Reloj Binario", "Relojes", "", "La hora en puntos encendidos, en binario, para los curiosos."),
            ("wordgrid", "Reloj de Palabras", "Relojes", "", "Se encienden las palabras que dicen la hora: «son las tres y cuarto»."),
            ("romanclock", "Reloj Romano", "Relojes", "", "Reloj de agujas clásico con números romanos."),
            ("daynight24", "Reloj de 24 Horas", "Relojes", "", "Esfera de 24 horas con el día y la noche de tu ciudad y dónde está el sol."),
            ("lcdclock", "Reloj LCD", "Relojes", "", "Pantalla verde de cristal líquido con dígitos de siete segmentos."),
            ("nixie", "Reloj Nixie", "Relojes", "", "Tubos de neón naranja con horas, minutos y segundos."),
            ("neonclock", "Reloj de Neón", "Relojes", "", "La hora en un letrero de neón que parpadea de vez en cuando."),
            ("tearoff", "Calendario de Taco", "Calendario", "", "La hoja del día, con el mes, el día de la semana y los días que quedan en el año."),
            ("yearmini", "Año Completo", "Calendario", "", "Los doce meses en miniatura con el día de hoy marcado."),
            ("weeknum", "Número de Semana", "Calendario", "", "Semana del año, día del año, trimestre y los días de esta semana."),
            ("yeardots", "Año en Puntos", "Calendario", "", "Un punto por cada día del año: los que han pasado, hoy y los que faltan."),
            ("tzplanner", "Husos Horarios", "Calendario", "", "Tu hora y la de dos ciudades, con las horas de trabajo de cada una para cuadrar llamadas."),
            ("weekend", "¿Ya es Viernes?", "Calendario", "", "La gran pregunta, con cuánto falta para el fin de semana."),
            ("birthdays", "Cumpleaños", "Calendario", "", "Los próximos cumpleaños de tu gente, cuántos años cumplen y en cuántos días."),
            ("alarm", "Alarma", "Relojes", "", "Suena y parpadea a la hora que pongas hasta que la detengas."),
            ("agecounter", "Mi Edad Exacta", "Calendario", "", "Tu edad con nueve decimales, corriendo en vivo, y los días vividos."),
            ("streak", "Racha", "Productividad", "", "Días seguidos sin (o con) algo, y tu mejor racha."),
            ("coverbig", "Carátula Grande", "Música", "", "La carátula a lo grande con su resplandor de color, barra de progreso y botones."),
            ("cassette", "Casete", "Música", "", "Lo que suena en un casete cuyas ruedas giran mientras reproduces."),
            ("radialviz", "Visualizador Circular", "Música", "", "Barras en círculo que bailan con el sonido real del PC alrededor de la carátula."),
            ("waveform", "Onda de Sonido", "Música", "", "Ondas que se mueven con el sonido real del PC."),
            ("mediapill", "Píldora Musical", "Música", "", "Barra compacta con la carátula girando, el título y los botones."),
            ("musicring", "Anillo Musical", "Música", "", "La carátula redonda con un anillo que marca el avance de la canción."),
            ("marquee", "Letrero Musical", "Música", "", "El título y el artista pasando como un letrero luminoso."),
            ("radio", "Radio Online", "Música", "", "Seis emisoras gratuitas (SomaFM) para trabajar o relajarte, con su volumen."),
            ("ambient", "Sonidos para Concentrarte", "Música", "", "Lluvia, ruido blanco y marrón, olas, viento y chimenea generados en tu PC; se pueden mezclar."),
            ("metronome", "Metrónomo", "Música", "", "Tempo de 30 a 240, tap tempo y el primer tiempo más agudo."),
            ("water", "Agua del Día", "Salud y bienestar", "", "Ocho vasos para marcar a lo largo del día."),
            ("breathe", "Respira", "Salud y bienestar", "", "Respiración guiada 4-7-8, en caja o tranquila, con un círculo que crece y se encoge."),
            ("eyerest", "Descanso Visual", "Salud y bienestar", "", "Regla 20-20-20: cada 20 minutos te avisa que mires lejos 20 segundos."),
            ("activebreak", "Pausas Activas", "Salud y bienestar", "", "Te recuerda levantarte cada 30, 45 o 60 minutos y te propone un estiramiento."),
            ("sleepcalc", "Calculadora de Sueño", "Salud y bienestar", "", "A qué hora despertar si te duermes ahora y a qué hora acostarte, por ciclos de 90 minutos."),
            ("mood", "Estado de Ánimo", "Salud y bienestar", "", "Un toque al día para anotar cómo te sientes y ver tu semana en colores."),
            ("meds", "Medicinas", "Salud y bienestar", "", "Tus medicinas o vitaminas con su hora; marca cada toma del día."),
            ("fasting", "Ayuno Intermitente", "Salud y bienestar", "", "Planes 16:8, 18:6 o 14:10 con un anillo que muestra cuánto llevas."),
            ("rates", "Divisas", "Finanzas", "", "Cambio del dólar, euro, peso y otras monedas, actualizado cada pocas horas. Solo referencia."),
            ("converter", "Conversor de Moneda", "Finanzas", "", "Convierte entre diez monedas con el cambio del día. Solo referencia."),
            ("crypto", "Criptomonedas", "Finanzas", "", "Precio de Bitcoin, Ethereum, Solana y BNB y su cambio en 24 horas. Solo información, no es consejo de inversión."),
            ("budget", "Presupuesto del Mes", "Finanzas", "", "Lo que puedes gastar, lo que llevas y cuánto te queda por día."),
            ("savings", "Meta de Ahorro", "Finanzas", "", "Tu meta, cuánto llevas ahorrado y un anillo de progreso."),
            ("subs", "Suscripciones", "Finanzas", "", "Tus suscripciones, cuánto suman al mes y cuál se cobra pronto."),
            ("wordday", "Palabra del Día", "Estudio", "", "Una palabra en inglés cada día con su significado y un ejemplo."),
            ("schedule", "Horario de Clases", "Estudio", "", "Tus clases o actividades de hoy, la actual resaltada."),
            ("calculator", "Calculadora", "Herramientas", "", "Calculadora con paréntesis y porcentajes siempre a mano."),
            ("units", "Conversor de Unidades", "Herramientas", "", "Longitud, peso, volumen, velocidad y temperatura."),
            ("palette", "Paleta de Colores", "Herramientas", "", "Cinco colores que combinan; toca uno para copiar su código."),
            ("password", "Generador de Contraseñas", "Herramientas", "", "Contraseñas seguras y aleatorias con medidor de fuerza; se copian con un clic."),
            ("dice", "Dados y Moneda", "Herramientas", "", "Dos dados, D20, cara o sello y un número del 1 al 100."),
            ("reading", "Libro que Leo", "Estudio", "", "Tu libro, la página en la que vas y cuándo lo terminarás a tu ritmo."),
            ("splitbill", "Dividir la Cuenta", "Herramientas", "", "Total, propina y personas: cuánto paga cada uno."),
            ("translate", "Traducir", "Herramientas", "", "Escribe un texto y ábrelo traducido en Google Traductor."),
        ];

        private static readonly Dictionary<string, string> PackAccent = new()
        {
            ["Productividad"] = "#7DD3FC", ["Accesos rápidos"] = "#A5B4FC", ["Sistema"] = "#4ADE80", ["Clima"] = "#FBBF24",
            ["Relojes"] = "#F9A8D4", ["Calendario"] = "#FCA5A5", ["Música"] = "#FF8A1E", ["Salud y bienestar"] = "#5EEAD4",
            ["Finanzas"] = "#86EFAC", ["Estudio"] = "#C4B5FD", ["Herramientas"] = "#C4B5FD",
        };

        private static IEnumerable<DesktopWidgetModel> PackWidgets() => Pack.Select((p, i) => new DesktopWidgetModel
        {
            Id = "wallpaperly.widget.x-" + p.Key,
            Name = p.Name,
            Category = p.Category,
            Description = p.Description,
            Author = "Velvet Desktop",
            Version = "1.0.0",
            IconGlyph = p.Glyph,
            IsInstalled = true,
            IsActive = false,
            VisualTheme = "Minimalista / Sencillo",
            Rating = 5.0,
            Downloads = "Nuevo",
            AccentColor = p.Key == "neonclock" ? "#E879F9" : (PackAccent.TryGetValue(p.Category, out var a) ? a : "#7DD3FC"),
            Scale = 1.0,
            Opacity = 1.0,
            PosX = 160 + i % 5 * 300,
            PosY = 140 + i / 5 % 3 * 260,
            GlassBlur = 50
        });

        public static List<DesktopWidgetModel> GetStoreWidgets()
        {
            return [];
        }

        public static List<DesktopModModel> GetDefaultInstalledMods()
        {
            string currentTaskbarTheme = "SimpleTransparent";
            string currentStartMenuTheme = "Liquid Glass";

            return
            [
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.taskbar.styler",
                    Name = "Windows 11 Taskbar Styler",
                    Category = "Barra de Tareas",
                    Description = "Barra de tareas propia de Velvet Desktop: sustituye a la de Windows con estilos transparentes, traslúcidos, cristal líquido, píldora o islas ajustadas a los iconos. Al desactivarlo vuelve la barra de Windows.",
                    Author = "Velvet Desktop",
                    Version = "2.0.0",
                    IconGlyph = "\uE790",
                    IsInstalled = true,
                    IsEnabled = true,
                    SelectedTheme = currentTaskbarTheme,
                    Themes = new() { "SimpleTransparent", "Translucent", "Liquid Glass", "Simple taskbar", "Liquid Glass Ajustado", "Simple Ajustado", "Píldora Flotante", "Islas Separadas" },
                    Rating = 5.0,
                    Downloads = "142.8k",
                    Compatibility = "Windows 11"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.startmenu.styler",
                    Name = "Buscador de Apps & Menú de Inicio",
                    Category = "Buscador y Menú",
                    Description = "Menú de Inicio propio de Velvet Desktop con cristal LiquidGlass, acrílico translúcido, diseño lado a lado o solo búsqueda. Se abre con la tecla Windows y el botón Inicio mientras el mod está activo.",
                    Author = "Velvet Desktop",
                    Version = "2.0.0",
                    IconGlyph = "\uE721",
                    IsInstalled = true,
                    IsEnabled = true,
                    SelectedTheme = currentStartMenuTheme,
                    Themes = new() { "Liquid Glass", "Una hoja", "Lado a lado", "Solo búsqueda", "Columna", "Mosaico" },
                    Rating = 4.9,
                    Downloads = "98.5k",
                    Compatibility = "Windows 11"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.controlcenter",
                    Name = "Centro de control",
                    Category = "Configuración rápida",
                    Description = "Sustituye la configuración rápida de Windows (Win+A y el botón de red, volumen y batería de la barra) por un Centro de control propio: Wi-Fi, Bluetooth, brillo, volumen, multimedia y accesos rápidos. Temas Liquid Glass y sencillos, con distintas organizaciones y animaciones.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsEnabled = false,
                    SelectedTheme = "Liquid Glass",
                    Themes = new() { "Liquid Glass", "Liquid Glass Burbujas", "Mosaico", "Velvet", "Grafito", "Sencillo Oscuro", "Sencillo Claro", "Lista Compacta", "Panel Lateral" },
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.ai.assistant",
                    Name = "Asistente IA flotante",
                    Category = "Productividad",
                    Description = "Un botón flotante que puedes arrastrar a cualquier parte y abre un chat de IA a su lado: ChatGPT, Claude, Gemini, Copilot o Perplexity. Inicias sesión una vez y se recuerda. También se abre con Ctrl+Mayús+Espacio.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE99A",
                    IsInstalled = true,
                    IsEnabled = false,
                    SelectedTheme = "ChatGPT",
                    Themes = new() { "ChatGPT", "Claude", "Gemini", "Copilot", "Perplexity" },
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.explorer.backdrop",
                    Name = "Explorador translúcido",
                    Category = "Explorador",
                    Description = "Todo el Explorador de archivos se vuelve de cristal: detrás de cada ventana va un cristal borroso con el tono que elijas (negro, grafito, azul noche, morado o vino) y la ventana se vuelve transparente para dejarlo ver; elige también cuánto. Sigue a la ventana al moverla, cambiarla de tamaño o minimizarla. Al desactivarlo todo vuelve a como estaba.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE8B7",
                    IsInstalled = true,
                    IsEnabled = false,
                    SelectedTheme = "Grafito, medio transparente",
                    Themes = new() { "Negro, poco transparente", "Negro, medio transparente", "Negro, muy transparente", "Grafito, poco transparente", "Grafito, medio transparente", "Grafito, muy transparente", "Azul noche, poco transparente", "Azul noche, medio transparente", "Azul noche, muy transparente", "Morado, poco transparente", "Morado, medio transparente", "Morado, muy transparente", "Vino, poco transparente", "Vino, medio transparente", "Vino, muy transparente" },
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.screenfx",
                    Name = "Animaciones de pantalla",
                    Category = "Escritorio",
                    Description = "Animaciones a pantalla completa con un atajo, la barra de tareas y la isla incluidas. Ctrl+Shift+1: una espada atraviesa la pantalla desde atrás con cuatro cortes entre chispas, la luz se cuela por las grietas, todo explota hacia ti en pedazos de cristal y se vuelve a armar solo. Ctrl+Shift+2: nace un agujero negro que curva la luz y se traga el escritorio por partes: primero los iconos, luego los widgets, cada ventana estirándose hacia él, la barra de tareas y al final el fondo, hasta dejarlo todo negro; después desaparece en un destello y la pantalla vuelve con una onda expansiva. Ctrl+Shift+3: la pantalla arde en brasas y ceniza y vuelve. Solo es una animación: no cierra ni toca nada. Si esos atajos los usa otro programa, elige F1, F2 y F3.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsEnabled = false,
                    SelectedTheme = "Ctrl+Shift+1, 2 y 3",
                    Themes = new() { "Ctrl+Shift+1, 2 y 3", "Ctrl+Shift+F1, F2 y F3" },
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.shortcut.guide",
                    Name = "Guía de atajos",
                    Category = "Ayuda",
                    Description = "Mantén pulsada la tecla Windows un momento y aparece una chuleta con los atajos de teclado más útiles de Windows y Velvet Desktop. Al soltarla desaparece.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE765",
                    IsInstalled = true,
                    IsEnabled = false,
                    SelectedTheme = null,
                    Themes = new() {  },
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.alwaysontop",
                    Name = "Siempre visible",
                    Category = "Productividad",
                    Description = "Pulsa Win+Ctrl+T para fijar la ventana activa por encima de todas las demás (un vídeo, unas notas, una calculadora). Vuelve a pulsarlo para soltarla.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE718",
                    IsInstalled = true,
                    IsEnabled = false,
                    SelectedTheme = null,
                    Themes = new() {  },
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.keepawake",
                    Name = "Mantener encendido",
                    Category = "Productividad",
                    Description = "Mientras está activo, el PC no se suspende y, si quieres, la pantalla tampoco se apaga. Útil para descargas largas, presentaciones o música.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE7E8",
                    IsInstalled = true,
                    IsEnabled = false,
                    SelectedTheme = "Sistema y pantalla",
                    Themes = new() { "Sistema y pantalla", "Solo el sistema" },
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.macos.tahoe",
                    Name = "GlassOS",
                    Category = "Interfaz completa",
                    Description = "Convierte el escritorio en GlassOS: barra superior de cristal, Dock con aumento, cuadrícula de apps, búsqueda rápida (Alt+Espacio), Centro de control, iconos de cristal y fondos día/noche. Sustituye a los mods de barra y menú mientras está activo.",
                    Author = "Velvet Desktop · iconos de Vince Liuice (MacTahoe)",
                    Version = "1.0.0",
                    IconGlyph = "",
                    IsInstalled = true,
                    IsEnabled = false,
                    SelectedTheme = "GlassOS Claro",
                    Themes = new() { "GlassOS Claro", "GlassOS Oscuro" },
                    GlassBlur = 60,
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.mod.desktop",
                    Name = "Velvet Desktop",
                    Category = "Interfaz completa",
                    Description = "El escritorio de Velvet Desktop: piezas que cuelgan del borde de la pantalla como la isla dinámica, una barra con tus escritorios virtuales y el reloj, un dock que sube desde abajo y un lanzador propio. Mismos temas que la isla y el coral de Velvet Desktop como acento (o el color que elijas). Sustituye a los mods de barra y menú mientras está activo.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\uE80F",
                    IsInstalled = true,
                    IsEnabled = false,
                    SelectedTheme = "Negro",
                    Themes = new() { "Negro", "Grafito", "Medianoche", "Aurora", "Océano", "Bosque", "Atardecer", "Blanco" },
                    GlassBlur = 60,
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.set.negro",
                    Name = "Negro",
                    Category = "Conjunto por color",
                    Description = "Todo en negro: barra en islas oscuras abajo, isla negra, el día en grande, la canción y el clima. Fondo negro de DesktopHut.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\ue793",
                    IsInstalled = true,
                    IsEnabled = false,
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.set.monocromo",
                    Name = "Monocromo",
                    Category = "Conjunto por color",
                    Description = "Blanco y negro: barra clara arriba con las apps a la izquierda, isla blanca y widgets de revista en tinta. Fondo en blanco y negro de DesktopHut.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\ue771",
                    IsInstalled = true,
                    IsEnabled = false,
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.set.oceano",
                    Name = "Océano",
                    Category = "Conjunto por color",
                    Description = "Azul profundo: barra de cristal abajo a la izquierda, isla océano, el clima y la música. Fondo azul de DesktopHut.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\ue753",
                    IsInstalled = true,
                    IsEnabled = false,
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.set.sakura",
                    Name = "Sakura",
                    Category = "Conjunto por color",
                    Description = "Rosa y suave: píldora a la derecha con el reloj arriba, isla atardecer, escritura vertical y tarjeta musical. Fondo rosa de DesktopHut.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\ue734",
                    IsInstalled = true,
                    IsEnabled = false,
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.set.medianoche",
                    Name = "Medianoche",
                    Category = "Conjunto por color",
                    Description = "Azul noche: barra de cristal a la izquierda, isla medianoche, barras de audio y saludo. Fondo del espacio de DesktopHut.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\ue945",
                    IsInstalled = true,
                    IsEnabled = false,
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                },
                new DesktopModModel
                {
                    Id = "wallpaperly.set.bosque",
                    Name = "Bosque",
                    Category = "Conjunto por color",
                    Description = "Verde y calma: islas abajo a la derecha con el reloj al inicio, isla bosque, el mes en grande y la música. Fondo de naturaleza de DesktopHut.",
                    Author = "Velvet Desktop",
                    Version = "1.0.0",
                    IconGlyph = "\ue913",
                    IsInstalled = true,
                    IsEnabled = false,
                    Rating = 5.0,
                    Downloads = "Nuevo",
                    Compatibility = "Windows 11 / 10"
                }
            ];
        }

        public static List<DesktopModModel> GetStoreMods()
        {
            return [];
        }

        private static List<DesktopWidgetModel> _cachedWidgets = null;

        public static List<DesktopWidgetModel> LoadWidgets()
        {
            if (File.Exists(WidgetsConfigPath))
            {
                for (int attempt = 0; attempt < 5; attempt++)
                {
                    try
                    {
                        using (var stream = new FileStream(WidgetsConfigPath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite))
                        using (var reader = new StreamReader(stream, System.Text.Encoding.UTF8))
                        {
                            var json = reader.ReadToEnd();
                            if (!string.IsNullOrWhiteSpace(json))
                            {
                                var list = JsonConvert.DeserializeObject<List<DesktopWidgetModel>>(json);
                                if (list != null && list.Count > 0)
                                {
                                    var defaults = GetDefaultInstalledWidgets();
                                    bool updated = false;
                                    var defaultIds = new HashSet<string>(defaults.Select(d => d.Id));
                                    int removed = list.RemoveAll(w => w.Id == "wallpaperly.widget.liquidglass.button" || w.Id == "wallpaperly.widget.macos.liquidglass.dock" || !defaultIds.Contains(w.Id) && (w.Id.Contains(".canopy.") || w.Id.Contains(".illustro.") || w.Id.Contains(".flatclean.") || w.Id.Contains(".mond.") || w.Id.Contains(".mii.") || w.Id.Contains(".enigma.") || w.Id.Contains(".brew.") || (w.Category != null && (w.Category.Contains("Canopy") || w.Category.Contains("illustro")))));
                                    if (removed > 0) updated = true;
                                    foreach (var def in defaults)
                                    {
                                        var existing = list.FirstOrDefault(w => w.Id == def.Id);
                                        if (existing == null)
                                        {
                                            list.Add(def);
                                            updated = true;
                                        }
                                        // Renamed or redescribed widgets: keep the user's settings, refresh the text.
                                        else if (existing.Name != def.Name || existing.Description != def.Description || existing.Category != def.Category)
                                        {
                                            existing.Name = def.Name;
                                            existing.Description = def.Description;
                                            existing.Category = def.Category;
                                            updated = true;
                                        }
                                    }
                                    if (updated)
                                    {
                                        SaveWidgets(list);
                                    }
                                    _cachedWidgets = list;
                                    return list;
                                }
                            }
                        }
                    }
                    catch (IOException)
                    {
                        Thread.Sleep(40);
                    }
                    catch (Exception ex)
                    {
                        System.Diagnostics.Debug.WriteLine($"Error reading widgets: {ex.Message}");
                        break;
                    }
                }
            }

            if (_cachedWidgets != null && _cachedWidgets.Count > 0)
            {
                return _cachedWidgets;
            }

            var initial = GetDefaultInstalledWidgets();
            _cachedWidgets = initial;
            SaveWidgets(initial);
            return initial;
        }

        public static void SaveWidgets(IEnumerable<DesktopWidgetModel> widgets)
        {
            try
            {
                var dir = Path.GetDirectoryName(WidgetsConfigPath);
                if (!Directory.Exists(dir))
                    Directory.CreateDirectory(dir);

                var listToSave = widgets.ToList();
                _cachedWidgets = listToSave;

                var json = JsonConvert.SerializeObject(listToSave, Formatting.Indented);
                for (int attempt = 0; attempt < 5; attempt++)
                {
                    try
                    {
                        using (var stream = new FileStream(WidgetsConfigPath, FileMode.Create, FileAccess.Write, FileShare.Read))
                        using (var writer = new StreamWriter(stream, System.Text.Encoding.UTF8))
                        {
                            writer.Write(json);
                        }
                        break;
                    }
                    catch (IOException)
                    {
                        Thread.Sleep(40);
                    }
                }
                WidgetsChanged?.Invoke(null, EventArgs.Empty);
            }
            catch (Exception ex)
            {
                System.Diagnostics.Debug.WriteLine($"Error saving widgets: {ex.Message}");
            }
        }

        public static void UpdateSingleWidget(DesktopWidgetModel widget)
        {
            if (widget == null) return;
            try
            {
                List<DesktopWidgetModel> current = null;
                if (File.Exists(WidgetsConfigPath))
                {
                    try
                    {
                        var diskJson = File.ReadAllText(WidgetsConfigPath);
                        current = JsonConvert.DeserializeObject<List<DesktopWidgetModel>>(diskJson);
                    }
                    catch { }
                }
                current ??= GetDefaultInstalledWidgets();

                var match = current.FirstOrDefault(w => w.Id == widget.Id);
                if (match != null)
                {
                    match.IsActive = widget.IsActive;
                    match.Scale = widget.Scale;
                    match.Rotation = widget.Rotation;
                    match.VizLength = widget.VizLength;
                    match.Opacity = widget.Opacity;
                    match.AccentColor = widget.AccentColor;
                    match.FolderStyle = widget.FolderStyle;
                    match.FolderTitle = widget.FolderTitle;
                    match.FolderApps = widget.FolderApps;
                    match.VisualTheme = widget.VisualTheme;
                    match.PosX = widget.PosX;
                    match.PosY = widget.PosY;
                    match.Language = widget.Language;
                    match.IsLocked = widget.IsLocked;
                    match.Is24Hour = widget.Is24Hour;
                    match.ShowSeconds = widget.ShowSeconds;
                    match.TemperatureUnit = widget.TemperatureUnit;
                    match.CityName = widget.CityName;
                }
                else
                {
                    current.Add(widget);
                }

                _cachedWidgets = current;

                var dir = Path.GetDirectoryName(WidgetsConfigPath);
                if (!Directory.Exists(dir))
                    Directory.CreateDirectory(dir);

                File.WriteAllText(WidgetsConfigPath, JsonConvert.SerializeObject(current, Formatting.Indented), System.Text.Encoding.UTF8);
                WidgetsChanged?.Invoke(null, EventArgs.Empty);
            }
            catch (Exception ex)
            {
                System.Diagnostics.Debug.WriteLine(ex.Message);
            }
        }

        private static readonly object ModsFileLock = new();

        public static List<DesktopModModel> LoadMods()
        {
            bool fileExists = File.Exists(ModsConfigPath);
            try
            {
                if (fileExists)
                {
                    List<DesktopModModel> list = null;
                    // The UI and core processes share this file; retry while the other side is mid-write.
                    for (int attempt = 0; attempt < 5; attempt++)
                    {
                        try
                        {
                            string json;
                            lock (ModsFileLock)
                            {
                                using var stream = new FileStream(ModsConfigPath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
                                using var reader = new StreamReader(stream, System.Text.Encoding.UTF8);
                                json = reader.ReadToEnd();
                            }
                            list = JsonConvert.DeserializeObject<List<DesktopModModel>>(json);
                            if (list != null)
                                break;
                        }
                        catch (Exception ex) when (ex is IOException || ex is JsonException)
                        {
                            list = null;
                        }
                        Thread.Sleep(40);
                    }

                    if (list == null)
                    {
                        // Unreadable right now: do not overwrite the user's file with defaults.
                        return _cachedMods ?? GetDefaultInstalledMods();
                    }

                    if (list.Count > 0 && list.Any(m => m.Id == "wallpaperly.mod.taskbar.styler"))
                    {
                        var defaults = GetDefaultInstalledMods();
                        bool updated = false;

                        var oldIsland = list.FirstOrDefault(m => m.Id == "wallpaperly.mod.dynamic.island");
                        if (oldIsland != null)
                            Lively.Common.Helpers.IslandSettingsStore.MigrateFromMod(oldIsland.IsEnabled);

                        // Remove deprecated/removed mods
                        var validList = list.Where(m => defaults.Any(d => d.Id == m.Id)).ToList();
                        if (validList.Count != list.Count)
                        {
                            list = validList;
                            updated = true;
                        }

                        foreach (var def in defaults)
                        {
                            var existing = list.FirstOrDefault(m => m.Id == def.Id);
                            if (existing == null)
                            {
                                list.Add(def);
                                updated = true;
                            }
                            else
                            {
                                // Keep display metadata in sync with the built-in definition (fixes stale or mis-encoded text).
                                if (existing.Name != def.Name || existing.Description != def.Description ||
                                    existing.Category != def.Category || existing.Version != def.Version ||
                                    existing.IconGlyph != def.IconGlyph || existing.Compatibility != def.Compatibility)
                                {
                                    existing.Name = def.Name;
                                    existing.Description = def.Description;
                                    existing.Category = def.Category;
                                    existing.Version = def.Version;
                                    existing.IconGlyph = def.IconGlyph;
                                    existing.Compatibility = def.Compatibility;
                                    updated = true;
                                }
                                // The macOS theme became GlassOS: keep the light/dark choice across the rename.
                                if (existing.SelectedTheme != null && existing.SelectedTheme.StartsWith("Tahoe "))
                                {
                                    existing.SelectedTheme = "GlassOS " + existing.SelectedTheme.Substring(6);
                                    updated = true;
                                }
                                // The launcher's designs got readable names.
                                if (existing.Id == "wallpaperly.mod.startmenu.styler" && existing.SelectedTheme != null &&
                                    StartMenuThemeNames.FromOld.TryGetValue(existing.SelectedTheme, out var renamed))
                                {
                                    existing.SelectedTheme = renamed;
                                    updated = true;
                                }
                                if (existing.Themes == null || !existing.Themes.SequenceEqual(def.Themes))
                                {
                                    existing.Themes = def.Themes;
                                    if (!def.Themes.Contains(existing.SelectedTheme))
                                    {
                                        existing.SelectedTheme = def.SelectedTheme;
                                    }
                                    updated = true;
                                }
                                if (string.IsNullOrEmpty(existing.SelectedTheme))
                                {
                                    existing.SelectedTheme = def.SelectedTheme;
                                    updated = true;
                                }
                            }
                        }
                        // Color sets that were retired (e.g. "Neón") leave the list.
                        if (list.RemoveAll(m => m.Id != null && m.Id.StartsWith("wallpaperly.set.") && !defaults.Any(d => d.Id == m.Id)) > 0)
                            updated = true;
                        if (updated)
                        {
                            WriteModsFile(list);
                        }
                        _cachedMods = list;
                        return list;
                    }
                }
            }
            catch (Exception ex)
            {
                System.Diagnostics.Debug.WriteLine(ex.Message);
            }

            var defaultsFallback = GetDefaultInstalledMods();
            WriteModsFile(defaultsFallback);
            _cachedMods = defaultsFallback;
            return defaultsFallback;
        }

        private static List<DesktopModModel> _cachedMods = null;

        private static bool WriteModsFile(IEnumerable<DesktopModModel> mods)
        {
            var dir = Path.GetDirectoryName(ModsConfigPath);
            if (!Directory.Exists(dir))
                Directory.CreateDirectory(dir);

            var json = JsonConvert.SerializeObject(mods, Formatting.Indented);
            for (int attempt = 0; attempt < 5; attempt++)
            {
                try
                {
                    lock (ModsFileLock)
                    {
                        using var stream = new FileStream(ModsConfigPath, FileMode.Create, FileAccess.Write, FileShare.Read);
                        using var writer = new StreamWriter(stream, System.Text.Encoding.UTF8);
                        writer.Write(json);
                    }
                    return true;
                }
                catch (IOException)
                {
                    Thread.Sleep(40);
                }
            }
            return false;
        }

        public static void SaveMods(IEnumerable<DesktopModModel> mods)
        {
            try
            {
                var listToSave = mods.ToList();
                if (WriteModsFile(listToSave))
                {
                    _cachedMods = listToSave;
                    ModsChanged?.Invoke(null, EventArgs.Empty);
                }
            }
            catch (Exception ex)
            {
                System.Diagnostics.Debug.WriteLine(ex.Message);
            }
        }
    }
}
