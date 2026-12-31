using Lively.Common;
using Lively.Models;
using Lively.Services.StartMenu;
using Lively.Views;
using Newtonsoft.Json;
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net.NetworkInformation;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows;

namespace Lively.Services.Dock
{
    /// <summary>
    /// Velvet Desktop's own taskbar ("Windows 11 Taskbar Styler" mod). The Windows taskbar is hidden with public
    /// APIs (auto-hide + hidden window) and our dock takes its edge as a registered app bar. Everything is
    /// restored when the mod is turned off, when the app exits, and on the next start after a crash.
    /// </summary>
    public static class DockService
    {
        public sealed class PinEntry
        {
            public string Key { get; set; }
            public string Name { get; set; }
            public string LaunchPath { get; set; }
            public string Aumid { get; set; }
            public string Target { get; set; }
        }

        private sealed class RestoreInfo
        {
            public bool WasAutoHide { get; set; }
        }

        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private static readonly string RestorePath = Path.Combine(Constants.CommonPaths.AppDataDir, "dock_restore.json");
        private static readonly string PinsPath = Path.Combine(Constants.CommonPaths.AppDataDir, "dock_pins.json");
        private static readonly object syncLock = new();

        private static bool enabled;
        private static string style = "liquid";
        private static int blur = 50;
        private static string edge = "bottom";
        private static int thicknessPx = 48;
        private static DockWindow window;
        private static DockWindowTracker tracker;
        private static Timer guardTimer;
        private static Timer trayTimer;
        private static List<PinEntry> pins;
        private static List<DockWindowTracker.RunningApp> running = new();
        private static bool processExitHooked;

        // Windows' light/dark mode as last seen while its taskbar was hidden, and whether it changed meanwhile.
        private const string PersonalizeKey = @"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
        private static int? hiddenLightTheme;
        private static bool taskbarThemeStale;
        private static Timer themeRefreshTimer;

        /// <summary>Maps the mod templates to dock looks.</summary>
        public static string StyleFor(string template)
        {
            var t = (template ?? string.Empty).Trim().ToLowerInvariant();
            if (t == "simpletransparent") return "acrylic";
            if (t == "translucent") return "clear";
            if (t.Contains("píldora") || t.Contains("pildora")) return "pill";
            if (t.Contains("islas")) return "islands";
            if (t.Contains("simple") && t.Contains("ajustad")) return "simple-fit";
            if (t.Contains("simple")) return "simple";
            if (t.Contains("ajustad")) return "liquid-fit";
            return "liquid";
        }

        // macOS Tahoe mod: the dock sits at the bottom, macOS-sized, with MacTahoe icons, Launchpad and Trash.
        private static bool tahoeMode;

        /// <summary>Another window came to the front (raised on the tracker thread). Used by the Tahoe menu bar.</summary>
        public static event Action ForegroundChanged;

        public static void Apply(DesktopModModel mod)
        {
            edgeChoice = mod.TaskbarEdge is "bottom" or "top" or "left" or "right" ? mod.TaskbarEdge : null;
            Align = mod.TaskbarAlign is "start" or "end" ? mod.TaskbarAlign : "center";
            TrayAtStart = mod.TrayAtStart == true;
            Configure(mod.IsEnabled, StyleFor(mod.SelectedTheme), mod.GlassBlur > 0 ? mod.GlassBlur : 50, tahoe: false);
        }

        /// <summary>The edge the user picked for the taskbar mod, or null to follow the Windows taskbar.</summary>
        private static string edgeChoice;
        /// <summary>Where the apps sit along the taskbar mod: center, start or end.</summary>
        public static string Align { get; private set; } = "center";
        /// <summary>The clock and system icons at the start of the taskbar mod.</summary>
        public static bool TrayAtStart { get; private set; }

        /// <summary>The edge the dock should be on now: the user's choice, else the Windows taskbar's.</summary>
        private static string WantedEdge() => edgeChoice ?? WindowsTaskbarEdge();

        public static void ApplyTahoe(bool on, bool dark, int glassBlur, string skinStyle = null, int iconDip = 46, bool magnify = true)
        {
            // The icon size sets the dock's thickness: a new size while it is open needs a rebuild.
            bool resize = enabled && tahoeMode && iconDip != tahoeIconDip;
            tahoeIconDip = iconDip;
            tahoeMagnify = magnify;
            DeskSkin = skinStyle != null;
            if (resize)
                lock (syncLock)
                    Disable();
            Configure(on, skinStyle ?? (dark ? "macos-dark" : "macos-light"), glassBlur > 0 ? glassBlur : 60, tahoe: true);
        }

        private static int tahoeIconDip = 46;
        private static bool tahoeMagnify = true;

        /// <summary>Velvet Desktop: real app icons (not the MacTahoe set) and our own look.</summary>
        public static bool DeskSkin { get; private set; }

        private static void Configure(bool on, string newStyle, int newBlur, bool tahoe)
        {
            lock (syncLock)
            {
                // Velvet Desktop is closing: nothing may bring the dock back (a new window then held up the exit).
                if (stopped)
                    return;
                // Switching between the taskbar mod and Tahoe changes edge and size: rebuild the dock.
                if (enabled && tahoe != tahoeMode)
                    Disable();
                // The Windows taskbar moved to another edge since the dock was built: build it on the new edge.
                else if (enabled && !tahoe && WantedEdge() is string now && now != edge)
                    Disable();
                tahoeMode = tahoe;
                style = newStyle;
                blur = newBlur;
                if (on)
                    Enable();
                else
                    Disable();
            }
            if (on)
                OnUi(() =>
                {
                    window?.ApplyStyle(style, blur, edge);
                    // Icon size and magnification belong to the macOS-style Dock (GlassOS / Velvet Desktop). Sent
                    // to the taskbar mod, they made its icons 46-48 px every time any mod setting was saved.
                    if (tahoeMode)
                        window?.Post("dockOptions", new { icon = tahoeIconDip, magnify = tahoeMagnify });
                });
            Refresh();
        }

        /// <summary>Set for good once Velvet Desktop starts closing (Stop is only called at exit).</summary>
        private static bool stopped;

        public static void Stop()
        {
            lock (syncLock)
            {
                stopped = true;
                Disable();
            }
            // Exiting: the delayed refresh will not run, so fix a stale taskbar look now.
            if (taskbarThemeStale)
            {
                Thread.Sleep(700);
                RefreshTaskbarTheme();
            }
        }

        /// <summary>Called at startup: if a previous run died with the taskbar hidden, bring it back.</summary>
        public static void RestoreAfterCrash()
        {
            if (!File.Exists(RestorePath))
                return;
            Logger.Warn("Dock: previous session ended without restoring the Windows taskbar, restoring now.");
            RestoreTaskbar();
        }

        private static void Enable()
        {
            if (enabled)
                return;
            enabled = true;

            if (!processExitHooked)
            {
                processExitHooked = true;
                AppDomain.CurrentDomain.ProcessExit += (s, e) => { if (enabled) RestoreTaskbar(); };
            }

            ReadTaskbarGeometry();
            if (tahoeMode)
            {
                // macOS layout: Dock at the bottom whatever edge the Windows taskbar used.
                edge = "bottom";
                thicknessPx = (int)Math.Round((tahoeIconDip + 22) * GetDpiForSystem() / 96.0);
            }
            HideTaskbar();

            ThreadPool.QueueUserWorkItem(_ =>
            {
                if (StartMenuAppsProvider.Apps.Count == 0)
                    StartMenuAppsProvider.RefreshApps();
                pins ??= LoadPins();
                Refresh();
            });

            tracker = new DockWindowTracker();
            tracker.Changed += () => { Refresh(); CheckFullscreen(); };
            tracker.ForegroundResized += CheckFullscreen;
            // Explorer shows its taskbar again on some events (the Win key, a right click, a flyout...): hide it the
            // moment it appears instead of on the next guard tick, so it never flashes over the dock.
            tracker.WindowShown += h =>
            {
                if (enabled && IsTaskbarWindow(h))
                    ShowWindow(h, SW_HIDE);
            };
            // Clicks on other windows never reach the dock: close any open pop-up when focus moves.
            tracker.ForegroundChanged += () =>
            {
                // Not when the focus moves to the dock itself: WebView2 takes it on mouse down, and closing the
                // pop-up then swallowed the click on its entries.
                var fg = GetForegroundWindow();
                GetWindowThreadProcessId(fg, out var fgPid);
                if (fgPid != Environment.ProcessId)
                {
                    lastAppInFront = fg.ToInt64();
                    OnUi(() => window?.Post("closePopup", null));
                }
                ForegroundChanged?.Invoke();
            };
            tracker.Start();

            // Explorer shows its taskbar again on some events (Win key, display changes): keep it hidden.
            guardTimer = new Timer(_ => { if (enabled) { KeepTaskbarHidden(); FollowTaskbarEdge(); } }, null, 1000, 1000);
            trayTimer = new Timer(_ => PushTray(), null, 0, 5000);

            OnUi(() =>
            {
                window = new DockWindow();
                window.MessageReceived += OnMessage;
                window.Broken += () =>
                {
                    // Never leave the user with a dead taskbar: Windows' own comes back until the next start.
                    Logger.Error("Dock: the dock page cannot recover, giving the taskbar back to Windows.");
                    // Off the WebView2 event that reported it: the window closes on its own turn.
                    ThreadPool.QueueUserWorkItem(_ => { lock (syncLock) Disable(); });
                };
                window.Open(edge, thicknessPx);
                window.ApplyStyle(style, blur, edge);
            });
            Logger.Info($"Dock enabled on the {edge} edge ({thicknessPx}px).");
        }

        private static void Disable()
        {
            if (!enabled)
                return;
            enabled = false;

            tracker?.Stop();
            tracker = null;
            guardTimer?.Dispose();
            guardTimer = null;
            trayTimer?.Dispose();
            trayTimer = null;

            var w = window;
            window = null;
            OnUi(() => w?.CloseDock());
            StartMenuService.DockAnchor = null;
            RestoreTaskbar();
            ScheduleThemeRefresh();
            Logger.Info("Dock disabled, Windows taskbar restored.");
        }

        /// <summary>Notes a light/dark change made while the Windows taskbar is hidden: Explorer can miss those.</summary>
        private static void TrackTheme()
        {
            using var key = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(PersonalizeKey);
            var now = key?.GetValue("SystemUsesLightTheme") as int?;
            if (hiddenLightTheme.HasValue && now != hiddenLightTheme)
                taskbarThemeStale = true;
            hiddenLightTheme = now;
        }

        /// <summary>Once the taskbar has settled, refreshes its look if the mode changed while it was hidden.</summary>
        private static void ScheduleThemeRefresh()
        {
            themeRefreshTimer?.Dispose();
            themeRefreshTimer = new Timer(_ =>
            {
                bool refresh;
                lock (syncLock)
                {
                    // The dock took over again meanwhile: the next restore will do it.
                    if (enabled)
                        return;
                    refresh = taskbarThemeStale;
                    if (!refresh)
                        hiddenLightTheme = null;
                }
                if (refresh)
                    RefreshTaskbarTheme();
            }, null, 1500, Timeout.Infinite);
        }

        /// <summary>
        /// A light/dark change that lands while the taskbar is hidden or reappearing can be dropped by Explorer: the
        /// bar keeps the old mode (a white taskbar on dark Windows) until the next real change. A theme broadcast
        /// does not fix it; switching transparency off and back on makes it rebuild its look.
        /// </summary>
        private static void RefreshTaskbarTheme()
        {
            taskbarThemeStale = false;
            hiddenLightTheme = null;
            try
            {
                using var key = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(PersonalizeKey, true);
                if (key?.GetValue("EnableTransparency") is not int value)
                    return;
                try
                {
                    key.SetValue("EnableTransparency", value == 0 ? 1 : 0, Microsoft.Win32.RegistryValueKind.DWord);
                    BroadcastColorSet();
                    Thread.Sleep(300);
                }
                finally
                {
                    key.SetValue("EnableTransparency", value, Microsoft.Win32.RegistryValueKind.DWord);
                    BroadcastColorSet();
                }
                Logger.Info("Dock: Windows taskbar look refreshed after a light/dark change.");
            }
            catch (Exception ex)
            {
                Logger.Warn($"Dock: could not refresh the Windows taskbar look: {ex.Message}");
            }
        }

        private static void BroadcastColorSet() =>
            SendMessageTimeout(new IntPtr(0xffff), 0x001A, IntPtr.Zero, "ImmersiveColorSet", 0x0002, 1000, out _);

        #region Windows taskbar

        /// <summary>The edge the Windows taskbar sits on (hidden or not), or null when it cannot be read.</summary>
        private static string WindowsTaskbarEdge()
        {
            var abd = NewAppBarData(FindWindow("Shell_TrayWnd", null));
            if (SHAppBarMessage(ABM_GETTASKBARPOS, ref abd) == IntPtr.Zero)
                return null;
            return abd.uEdge switch { 0 => "left", 1 => "top", 2 => "right", _ => "bottom" };
        }

        /// <summary>The user moved the Windows taskbar while the mod runs: rebuild the dock on that edge.</summary>
        private static void FollowTaskbarEdge()
        {
            if (tahoeMode || WantedEdge() is not string now || now == edge)
                return;
            lock (syncLock)
            {
                if (!enabled || tahoeMode || stopped)
                    return;
                Logger.Info($"Dock: the Windows taskbar moved from {edge} to {now}, following it.");
                Disable();
                Enable();
            }
        }

        private static void ReadTaskbarGeometry()
        {
            var abd = NewAppBarData(FindWindow("Shell_TrayWnd", null));
            if (SHAppBarMessage(ABM_GETTASKBARPOS, ref abd) == IntPtr.Zero)
            {
                edge = edgeChoice ?? edge;
                return;
            }
            var winEdge = abd.uEdge switch { 0 => "left", 1 => "top", 2 => "right", _ => "bottom" };
            int t = winEdge is "left" or "right" ? abd.rc.right - abd.rc.left : abd.rc.bottom - abd.rc.top;
            // Auto-hidden taskbars report a 2px sliver; fall back to the standard size.
            thicknessPx = t >= 24 ? t : (int)Math.Round(48 * GetDpiForSystem() / 96.0);
            // The taskbar mod can sit on another edge than the Windows taskbar (no Explorer restart needed).
            edge = edgeChoice ?? winEdge;
        }

        private static void HideTaskbar()
        {
            var tray = FindWindow("Shell_TrayWnd", null);
            if (tray == IntPtr.Zero)
                return;

            if (!File.Exists(RestorePath))
            {
                var abd = NewAppBarData(tray);
                var state = SHAppBarMessage(ABM_GETSTATE, ref abd).ToInt64();
                File.WriteAllText(RestorePath, JsonConvert.SerializeObject(new RestoreInfo { WasAutoHide = (state & ABS_AUTOHIDE) != 0 }));
            }

            // Auto-hide releases the screen space; hiding the window keeps it from sliding back in.
            var set = NewAppBarData(tray);
            set.lParam = new IntPtr(ABS_AUTOHIDE);
            SHAppBarMessage(ABM_SETSTATE, ref set);
            ForEachTaskbar(h => ShowWindow(h, SW_HIDE));
            TrackTheme();
        }

        private static void KeepTaskbarHidden()
        {
            ForEachTaskbar(h =>
            {
                if (IsWindowVisible(h))
                    ShowWindow(h, SW_HIDE);
            });
            KeepWorkArea();
            TrackTheme();
        }

        /// <summary>Extra space reserved at the top by the Tahoe menu bar (physical pixels).</summary>
        public static int TopReservePx { get; set; }

        /// <summary>
        /// Some Windows builds ignore ABM_SETSTATE, so the hidden taskbar keeps its strip of the work area.
        /// Set the work area to "screen minus our bars" and keep it that way.
        /// </summary>
        private static void KeepWorkArea()
        {
            int sw = GetSystemMetrics(SM_CXSCREEN), sh = GetSystemMetrics(SM_CYSCREEN);
            var want = new RECT { left = 0, top = 0, right = sw, bottom = sh };
            switch (edge)
            {
                case "left": want.left = thicknessPx; break;
                case "right": want.right = sw - thicknessPx; break;
                case "top": want.top = thicknessPx; break;
                default: want.bottom = sh - thicknessPx; break;
            }
            want.top = Math.Max(want.top, TopReservePx);

            var now = new RECT();
            SystemParametersInfo(SPI_GETWORKAREA, 0, ref now, 0);
            if (now.left != want.left || now.top != want.top || now.right != want.right || now.bottom != want.bottom)
            {
                // No SPIF_SENDCHANGE: the broadcast makes the shell put the hidden taskbar's strip straight back.
                bool ok = SystemParametersInfo(SPI_SETWORKAREA, 0, ref want, 0);
                Logger.Info($"Dock: work area ({now.left},{now.top},{now.right},{now.bottom}) -> ({want.left},{want.top},{want.right},{want.bottom}) ok={ok}");
                if (ok)
                    RefitMaximizedWindows(now, want);
            }
        }

        /// <summary>After the dock goes away: work area = screen minus the (visible again) Windows taskbar.</summary>
        private static void RestoreWorkArea()
        {
            int sw = GetSystemMetrics(SM_CXSCREEN), sh = GetSystemMetrics(SM_CYSCREEN);
            var area = new RECT { left = 0, top = 0, right = sw, bottom = sh };
            var abd = NewAppBarData(FindWindow("Shell_TrayWnd", null));
            bool autoHide = (SHAppBarMessage(ABM_GETSTATE, ref abd).ToInt64() & ABS_AUTOHIDE) != 0;
            if (!autoHide && SHAppBarMessage(ABM_GETTASKBARPOS, ref abd) != IntPtr.Zero)
            {
                switch (abd.uEdge)
                {
                    case 0: area.left = abd.rc.right; break;
                    case 1: area.top = abd.rc.bottom; break;
                    case 2: area.right = abd.rc.left; break;
                    default: area.bottom = abd.rc.top; break;
                }
            }
            var before = new RECT();
            SystemParametersInfo(SPI_GETWORKAREA, 0, ref before, 0);
            if (SystemParametersInfo(SPI_SETWORKAREA, 0, ref area, SPIF_SENDCHANGE))
                RefitMaximizedWindows(before, area);
        }

        /// <summary>
        /// The work area is set without telling the shell (the broadcast brings the hidden taskbar's strip back),
        /// so maximized windows keep their old size: their buttons end up under the menu bar, or a gap is left
        /// where a bar went away. Resize them to the new area, keeping the frame overhang they had.
        /// </summary>
        private static void RefitMaximizedWindows(RECT oldArea, RECT newArea)
        {
            try
            {
                EnumWindows((h, _) =>
                {
                    if (!IsWindowVisible(h) || !IsZoomed(h) || !GetWindowRect(h, out var r))
                        return true;
                    GetWindowThreadProcessId(h, out var pid);
                    if (pid == Environment.ProcessId)
                        return true;
                    // Only windows maximized on the screen whose work area changed (the primary one).
                    int cx = (r.left + r.right) / 2, cy = (r.top + r.bottom) / 2;
                    if (cx < oldArea.left || cx > oldArea.right || cy < oldArea.top || cy > oldArea.bottom)
                        return true;
                    // Maximized windows overhang the work area by their invisible frame (0..16 px a side).
                    static int Overhang(int v) => Math.Clamp(v, 0, 16);
                    int l = Overhang(oldArea.left - r.left), t = Overhang(oldArea.top - r.top);
                    int rr = Overhang(r.right - oldArea.right), b = Overhang(r.bottom - oldArea.bottom);
                    SetWindowPos(h, IntPtr.Zero, newArea.left - l, newArea.top - t,
                        newArea.right - newArea.left + l + rr, newArea.bottom - newArea.top + t + b,
                        SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
                    return true;
                }, IntPtr.Zero);
            }
            catch (Exception ex)
            {
                Logger.Warn($"Dock: could not refit maximized windows: {ex.Message}");
            }
        }

        private static void RestoreTaskbar()
        {
            try
            {
                TrackTheme();
                var info = File.Exists(RestorePath) ? JsonConvert.DeserializeObject<RestoreInfo>(File.ReadAllText(RestorePath)) : null;
                var tray = FindWindow("Shell_TrayWnd", null);
                if (tray != IntPtr.Zero)
                {
                    var set = NewAppBarData(tray);
                    set.lParam = new IntPtr(info?.WasAutoHide == true ? ABS_AUTOHIDE : 0);
                    SHAppBarMessage(ABM_SETSTATE, ref set);
                    ForEachTaskbar(h => ShowWindow(h, SW_SHOWNA));
                }
                RestoreWorkArea();
                if (File.Exists(RestorePath))
                    File.Delete(RestorePath);
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Dock: failed to restore the Windows taskbar");
            }
        }

        private static void ForEachTaskbar(Action<IntPtr> action)
        {
            var tray = FindWindow("Shell_TrayWnd", null);
            if (tray != IntPtr.Zero)
                action(tray);
            var secondary = IntPtr.Zero;
            while ((secondary = FindWindowEx(IntPtr.Zero, secondary, "Shell_SecondaryTrayWnd", null)) != IntPtr.Zero)
                action(secondary);
        }

        private static void CheckFullscreen()
        {
            // Like the Windows taskbar: step aside while a full-screen app (video, game) is in front.
            var fg = GetForegroundWindow();
            bool fullscreen = false;
            if (fg != IntPtr.Zero && fg != GetShellWindow() && GetWindowRect(fg, out var r))
            {
                var cls = new System.Text.StringBuilder(64);
                GetClassName(fg, cls, 64);
                var c = cls.ToString();
                // Our own full-screen windows (desktop widgets layer, Launchpad) are not a full-screen app.
                GetWindowThreadProcessId(fg, out var pid);
                fullscreen = pid != Environment.ProcessId && c != "Progman" && c != "WorkerW" &&
                             r.left <= 0 && r.top <= 0 &&
                             r.right >= GetSystemMetrics(SM_CXSCREEN) && r.bottom >= GetSystemMetrics(SM_CYSCREEN);
            }
            OnUi(() => window?.SetFullscreenHidden(fullscreen));
        }

        #endregion

        #region pins

        private static List<PinEntry> LoadPins()
        {
            try
            {
                if (File.Exists(PinsPath))
                    return JsonConvert.DeserializeObject<List<PinEntry>>(File.ReadAllText(PinsPath)) ?? new();
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Dock: failed to read pins");
            }

            // First run: start with the apps pinned to the Windows taskbar.
            var list = new List<PinEntry>();
            var dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
                @"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar");
            if (Directory.Exists(dir))
            {
                var files = new DirectoryInfo(dir).GetFiles("*.lnk").OrderBy(f => f.CreationTime).ToList();
                var t = new Thread(() =>
                {
                    dynamic shell = Activator.CreateInstance(Type.GetTypeFromProgID("Shell.Application"));
                    dynamic folder = shell.NameSpace(dir);
                    foreach (var f in files)
                    {
                        try
                        {
                            dynamic item = folder.ParseName(f.Name);
                            string target = null, aumid = null;
                            try { target = item.GetLink.Path; } catch { }
                            try { aumid = item.ExtendedProperty("System.AppUserModel.ID") as string; } catch { }
                            list.Add(new PinEntry
                            {
                                Key = aumid ?? target ?? f.FullName,
                                Name = Path.GetFileNameWithoutExtension(f.Name),
                                LaunchPath = f.FullName,
                                Aumid = string.IsNullOrWhiteSpace(aumid) ? null : aumid,
                                Target = string.IsNullOrWhiteSpace(target) ? null : target
                            });
                        }
                        catch (Exception ex)
                        {
                            Logger.Warn($"Dock: could not read pin {f.Name}: {ex.Message}");
                        }
                    }
                });
                t.SetApartmentState(ApartmentState.STA);
                t.Start();
                t.Join();
            }
            SavePins(list);
            return list;
        }

        private static void SavePins(List<PinEntry> list)
        {
            try
            {
                File.WriteAllText(PinsPath, JsonConvert.SerializeObject(list, Formatting.Indented));
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Dock: failed to save pins");
            }
        }

        private static bool Matches(PinEntry pin, DockWindowTracker.RunningApp app) =>
            (pin.Aumid != null && app.Aumid != null && pin.Aumid.Equals(app.Aumid, StringComparison.OrdinalIgnoreCase)) ||
            (pin.Target != null && app.ExePath != null && pin.Target.Equals(app.ExePath, StringComparison.OrdinalIgnoreCase)) ||
            pin.Key.Equals(app.Key, StringComparison.OrdinalIgnoreCase) ||
            // The File Explorer pin is an AUMID with no target, but its windows report no AUMID: match the exe.
            (IsFileExplorer(pin) && (app.ExePath ?? string.Empty).EndsWith(@"\explorer.exe", StringComparison.OrdinalIgnoreCase));

        #endregion

        #region state

        private static int refreshQueued;
        private static readonly object refreshLock = new();

        /// <summary>
        /// Rebuilds the app list on a worker, one at a time. Reading other apps' windows and icons can be slow or
        /// hang: on the UI thread that froze the whole dock (no clicks, no new apps), and several at once
        /// corrupted the tracker's bookkeeping. A request made while one runs is picked up right after it.
        /// </summary>
        private static void Refresh()
        {
            if (!enabled || Interlocked.Exchange(ref refreshQueued, 1) == 1)
                return;
            ThreadPool.QueueUserWorkItem(_ =>
            {
                lock (refreshLock)
                {
                    Interlocked.Exchange(ref refreshQueued, 0);
                    RefreshNow();
                }
            });
        }

        private static void RefreshNow()
        {
            var t = tracker;
            if (!enabled || t == null)
                return;
            try
            {
                running = t.Snapshot();
                var items = new List<object>();
                var used = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

                var orderedPins = (pins ?? new List<PinEntry>()).ToList();
                if (tahoeMode)
                {
                    // Finder (File Explorer) always leads the macOS Dock.
                    var finder = orderedPins.FirstOrDefault(IsFileExplorer);
                    if (finder != null)
                    {
                        orderedPins.Remove(finder);
                        orderedPins.Insert(0, finder);
                    }
                }

                foreach (var pin in orderedPins)
                {
                    var app = running.FirstOrDefault(a => !used.Contains(a.Key) && Matches(pin, a));
                    if (app != null)
                        used.Add(app.Key);
                    items.Add(Item("pin:" + pin.Key, app?.Name ?? pin.Name, app?.Icon ?? StartMenuAppsProvider.GetIcon(pin.LaunchPath), true, app,
                        pin.Target ?? app?.ExePath));
                }
                foreach (var app in running.Where(a => !used.Contains(a.Key)))
                    items.Add(Item("app:" + app.Key, app.Name, app.Icon, false, app, app.ExePath));

                var state = new
                {
                    items,
                    startMenu = StartMenuService.IsEnabled,
                    tahoe = tahoeMode,
                    trashFull = tahoeMode && IsTrashFull()
                };
                OnUi(() => window?.Post("apps", state));
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Dock: refresh failed");
            }
        }

        private static bool IsFileExplorer(PinEntry p) =>
            (p.Target ?? string.Empty).EndsWith("explorer.exe", StringComparison.OrdinalIgnoreCase) ||
            (p.Name ?? string.Empty).Contains("Explor", StringComparison.OrdinalIgnoreCase) ||
            (p.Aumid ?? string.Empty).Equals("Microsoft.Windows.Explorer", StringComparison.OrdinalIgnoreCase);

        private static object Item(string key, string name, string icon, bool pinned, DockWindowTracker.RunningApp app, string exePath) => new
        {
            key,
            name,
            icon,
            themeIcon = tahoeMode && !DeskSkin ? Tahoe.TahoeIcons.Resolve(name, exePath) : null,
            pinned,
            running = app != null,
            active = app?.IsActive == true,
            windows = app?.Windows.Select(w => new { hwnd = w.Hwnd.ToString(), title = w.Title, minimized = w.Minimized }).ToList()
        };

        private static bool lastTrashFull;

        private static void PushTray()
        {
            if (!enabled)
                return;
            if (tahoeMode && IsTrashFull() != lastTrashFull)
            {
                lastTrashFull = !lastTrashFull;
                Refresh();
            }
            try
            {
                GetSystemPowerStatus(out var power);
                bool hasBattery = power.BatteryFlag != 128 && power.BatteryFlag != 255;
                var nics = NetworkInterface.GetAllNetworkInterfaces()
                    .Where(n => n.OperationalStatus == OperationalStatus.Up && n.NetworkInterfaceType != NetworkInterfaceType.Loopback && n.NetworkInterfaceType != NetworkInterfaceType.Tunnel)
                    .ToList();
                var state = new
                {
                    battery = hasBattery ? (int?)Math.Min(100, (int)power.BatteryLifePercent) : null,
                    charging = power.ACLineStatus == 1,
                    online = NetworkInterface.GetIsNetworkAvailable(),
                    wifi = nics.Any(n => n.NetworkInterfaceType == NetworkInterfaceType.Wireless80211)
                };
                OnUi(() => window?.Post("tray", state));
            }
            catch (Exception ex)
            {
                Logger.Warn($"Dock: tray update failed: {ex.Message}");
            }
        }

        #endregion

        #region actions

        private static void OnMessage(string action, Newtonsoft.Json.Linq.JObject msg)
        {
            try
            {
                switch (action)
                {
                    case "ready":
                        Refresh();
                        PushTray();
                        break;
                    case "start":
                        if (StartMenuService.IsEnabled)
                        {
                            var anchor = window?.ToScreenPixels((double)msg["x"], (double)msg["y"], (double)msg["w"], (double)msg["h"]);
                            StartMenuService.Toggle(anchor);
                        }
                        else
                            SendKeys(VK_LWIN);
                        break;
                    case "activate":
                        ActivateOrMinimize(long.Parse((string)msg["hwnd"]));
                        break;
                    case "launch":
                        // Starting an app can take a while (network paths, slow shell handlers): never on the UI thread.
                        var launchKey = (string)msg["key"];
                        ThreadPool.QueueUserWorkItem(_ =>
                        {
                            try { Launch(launchKey); }
                            catch (Exception ex) { Logger.Error(ex, $"Dock: could not start {launchKey}"); }
                        });
                        break;
                    case "pin":
                        Pin((string)msg["key"]);
                        break;
                    case "unpin":
                        Unpin((string)msg["key"]);
                        break;
                    case "closeWindow":
                        DockWindowTracker.Close(long.Parse((string)msg["hwnd"]));
                        break;
                    case "closeAll":
                        foreach (var w in FindApp((string)msg["key"])?.Windows ?? new List<DockWindowTracker.WindowItem>())
                            DockWindowTracker.Close(w.Hwnd);
                        break;
                    case "quickSettings":
                        if (ControlCenter.ControlCenterService.IsEnabled)
                            ControlCenter.ControlCenterService.Toggle(msg["x"] == null ? null
                                : window?.ToScreenPixels((double)msg["x"], (double)msg["y"], (double)msg["w"], (double)msg["h"]));
                        else
                            SendKeys(VK_LWIN, 0x41 /* A */);
                        break;
                    case "notifications":
                        SendKeys(VK_LWIN, 0x4E /* N */);
                        break;
                    case "trayOverflow":
                        ShowHiddenTrayIcons();
                        break;
                    case "taskbarMenu":
                        if (window != null)
                            switch (Helpers.NativeMenu.Show(new System.Windows.Interop.WindowInteropHelper(window).Handle, "Administrador de tareas", null, "Configuración de la barra de tareas"))
                            {
                                case 0: StartMenuAppsProvider.OpenPath("taskmgr.exe"); break;
                                case 2: StartMenuAppsProvider.OpenPath("ms-settings:taskbar"); break;
                            }
                        break;
                    case "taskManager":
                        Logger.Info("Dock: taskbar menu -> Task Manager");
                        StartMenuAppsProvider.OpenPath("taskmgr.exe");
                        break;
                    case "taskbarSettings":
                        Logger.Info("Dock: taskbar menu -> taskbar settings");
                        StartMenuAppsProvider.OpenPath("ms-settings:taskbar");
                        break;
                    case "desktop":
                        SendKeys(VK_LWIN, 0x44 /* D */);
                        break;
                    case "launchpad":
                        StartMenuService.ToggleTemplate(DeskSkin ? "DeskLauncher" : "Launchpad");
                        break;
                    case "trash":
                        StartMenuAppsProvider.OpenPath("shell:RecycleBinFolder");
                        break;
                    case "emptyTrash":
                        // Windows asks for confirmation itself.
                        SHEmptyRecycleBin(IntPtr.Zero, null, 0);
                        Refresh();
                        break;
                }
            }
            catch (Exception ex)
            {
                Logger.Error(ex, $"Dock action failed: {action}");
            }
        }

        /// <summary>
        /// Opens the hidden tray icons (apps running in the background) with the chevron of the Windows taskbar,
        /// which stays hidden: the flyout is a window of its own. No keyboard fallback (Win+B): that gives the
        /// taskbar the focus, and Windows then keeps it on screen until the flyout closes.
        /// </summary>
        public static void ShowHiddenTrayIcons()
        {
            ThreadPool.QueueUserWorkItem(_ =>
            {
                try
                {
                    if (!InvokeChevron(FindWindow("Shell_TrayWnd", null)))
                        Logger.Warn("Dock: the hidden tray icons button was not found.");
                }
                catch (Exception ex)
                {
                    Logger.Error(ex, "Dock: cannot open the hidden tray icons");
                }
            });
        }

        private static bool IsTaskbarWindow(IntPtr h)
        {
            var cls = new System.Text.StringBuilder(32);
            GetClassName(h, cls, 32);
            return cls.ToString() is "Shell_TrayWnd" or "Shell_SecondaryTrayWnd";
        }

        private static bool InvokeChevron(IntPtr tray)
        {
            if (tray == IntPtr.Zero)
                return false;
            // UI Automation skips hidden windows, so walking down from the hidden taskbar finds nothing. Its XAML host
            // answers by itself even while hidden, so start there and the taskbar never has to show.
            var host = IntPtr.Zero;
            EnumChildWindows(tray, (h, _) =>
            {
                var cls = new System.Text.StringBuilder(64);
                GetClassName(h, cls, 64);
                if (cls.ToString() != "Windows.UI.Composition.DesktopWindowContentBridge")
                    return true;
                host = h;
                return false;
            }, IntPtr.Zero);
            var root = System.Windows.Automation.AutomationElement.FromHandle(host != IntPtr.Zero ? host : tray);
            // The chevron is the first plain tray button (the emoji and input buttons come after it).
            var chevron = root.FindFirst(System.Windows.Automation.TreeScope.Descendants,
                new System.Windows.Automation.PropertyCondition(System.Windows.Automation.AutomationElement.ClassNameProperty, "SystemTray.NormalButton"));
            if (chevron?.GetCurrentPattern(System.Windows.Automation.InvokePattern.Pattern) is not System.Windows.Automation.InvokePattern invoke)
                return false;
            invoke.Invoke();
            return true;
        }

        /// <summary>The last window in front that is not ours: a click on the dock can move the focus to it.</summary>
        private static long lastAppInFront;

        private static void ActivateOrMinimize(long hwnd)
        {
            // WebView2 may take the focus on mouse down, so the app the user sees in front is no longer the
            // foreground window by the time the click arrives: count it as in front all the same.
            GetWindowThreadProcessId(GetForegroundWindow(), out var fgPid);
            bool inFront = DockWindowTracker.IsForeground(hwnd) || (fgPid == Environment.ProcessId && lastAppInFront == hwnd && !IsIconic(new IntPtr(hwnd)));
            if (inFront)
                DockWindowTracker.Minimize(hwnd);
            else
                DockWindowTracker.Activate(hwnd);
        }

        private static DockWindowTracker.RunningApp FindApp(string key)
        {
            if (key.StartsWith("app:"))
                return running.FirstOrDefault(a => a.Key.Equals(key[4..], StringComparison.OrdinalIgnoreCase));
            var pin = pins?.FirstOrDefault(p => ("pin:" + p.Key).Equals(key, StringComparison.OrdinalIgnoreCase));
            return pin == null ? null : running.FirstOrDefault(a => Matches(pin, a));
        }

        private static void Launch(string key)
        {
            // Without this the new app opened behind the others, and with the Windows taskbar hidden it looked as
            // if the click did nothing.
            DockWindowTracker.AllowNextAppToFront();
            var pin = pins?.FirstOrDefault(p => ("pin:" + p.Key).Equals(key, StringComparison.OrdinalIgnoreCase));
            if (pin != null)
            {
                Process.Start(new ProcessStartInfo(pin.LaunchPath) { UseShellExecute = true });
                return;
            }
            var app = FindApp(key);
            if (app?.Aumid != null)
                StartMenuAppsProvider.LaunchApp(app.Aumid);
            else if (app?.ExePath != null)
                Process.Start(new ProcessStartInfo(app.ExePath) { UseShellExecute = true });
        }

        private static void Pin(string key)
        {
            var app = FindApp(key);
            if (app == null || pins == null)
                return;
            if (pins.Any(p => Matches(p, app)))
                return;
            pins.Add(new PinEntry
            {
                Key = app.Aumid ?? app.ExePath,
                Name = app.Name,
                LaunchPath = app.Aumid != null ? "shell:AppsFolder\\" + app.Aumid : app.ExePath,
                Aumid = app.Aumid,
                Target = app.ExePath
            });
            SavePins(pins);
            Refresh();
        }

        private static void Unpin(string key)
        {
            if (pins == null)
                return;
            pins.RemoveAll(p => ("pin:" + p.Key).Equals(key, StringComparison.OrdinalIgnoreCase));
            SavePins(pins);
            Refresh();
        }

        private static bool IsTrashFull()
        {
            var info = new SHQUERYRBINFO { cbSize = Marshal.SizeOf<SHQUERYRBINFO>() };
            return SHQueryRecycleBin(null, ref info) == 0 && info.i64NumItems > 0;
        }

        private static void SendKeys(params byte[] keys)
        {
            // Tagged as our own input so the Start menu hook does not react to it.
            var marker = StartMenuHook.OwnInputMarker;
            foreach (var k in keys)
                keybd_event(k, 0, 0, marker);
            foreach (var k in keys.Reverse())
                keybd_event(k, 0, KEYEVENTF_KEYUP, marker);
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

        private const uint ABM_GETSTATE = 4, ABM_GETTASKBARPOS = 5, ABM_SETSTATE = 10;
        private const int ABS_AUTOHIDE = 1;
        private const int SW_HIDE = 0, SW_SHOWNA = 8;
        private const int SM_CXSCREEN = 0, SM_CYSCREEN = 1;
        private const byte VK_LWIN = 0x5B;
        private const uint KEYEVENTF_KEYUP = 0x0002;

        [StructLayout(LayoutKind.Sequential)]
        internal struct RECT
        {
            public int left, top, right, bottom;
        }

        [StructLayout(LayoutKind.Sequential)]
        internal struct APPBARDATA
        {
            public int cbSize;
            public IntPtr hWnd;
            public uint uCallbackMessage;
            public uint uEdge;
            public RECT rc;
            public IntPtr lParam;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct SYSTEM_POWER_STATUS
        {
            public byte ACLineStatus;
            public byte BatteryFlag;
            public byte BatteryLifePercent;
            public byte SystemStatusFlag;
            public int BatteryLifeTime;
            public int BatteryFullLifeTime;
        }

        [StructLayout(LayoutKind.Sequential, Pack = 4)]
        private struct SHQUERYRBINFO
        {
            public int cbSize;
            public long i64Size;
            public long i64NumItems;
        }

        [DllImport("shell32.dll", CharSet = CharSet.Unicode)] private static extern int SHQueryRecycleBin(string rootPath, ref SHQUERYRBINFO info);
        [DllImport("shell32.dll", CharSet = CharSet.Unicode)] private static extern int SHEmptyRecycleBin(IntPtr hwnd, string rootPath, uint flags);

        private static APPBARDATA NewAppBarData(IntPtr hwnd) => new() { cbSize = Marshal.SizeOf<APPBARDATA>(), hWnd = hwnd };

        [DllImport("shell32.dll")] internal static extern IntPtr SHAppBarMessage(uint msg, ref APPBARDATA data);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern IntPtr FindWindow(string cls, string name);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern IntPtr SendMessageTimeout(IntPtr hwnd, uint msg, IntPtr wParam, string lParam, uint flags, uint timeout, out IntPtr result);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string name);
        [DllImport("user32.dll")] private static extern bool ShowWindow(IntPtr hwnd, int cmd);
        [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr hwnd, out int processId);
        [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
        [DllImport("user32.dll")] private static extern bool IsIconic(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern IntPtr GetShellWindow();
        [DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetClassName(IntPtr hwnd, System.Text.StringBuilder sb, int max);
        private delegate bool EnumWindowsProc(IntPtr hwnd, IntPtr lParam);
        [DllImport("user32.dll")] private static extern bool EnumWindows(EnumWindowsProc proc, IntPtr lParam);
        [DllImport("user32.dll")] private static extern bool EnumChildWindows(IntPtr parent, EnumWindowsProc proc, IntPtr lParam);
        [DllImport("user32.dll")] private static extern bool IsZoomed(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int w, int h, uint flags);
        private const uint SWP_NOZORDER = 0x0004, SWP_NOACTIVATE = 0x0010, SWP_NOOWNERZORDER = 0x0200;
        [DllImport("user32.dll")] private static extern int GetSystemMetrics(int index);
        [DllImport("user32.dll")] private static extern uint GetDpiForSystem();
        [DllImport("user32.dll")] private static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
        [DllImport("kernel32.dll")] private static extern bool GetSystemPowerStatus(out SYSTEM_POWER_STATUS status);
        [DllImport("user32.dll")] private static extern bool SystemParametersInfo(uint action, uint param, ref RECT rect, uint flags);
        private const uint SPI_GETWORKAREA = 0x0030, SPI_SETWORKAREA = 0x002F, SPIF_SENDCHANGE = 0x0002;

        #endregion
    }
}
