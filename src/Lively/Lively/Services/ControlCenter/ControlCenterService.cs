using Lively.Models;
using Lively.Services.StartMenu;
using Lively.Services.Tahoe;
using System;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using Windows.Devices.Radios;

namespace Lively.Services.ControlCenter
{
    /// <summary>
    /// "Centro de control" mod: Velvet Desktop's own Quick Settings in place of the Windows one. Win+A, the quick
    /// settings button of the Windows taskbar and the one of the Taskbar Styler open it. The page
    /// (assets/control_center) draws every theme; the shared glass panel window hosts it over a live capture of
    /// what is behind, like the macOS Control Center.
    /// </summary>
    public static class ControlCenterService
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        public const string ModId = "wallpaperly.mod.controlcenter";

        private static readonly object syncLock = new();
        private static volatile bool enabled;
        private static string theme = "Liquid Glass";
        private static ControlCenterHook hook;
        private static Timer probeTimer;
        private static Views.StartMenuWindow window;
        private static TahoeSystem.State last;

        public static bool IsEnabled => enabled;

        public static void Apply(DesktopModModel mod)
        {
            lock (syncLock)
            {
                theme = string.IsNullOrWhiteSpace(mod.SelectedTheme) ? "Liquid Glass" : mod.SelectedTheme;
                if (mod.IsEnabled)
                    Enable();
                else
                    Disable();
            }
            OnUi(() => { if (window?.IsOpen == true) window.HideMenu(); });
        }

        private static void Enable()
        {
            if (enabled)
                return;
            enabled = true;
            hook = new ControlCenterHook();
            hook.Triggered += anchor => Toggle(anchor);
            hook.Start();
            // The quick settings button moves with the taskbar; a hidden taskbar (Taskbar Styler) has none.
            probeTimer = new Timer(_ =>
            {
                var tray = FindWindow("Shell_TrayWnd", null);
                bool shown = tray != IntPtr.Zero && IsWindowVisible(tray);
                var l = shown ? TaskbarLayoutProbe.Probe() : null;
                // UI Automation can stop answering for the taskbar for a while: keep the last known button then.
                if (hook != null && (!shown || l?.QuickSettings.IsEmpty == false))
                    hook.Button = l?.QuickSettings ?? default;
            }, null, 0, 3000);
            Logger.Info("Control Center mod enabled.");
        }

        private static void Disable()
        {
            if (!enabled)
                return;
            enabled = false;
            probeTimer?.Dispose();
            probeTimer = null;
            hook?.Dispose();
            hook = null;
            Logger.Info("Control Center mod disabled.");
        }

        public static void Toggle() => Toggle(null);

        /// <param name="anchorPx">What was clicked (physical pixels): the panel opens from there, on the taskbar's
        /// edge. Null (Win+A): from the quick settings button of the taskbar.</param>
        public static void Toggle(TaskbarLayoutProbe.PixelRect? anchorPx)
        {
            if (!enabled)
                return;
            var anchor = anchorPx is { IsEmpty: false } a ? a : hook?.Button ?? default;
            OnUi(async () =>
            {
                window ??= CreateWindow();
                if (window.IsOpen)
                {
                    window.HideMenu("toggle");
                    return;
                }
                // The click on the button first deactivated (closed) the panel: don't reopen it.
                if ((DateTime.Now - window.LastHidden).TotalMilliseconds < 250)
                    return;

                await window.EnsureInitializedAsync();
                var (bounds, edge, align) = Place(anchor, theme.Contains("Lateral", StringComparison.OrdinalIgnoreCase));
                window.ShowOverCapture(bounds);
                window.PostState("show", new { theme, edge, align, cc = last, battery = Battery() });
                last = await TahoeSystem.ReadAsync();
                window?.PostState("render", new { cc = last, battery = Battery() });
            });
        }

        /// <summary>
        /// Window bounds (DIP) on the taskbar's edge, next to the anchor. The edge is the side the work area gives
        /// up (Windows taskbar or Taskbar Styler), else the screen side nearest the anchor, else the bottom.
        /// align: where the panel sits along that edge inside the window ("start", "center" or "end").
        /// </summary>
        private static (Rect bounds, string edge, string align) Place(TaskbarLayoutProbe.PixelRect anchor, bool side)
        {
            var work = SystemParameters.WorkArea;
            var screen = new Rect(0, 0, SystemParameters.PrimaryScreenWidth, SystemParameters.PrimaryScreenHeight);
            double dpi = window != null ? System.Windows.Media.VisualTreeHelper.GetDpi(window).DpiScaleX : 1.0;
            double ax = anchor.IsEmpty ? work.Right : (anchor.Left + anchor.Width / 2.0) / dpi;
            double ay = anchor.IsEmpty ? work.Bottom : (anchor.Top + anchor.Height / 2.0) / dpi;

            string edge = work.Left > screen.Left + 1 ? "left" : work.Right < screen.Right - 1 ? "right"
                : work.Top > screen.Top + 1 ? "top" : work.Bottom < screen.Bottom - 1 ? "bottom" : null;
            if (edge == null && !anchor.IsEmpty)
            {
                // Auto-hidden taskbar: the nearest screen side to what was clicked.
                double l = ax - screen.Left, r = screen.Right - ax, t = ay - screen.Top, b = screen.Bottom - ay;
                double min = Math.Min(Math.Min(l, r), Math.Min(t, b));
                edge = min == l ? "left" : min == r ? "right" : min == t ? "top" : "bottom";
            }
            edge ??= "bottom";

            // Room around the panel for its shadow and opening animation; the page leaves it transparent.
            double w = 400, h = Math.Min(620, work.Height);
            if (side)
            {
                // Full-length panel along the taskbar's side (a full-height column for top / bottom taskbars).
                h = work.Height;
                w = 420;
            }
            double x, y;
            string align;
            if (edge is "left" or "right")
            {
                x = edge == "left" ? work.Left : work.Right - w;
                // Grow away from the click: up when it is in the lower half, down otherwise.
                bool lower = ay > work.Top + work.Height / 2;
                y = side ? work.Top : lower ? ay + 40 - h : ay - 40;
                align = side ? "center" : lower ? "end" : "start";
            }
            else
            {
                x = side ? (ax > work.Left + work.Width / 2 ? work.Right - w : work.Left) : ax - w / 2;
                y = edge == "top" ? work.Top : work.Bottom - h;
                align = "center";
            }
            x = Math.Clamp(x, work.Left, work.Right - w);
            y = Math.Clamp(y, work.Top, work.Bottom - h);
            return (new Rect(x, y, w, h), edge, align);
        }

        private static Views.StartMenuWindow CreateWindow()
        {
            var w = new Views.StartMenuWindow("control_center", "Velvet Desktop Control Center");
            w.MessageReceived += OnMessage;
            w.Park();
            return w;
        }

        private static async void OnMessage(string action, Newtonsoft.Json.Linq.JObject msg)
        {
            try
            {
                switch (action)
                {
                    case "open":
                        var target = (string)msg["target"];
                        window?.HideMenu("action");
                        // Let the panel leave the screen first: a screen snip would freeze it into the shot.
                        await Task.Delay(target.StartsWith("ms-screenclip", StringComparison.OrdinalIgnoreCase) ? 250 : 0);
                        StartMenuAppsProvider.OpenPath(target);
                        break;
                    case "cc":
                        var op = (string)msg["op"];
                        int value = msg["value"]?.ToObject<int?>() ?? 50;
                        switch (op)
                        {
                            case "wifi": await TahoeSystem.ToggleRadioAsync(RadioKind.WiFi); break;
                            case "bluetooth": await TahoeSystem.ToggleRadioAsync(RadioKind.Bluetooth); break;
                            case "volume": TahoeSystem.Audio.Set(value); return;
                            case "brightness": TahoeSystem.SetBrightness(value); return;
                            case "playpause":
                            case "next":
                            case "prev":
                                await TahoeSystem.MediaAsync(op);
                                await Task.Delay(400);
                                break;
                        }
                        last = await TahoeSystem.ReadAsync();
                        OnUi(() => window?.PostState("render", new { cc = last, battery = Battery() }));
                        break;
                }
            }
            catch (Exception ex)
            {
                Logger.Error(ex, $"Control Center action failed: {action}");
            }
        }

        /// <summary>Battery percentage and charging state, or null on desktops.</summary>
        private static object Battery()
        {
            GetSystemPowerStatus(out var power);
            if (power.BatteryFlag == 128 || power.BatteryFlag == 255)
                return null;
            return new { percent = Math.Min(100, (int)power.BatteryLifePercent), charging = power.ACLineStatus == 1 };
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

        [StructLayout(LayoutKind.Sequential)]
        private struct SYSTEM_POWER_STATUS
        {
            public byte ACLineStatus, BatteryFlag, BatteryLifePercent, SystemStatusFlag;
            public int BatteryLifeTime, BatteryFullLifeTime;
        }

        [DllImport("kernel32.dll")] private static extern bool GetSystemPowerStatus(out SYSTEM_POWER_STATUS status);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern IntPtr FindWindow(string cls, string name);
        [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hwnd);
    }
}
