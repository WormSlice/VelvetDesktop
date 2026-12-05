using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;

namespace Lively.Services.Tahoe
{
    /// <summary>
    /// Finds the MacTahoe icon (assets/macos/icons/apps/*.svg) for a Windows app, by exe name, display name
    /// or a table of Windows-specific equivalents. Returns paths relative to the "macos.wallpaperly" host.
    /// </summary>
    public static class TahoeIcons
    {
        public static readonly string AssetsDir = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "assets", "macos");
        private static readonly Lazy<HashSet<string>> available = new(() =>
        {
            var dir = Path.Combine(AssetsDir, "icons", "apps");
            return Directory.Exists(dir)
                ? new HashSet<string>(Directory.GetFiles(dir, "*.svg").Select(Path.GetFileNameWithoutExtension), StringComparer.OrdinalIgnoreCase)
                : new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        });

        // Windows apps whose Linux/macOS counterpart has a different name. Keys are matched against
        // the lower-case display name and exe name; first hit wins, so specific entries go first.
        private static readonly (string key, string icon)[] Aliases =
        {
            ("explorador de archivos", "file-manager"), ("file explorer", "file-manager"), ("explorer", "file-manager"),
            ("configuración", "preferences-system"), ("settings", "preferences-system"), ("systemsettings", "preferences-system"),
            ("panel de control", "preferences-system"), ("control panel", "preferences-system"),
            ("microsoft store", "softwarecenter"), ("winstore", "softwarecenter"),
            ("terminal", "terminal"), ("windowsterminal", "terminal"), ("powershell", "terminal"), ("símbolo del sistema", "terminal"), ("cmd", "terminal"),
            ("calculadora", "calc"), ("calculator", "calc"),
            ("bloc de notas", "accessories-text-editor"), ("notepad", "accessories-text-editor"),
            ("paint", "gnome-paint"), ("mspaint", "gnome-paint"),
            ("fotos", "eog"), ("photos", "eog"),
            ("reproductor multimedia", "org.gnome.Totem"), ("media player", "org.gnome.Totem"),
            ("recortes", "accessories-screenshot"), ("snipping", "accessories-screenshot"),
            ("administrador de tareas", "utilities-system-monitor"), ("task manager", "utilities-system-monitor"), ("taskmgr", "utilities-system-monitor"),
            ("correo", "internet-mail"), ("outlook", "ms-outlook"), ("mail", "internet-mail"),
            ("calendario", "calendar"), ("calendar", "calendar"),
            ("visual studio code", "visual-studio-code"), ("code", "visual-studio-code"),
            ("google chrome", "google-chrome"), ("chrome", "google-chrome"),
            ("microsoft edge", "microsoft-edge"), ("msedge", "microsoft-edge"),
            ("brave", "brave"), ("firefox", "firefox"),
            ("spotify", "spotify-client"), ("whatsapp", "whatsapp"), ("telegram", "telegram"), ("discord", "discord"),
            ("steam", "steam"), ("claude", "claude"), ("obs", "obs"), ("vlc", "vlc"), ("gimp", "gimp"),
            ("word", "ms-word"), ("winword", "ms-word"), ("excel", "ms-excel"), ("powerpoint", "ms-powerpoint"), ("powerpnt", "ms-powerpoint"),
            ("onenote", "ms-onenote"), ("teams", "teams-for-linux"), ("zoom", "Zoom"), ("slack", "slack"), ("notion", "notion"),
            ("android studio", "android-studio"), ("minecraft", "minecraft"), ("dropbox", "dropbox"), ("postman", "postman"),
            ("wallpaperly", null), ("lively", null),
        };

        /// <returns>"icons/apps/x.svg", or null when MacTahoe has no icon for this app.</returns>
        public static string Resolve(string displayName, string exePath)
        {
            var set = available.Value;
            if (set.Count == 0)
                return null;

            var name = (displayName ?? string.Empty).Trim().ToLowerInvariant();
            var exe = string.IsNullOrEmpty(exePath) ? string.Empty : Path.GetFileNameWithoutExtension(exePath).ToLowerInvariant();

            foreach (var (key, icon) in Aliases)
            {
                if (name == key || exe == key || (key.Length > 4 && name.StartsWith(key)))
                    return icon == null ? null : Existing(icon);
            }

            // Direct hits: "steam" -> steam.svg, "Android Studio" -> android-studio.svg.
            foreach (var candidate in new[] { exe, Slug(name), Slug(exe) })
            {
                if (!string.IsNullOrEmpty(candidate) && set.Contains(candidate))
                    return Existing(candidate);
            }
            return null;
        }

        private static string Existing(string icon) =>
            available.Value.Contains(icon) ? $"icons/apps/{icon}.svg" : null;

        private static string Slug(string s) => Regex.Replace(s ?? string.Empty, @"[^a-z0-9]+", "-").Trim('-');
    }
}
