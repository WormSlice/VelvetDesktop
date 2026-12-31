using Lively.Common;
using Newtonsoft.Json;
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Threading;

namespace Lively.Services.StartMenu
{
    /// <summary>
    /// Everything the Start menu shows: installed apps (desktop and Store, from the shell's AppsFolder),
    /// their icons (cached as PNG files), recent files and the user's pinned apps.
    /// </summary>
    internal static class StartMenuAppsProvider
    {
        public sealed class AppEntry
        {
            public string Id { get; init; }
            public string Name { get; init; }
            public string Icon { get; init; }
        }

        public sealed class RecentEntry
        {
            public string Path { get; init; }
            public string Name { get; init; }
            public string Icon { get; init; }
            public string When { get; init; }
        }

        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        public static readonly string CacheDir = Path.Combine(Constants.CommonPaths.AppDataDir, "StartMenuCache");
        private static readonly string IconsDir = Path.Combine(CacheDir, "icons");
        public static readonly string AppsListPath = Path.Combine(CacheDir, "apps.json");
        private static readonly string PinsPath = Path.Combine(Constants.CommonPaths.AppDataDir, "startmenu_pins.json");
        private const string AppsFolder = "shell:::{4234d49b-0245-4df3-b780-3893943456e1}";

        // Pinned by default when present, matched by display name (Spanish and English Windows).
        private static readonly string[] DefaultPins =
        {
            "Microsoft Edge", "Google Chrome", "Brave", "Firefox", "Explorador de archivos", "File Explorer",
            "Configuración", "Settings", "Microsoft Store", "Bloc de notas", "Notepad", "Calculadora", "Calculator",
            "Fotos", "Photos", "Terminal", "Visual Studio Code", "Spotify", "WhatsApp", "Discord", "Steam", "Paint",
        };

        private static readonly object appsLock = new();
        private static List<AppEntry> apps = new();
        private static DateTime appsTime = DateTime.MinValue;

        public static List<AppEntry> Apps
        {
            get { lock (appsLock) return apps; }
        }

        public static bool IsStale => DateTime.Now - appsTime > TimeSpan.FromMinutes(5);

        private static int refreshing;

        /// <summary>Re-reads installed apps and extracts any missing icons. Slow the first time: run in background.</summary>
        public static void RefreshApps()
        {
            // One refresh at a time: the menu can ask for one while the startup refresh is still running.
            if (Interlocked.Exchange(ref refreshing, 1) == 1)
                return;
            try
            {
                var list = new List<AppEntry>();
                RunSta(() =>
                {
                    Directory.CreateDirectory(IconsDir);
                    dynamic shell = Activator.CreateInstance(Type.GetTypeFromProgID("Shell.Application"));
                    dynamic folder = shell.NameSpace(AppsFolder);
                    var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                    foreach (dynamic item in folder.Items())
                    {
                        // Some shortcut names start with invisible direction marks, which break sorting and grouping.
                        string name = ((string)item.Name)?.Trim().Trim('‎', '‏', '‪', '‫', '‬', '‭', '‮', '﻿');
                        string id = item.Path;
                        if (string.IsNullOrWhiteSpace(name) || string.IsNullOrWhiteSpace(id) || IsNoise(name, id) || !seen.Add(id))
                            continue;

                        list.Add(new AppEntry { Id = id, Name = name, Icon = EnsureIcon("shell:AppsFolder\\" + id, id) });
                    }
                });

                // A failed query must not wipe the list the menu is showing.
                if (list.Count == 0)
                    return;

                list.Sort((a, b) => string.Compare(a.Name, b.Name, StringComparison.CurrentCultureIgnoreCase));
                lock (appsLock)
                {
                    apps = list;
                    appsTime = DateTime.Now;
                }
                // The app's "Isla dinámica" section picks apps for the drawers from this list (with these icons).
                try { File.WriteAllText(AppsListPath, Newtonsoft.Json.JsonConvert.SerializeObject(list)); }
                catch (Exception ex) { Logger.Warn($"Start menu: could not save the app list: {ex.Message}"); }
                Logger.Info($"Start menu: {list.Count} apps indexed.");
            }
            finally
            {
                Interlocked.Exchange(ref refreshing, 0);
            }
        }

        private static bool IsNoise(string name, string id)
        {
            // Uninstallers, help files and web links clutter the list; the Windows Start menu hides most of them too.
            var n = name.ToLowerInvariant();
            return n.Contains("uninstall") || n.Contains("desinstalar") || n.StartsWith("readme") ||
                   id.StartsWith("http", StringComparison.OrdinalIgnoreCase) ||
                   id.EndsWith(".url", StringComparison.OrdinalIgnoreCase) ||
                   id.EndsWith(".chm", StringComparison.OrdinalIgnoreCase) ||
                   id.EndsWith(".txt", StringComparison.OrdinalIgnoreCase) ||
                   id.EndsWith(".pdf", StringComparison.OrdinalIgnoreCase);
        }

        public static List<RecentEntry> GetRecent(int count)
        {
            var result = new List<RecentEntry>();
            try
            {
                var dir = Environment.GetFolderPath(Environment.SpecialFolder.Recent);
                var files = new DirectoryInfo(dir).GetFiles("*.lnk")
                    .OrderByDescending(f => f.LastWriteTime)
                    .Take(count * 2);

                RunSta(() =>
                {
                    foreach (var f in files)
                    {
                        if (result.Count >= count)
                            break;
                        result.Add(new RecentEntry
                        {
                            Path = f.FullName,
                            Name = Path.GetFileNameWithoutExtension(f.Name),
                            Icon = EnsureIcon(f.FullName, f.FullName),
                            When = FormatWhen(f.LastWriteTime)
                        });
                    }
                });
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Start menu: failed to read recent files");
            }
            return result;
        }

        private static string FormatWhen(DateTime t)
        {
            var span = DateTime.Now - t;
            if (span.TotalMinutes < 1) return "Ahora";
            if (span.TotalHours < 1) return $"Hace {(int)span.TotalMinutes} min";
            if (span.TotalDays < 1) return $"Hace {(int)span.TotalHours} h";
            if (span.TotalDays < 2) return "Ayer";
            return t.ToString("d MMM", new System.Globalization.CultureInfo("es-ES"));
        }

        #region pins

        public static List<string> LoadPins()
        {
            try
            {
                if (File.Exists(PinsPath))
                    return JsonConvert.DeserializeObject<List<string>>(File.ReadAllText(PinsPath)) ?? new();
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Start menu: failed to read pins");
            }

            // First run: pin the common apps that are installed, in DefaultPins order.
            var all = Apps;
            var pins = new List<string>();
            foreach (var name in DefaultPins)
            {
                var match = all.FirstOrDefault(a => a.Name.Equals(name, StringComparison.OrdinalIgnoreCase));
                if (match != null && !pins.Contains(match.Id))
                    pins.Add(match.Id);
                if (pins.Count >= 18)
                    break;
            }
            if (all.Count > 0)
                SavePins(pins);
            return pins;
        }

        public static void SavePins(List<string> pins)
        {
            try
            {
                Directory.CreateDirectory(Path.GetDirectoryName(PinsPath));
                File.WriteAllText(PinsPath, JsonConvert.SerializeObject(pins, Formatting.Indented));
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Start menu: failed to save pins");
            }
        }

        #endregion

        #region launch

        public static void LaunchApp(string id)
        {
            // explorer.exe shell:AppsFolder\<id> starts both desktop and Store apps exactly like the Start menu does.
            Process.Start(new ProcessStartInfo("explorer.exe", "shell:AppsFolder\\" + id) { UseShellExecute = true });
        }

        public static void OpenPath(string path)
        {
            Process.Start(new ProcessStartInfo(path) { UseShellExecute = true });
        }

        #endregion

        #region icons

        /// <summary>Icon file (in the shared icon cache) for any shell parsing name: exe, .lnk or shell:AppsFolder\id.</summary>
        public static string GetIcon(string parsingName)
        {
            if (string.IsNullOrEmpty(parsingName))
                return null;
            var cached = Hash(parsingName) + ".png";
            if (File.Exists(Path.Combine(IconsDir, cached)))
                return cached;
            // Some icon handlers never answer (apps on a network drive, a broken shell extension): waiting on one
            // froze the dock for good, and again after every restart while that app stayed open. Ask once.
            if (slowIcons.ContainsKey(parsingName))
                return null;

            Directory.CreateDirectory(IconsDir);
            string result = null;
            if (!RunSta(() => result = EnsureIcon(parsingName, parsingName), 4000))
            {
                slowIcons[parsingName] = 0;
                Logger.Warn($"Start menu: the icon of {parsingName} did not come in 4 s, shown without it.");
                return null;
            }
            return result;
        }

        private static readonly System.Collections.Concurrent.ConcurrentDictionary<string, byte> slowIcons = new(StringComparer.OrdinalIgnoreCase);

        /// <returns>The icon file name inside <see cref="IconsDir"/>, or null if Windows has no icon for it.</returns>
        private static string EnsureIcon(string parsingName, string key)
        {
            var file = Hash(key) + ".png";
            var path = Path.Combine(IconsDir, file);
            if (File.Exists(path))
                return file;

            return SaveShellIcon(parsingName, path, 64) ? file : null;
        }

        private static string Hash(string s)
        {
            var bytes = SHA1.HashData(Encoding.UTF8.GetBytes(s.ToLowerInvariant()));
            return Convert.ToHexString(bytes, 0, 10).ToLowerInvariant();
        }

        private static bool SaveShellIcon(string parsingName, string pngPath, int size)
        {
            var iid = typeof(IShellItemImageFactory).GUID;
            if (SHCreateItemFromParsingName(parsingName, IntPtr.Zero, ref iid, out var factory) != 0 || factory == null)
                return false;

            try
            {
                if (factory.GetImage(new SIZE { cx = size, cy = size }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK, out var hbmp) != 0 || hbmp == IntPtr.Zero)
                    return false;
                try
                {
                    using var bmp = ToAlphaBitmap(hbmp);
                    bmp.Save(pngPath, ImageFormat.Png);
                    return true;
                }
                finally
                {
                    DeleteObject(hbmp);
                }
            }
            catch (Exception ex)
            {
                Logger.Warn($"Start menu: no icon for {parsingName}: {ex.Message}");
                return false;
            }
            finally
            {
                Marshal.ReleaseComObject(factory);
            }
        }

        /// <summary>
        /// Image.FromHbitmap drops the alpha channel of 32-bit shell bitmaps, but the bytes are still there:
        /// copy them into a premultiplied ARGB bitmap (shell images are premultiplied).
        /// </summary>
        private static Bitmap ToAlphaBitmap(IntPtr hbmp)
        {
            using var src = Image.FromHbitmap(hbmp);
            var rect = new Rectangle(0, 0, src.Width, src.Height);
            var dst = new Bitmap(src.Width, src.Height, PixelFormat.Format32bppPArgb);
            var sd = src.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format32bppRgb);
            var dd = dst.LockBits(rect, ImageLockMode.WriteOnly, PixelFormat.Format32bppPArgb);
            try
            {
                // Row by row through Scan0 + y * Stride: bottom-up bitmaps have a negative stride.
                int rowBytes = src.Width * 4;
                var pixels = new byte[rowBytes * src.Height];
                for (int y = 0; y < src.Height; y++)
                    Marshal.Copy(sd.Scan0 + y * sd.Stride, pixels, y * rowBytes, rowBytes);

                bool anyAlpha = false;
                for (int i = 3; i < pixels.Length; i += 4)
                {
                    if (pixels[i] != 0) { anyAlpha = true; break; }
                }
                if (!anyAlpha)
                {
                    // Old-style icon without an alpha channel: treat it as fully opaque.
                    for (int i = 3; i < pixels.Length; i += 4)
                        pixels[i] = 255;
                }
                for (int y = 0; y < src.Height; y++)
                    Marshal.Copy(pixels, y * rowBytes, dd.Scan0 + y * dd.Stride, rowBytes);
            }
            finally
            {
                src.UnlockBits(sd);
                dst.UnlockBits(dd);
            }
            return dst;
        }

        private const int SIIGBF_BIGGERSIZEOK = 0x01;
        private const int SIIGBF_ICONONLY = 0x04;

        [StructLayout(LayoutKind.Sequential)]
        private struct SIZE
        {
            public int cx;
            public int cy;
        }

        [ComImport]
        [Guid("bcc18b79-ba16-442f-80c4-8a59c30c463b")]
        [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IShellItemImageFactory
        {
            [PreserveSig]
            int GetImage(SIZE size, int flags, out IntPtr phbm);
        }

        [DllImport("shell32.dll", CharSet = CharSet.Unicode, PreserveSig = true)]
        private static extern int SHCreateItemFromParsingName(string pszPath, IntPtr pbc, ref Guid riid,
            [MarshalAs(UnmanagedType.Interface)] out IShellItemImageFactory ppv);

        [DllImport("gdi32.dll")]
        private static extern bool DeleteObject(IntPtr hObject);

        #endregion

        /// <returns>False when the action did not finish within <paramref name="timeoutMs"/> (it keeps running).</returns>
        private static bool RunSta(Action action, int timeoutMs = Timeout.Infinite)
        {
            Exception error = null;
            var t = new Thread(() =>
            {
                try { action(); }
                catch (Exception ex) { error = ex; }
            });
            t.SetApartmentState(ApartmentState.STA);
            t.IsBackground = true;
            t.Start();
            if (!t.Join(timeoutMs))
                return false;
            if (error != null)
                Logger.Error(error, "Start menu: shell query failed");
            return true;
        }
    }
}
