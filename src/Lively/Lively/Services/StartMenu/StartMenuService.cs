using Lively.Models;
using Lively.Views;
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows;

namespace Lively.Services.StartMenu
{
    /// <summary>
    /// Velvet Desktop's own Start menu ("Buscador de Apps &amp; MenÃº de Inicio" mod). While the mod is on, the Windows key
    /// and the taskbar Start button open this menu instead of the system one; turning the mod off gives them back.
    /// </summary>
    public static class StartMenuService
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        // Lets other processes (and the command line) open the menu: SetEvent on this name toggles it.
        public const string ToggleEventName = @"Local\VelvetDesktopStartMenuToggle";

        private static readonly object syncLock = new();
        private static StartMenuHook hook;
        private static Timer probeTimer;
        private static EventWaitHandle toggleEvent;
        private static Thread toggleThread;
        private static volatile bool enabled;
        private static StartMenuWindow window;
        private static TaskbarLayoutProbe.Layout layout;

        private static string theme = "LiquidGlass2";
        private static bool compact;
        private static bool hideRecommended = true;

        public static bool IsEnabled => enabled;

        // macOS Tahoe mod: Windows key -> Launchpad, Alt+Space -> Spotlight, light/dark from the mod.
        private static bool tahoeMode;
        // Velvet Desktop: our launcher (DeskLauncher) and real app icons instead of Launchpad / MacTahoe.
        private static bool deskMode;
        private static string deskVariant;
        private static bool tahoeDark;
        private static string requestedTemplate;
        private static string currentTemplate = "LiquidGlass2";

        public static void ApplyTahoe(bool on, bool dark, bool desk = false, string variant = null)
        {
            lock (syncLock)
            {
                tahoeMode = on;
                tahoeDark = dark;
                deskMode = desk;
                deskVariant = variant;
                if (on)
                    Enable();
            }
            OnUi(() =>
            {
                if (window?.IsOpen == true)
                    window.HideMenu();
                window?.SetSpotlightHotkey(on);
            });
        }

        /// <summary>Opens (or closes) the menu with a given template: "Launchpad", "Spotlight"...</summary>
        public static void ToggleTemplate(string template)
        {
            requestedTemplate = template;
            Toggle();
        }

        public static void Apply(DesktopModModel mod)
        {
            lock (syncLock)
            {
                theme = Lively.Common.Services.StartMenuThemeNames.Template(mod.SelectedTheme);
                compact = mod.IsCompactMode == true;
                hideRecommended = mod.HideRecommended == true;

                if (mod.IsEnabled)
                    Enable();
                else
                    Disable();
            }

            OnUi(() =>
            {
                if (window?.IsOpen == true)
                    window.HideMenu();
            });
        }

        private static void Enable()
        {
            if (enabled)
                return;
            enabled = true;

            ThreadPool.QueueUserWorkItem(_ => StartMenuAppsProvider.RefreshApps());
            _ = UserAccount.LoadAsync();

            hook = new StartMenuHook();
            hook.Triggered += Toggle;
            hook.Start();

            // The Start button moves with the taskbar (alignment, edge, DPI): keep its position fresh.
            probeTimer = new Timer(_ =>
            {
                var l = TaskbarLayoutProbe.Probe();
                // UI Automation can stop answering for the taskbar (e.g. while a shell flyout is open):
                // keep the last known Start button instead of forgetting it.
                if (l != null && !l.StartButton.IsEmpty)
                {
                    if (layout == null || !layout.StartButton.Equals(l.StartButton))
                        Logger.Info($"Start button at ({l.StartButton.Left},{l.StartButton.Top})-({l.StartButton.Right},{l.StartButton.Bottom}).");
                    layout = l;
                    if (hook != null)
                        hook.StartButton = l.StartButton;
                }
            }, null, 0, 3000);

            toggleEvent = new EventWaitHandle(false, EventResetMode.AutoReset, ToggleEventName);
            toggleThread = new Thread(() =>
            {
                while (enabled)
                {
                    if (toggleEvent.WaitOne(500) && enabled)
                        Toggle();
                }
            })
            { IsBackground = true, Name = "StartMenuToggle" };
            toggleThread.Start();

            OnUi(() =>
            {
                window ??= CreateWindow();
                _ = window.EnsureInitializedAsync();
            });
            Logger.Info("Velvet Desktop Start menu enabled.");
        }

        private static void Disable()
        {
            if (!enabled)
                return;
            enabled = false;

            hook?.Stop();
            hook = null;
            probeTimer?.Dispose();
            probeTimer = null;
            toggleThread?.Join(1000);
            toggleThread = null;
            toggleEvent?.Dispose();
            toggleEvent = null;
            Logger.Info("Velvet Desktop Start menu disabled, Windows Start menu restored.");
        }

        public static void Stop()
        {
            lock (syncLock)
                Disable();
        }

        /// <summary>
        /// Start button of the Velvet Desktop dock (physical pixels), used instead of the hidden Windows one.
        /// Set by the dock when it opens the menu; cleared when the dock is turned off.
        /// </summary>
        public static TaskbarLayoutProbe.PixelRect? DockAnchor { get; set; }

        public static void Toggle(TaskbarLayoutProbe.PixelRect? anchor)
        {
            if (anchor.HasValue && !anchor.Value.IsEmpty)
                DockAnchor = anchor;
            Toggle();
        }

        public static void Toggle()
        {
            if (!enabled)
                return;

            // Tahoe: the Windows key opens Launchpad; Spotlight comes from Alt+Space or the menu bar.
            var template = requestedTemplate ?? (tahoeMode ? (deskMode ? "DeskLauncher" : "Launchpad") : theme);
            requestedTemplate = null;

            OnUi(async () =>
            {
                window ??= CreateWindow();
                if (window.IsOpen)
                {
                    bool same = template.Equals(currentTemplate, StringComparison.OrdinalIgnoreCase);
                    window.HideMenu("toggle");
                    if (same)
                        return;
                }
                // Clicking the Start button while open first deactivates (hides) the menu: don't reopen it.
                else if ((DateTime.Now - window.LastHidden).TotalMilliseconds < 250)
                    return;

                currentTemplate = template;
                await window.EnsureInitializedAsync();
                var bounds = ComputeBounds();
                // Every design is made of the Control Center's lens glass, over a capture of what is behind.
                if (tahoeMode || !currentTemplate.Equals("Launchpad", StringComparison.OrdinalIgnoreCase))
                {
                    // Spotlight grows with its results: capture enough of the screen for its tallest size.
                    window.ShowOverCapture(bounds, 700);
                }
                else
                {
                    // The look (backdrop, rounded clip) is set while still parked, at the final size: set after
                    // showing, the first frames showed the old shape and backdrop.
                    window.Width = bounds.Width;
                    window.Height = bounds.Height;
                    window.ApplyLook(IsLargeRadius(currentTemplate), currentTemplate.Equals("Spotlight", StringComparison.OrdinalIgnoreCase) ? 24 : 26,
                        fullScreen: currentTemplate.Equals("Launchpad", StringComparison.OrdinalIgnoreCase));
                    window.ShowAt(bounds);
                }
                window.PostState("show", BuildState());

                if (StartMenuAppsProvider.IsStale)
                {
                    ThreadPool.QueueUserWorkItem(_ =>
                    {
                        StartMenuAppsProvider.RefreshApps();
                        OnUi(() =>
                        {
                            if (window.IsOpen)
                                window.PostState("render", BuildState());
                        });
                    });
                }
            });
        }

        private static StartMenuWindow CreateWindow()
        {
            var w = new StartMenuWindow();
            w.MessageReceived += OnMessage;
            w.SpotlightHotkeyPressed += () => ToggleTemplate("Spotlight");
            // Create the native window and the web page now, parked off screen, so the first open is instant.
            w.Park();
            return w;
        }

        private static bool IsLargeRadius(string t) =>
            t.Equals("LiquidGlass2", StringComparison.OrdinalIgnoreCase) || t.Equals("OnlySearch", StringComparison.OrdinalIgnoreCase) ||
            t.Equals("Column", StringComparison.OrdinalIgnoreCase) || t.Equals("Mosaic", StringComparison.OrdinalIgnoreCase) ||
            t.Equals("Spotlight", StringComparison.OrdinalIgnoreCase);

        private static object BuildState()
        {
            var apps = StartMenuAppsProvider.Apps;
            var byId = apps.ToDictionary(a => a.Id, StringComparer.OrdinalIgnoreCase);
            var pinned = StartMenuAppsProvider.LoadPins()
                .Select(id => byId.TryGetValue(id, out var a) ? a : null)
                .Where(a => a != null)
                .ToList();

            // In Tahoe mode every app also gets its MacTahoe icon (when the theme has one).
            object Themed(StartMenuAppsProvider.AppEntry a) => tahoeMode && !deskMode
                ? new { a.Id, a.Name, a.Icon, ThemeIcon = Tahoe.TahoeIcons.Resolve(a.Name, a.Id) }
                : a;

            return new
            {
                theme = currentTemplate,
                dark = tahoeMode && tahoeDark,
                tahoe = tahoeMode && !deskMode,
                desk = deskMode,
                variant = deskVariant,
                compact,
                hideRecommended,
                user = UserAccount.Name,
                avatar = UserAccount.Avatar,
                apps = apps.Select(Themed).ToList(),
                pinned = pinned.Select(Themed).ToList(),
                recent = hideRecommended ? new List<StartMenuAppsProvider.RecentEntry>() : StartMenuAppsProvider.GetRecent(compact ? 4 : 6)
            };
        }

        /// <summary>Size from the template, placed next to the Start button on whichever edge the taskbar is.</summary>
        private static Rect ComputeBounds()
        {
            var work = CurrentWorkArea();
            switch (currentTemplate.ToLowerInvariant())
            {
                // Launchpad covers the whole work area; Spotlight floats in the upper third, centred.
                case "launchpad":
                    return new Rect(work.Left, work.Top, work.Width, work.Height);
                case "spotlight":
                    double sw = Math.Min(680, work.Width - 40);
                    return new Rect(work.Left + (work.Width - sw) / 2, work.Top + work.Height * 0.16, sw, 460);
                // Our launcher: centred above the dock.
                case "desklauncher":
                    double lw = Math.Min(720, work.Width - 24), lh = Math.Min(600, work.Height - 24);
                    return new Rect(work.Left + (work.Width - lw) / 2, work.Bottom - lh - 14, lw, lh);
            }

            double w, h;
            switch (currentTemplate.ToLowerInvariant())
            {
                case "sidebyside": w = compact ? 760 : 880; h = compact ? 560 : 660; break;
                case "onlysearch": w = compact ? 540 : 620; h = compact ? 300 : 340; break;
                case "column": w = compact ? 360 : 400; h = compact ? 580 : 680; break;
                case "mosaic": w = compact ? 640 : 760; h = compact ? 520 : 600; break;
                default: w = compact ? 560 : 650; h = compact ? 560 : 660; break;
            }

            w = Math.Min(w, work.Width - 24);
            h = Math.Min(h, work.Height - 24);

            double dpi = window != null ? System.Windows.Media.VisualTreeHelper.GetDpi(window).DpiScaleX : 1.0;
            var start = DockAnchor ?? layout?.StartButton ?? default;
            double sx = start.IsEmpty ? work.Left + work.Width / 2 : (start.Left + start.Width / 2.0) / dpi;
            double sy = start.IsEmpty ? work.Bottom : (start.Top + start.Height / 2.0) / dpi;

            var screen = new Rect(0, 0, SystemParameters.PrimaryScreenWidth, SystemParameters.PrimaryScreenHeight);
            const double gap = 12;
            double x, y;
            if (work.Left > screen.Left + 1)          // taskbar on the left
            {
                x = work.Left + gap;
                y = sy - 60;
            }
            else if (work.Right < screen.Right - 1)   // right
            {
                x = work.Right - w - gap;
                y = sy - 60;
            }
            else if (work.Top > screen.Top + 1)       // top
            {
                x = sx - w / 2;
                y = work.Top + gap;
            }
            else                                       // bottom (default)
            {
                x = sx - w / 2;
                y = work.Bottom - h - gap;
            }

            x = Math.Clamp(x, work.Left + gap, work.Right - w - gap);
            y = Math.Clamp(y, work.Top + gap, work.Bottom - h - gap);
            return new Rect(x, y, w, h);
        }

        private static void OnMessage(string action, Newtonsoft.Json.Linq.JObject msg)
        {
            try
            {
                switch (action)
                {
                    case "launch":
                        StartMenuAppsProvider.LaunchApp((string)msg["id"]);
                        window.HideMenu();
                        break;
                    case "open":
                        StartMenuAppsProvider.OpenPath((string)msg["path"]);
                        window.HideMenu();
                        break;
                    case "pin":
                    case "unpin":
                        var id = (string)msg["id"];
                        var pins = StartMenuAppsProvider.LoadPins();
                        pins.RemoveAll(p => p.Equals(id, StringComparison.OrdinalIgnoreCase));
                        if (action == "pin")
                            pins.Add(id);
                        StartMenuAppsProvider.SavePins(pins);
                        break;
                    case "settings":
                        StartMenuAppsProvider.OpenPath("ms-settings:");
                        window.HideMenu();
                        break;
                    case "user":
                        StartMenuAppsProvider.OpenPath(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile));
                        window.HideMenu();
                        break;
                    case "power":
                        window.HideMenu();
                        Power((string)msg["kind"]);
                        break;
                }
            }
            catch (Exception ex)
            {
                Logger.Error(ex, $"Start menu action failed: {action}");
            }
        }

        /// <summary>
        /// The live work area in DIP. WPF's SystemParameters.WorkArea is cached and only refreshed by the
        /// WM_SETTINGCHANGE broadcast, which the dock deliberately does not send when it sets the work area.
        /// </summary>
        private static Rect CurrentWorkArea()
        {
            var r = new WORKRECT();
            if (!SystemParametersInfo(0x0030 /* SPI_GETWORKAREA */, 0, ref r, 0))
                return SystemParameters.WorkArea;
            double dpi = window != null ? System.Windows.Media.VisualTreeHelper.GetDpi(window).DpiScaleX : 1.0;
            return new Rect(r.left / dpi, r.top / dpi, (r.right - r.left) / dpi, (r.bottom - r.top) / dpi);
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct WORKRECT { public int left, top, right, bottom; }

        [DllImport("user32.dll")]
        private static extern bool SystemParametersInfo(uint action, uint param, ref WORKRECT rect, uint flags);

        public static void Power(string kind)
        {
            switch (kind)
            {
                case "lock": LockWorkStation(); break;
                case "signout": ExitWindowsEx(0 /* EWX_LOGOFF */, 0); break;
                case "sleep": SetSuspendState(false, false, false); break;
                case "restart": RunShutdown("/r /t 0"); break;
                case "shutdown": RunShutdown("/s /t 0"); break;
            }
        }

        private static void RunShutdown(string args)
        {
            Process.Start(new ProcessStartInfo("shutdown.exe", args) { CreateNoWindow = true, UseShellExecute = false });
        }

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

        [DllImport("user32.dll")]
        private static extern bool LockWorkStation();

        [DllImport("user32.dll")]
        private static extern bool ExitWindowsEx(uint uFlags, uint dwReason);

        [DllImport("powrprof.dll")]
        private static extern bool SetSuspendState(bool hibernate, bool forceCritical, bool disableWakeEvent);
    }
}
