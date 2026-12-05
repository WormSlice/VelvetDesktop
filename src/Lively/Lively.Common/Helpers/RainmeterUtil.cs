using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;

namespace Lively.Common.Helpers
{
    public class RainmeterSkinInfo
    {
        public string ConfigName { get; set; } = string.Empty;
        public string GroupName { get; set; } = string.Empty;
        public string IniFileName { get; set; } = string.Empty;
        public bool IsActive { get; set; }
        public int WindowX { get; set; }
        public int WindowY { get; set; }
        public int AlwaysOnTop { get; set; } // -2: On Desktop, -1: Bottom, 0: Normal, 1: On Top, 2: Stay Topmost
    }

    public class RainmeterWidgetModel : System.ComponentModel.INotifyPropertyChanged
    {
        public event System.ComponentModel.PropertyChangedEventHandler PropertyChanged;

        private bool _isActive;

        public string Name { get; set; } = string.Empty;
        public string Pack { get; set; } = string.Empty;
        public string ConfigName { get; set; } = string.Empty;
        public string IniFileName { get; set; } = string.Empty;
        public string IconGlyph { get; set; } = "\uF168";

        public bool IsActive
        {
            get => _isActive;
            set
            {
                if (_isActive != value)
                {
                    _isActive = value;
                    PropertyChanged?.Invoke(this, new System.ComponentModel.PropertyChangedEventArgs(nameof(IsActive)));
                }
            }
        }
    }

    public static class RainmeterUtil
    {
        private static readonly string[] PossibleExePaths =
        [
            Path.Combine(AppDomain.CurrentDomain.BaseDirectory, Constants.PlayerPartialPaths.RainmeterPath),
            Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "plugins", "rainmeter", "Rainmeter.exe"),
            Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "..", "rainmeter", "Rainmeter.exe"),
            Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "..", "plugins", "rainmeter", "Rainmeter.exe"),
            Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "..", "..", "..", "..", "..", "Lively", "bin", "x64", "Debug", "net9.0-windows10.0.18362.0", "plugins", "rainmeter", "Rainmeter.exe"),
            Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "..", "..", "..", "..", "..", "Lively", "bin", "x64", "Release", "net9.0-windows10.0.18362.0", "plugins", "rainmeter", "Rainmeter.exe"),
            Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "..", "..", "..", "..", "..", "..", "plugins_extra", "rainmeter", "Rainmeter.exe"),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "Rainmeter", "Rainmeter.exe"),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86), "Rainmeter", "Rainmeter.exe"),
        ];

        public static bool IsRainmeterInstalled => GetRainmeterExePath() != null;

        public static bool IsRainmeterRunning
        {
            get
            {
                try
                {
                    return Process.GetProcessesByName("Rainmeter").Length > 0;
                }
                catch
                {
                    return false;
                }
            }
        }

        public static string GetRainmeterExePath()
        {
            foreach (var path in PossibleExePaths)
            {
                if (File.Exists(path))
                    return path;
            }
            return null;
        }

        public static string RainmeterIniPath =>
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Rainmeter", "Rainmeter.ini");

        public static string RainmeterSkinsPath
        {
            get
            {
                var customPath = ReadSkinPathFromIni();
                if (!string.IsNullOrEmpty(customPath) && Directory.Exists(customPath))
                    return customPath;

                var defaultPath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments), "Rainmeter", "Skins");
                return Directory.Exists(defaultPath) ? defaultPath : string.Empty;
            }
        }

        private static string ReadSkinPathFromIni()
        {
            try
            {
                if (File.Exists(RainmeterIniPath))
                {
                    var lines = ReadAllIniLines(RainmeterIniPath);
                    foreach (var line in lines)
                    {
                        var trimmed = line.Trim();
                        if (trimmed.StartsWith("SkinPath=", StringComparison.OrdinalIgnoreCase))
                        {
                            var path = trimmed.Substring("SkinPath=".Length).Trim();
                            if (Directory.Exists(path))
                                return path;
                        }
                    }
                }
            }
            catch { }
            return null;
        }

        public static List<RainmeterSkinInfo> GetActiveSkins()
        {
            var result = new List<RainmeterSkinInfo>();
            if (!File.Exists(RainmeterIniPath))
                return result;

            try
            {
                var lines = ReadAllIniLines(RainmeterIniPath);
                RainmeterSkinInfo currentSkin = null;

                foreach (var rawLine in lines)
                {
                    var line = rawLine.Trim();
                    if (string.IsNullOrEmpty(line) || line.StartsWith(";"))
                        continue;

                    if (line.StartsWith("[") && line.EndsWith("]"))
                    {
                        var section = line.Substring(1, line.Length - 2);
                        if (!string.Equals(section, "Rainmeter", StringComparison.OrdinalIgnoreCase))
                        {
                            currentSkin = new RainmeterSkinInfo
                            {
                                ConfigName = section,
                                GroupName = section.Split(new[] { '\\', '/' }, StringSplitOptions.RemoveEmptyEntries).FirstOrDefault() ?? section
                            };
                            result.Add(currentSkin);
                        }
                        else
                        {
                            currentSkin = null;
                        }
                    }
                    else if (currentSkin != null)
                    {
                        var split = line.Split(['='], 2);
                        if (split.Length == 2)
                        {
                            var key = split[0].Trim();
                            var val = split[1].Trim();

                            if (key.Equals("Active", StringComparison.OrdinalIgnoreCase))
                            {
                                currentSkin.IsActive = val != "0";
                                if (val.EndsWith(".ini", StringComparison.OrdinalIgnoreCase))
                                    currentSkin.IniFileName = val;
                            }
                            else if (key.Equals("WindowX", StringComparison.OrdinalIgnoreCase) && int.TryParse(val, out int wx))
                            {
                                currentSkin.WindowX = wx;
                            }
                            else if (key.Equals("WindowY", StringComparison.OrdinalIgnoreCase) && int.TryParse(val, out int wy))
                            {
                                currentSkin.WindowY = wy;
                            }
                            else if (key.Equals("AlwaysOnTop", StringComparison.OrdinalIgnoreCase) && int.TryParse(val, out int aot))
                            {
                                currentSkin.AlwaysOnTop = aot;
                            }
                        }
                    }
                }
            }
            catch { }

            return result.Where(s => s.IsActive).ToList();
        }

        public static List<string> GetInstalledSkinGroups()
        {
            var list = new List<string>();
            var path = RainmeterSkinsPath;
            if (!string.IsNullOrEmpty(path) && Directory.Exists(path))
            {
                try
                {
                    foreach (var dir in Directory.GetDirectories(path))
                    {
                        var name = Path.GetFileName(dir);
                        if (!name.StartsWith("@"))
                            list.Add(name);
                    }
                }
                catch { }
            }
            return list;
        }

        public static bool SendBang(string bang)
        {
            var exe = GetRainmeterExePath();
            if (string.IsNullOrEmpty(exe) || !File.Exists(exe))
                return false;

            try
            {
                var psi = new ProcessStartInfo
                {
                    FileName = exe,
                    Arguments = bang,
                    UseShellExecute = false,
                    CreateNoWindow = true
                };
                Process.Start(psi);
                return true;
            }
            catch
            {
                return false;
            }
        }

        public static void EnsureSkinsOnDesktop()
        {
            if (!IsRainmeterRunning)
                return;

            var active = GetActiveSkins();
            foreach (var skin in active)
            {
                if (skin.AlwaysOnTop > 0)
                {
                    SendBang($"!ZPos 0 \"{skin.ConfigName}\"");
                }
            }
        }

        public static void ElevateActiveSkinsToTopmost()
        {
            // Do not alter Rainmeter ZPos globally, as !ZPos 2 permanently sets skins to Stay Topmost,
            // corrupting desktop multitasking by floating widgets over normal applications.
        }

        public static void RestoreActiveSkinsZPos()
        {
            EnsureSkinsOnDesktop();
        }

        public static void OpenManageWindow() => SendBang("!Manage");
        public static void RefreshApp() => SendBang("!RefreshApp");

        public static bool StartEngine()
        {
            if (IsRainmeterRunning)
                return true;

            var exe = GetRainmeterExePath();
            if (string.IsNullOrEmpty(exe) || !File.Exists(exe))
                return false;

            try
            {
                var psi = new ProcessStartInfo
                {
                    FileName = exe,
                    WorkingDirectory = Path.GetDirectoryName(exe),
                    UseShellExecute = true
                };
                Process.Start(psi);
                return true;
            }
            catch
            {
                return false;
            }
        }

        public static bool StopEngine()
        {
            return SendBang("!Quit");
        }

        public static void ActivateSkin(string config, string iniFile)
        {
            if (!IsRainmeterRunning)
                StartEngine();

            SendBang($"!ActivateConfig \"{config}\" \"{iniFile}\"");
        }

        public static void DeactivateSkin(string config)
        {
            SendBang($"!DeactivateConfig \"{config}\"");
        }

        public static void ToggleSkin(string config, string iniFile)
        {
            if (!IsRainmeterRunning)
                StartEngine();

            SendBang($"!ToggleConfig \"{config}\" \"{iniFile}\"");
        }

        public static void RefreshSkin(string config)
        {
            SendBang($"!Refresh \"{config}\"");
        }

        public static void OpenSkinsFolder()
        {
            try
            {
                var path = RainmeterSkinsPath;
                if (!string.IsNullOrEmpty(path) && Directory.Exists(path))
                {
                    Process.Start(new ProcessStartInfo
                    {
                        FileName = "explorer.exe",
                        Arguments = $"\"{path}\"",
                        UseShellExecute = true
                    });
                }
            }
            catch { }
        }

        public static void EnsureDefaultSkins()
        {
            try
            {
                var skinsPath = RainmeterSkinsPath;
                if (string.IsNullOrEmpty(skinsPath))
                {
                    skinsPath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments), "Rainmeter", "Skins");
                }

                if (!Directory.Exists(skinsPath))
                {
                    Directory.CreateDirectory(skinsPath);
                }

                if (Directory.GetDirectories(skinsPath).Length == 0)
                {
                    var exePath = GetRainmeterExePath();
                    if (!string.IsNullOrEmpty(exePath))
                    {
                        var exeDir = Path.GetDirectoryName(exePath);
                        var defaultSkinsDir = Path.Combine(exeDir, "Defaults", "Skins");
                        if (Directory.Exists(defaultSkinsDir))
                        {
                            CopyDirectoryRecursively(defaultSkinsDir, skinsPath);
                        }
                    }
                }
            }
            catch { }
        }

        private static void CopyDirectoryRecursively(string sourceDir, string targetDir)
        {
            Directory.CreateDirectory(targetDir);
            foreach (var file in Directory.GetFiles(sourceDir))
            {
                var dest = Path.Combine(targetDir, Path.GetFileName(file));
                File.Copy(file, dest, true);
            }
            foreach (var subDir in Directory.GetDirectories(sourceDir))
            {
                var destSub = Path.Combine(targetDir, Path.GetFileName(subDir));
                CopyDirectoryRecursively(subDir, destSub);
            }
        }

        public static List<RainmeterWidgetModel> GetAllAvailableWidgets()
        {
            EnsureDefaultSkins();
            var list = new List<RainmeterWidgetModel>();
            var skinsPath = RainmeterSkinsPath;
            if (string.IsNullOrEmpty(skinsPath) || !Directory.Exists(skinsPath))
                return list;

            var activeSkins = GetActiveSkins();
            var activeConfigSet = new HashSet<string>(activeSkins.Select(s => s.ConfigName), StringComparer.OrdinalIgnoreCase);

            try
            {
                foreach (var packDir in Directory.GetDirectories(skinsPath))
                {
                    var packName = Path.GetFileName(packDir);
                    if (packName.StartsWith("@"))
                        continue;

                    foreach (var widgetDir in Directory.GetDirectories(packDir))
                    {
                        var widgetName = Path.GetFileName(widgetDir);
                        if (widgetName.StartsWith("@"))
                            continue;

                        var inis = Directory.GetFiles(widgetDir, "*.ini");
                        if (inis.Length > 0)
                        {
                            var iniName = Path.GetFileName(inis[0]);
                            var config = $"{packName}\\{widgetName}";

                            list.Add(new RainmeterWidgetModel
                            {
                                Name = widgetName,
                                Pack = packName,
                                ConfigName = config,
                                IniFileName = iniName,
                                IconGlyph = GetGlyphForWidget(widgetName),
                                IsActive = activeConfigSet.Contains(config)
                            });
                        }
                    }
                }
            }
            catch { }

            return list;
        }

        private static string GetGlyphForWidget(string name)
        {
            var lower = name.ToLowerInvariant();
            if (lower.Contains("clock") || lower.Contains("reloj") || lower.Contains("time") || lower.Contains("date"))
                return "\uE823"; // Clock
            if (lower.Contains("visualizer") || lower.Contains("music") || lower.Contains("player") || lower.Contains("audio"))
                return "\uE8D6"; // Audio / Music
            if (lower.Contains("weather") || lower.Contains("clima"))
                return "\uE753"; // Weather
            if (lower.Contains("dock") || lower.Contains("app") || lower.Contains("bar") || lower.Contains("launcher"))
                return "\uE74C"; // Tiles / Dock
            if (lower.Contains("battery") || lower.Contains("bateria"))
                return "\uEBAA"; // Battery
            if (lower.Contains("system") || lower.Contains("cpu") || lower.Contains("ram") || lower.Contains("disk") || lower.Contains("network"))
                return "\uE950"; // System / Process
            if (lower.Contains("bin") || lower.Contains("papelera"))
                return "\uE74D"; // Recycle bin

            return "\uF168"; // Default Widgets glyph
        }

        private static string[] ReadAllIniLines(string filePath)
        {
            try
            {
                return File.ReadAllLines(filePath, Encoding.Unicode);
            }
            catch
            {
                try
                {
                    return File.ReadAllLines(filePath, Encoding.UTF8);
                }
                catch
                {
                    return File.ReadAllLines(filePath);
                }
            }
        }
    }
}
