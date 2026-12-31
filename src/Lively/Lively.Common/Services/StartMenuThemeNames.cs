using System;
using System.Collections.Generic;

namespace Lively.Common.Services
{
    /// <summary>Names the launcher designs show, and the template ids the page and the window use.</summary>
    public static class StartMenuThemeNames
    {
        public static readonly Dictionary<string, string> ToTemplate = new(StringComparer.OrdinalIgnoreCase)
        {
            ["Liquid Glass"] = "LiquidGlass2",
            ["Una hoja"] = "TranslucentStartMenu",
            ["Lado a lado"] = "SideBySide",
            ["Solo búsqueda"] = "OnlySearch",
            ["Columna"] = "Column",
            ["Mosaico"] = "Mosaic",
        };

        public static readonly Dictionary<string, string> FromOld = new(StringComparer.OrdinalIgnoreCase)
        {
            ["LiquidGlass2"] = "Liquid Glass",
            ["TranslucentStartMenu"] = "Una hoja",
            ["SideBySide"] = "Lado a lado",
            ["OnlySearch"] = "Solo búsqueda",
        };

        /// <summary>Template id for a design name (old ids pass through).</summary>
        public static string Template(string name) =>
            string.IsNullOrWhiteSpace(name) ? "LiquidGlass2" : ToTemplate.TryGetValue(name, out var t) ? t : name;
    }
}
