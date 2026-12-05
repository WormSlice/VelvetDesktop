using Lively.Common;
using Lively.Common.Factories;
using Lively.Common.Services;
using Lively.Core;
using Lively.Core.Display;
using Lively.Models;
using Lively.Services.Dock;
using Lively.Services.StartMenu;
using Lively.Views;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.Win32;
using Newtonsoft.Json;
using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net.NetworkInformation;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using Windows.Devices.Radios;

namespace Lively.Services.Tahoe
{
    /// <summary>
    /// The GlassOS mod (macOS-style desktop): menu bar on top, macOS Dock at the bottom, Launchpad / Spotlight, Control Center,
    /// MacTahoe icons, day/night wallpaper and (optionally) Windows light/dark mode. Everything it changes on
    /// the system is recorded in tahoe_restore.json and put back when the mod is turned off.
    /// </summary>
    public static class TahoeService
    {
        public const string ModId = "wallpaperly.mod.macos.tahoe";
        public const string DeskModId = "wallpaperly.mod.desktop";

        // Velvet Desktop runs on this same engine with its own skin (tabs hanging from the screen edges like
        // the Dynamic Island, its themes as palettes, workspaces = virtual desktops, our launcher) and options.
        private static bool desk;
        /// <summary>Velvet Desktop is on: its bar is tabs at the screen's ends, the middle stays free for the island.</summary>
        public static bool DeskActive => desk;
        /// <summary>Palette key from hypr.css, plus ":accent" when the user picked one (e.g. "negro:pink").</summary>
        private static string deskVariant = "negro";
        private static Timer workspaceTimer;
        private static string lastWorkspaces;
        private static bool showTopBar = true;
        private static string currentModId = ModId;

        /// <summary>Style name the bar page understands: tahoe-light/dark or desk-&lt;palette&gt;[:&lt;accent&gt;].</summary>
        private static string BarStyle => desk ? $"desk-{deskVariant}" : (dark ? "tahoe-dark" : "tahoe-light");

        private sealed class RestoreInfo
        {
            public int? AppsUseLightTheme { get; set; }
            public int? SystemUsesLightTheme { get; set; }
            public string WallpaperFolder { get; set; }
            /// <summary>No wallpaper of the user's was running: turning off closes ours to show the Windows picture again.</summary>
            public bool? NoWallpaper { get; set; }
            public int? TaskbarEdge { get; set; }
        }

        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private static readonly string RestorePath = Path.Combine(Constants.CommonPaths.AppDataDir, "tahoe_restore.json");
        private const string PersonalizeKey = @"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
        private static readonly object syncLock = new();

        private static bool enabled;
        private static bool dark;
        private static int blur = 60;
        private static bool applyWallpaper = true;
        private static bool syncTheme = true;
        private static bool minimizeToDock;
        private static string appliedWallpaperMode;
        private static DockWindow menuBar;
        private static StartMenuWindow panel;
        private static IntPtr panelTarget;
        private static string lastPanelKey;
        private static TahoeSystem.State lastCc;
        private static string lastAppName = "Escritorio";
        private static Timer statusTimer;

        public static bool IsEnabled => enabled;

        public static void Apply(DesktopModModel mod)
        {
            bool on = mod.IsEnabled;
            bool newDesk = mod.Id == DeskModId;
            var theme = mod.SelectedTheme ?? string.Empty;
            bool newDark = newDesk ? PaletteOf(theme) != "blanco"
                                   : theme.Contains("Oscuro", StringComparison.OrdinalIgnoreCase);
            bool newTopBar = !newDesk || mod.ShowTopBar != false;
            lock (syncLock)
            {
                // Another skin, or the bar shown / hidden: rebuild the windows.
                if (enabled && (newDesk != desk || newTopBar != showTopBar))
                    Disable();
                desk = newDesk;
                currentModId = mod.Id;
                var accent = AccentOf(mod.DeskAccent);
                deskVariant = accent == null ? PaletteOf(theme) : $"{PaletteOf(theme)}:{accent}";
                showTopBar = newTopBar;
                dark = newDark;
                blur = mod.GlassBlur > 0 ? mod.GlassBlur : 60;
                // Our desktop keeps the user's wallpaper; GlassOS brings its day / night pictures.
                applyWallpaper = !desk && mod.ApplyThemeWallpaper != false;
                syncTheme = mod.SyncWindowsTheme != false;
                minimizeToDock = mod.MinimizeToDock == true;

                // Light/dark goes back while the Windows taskbar is still hidden, so the dock sees the change when
                // it hands the taskbar back and refreshes its look (it can keep GlassOS Claro's white otherwise).
                if (!on)
                    Disable();

                if (desk)
                    DockService.ApplyTahoe(on, dark, blur, $"desk-{deskVariant}", (int)Math.Clamp(mod.DockIconSize, 36, 64), mod.DockMagnify != false);
                else
                    DockService.ApplyTahoe(on, dark, blur);
                StartMenuService.ApplyTahoe(on, dark, desk, deskVariant);

                if (on)
                {
                    Enable();
                    ApplySystemLook();
                }
            }
        }

        /// <summary>Template name to palette (the Dynamic Island's themes; older Hyprland names map onto them).</summary>
        private static string PaletteOf(string theme)
        {
            var t = theme.ToLowerInvariant();
            if (t.Contains("blanco") || t.Contains("latte")) return "blanco";
            if (t.Contains("grafito") || t.Contains("nord")) return "grafito";
            if (t.Contains("medianoche") || t.Contains("tokyo")) return "medianoche";
            if (t.Contains("aurora") || t.Contains("dracula") || t.Contains("ros")) return "aurora";
            if (t.Contains("océano") || t.Contains("oceano")) return "oceano";
            if (t.Contains("bosque") || t.Contains("everforest")) return "bosque";
            if (t.Contains("atardecer") || t.Contains("gruvbox")) return "atardecer";
            return "negro";
        }

        private static string AccentOf(string name) => (name ?? string.Empty).ToLowerInvariant() switch
        {
            "coral" => null, "malva" => "mauve", "rosa" => "pink", "rojo" => "red", "melocotón" => "peach", "amarillo" => "yellow",
            "verde" => "green", "turquesa" => "teal", "azul" => "blue", _ => null
        };

        /// <summary>At startup, undo what a crashed session left applied.</summary>
        public static void RestoreAfterCrash(bool modStillEnabled)
        {
            if (!modStillEnabled && File.Exists(RestorePath))
                RestoreSystem();
        }

        private static void Enable()
        {
            if (enabled)
                return;
            enabled = true;

            int barPx = (int)Math.Round((desk ? 40 : 30) * GetDpiForSystem() / 96.0);
            DockService.TopReservePx = showTopBar ? barPx : 0;
            OnUi(() =>
            {
                if (showTopBar)
                {
                    menuBar = new DockWindow(Path.Combine("macos", "menubar"), "Velvet Desktop Menu Bar", 560);
                    menuBar.MessageReceived += OnMessage;
                    menuBar.Open("top", barPx);
                    menuBar.ApplyStyle(BarStyle, blur, "top");
                }

                // Menus and Control Center: an activatable window so the system acrylic (real blur) applies,
                // clipped to rounded glass. Parked off screen until needed.
                panel = new StartMenuWindow(Path.Combine("macos", "panel"), "Velvet Desktop Glass Panel");
                panel.MessageReceived += OnPanelMessage;
                panel.MenuClosed += _ => menuBar?.Post("panelClosed", null);
                panel.Park();
                _ = panel.EnsureInitializedAsync();
            });
            DockService.ForegroundChanged += OnForegroundChanged;
            statusTimer = new Timer(_ => PushStatus(), null, 500, 5000);
            lastWorkspaces = null;
            if (desk && showTopBar)
                workspaceTimer = new Timer(_ => PushWorkspaces(), null, 400, 700);
            Logger.Info(desk ? "Velvet Desktop enabled." : "GlassOS enabled.");
        }

        private static void Disable()
        {
            if (!enabled)
                return;
            enabled = false;
            DockService.TopReservePx = 0;
            DockService.ForegroundChanged -= OnForegroundChanged;
            statusTimer?.Dispose();
            statusTimer = null;
            workspaceTimer?.Dispose();
            workspaceTimer = null;
            var bar = menuBar;
            var glass = panel;
            menuBar = null;
            panel = null;
            OnUi(() =>
            {
                bar?.CloseDock();
                glass?.Close();
            });
            RestoreSystem();
            appliedWallpaperMode = null;
            Logger.Info("GlassOS disabled, system look restored.");
        }

        public static void Stop()
        {
            lock (syncLock)
                Disable();
        }

        #region system look (light/dark + wallpaper)

        private static void ApplySystemLook()
        {
            OnUi(() => menuBar?.ApplyStyle(BarStyle, blur, "top"));
            var restore = LoadRestore() ?? new RestoreInfo();
            try
            {
                using var key = Registry.CurrentUser.CreateSubKey(PersonalizeKey, true);
                if (syncTheme)
                {
                    restore.AppsUseLightTheme ??= key.GetValue("AppsUseLightTheme") as int? ?? 1;
                    restore.SystemUsesLightTheme ??= key.GetValue("SystemUsesLightTheme") as int? ?? 1;
                    int light = dark ? 0 : 1;
                    if ((key.GetValue("AppsUseLightTheme") as int?) != light || (key.GetValue("SystemUsesLightTheme") as int?) != light)
                    {
                        key.SetValue("AppsUseLightTheme", light, RegistryValueKind.DWord);
                        key.SetValue("SystemUsesLightTheme", light, RegistryValueKind.DWord);
                        BroadcastThemeChange();
                    }
                }
                else if (restore.AppsUseLightTheme.HasValue)
                {
                    // The option was turned off while active: give Windows its own mode back.
                    key.SetValue("AppsUseLightTheme", restore.AppsUseLightTheme.Value, RegistryValueKind.DWord);
                    key.SetValue("SystemUsesLightTheme", restore.SystemUsesLightTheme ?? 1, RegistryValueKind.DWord);
                    restore.AppsUseLightTheme = restore.SystemUsesLightTheme = null;
                    BroadcastThemeChange();
                }
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Tahoe: failed to apply light/dark mode");
            }

            var mode = dark ? "night" : "day";
            if (applyWallpaper && appliedWallpaperMode != mode)
            {
                if (restore.WallpaperFolder == null && restore.NoWallpaper != true)
                {
                    restore.WallpaperFolder = CurrentWallpaperFolder();
                    restore.NoWallpaper = restore.WallpaperFolder == null ? true : null;
                }
                appliedWallpaperMode = mode;
                SaveRestore(restore);
                _ = SetTahoeWallpaperAsync(mode);
            }
            else if (!applyWallpaper && (restore.WallpaperFolder != null || restore.NoWallpaper == true))
            {
                var folder = restore.WallpaperFolder;
                restore.WallpaperFolder = null;
                restore.NoWallpaper = null;
                appliedWallpaperMode = null;
                _ = RestoreWallpaperAsync(folder);
            }

            // Minimize toward the dock: the hidden taskbar has to sit on the bottom edge (restarts Explorer).
            int? edge = TaskbarEdge.Get();
            if (minimizeToDock && edge.HasValue && edge != TaskbarEdge.Bottom)
            {
                restore.TaskbarEdge ??= edge;
                Task.Run(() => TaskbarEdge.MoveTo(TaskbarEdge.Bottom));
            }
            else if (!minimizeToDock && restore.TaskbarEdge.HasValue)
            {
                int original = restore.TaskbarEdge.Value;
                restore.TaskbarEdge = null;
                Task.Run(() => TaskbarEdge.MoveTo(original));
            }
            SaveRestore(restore);
        }

        private static void RestoreSystem()
        {
            var restore = LoadRestore();
            if (restore == null)
                return;
            try
            {
                if (restore.AppsUseLightTheme.HasValue)
                {
                    using var key = Registry.CurrentUser.CreateSubKey(PersonalizeKey, true);
                    key.SetValue("AppsUseLightTheme", restore.AppsUseLightTheme.Value, RegistryValueKind.DWord);
                    key.SetValue("SystemUsesLightTheme", restore.SystemUsesLightTheme ?? 1, RegistryValueKind.DWord);
                    BroadcastThemeChange();
                }
                if (restore.WallpaperFolder != null || restore.NoWallpaper == true)
                    _ = RestoreWallpaperAsync(restore.WallpaperFolder);
                // Synchronous: on exit the process must not end before Explorer is back on the user's edge.
                if (restore.TaskbarEdge.HasValue)
                    TaskbarEdge.MoveTo(restore.TaskbarEdge.Value);
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Tahoe: failed to restore the system look");
            }
            File.Delete(RestorePath);
        }

        /// <summary>The user's running wallpaper; null when there is none or it is one of ours (left by an older version).</summary>
        private static string CurrentWallpaperFolder()
        {
            var folder = RunningWallpaperFolder();
            return IsGlassOsWallpaper(folder) ? null : folder;
        }

        private static string RunningWallpaperFolder()
        {
            try
            {
                return App.Services.GetRequiredService<IDesktopCore>().Wallpapers.FirstOrDefault()?.Model?.LivelyInfoFolderPath;
            }
            catch
            {
                return null;
            }
        }

        private static bool IsGlassOsWallpaper(string folder) =>
            folder != null && Path.GetFileName(folder.TrimEnd('\\', '/')).StartsWith("MacTahoe-", StringComparison.OrdinalIgnoreCase);

        /// <summary>
        /// Puts back the wallpaper the user had before GlassOS, or none (the Windows picture) when there was none.
        /// Left alone when the user picked another wallpaper in the meantime.
        /// </summary>
        private static async Task RestoreWallpaperAsync(string folder)
        {
            if (!IsGlassOsWallpaper(RunningWallpaperFolder()))
                return;
            if (folder != null)
            {
                await SetWallpaperFromFolderAsync(folder);
                return;
            }
            try
            {
                var display = App.Services.GetRequiredService<IDisplayManager>().PrimaryDisplayMonitor;
                await Application.Current.Dispatcher.InvokeAsync(() => App.Services.GetRequiredService<IDesktopCore>().CloseWallpaper(display));
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Tahoe: failed to close the GlassOS wallpaper");
            }
        }

        /// <summary>Installs the MacTahoe picture into the Lively library (once) and sets it.</summary>
        private static async Task SetTahoeWallpaperAsync(string mode)
        {
            try
            {
                var settings = App.Services.GetRequiredService<IUserSettingsService>();
                var factory = App.Services.GetRequiredService<IWallpaperLibraryFactory>();
                var folder = Path.Combine(settings.Settings.WallpaperDir, Constants.CommonPartialPaths.WallpaperInstallDir, $"MacTahoe-{mode}");
                if (!File.Exists(Path.Combine(folder, "LivelyInfo.json")))
                {
                    Directory.CreateDirectory(folder);
                    var image = Path.Combine(TahoeIcons.AssetsDir, "wallpapers", $"MacTahoe-{mode}.jpeg");
                    var info = await factory.CreateMediaWallpaperPackageAsync(image, folder, true);
                    info.Title = mode == "day" ? "GlassOS (día)" : "GlassOS (noche)";
                    info.Author = "Vince Liuice (MacTahoe)";
                    info.Desc = "Fondo del tema MacTahoe — licencia MIT.";
                    File.WriteAllText(Path.Combine(folder, "LivelyInfo.json"), JsonConvert.SerializeObject(info, Formatting.Indented));
                }
                else
                {
                    // Installed before the rename: show the GlassOS title in the library too.
                    var infoPath = Path.Combine(folder, "LivelyInfo.json");
                    var text = File.ReadAllText(infoPath);
                    if (text.Contains("macOS Tahoe"))
                        File.WriteAllText(infoPath, text.Replace("macOS Tahoe", "GlassOS"));
                }
                await SetWallpaperFromFolderAsync(folder);
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Tahoe: failed to set the wallpaper");
            }
        }

        private static async Task SetWallpaperFromFolderAsync(string folder)
        {
            if (string.IsNullOrEmpty(folder) || !Directory.Exists(folder))
                return;
            try
            {
                var model = App.Services.GetRequiredService<IWallpaperLibraryFactory>().CreateFromDirectory(folder);
                var display = App.Services.GetRequiredService<IDisplayManager>().PrimaryDisplayMonitor;
                await Application.Current.Dispatcher.InvokeAsync(() =>
                    App.Services.GetRequiredService<IDesktopCore>().SetWallpaperAsync(model, display)).Task.Unwrap();
            }
            catch (Exception ex)
            {
                Logger.Error(ex, $"Tahoe: failed to set wallpaper {folder}");
            }
        }

        private static RestoreInfo LoadRestore()
        {
            try
            {
                return File.Exists(RestorePath) ? JsonConvert.DeserializeObject<RestoreInfo>(File.ReadAllText(RestorePath)) : null;
            }
            catch
            {
                return null;
            }
        }

        private static void SaveRestore(RestoreInfo info)
        {
            if (info.AppsUseLightTheme == null && info.WallpaperFolder == null && info.NoWallpaper == null && info.TaskbarEdge == null)
            {
                if (File.Exists(RestorePath))
                    File.Delete(RestorePath);
                return;
            }
            File.WriteAllText(RestorePath, JsonConvert.SerializeObject(info, Formatting.Indented));
        }

        private static void BroadcastThemeChange() =>
            SendMessageTimeout(new IntPtr(0xffff), 0x001A, IntPtr.Zero, "ImmersiveColorSet", 0x0002, 1000, out _);

        #endregion

        #region menu bar

        private static void OnForegroundChanged() => PushStatus();

        private static void PushStatus()
        {
            if (!enabled)
                return;
            try
            {
                GetSystemPowerStatus(out var power);
                bool hasBattery = power.BatteryFlag != 128 && power.BatteryFlag != 255;
                bool wifi = NetworkInterface.GetAllNetworkInterfaces()
                    .Any(n => n.OperationalStatus == OperationalStatus.Up && n.NetworkInterfaceType == NetworkInterfaceType.Wireless80211);
                var state = new
                {
                    app = ForegroundAppName(),
                    battery = hasBattery ? (int?)Math.Min(100, (int)power.BatteryLifePercent) : null,
                    charging = power.ACLineStatus == 1,
                    online = NetworkInterface.GetIsNetworkAvailable(),
                    wifi
                };
                OnUi(() => menuBar?.Post("state", state));
            }
            catch (Exception ex)
            {
                Logger.Warn($"Tahoe: status update failed: {ex.Message}");
            }
        }

        #region workspaces (Windows virtual desktops)

        /// <summary>How many virtual desktops there are and which one is current, read from Explorer's registry state.</summary>
        private static (int count, int current) VirtualDesktops()
        {
            try
            {
                const string root = @"Software\Microsoft\Windows\CurrentVersion\Explorer";
                using var key = Registry.CurrentUser.OpenSubKey(root + @"\VirtualDesktops");
                var ids = key?.GetValue("VirtualDesktopIDs") as byte[];
                var cur = key?.GetValue("CurrentVirtualDesktop") as byte[];
                if (cur == null)
                {
                    // Windows 10 keeps the current desktop per session.
                    using var session = Registry.CurrentUser.OpenSubKey($@"{root}\SessionInfo\{Process.GetCurrentProcess().SessionId}\VirtualDesktops");
                    cur = session?.GetValue("CurrentVirtualDesktop") as byte[];
                }
                if (ids == null || ids.Length < 16)
                    return (1, 0);
                int n = ids.Length / 16;
                for (int i = 0; cur != null && cur.Length == 16 && i < n; i++)
                    if (ids.AsSpan(i * 16, 16).SequenceEqual(cur))
                        return (n, i);
                return (n, 0);
            }
            catch
            {
                return (1, 0);
            }
        }

        private static void PushWorkspaces()
        {
            if (!enabled || !desk)
                return;
            var (count, current) = VirtualDesktops();
            var key = $"{count}:{current}";
            if (key == lastWorkspaces)
                return;
            lastWorkspaces = key;
            OnUi(() => menuBar?.Post("workspaces", new { count, current }));
        }

        /// <summary>Goes to a desktop with the system shortcuts (Ctrl+Win+Left/Right); -1 adds one (Ctrl+Win+D).</summary>
        private static void SwitchWorkspace(int target)
        {
            Task.Run(async () =>
            {
                if (target < 0)
                    SendKeys("ctrl", "win", "d");
                else
                {
                    var (count, current) = VirtualDesktops();
                    target = Math.Clamp(target, 0, count - 1);
                    for (int i = 0; i < Math.Abs(target - current); i++)
                    {
                        SendKeys("ctrl", "win", target > current ? "right" : "left");
                        await Task.Delay(140);
                    }
                }
                await Task.Delay(250);
                PushWorkspaces();
            });
        }

        #endregion

        /// <summary>Name shown in bold next to the logo: the app in front, or "Escritorio" on the desktop.</summary>
        private static string ForegroundAppName()
        {
            var fg = GetForegroundWindow();
            if (fg == IntPtr.Zero)
                return "Escritorio";
            var cls = new System.Text.StringBuilder(64);
            GetClassName(fg, cls, 64);
            if (cls.ToString() is "Progman" or "WorkerW" or "Shell_TrayWnd")
                return "Escritorio";

            GetWindowThreadProcessId(fg, out var pid);
            // Our own panels, Launchpad and Spotlight take focus while open: keep showing the app behind them.
            if (pid == Environment.ProcessId)
                return lastAppName;
            return lastAppName = AppNameFor(fg, pid);
        }

        private static string AppNameFor(IntPtr fg, int pid)
        {
            try
            {
                using var p = Process.GetProcessById(pid);
                if (p.ProcessName.Equals("explorer", StringComparison.OrdinalIgnoreCase))
                    return "Escritorio";
                if (p.ProcessName.StartsWith("Lively", StringComparison.OrdinalIgnoreCase))
                    return "Velvet Desktop";

                var title = new System.Text.StringBuilder(256);
                GetWindowText(fg, title, 256);
                var t = title.ToString();
                // Prefer the Start menu index name (the same one the Dock shows).
                var indexed = StartMenuAppsProvider.Apps.FirstOrDefault(a =>
                    t.EndsWith(" - " + a.Name, StringComparison.OrdinalIgnoreCase) || t.EndsWith(": " + a.Name, StringComparison.OrdinalIgnoreCase) ||
                    t.Equals(a.Name, StringComparison.OrdinalIgnoreCase));
                if (indexed != null)
                    return indexed.Name;

                var desc = p.MainModule?.FileVersionInfo?.FileDescription;
                return string.IsNullOrWhiteSpace(desc) ? p.ProcessName : desc;
            }
            catch
            {
                return "Escritorio";
            }
        }

        private static void OnMessage(string action, Newtonsoft.Json.Linq.JObject msg)
        {
            try
            {
                switch (action)
                {
                    case "ready":
                        PushStatus();
                        lastWorkspaces = null;
                        PushWorkspaces();
                        break;
                    case "workspace":
                        SwitchWorkspace(msg["add"] != null ? -1 : (int)msg["index"]);
                        break;
                    case "openPanel":
                        OpenPanel((string)msg["kind"], (string)msg["menu"], (double)msg["x"], (double)msg["y"], (double)msg["right"]);
                        break;
                    case "closePanel":
                        panel?.HideMenu("toggle");
                        break;
                    case "spotlight":
                        StartMenuService.ToggleTemplate("Spotlight");
                        break;
                    case "launcher":
                        StartMenuService.ToggleTemplate("DeskLauncher");
                        break;
                    case "trayOverflow":
                        DockService.ShowHiddenTrayIcons();
                        break;
                }
            }
            catch (Exception ex)
            {
                Logger.Error(ex, $"Tahoe menu bar action failed: {action}");
            }
        }

        private static async void OpenPanel(string kind, string menuName, double x, double y, double right)
        {
            if (panel == null)
                return;
            // Clicking the same menu bar item again closes it. The click first deactivates the panel (which
            // hides it), so "just hidden by that click" counts as open too.
            var key = $"{kind}:{menuName}";
            bool sameAsLast = key == lastPanelKey;
            lastPanelKey = key;
            if (sameAsLast && (panel.IsOpen || (DateTime.Now - panel.LastHidden).TotalMilliseconds < 350))
            {
                panel.HideMenu("toggle");
                menuBar?.Post("panelClosed", null); // HideMenu is silent when the click already closed it
                lastPanelKey = null;
                return;
            }
            // Remember the app in front: menu commands go back to it.
            var fg = GetForegroundWindow();
            GetWindowThreadProcessId(fg, out var pid);
            if (pid != Environment.ProcessId)
                panelTarget = fg;

            await panel.EnsureInitializedAsync();
            bool cc = kind == "cc";
            double width = cc ? 348 : 250; // cc: 300px of tiles plus room for the soft blur around them
            double left = cc ? SystemParameters.PrimaryScreenWidth - width : Math.Max(4, x - 4);
            left = Math.Min(left, SystemParameters.PrimaryScreenWidth - width - 4);
            panel.ShowOverCapture(new Rect(left, y + 2, width, cc ? 660 : 320));
            panel.PostState("show", new
            {
                kind,
                menu = menuName,
                dark,
                desk = desk ? deskVariant : null,
                appName = lastAppName,
                batteryInfo = BatteryInfo(),
                // Open right away with the last readings; the fresh ones follow (reading them takes a moment).
                cc = cc ? lastCc : null
            });
            if (cc)
            {
                lastCc = await TahoeSystem.ReadAsync();
                panel?.PostState("render", new { cc = lastCc });
            }
        }

        private static string BatteryInfo()
        {
            GetSystemPowerStatus(out var power);
            if (power.BatteryFlag == 128 || power.BatteryFlag == 255)
                return null;
            return $"Batería: {Math.Min(100, (int)power.BatteryLifePercent)}%{(power.ACLineStatus == 1 ? " · Conectado" : string.Empty)}";
        }

        private static async void OnPanelMessage(string action, Newtonsoft.Json.Linq.JObject msg)
        {
            try
            {
                switch (action)
                {
                    case "menuAction":
                        panel?.HideMenu("action");
                        await RunMenuActionAsync((Newtonsoft.Json.Linq.JObject)msg["act"]);
                        break;
                    case "cc":
                        await ControlCenterAsync((string)msg["op"], msg["value"]?.ToObject<int?>());
                        break;
                }
            }
            catch (Exception ex)
            {
                Logger.Error(ex, $"Tahoe panel action failed: {action}");
            }
        }

        private static async Task RunMenuActionAsync(Newtonsoft.Json.Linq.JObject act)
        {
            var kind = (string)act["action"];
            // Give the focus back to the app that was in front before sending it shortcuts or window commands.
            if ((kind == "keys" || kind == "window") && panelTarget != IntPtr.Zero)
            {
                StartMenuHook.GrantForegroundRights();
                SetForegroundWindow(panelTarget);
                await Task.Delay(80);
            }
            switch (kind)
            {
                case "keys": SendKeys(act["keys"].Select(k => (string)k).ToArray()); break;
                case "window": WindowOp((string)act["op"], panelTarget); break;
                case "open":
                    // Screen snip: let the closed panel leave the screen first, or it freezes into the snip overlay.
                    if (((string)act["target"]).StartsWith("ms-screenclip", StringComparison.OrdinalIgnoreCase))
                        await Task.Delay(250);
                    StartMenuAppsProvider.OpenPath((string)act["target"]);
                    break;
                case "power": StartMenuService.Power((string)act["kind"]); break;
            }
        }

        private static void WindowOp(string op, IntPtr target)
        {
            var fg = target != IntPtr.Zero ? target : GetForegroundWindow();
            if (fg == IntPtr.Zero)
                return;
            switch (op)
            {
                case "minimize": ShowWindow(fg, 6 /* SW_MINIMIZE */); break;
                case "zoom": ShowWindow(fg, IsZoomed(fg) ? 9 /* SW_RESTORE */ : 3 /* SW_MAXIMIZE */); break;
                case "close": PostMessage(fg, 0x0010 /* WM_CLOSE */, IntPtr.Zero, IntPtr.Zero); break;
            }
        }

        private static async Task PushControlCenterAsync()
        {
            var s = await TahoeSystem.ReadAsync();
            OnUi(() => panel?.PostState("render", new { cc = s }));
        }

        private static async Task ControlCenterAsync(string op, int? value)
        {
            switch (op)
            {
                case "wifi": await TahoeSystem.ToggleRadioAsync(RadioKind.WiFi); break;
                case "bluetooth": await TahoeSystem.ToggleRadioAsync(RadioKind.Bluetooth); break;
                case "volume": TahoeSystem.Audio.Set(value ?? 50); return;
                case "brightness": TahoeSystem.SetBrightness(value ?? 50); return;
                case "playpause":
                case "next":
                case "prev":
                    await TahoeSystem.MediaAsync(op);
                    await Task.Delay(400);
                    break;
                case "dark":
                    ToggleDarkInMod();
                    return;
            }
            await PushControlCenterAsync();
        }

        /// <summary>Control Center "Dark mode" switches the mod's template, so the change is saved like any other.</summary>
        private static void ToggleDarkInMod()
        {
            var mods = DesktopWidgetsService.LoadMods();
            var mod = mods.FirstOrDefault(m => m.Id == currentModId);
            if (mod == null)
                return;
            mod.SelectedTheme = desk ? (dark ? "Blanco" : "Negro") : (dark ? "GlassOS Claro" : "GlassOS Oscuro");
            DesktopWidgetsService.SaveMods(mods);
        }

        private static readonly System.Collections.Generic.Dictionary<string, byte> Vk = new()
        {
            ["ctrl"] = 0x11, ["shift"] = 0x10, ["alt"] = 0x12, ["win"] = 0x5B,
            ["left"] = 0x25, ["right"] = 0x27, ["tab"] = 0x09, ["plus"] = 0xBB, ["minus"] = 0xBD, ["period"] = 0xBE,
            ["f1"] = 0x70, ["f5"] = 0x74, ["f11"] = 0x7A,
        };

        private static void SendKeys(params string[] keys)
        {
            var codes = keys.Select(k => Vk.TryGetValue(k, out var v) ? v : (byte)char.ToUpperInvariant(k[0])).ToArray();
            var marker = StartMenuHook.OwnInputMarker;
            foreach (var c in codes)
                keybd_event(c, 0, 0, marker);
            foreach (var c in codes.Reverse())
                keybd_event(c, 0, 0x0002, marker);
        }

        #endregion

        private static void OnUi(Action action)
        {
            var app = Application.Current;
            if (app == null)
                return;
            if (app.Dispatcher.CheckAccess())
                action();
            else
                app.Dispatcher.BeginInvoke(action);
        }

        #region pinvoke

        [StructLayout(LayoutKind.Sequential)]
        private struct SYSTEM_POWER_STATUS
        {
            public byte ACLineStatus, BatteryFlag, BatteryLifePercent, SystemStatusFlag;
            public int BatteryLifeTime, BatteryFullLifeTime;
        }

        [DllImport("kernel32.dll")] private static extern bool GetSystemPowerStatus(out SYSTEM_POWER_STATUS status);
        [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
        [DllImport("user32.dll")] private static extern int GetWindowThreadProcessId(IntPtr hwnd, out int pid);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetClassName(IntPtr hwnd, System.Text.StringBuilder sb, int max);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetWindowText(IntPtr hwnd, System.Text.StringBuilder sb, int max);
        [DllImport("user32.dll")] private static extern bool ShowWindow(IntPtr hwnd, int cmd);
        [DllImport("user32.dll")] private static extern bool SetForegroundWindow(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool IsZoomed(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool PostMessage(IntPtr hwnd, uint msg, IntPtr wParam, IntPtr lParam);
        [DllImport("user32.dll")] private static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
        [DllImport("user32.dll")] private static extern uint GetDpiForSystem();
        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        private static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint msg, IntPtr wParam, string lParam, uint flags, uint timeout, out IntPtr result);

        #endregion
    }
}
