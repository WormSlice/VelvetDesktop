using System.Collections.Generic;
using System.Linq;

namespace Lively.UI.Shared
{
    /// <summary>One piece a customization layer brings. <see cref="Option"/> names what turns it off: a
    /// DesktopModModel bool? property, or "part:x" for a piece of a color set; null when it cannot be turned off.</summary>
    public sealed record LayerPart(string Name, string Detail, string Glyph, string Option);

    /// <summary>What a color set changes when it is turned on.</summary>
    public sealed record SetRecipe(
        string IslandTheme,
        string TaskbarTheme,
        string Edge,
        string Align,
        bool TrayAtStart,
        string DesktopHutUrl,
        string DesktopHutName,
        (string id, double cx, double y, double width, string theme)[] Widgets);

    public sealed record LayerInfo(string Id, string Preview, string Tagline, string[] Changes, LayerPart[] Parts, SetRecipe Recipe = null);

    /// <summary>The detail page of each customization layer: preview, what it changes and its pieces.</summary>
    public static class LayerCatalog
    {
        public const string SetPrefix = "wallpaperly.set.";

        private static readonly LayerPart Wallpaper = new("Fondo de DesktopHut", "Abre la colección en DesktopHut; el fondo que descargues ahí se instala solo.", "", "part:wallpaper");
        private static readonly LayerPart Widgets = new("Widgets del conjunto", "Activa y coloca sus widgets (los demás se apagan).", "", "part:widgets");
        private static readonly LayerPart Taskbar = new("Barra de tareas", "El diseño, la posición y la alineación de la barra.", "", "part:taskbar");
        private static readonly LayerPart Island = new("Tema de la isla dinámica", "Pinta la isla con el color del conjunto.", "", "part:island");

        private static string Edge(string e) => e switch { "left" => "a la izquierda", "right" => "a la derecha", "top" => "arriba", _ => "abajo" };
        private static string Align(string a, string e) => a switch
        {
            "start" => e is "left" or "right" ? ", apps arriba" : ", apps a la izquierda",
            "end" => e is "left" or "right" ? ", apps abajo" : ", apps a la derecha",
            _ => ", apps al centro"
        };

        private static LayerInfo Set(string key, string tagline, SetRecipe r, params string[] widgets) => new(
            SetPrefix + key,
            $"ms-appx:///Assets/Layers/{key}.jpg",
            tagline,
            new[]
            {
                $"Barra «{r.TaskbarTheme}» {Edge(r.Edge)}{Align(r.Align, r.Edge)}, con el reloj al {(r.TrayAtStart ? "inicio" : "final")}.",
                $"Isla dinámica en tema {r.IslandTheme}.",
                "Widgets: " + string.Join(", ", widgets) + ".",
                $"Fondo: eliges uno de {r.DesktopHutName} en DesktopHut (se abre en tu navegador)."
            },
            new[] { Taskbar, Island, Widgets, Wallpaper },
            r);

        public static readonly LayerInfo[] All =
        {
            new("wallpaperly.mod.macos.tahoe", "ms-appx:///Assets/Layers/glassos.jpg",
                "Un escritorio de cristal: barra superior, Dock con aumento y búsqueda rápida.",
                new[]
                {
                    "Oculta la barra de tareas de Windows y pone una barra superior de cristal con el menú de la app activa.",
                    "Un Dock abajo con aumento, Launchpad (cuadrícula de apps) y Papelera.",
                    "Búsqueda rápida con Alt+Espacio y un Centro de control de cristal.",
                    "Sustituye a los mods de barra y menú mientras está activa."
                },
                new[]
                {
                    new LayerPart("Barra superior de cristal", "Menú de la app activa, Wi-Fi, batería, búsqueda y reloj.", "", null),
                    new LayerPart("Dock con Launchpad", "Apps fijadas y abiertas, cuadrícula de apps y Papelera.", "", null),
                    new LayerPart("Búsqueda y Centro de control", "Alt+Espacio para buscar; controles rápidos de cristal.", "", null),
                    new LayerPart("Fondos GlassOS día / noche", "Cambia el fondo con el modo claro u oscuro.", "", nameof(Lively.Models.DesktopModModel.ApplyThemeWallpaper)),
                    new LayerPart("Modo claro / oscuro de Windows", "Windows cambia de modo junto con la capa.", "", nameof(Lively.Models.DesktopModModel.SyncWindowsTheme)),
                    new LayerPart("Minimizar hacia el Dock", "Las ventanas se minimizan hacia el Dock (reinicia el Explorador).", "", nameof(Lively.Models.DesktopModModel.MinimizeToDock)),
                }),
            new("wallpaperly.mod.desktop", "ms-appx:///Assets/Layers/desktop.jpg",
                "El escritorio de Velvet Desktop: piezas que cuelgan del borde, como la isla.",
                new[]
                {
                    "Una barra en pestañas que cuelgan del borde superior, con tus escritorios virtuales y el reloj; el centro queda libre para la isla.",
                    "Un dock que sube desde el borde inferior y un lanzador propio.",
                    "Ocho temas (los de la isla) con el coral de Velvet Desktop o el acento que elijas.",
                    "Sustituye a los mods de barra y menú mientras está activa."
                },
                new[]
                {
                    new LayerPart("Barra superior", "Pestañas con el logo, los escritorios, la app activa, los iconos y el reloj.", "", nameof(Lively.Models.DesktopModModel.ShowTopBar)),
                    new LayerPart("Dock con aumento", "Los iconos crecen al pasar el mouse.", "", nameof(Lively.Models.DesktopModModel.DockMagnify)),
                    new LayerPart("Lanzador propio", "Se abre desde el logo de la barra.", "", null),
                    new LayerPart("Modo claro / oscuro de Windows", "Windows cambia de modo junto con el tema.", "", nameof(Lively.Models.DesktopModModel.SyncWindowsTheme)),
                }),
            Set("negro", "Todo en negro: islas oscuras abajo y la hora en grande.",
                new SetRecipe("negro", "Islas Separadas", "bottom", "center", false,
                    "https://www.desktophut.com/category/black-live-wallpapers", "fondos negros",
                    new[]
                    {
                        ("wallpaperly.widget.geoday", 0.50, 0.16, 354.0, "Minimalista / Sencillo"),
                        ("wallpaperly.widget.musicmini", 0.50, 0.80, 322.0, "Minimalista / Sencillo"),
                        ("wallpaperly.widget.weatherorb", 0.88, 0.10, 230.0, "Minimalista / Sencillo"),
                    }),
                "día futurista", "canción mínima", "clima en orbe"),
            Set("monocromo", "Blanco y negro: barra clara arriba a la izquierda y tinta de revista.",
                new SetRecipe("blanco", "Simple Ajustado", "top", "start", false,
                    "https://www.desktophut.com/category/black-and-white", "fondos en blanco y negro",
                    new[]
                    {
                        ("wallpaperly.widget.magazine", 0.74, 0.26, 266.0, "Tinta oscura (fondos claros)"),
                        ("wallpaperly.widget.timewords", 0.74, 0.54, 139.0, "Tinta oscura (fondos claros)"),
                        ("wallpaperly.widget.powermini", 0.97, 0.80, 15.0, "Tinta oscura (fondos claros)"),
                    }),
                "revista", "hora en palabras", "energía mínima"),
            Set("oceano", "Azul profundo: cristal abajo a la izquierda y el clima a la vista.",
                new SetRecipe("oceano", "Liquid Glass Ajustado", "bottom", "start", false,
                    "https://www.desktophut.com/category/blue-live-wallpapers", "fondos azules",
                    new[]
                    {
                        ("wallpaperly.widget.weatherorb", 0.84, 0.12, 230.0, "Minimalista / Sencillo"),
                        ("wallpaperly.widget.nowplaying", 0.82, 0.42, 300.0, "Minimalista / Sencillo"),
                    }),
                "clima en orbe", "música en reproducción"),
            Set("sakura", "Rosa y suave: píldora a la derecha y letras de estilo japonés.",
                new SetRecipe("atardecer", "Píldora Flotante", "right", "center", true,
                    "https://www.desktophut.com/category/pink-live-wallpapers", "fondos rosas",
                    new[]
                    {
                        ("wallpaperly.widget.tategaki", 0.10, 0.10, 230.0, "Minimalista / Sencillo"),
                        ("wallpaperly.widget.musiccard", 0.20, 0.66, 308.0, "Minimalista / Sencillo"),
                    }),
                "escritura vertical", "tarjeta musical"),
            Set("medianoche", "Azul noche: cristal a la izquierda y barras de audio.",
                new SetRecipe("medianoche", "Liquid Glass", "left", "start", false,
                    "https://www.desktophut.com/tag/space", "fondos del espacio",
                    new[]
                    {
                        ("wallpaperly.widget.topviz", 0.55, 0.0, 1195.0, "Minimalista / Sencillo"),
                        ("wallpaperly.widget.geogreet", 0.82, 0.22, 137.0, "Minimalista / Sencillo"),
                        ("wallpaperly.widget.musicmini", 0.80, 0.86, 322.0, "Minimalista / Sencillo"),
                    }),
                "barras de audio", "saludo futurista", "canción mínima"),
            Set("bosque", "Verde y calma: islas abajo a la derecha y el mes en grande.",
                new SetRecipe("bosque", "Islas Separadas", "bottom", "end", true,
                    "https://www.desktophut.com/category/nature-live-wallpapers", "fondos de naturaleza",
                    new[]
                    {
                        ("wallpaperly.widget.aesthmonth", 0.50, 0.12, 603.0, "Minimalista / Sencillo"),
                        ("wallpaperly.widget.musiccard", 0.50, 0.42, 308.0, "Minimalista / Sencillo"),
                    }),
                "mes estético", "tarjeta musical"),
        };

        public static LayerInfo For(string id) => All.FirstOrDefault(l => l.Id == id);

        public static bool IsSet(string id) => id != null && id.StartsWith(SetPrefix);

        public static IEnumerable<string> SetIds => All.Where(l => l.Recipe != null).Select(l => l.Id);
    }
}
