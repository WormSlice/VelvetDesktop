using Lively.Models.Enums;
using System;

namespace Lively.Services
{
    /// <summary>
    /// What each "Windows 11 Taskbar Styler" template does: the native accent applied to the taskbar and
    /// the island drawn behind its icons (none, the full bar, or only from Start to the last app).
    /// </summary>
    public static class TaskbarStyles
    {
        public readonly record struct Style(TaskbarTheme Accent, string Island, bool Fit, bool TrayIsland);

        public static Style Resolve(string template)
        {
            var t = (template ?? string.Empty).Trim();
            bool fitted = t.Contains("Ajustad", StringComparison.OrdinalIgnoreCase);

            if (t.Equals("SimpleTransparent", StringComparison.OrdinalIgnoreCase))
                return new(TaskbarTheme.wallpaper, null, false, false);
            if (t.Equals("Translucent", StringComparison.OrdinalIgnoreCase))
                return new(TaskbarTheme.clear, null, false, false);
            if (t.Contains("Píldora", StringComparison.OrdinalIgnoreCase) || t.Contains("Pildora", StringComparison.OrdinalIgnoreCase))
                return new(TaskbarTheme.clear, "pill", true, false);
            if (t.Contains("Islas", StringComparison.OrdinalIgnoreCase))
                return new(TaskbarTheme.clear, "liquid_glass", true, true);
            if (t.Contains("Simple", StringComparison.OrdinalIgnoreCase))
                return new(TaskbarTheme.clear, "simple_taskbar", fitted, false);

            // "Liquid Glass", "Liquid Glass Ajustado" and anything unknown.
            return new(TaskbarTheme.clear, "liquid_glass", fitted, false);
        }
    }
}
