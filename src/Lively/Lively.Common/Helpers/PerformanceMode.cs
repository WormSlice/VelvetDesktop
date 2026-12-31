using System;
using System.IO;
using Newtonsoft.Json;

namespace Lively.Common.Helpers
{
    /// <summary>
    /// "Modo optimizado" for low-resource PCs, and whether the welcome was shown. Shared by the UI (welcome, settings)
    /// and the core through a small file in the app data folder, like <see cref="GlassSettings"/>.
    /// Optimized: animated wallpapers stay paused on their first frame (a still picture), no live glass captures,
    /// overlays on the power-saving GPU with reduced motion and fewer browser processes.
    /// </summary>
    public static class PerformanceMode
    {
        private sealed class State
        {
            public bool Optimized { get; set; }
            public bool Welcomed { get; set; }
        }

        private static readonly string FilePath = Path.Combine(Constants.CommonPaths.AppDataDir, "performance_mode.json");
        private static State cached = new();
        private static long checkedAt; // 0: the first read always hits the file

        private static State Current
        {
            get
            {
                // Read at most once a second: the playback timer asks several times per second.
                long now = (DateTime.UtcNow.Ticks / TimeSpan.TicksPerMillisecond);
                if (checkedAt != 0 && now - checkedAt < 1000)
                    return cached;
                checkedAt = now;
                try
                {
                    cached = File.Exists(FilePath) ? JsonConvert.DeserializeObject<State>(File.ReadAllText(FilePath)) ?? new() : new();
                }
                catch
                {
                    // Keep the last known value while the file is being written.
                }
                return cached;
            }
        }

        public static bool Optimized
        {
            get => Current.Optimized;
            set => Save(new State { Optimized = value, Welcomed = Current.Welcomed });
        }

        public static bool Welcomed
        {
            get => Current.Welcomed;
            set => Save(new State { Optimized = Current.Optimized, Welcomed = value });
        }

        private static void Save(State s)
        {
            Directory.CreateDirectory(Path.GetDirectoryName(FilePath));
            File.WriteAllText(FilePath, JsonConvert.SerializeObject(s));
            cached = s;
            checkedAt = (DateTime.UtcNow.Ticks / TimeSpan.TicksPerMillisecond);
        }
    }
}
