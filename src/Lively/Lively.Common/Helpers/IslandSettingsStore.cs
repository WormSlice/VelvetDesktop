using Lively.Models;
using Newtonsoft.Json;
using System;
using System.IO;
using System.Threading;

namespace Lively.Common.Helpers
{
    /// <summary>
    /// The Dynamic Island's own settings file (island.json in the app data folder). The app writes it from its
    /// "Isla dinámica" section; the core watches it and rebuilds the island.
    /// </summary>
    public static class IslandSettingsStore
    {
        public static readonly string FilePath = Path.Combine(Constants.CommonPaths.AppDataDir, "island.json");
        private static readonly object fileLock = new();

        public static IslandSettingsModel Load()
        {
            // The app and the core share the file: retry while the other side is writing it.
            for (int attempt = 0; attempt < 5; attempt++)
            {
                try
                {
                    lock (fileLock)
                    {
                        if (!File.Exists(FilePath))
                            return new IslandSettingsModel();
                        var s = JsonConvert.DeserializeObject<IslandSettingsModel>(File.ReadAllText(FilePath));
                        if (s != null)
                        {
                            s.Pods ??= new();
                            return s;
                        }
                    }
                }
                catch (Exception ex) when (ex is IOException || ex is JsonException) { }
                Thread.Sleep(40);
            }
            return new IslandSettingsModel();
        }

        public static void Save(IslandSettingsModel settings)
        {
            lock (fileLock)
            {
                Directory.CreateDirectory(Path.GetDirectoryName(FilePath));
                // Write then swap, so the other process never reads half a file; the swap waits out its read.
                var tmp = FilePath + ".tmp";
                File.WriteAllText(tmp, JsonConvert.SerializeObject(settings, Formatting.Indented));
                for (int attempt = 0; ; attempt++)
                {
                    try
                    {
                        if (File.Exists(FilePath))
                            File.Replace(tmp, FilePath, null);
                        else
                            File.Move(tmp, FilePath);
                        return;
                    }
                    catch (IOException) when (attempt < 5)
                    {
                        Thread.Sleep(40);
                    }
                }
            }
        }

        /// <summary>The island used to be a mod: keep it on for whoever had that mod on.</summary>
        public static void MigrateFromMod(bool modWasEnabled)
        {
            if (File.Exists(FilePath))
                return;
            Save(new IslandSettingsModel { Enabled = modWasEnabled });
        }
    }
}
