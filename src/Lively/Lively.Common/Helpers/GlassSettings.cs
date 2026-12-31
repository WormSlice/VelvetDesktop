using System;
using System.IO;

namespace Lively.Common.Helpers
{
    /// <summary>
    /// "Cristal en vivo": Liquid Glass panels and widgets refract what is behind them live. That needs their windows
    /// left out of screen captures (a Windows rule), so with it on they are missing from screenshots and recordings.
    /// Shared by the UI (Mods page switch) and the core through a small file in the app data folder.
    /// </summary>
    public static class GlassSettings
    {
        private static readonly string FilePath = Path.Combine(Constants.CommonPaths.AppDataDir, "glass_settings.json");
        private static bool cached = true;
        private static long checkedAt; // 0: the first read always hits the file

        public static bool LiveGlass
        {
            get
            {
                // Read at most once a second: the widgets ask many times per second.
                long now = (DateTime.UtcNow.Ticks / TimeSpan.TicksPerMillisecond);
                if (now - checkedAt < 1000)
                    return cached && !PerformanceMode.Optimized;
                checkedAt = now;
                try
                {
                    cached = !File.Exists(FilePath) || !File.ReadAllText(FilePath).Replace(" ", "").Contains("\"LiveGlass\":false");
                }
                catch
                {
                    // Keep the last known value while the file is being written.
                }
                return cached && !PerformanceMode.Optimized; // optimized mode: no live screen captures
            }
            set
            {
                Directory.CreateDirectory(Path.GetDirectoryName(FilePath));
                File.WriteAllText(FilePath, $"{{\"LiveGlass\":{(value ? "true" : "false")}}}");
                cached = value;
                checkedAt = (DateTime.UtcNow.Ticks / TimeSpan.TicksPerMillisecond);
            }
        }
    }
}
