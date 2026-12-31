using Lively.Common.Helpers;
using Lively.Common.Helpers.Pinvoke;
using Lively.Services.Dock;
using Microsoft.Web.WebView2.Core;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;
using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;

namespace Lively.Views
{
    /// <summary>
    /// The Velvet Desktop dock: a topmost, never-activated strip along one screen edge, registered as an app bar.
    /// The window is deeper than the bar so pop-ups have room; its region is cut to the visible shapes,
    /// so everywhere else clicks fall through to the windows below.
    /// </summary>
    public partial class DockWindow : Window
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private readonly int PopupSpaceDip;
        private readonly string assetFolder;

        public event Action<string, JObject> MessageReceived;

        private IntPtr hwnd;
        private uint appBarMessage;
        private bool appBarRegistered;
        private DockService.RECT lastAppBarRect;
        private string edge = "bottom";
        private int thicknessPx;
        private int depthPx;
        private bool pageReady;
        private bool fullscreenHidden;
        // Latest message of each kind, sent again whenever the page (re)loads: style must not be lost behind app
        // updates, and a page reloaded after a crash needs everything again.
        private readonly Dictionary<string, string> last = new();
        private static readonly string[] Resent = { "style", "dockOptions", "apps", "tray", "wallpaper" };
        private readonly Queue<DateTime> pageFailures = new();

        /// <summary>The page cannot be brought back (WebView2 itself stopped, or it keeps crashing).</summary>
        public event Action Broken;
        private List<(double x, double y, double w, double h, double r)> shapes = new();

        /// <param name="folder">Page folder under assets (the dock, or the macOS menu bar).</param>
        /// <param name="popupSpaceDip">Room for pop-ups away from the edge while expanded.</param>
        public DockWindow(string folder = "dock", string title = "Velvet Desktop Dock", int popupSpaceDip = 380)
        {
            InitializeComponent();
            assetFolder = folder;
            PopupSpaceDip = popupSpaceDip;
            Title = title;
            // Liquid Glass refracts the wallpaper behind the window: tell the page where it lies.
            LocationChanged += (s, e) => PostWallpaper();
            Services.GlassWallpaper.Changed += OnWallpaperChanged;
            Closed += (s, e) => Services.GlassWallpaper.Changed -= OnWallpaperChanged;
        }

        private void OnWallpaperChanged() => Dispatcher.BeginInvoke(new Action(PostWallpaper));

        private void PostWallpaper()
        {
            if (hwnd == IntPtr.Zero)
                return;
            GetWindowRect(hwnd, out var wr);
            var info = Services.GlassWallpaper.For(wr.left / Dpi, wr.top / Dpi);
            Services.GlassWallpaper.MapMedia(DockWebView.CoreWebView2, ref mediaFolder);
            Post("wallpaper", info);
        }

        private string mediaFolder;

        protected override void OnSourceInitialized(EventArgs e)
        {
            base.OnSourceInitialized(e);
            hwnd = new WindowInteropHelper(this).Handle;

            if (HwndSource.FromHwnd(hwnd) is HwndSource source)
            {
                if (source.CompositionTarget is HwndTarget target)
                    target.BackgroundColor = Colors.Transparent;
                source.AddHook(WndProc);
            }

            var margins = new MARGINS { cxLeftWidth = -1, cxRightWidth = -1, cyTopHeight = -1, cyBottomHeight = -1 };
            DwmExtendFrameIntoClientArea(hwnd, ref margins);
            int dark = 1;
            DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, ref dark, sizeof(int));
            int noRound = DWMWCP_DONOTROUND;
            DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, ref noRound, sizeof(int));

            WindowUtil.SetWindowExStyle(hwnd, (long)(NativeMethods.WindowStyles.WS_EX_TOOLWINDOW | NativeMethods.WindowStyles.WS_EX_NOACTIVATE));
        }

        public async void Open(string dockEdge, int barThicknessPx)
        {
            edge = dockEdge;
            thicknessPx = barThicknessPx;
            Show();
            RegisterAppBar();

            try
            {
                var env = await Helpers.OverlayWebView.Environment;
                await DockWebView.EnsureCoreWebView2Async(env);
                DockWebView.DefaultBackgroundColor = System.Drawing.Color.Transparent;
                var core = DockWebView.CoreWebView2;
                core.Settings.AreDefaultContextMenusEnabled = false;
                core.Settings.IsStatusBarEnabled = false;
                core.Settings.IsZoomControlEnabled = false;
                core.SetVirtualHostNameToFolderMapping("dock.wallpaperly",
                    Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "assets", assetFolder), CoreWebView2HostResourceAccessKind.Allow);
                core.SetVirtualHostNameToFolderMapping("macos.wallpaperly",
                    Services.Tahoe.TahoeIcons.AssetsDir, CoreWebView2HostResourceAccessKind.Allow);
                Directory.CreateDirectory(Services.StartMenu.StartMenuAppsProvider.CacheDir);
                core.SetVirtualHostNameToFolderMapping("smcache.wallpaperly",
                    Services.StartMenu.StartMenuAppsProvider.CacheDir, CoreWebView2HostResourceAccessKind.Allow);
                core.WebMessageReceived += OnWebMessage;
                core.ProcessFailed += OnProcessFailed;
                core.Navigate("https://dock.wallpaperly/index.html");
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Dock: WebView2 failed to start");
            }
        }

        /// <summary>
        /// A dead or hung page still shows its last picture but takes no clicks: reload it, and give the taskbar
        /// back to Windows when that does not help.
        /// </summary>
        private void OnProcessFailed(object sender, CoreWebView2ProcessFailedEventArgs e)
        {
            Logger.Error($"Dock: WebView2 {e.ProcessFailedKind} ({e.Reason}).");
            if (e.ProcessFailedKind is CoreWebView2ProcessFailedKind.GpuProcessExited or CoreWebView2ProcessFailedKind.UtilityProcessExited)
                return; // WebView2 brings these back by itself
            var now = DateTime.UtcNow;
            pageFailures.Enqueue(now);
            while (pageFailures.Count > 0 && now - pageFailures.Peek() > TimeSpan.FromMinutes(5))
                pageFailures.Dequeue();
            if (e.ProcessFailedKind == CoreWebView2ProcessFailedKind.BrowserProcessExited || pageFailures.Count > 3)
            {
                Broken?.Invoke();
                return;
            }
            pageReady = false;
            try
            {
                DockWebView.CoreWebView2?.Reload();
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Dock: reload after a page failure failed");
                Broken?.Invoke();
            }
        }

        public void CloseDock()
        {
            liveTimer?.Dispose();
            liveSettingTimer?.Dispose();
            UnregisterAppBar();
            Close();
        }

        private List<Rect> glassRects = new();
        private System.Threading.Timer liveTimer, liveSettingTimer;
        private int liveBusy;
        private bool liveOn;

        /// <summary>
        /// "Cristal en vivo": over a moving wallpaper the glass shows it moving (reads of the wallpaper window, see
        /// LiveGlassFrames) instead of its still thumbnail. The window stays in screenshots and recordings.
        /// </summary>
        private void ApplyLiveGlass()
        {
            bool on = hwnd != IntPtr.Zero && glassRects.Count > 0 && !fullscreenHidden
                && GlassSettings.LiveGlass && Services.GlassWallpaper.NeedsCapture;
            if (on == liveOn)
                return;
            liveOn = on;
            liveTimer?.Dispose();
            liveTimer = on ? new System.Threading.Timer(_ => SendGlassFrames(), null, 0, Helpers.LiveGlassFrames.FrameMs) : null;
            if (!on)
                Post("frames", Array.Empty<object>());
        }

        private void SendGlassFrames()
        {
            if (System.Threading.Interlocked.Exchange(ref liveBusy, 1) == 1)
                return; // the previous frame is still on its way
            try
            {
                var rects = glassRects;
                double x = 0, y = 0, dpi = 1;
                Dispatcher.Invoke(() => { GetWindowRect(hwnd, out var wr); x = wr.left; y = wr.top; dpi = Dpi; });
                var items = Helpers.LiveGlassFrames.Capture(rects, x, y, dpi);
                Dispatcher.BeginInvoke(new Action(() =>
                {
                    if (liveOn)
                        Post("frames", items);
                    System.Threading.Interlocked.Exchange(ref liveBusy, 0);
                }));
                return;
            }
            catch (Exception ex)
            {
                Logger.Debug($"Dock: live glass frame failed: {ex.Message}");
            }
            System.Threading.Interlocked.Exchange(ref liveBusy, 0);
        }

        public void ApplyStyle(string style, int blur, string dockEdge)
        {
            if (hwnd == IntPtr.Zero)
                return;
            // No system backdrop: the dock is never activated, and inactive windows get its flat fallback colour
            // over the whole window. The accent blur works while inactive and follows the window region.
            int backdrop = DWMSBT_NONE;
            DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, ref backdrop, sizeof(int));
            // The accent blur also ignores the region and fills the whole window: only use it when the window is
            // exactly the visible bar (full-length glass styles, no pop-up open). Fitted islands use CSS glass.
            // Liquid and Tahoe styles draw their own glass over a wallpaper slice (liquidglass.js).
            blurStyle = style is "acrylic";
            // Tint (AABBGGRR) laid over the blur: the bare acrylic is too bright for white icons and text.
            // The blur slider makes the glass more or less frosted (less blur = more see-through).
            byte alpha = (byte)Math.Clamp(0x50 + blur * 1.2, 0x50, 0xD0);
            accentTint = style switch
            {
                "acrylic" => ((uint)alpha << 24) | 0x1C1C1C,
                "tahoe-light" => ((uint)(alpha * 3 / 4) << 24) | 0xF4F2F0,
                "tahoe-dark" => ((uint)(alpha * 3 / 4) << 24) | 0x262422,
                _ => ((uint)(alpha / 2) << 24) | 0x2A2A2A
            };
            UpdateAccent();
            if (thicknessPx > 0)
                PositionAppBar();
            Post("style", new { style, blur, edge = dockEdge, thickness = thicknessPx / Dpi,
                align = Services.Dock.DockService.Align, trayStart = Services.Dock.DockService.TrayAtStart });
        }

        public void SetFullscreenHidden(bool hidden)
        {
            if (fullscreenHidden == hidden)
                return;
            fullscreenHidden = hidden;
            // The accent blur ignores the region: an empty region alone left a blurred strip over full-screen apps.
            UpdateAccent();
            ApplyRegion();
        }

        public void Post(string action, object state)
        {
            var json = JsonConvert.SerializeObject(new { action, state });
            if (Array.IndexOf(Resent, action) >= 0)
                last[action] = json;
            if (pageReady && DockWebView.CoreWebView2 != null)
                DockWebView.CoreWebView2.PostWebMessageAsString(json);
        }

        private void OnWebMessage(object sender, CoreWebView2WebMessageReceivedEventArgs e)
        {
            try
            {
                var msg = JObject.Parse(e.TryGetWebMessageAsString());
                var action = (string)msg["action"];
                switch (action)
                {
                    case "ready":
                        pageReady = true;
                        foreach (var kind in Resent)
                        {
                            if (last.TryGetValue(kind, out var json))
                                DockWebView.CoreWebView2.PostWebMessageAsString(json);
                        }
                        PostWallpaper();
                        break;
                    case "shapes":
                        var list = new List<(double, double, double, double, double)>();
                        foreach (var s in (JArray)msg["shapes"])
                            list.Add(((double)s["x"], (double)s["y"], (double)s["w"], (double)s["h"], (double)s["r"]));
                        shapes = list;
                        ApplyRegion();
                        return;
                    case "glass_rects":
                        var glass = new List<Rect>();
                        foreach (var r in (JArray)msg["rects"])
                            glass.Add(new Rect((double)r["x"], (double)r["y"], (double)r["w"], (double)r["h"]));
                        glassRects = glass;
                        // Follow the switch and the wallpaper even when the glass does not move.
                        liveSettingTimer ??= new System.Threading.Timer(_ => Dispatcher.BeginInvoke(new Action(ApplyLiveGlass)), null, 2000, 2000);
                        ApplyLiveGlass();
                        return;
                    case "expand":
                        SetExpanded((bool)msg["on"]);
                        return;
                    case "js_error":
                        Logger.Error($"Dock page error: {msg["error"]}");
                        return;
                }
                MessageReceived?.Invoke(action, msg);
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Dock: bad web message");
            }
        }

        private double Dpi => VisualTreeHelper.GetDpi(this).DpiScaleX;

        /// <summary>Converts a rectangle from the page (DIP, relative to this window) to physical screen pixels.</summary>
        public Services.TaskbarLayoutProbe.PixelRect ToScreenPixels(double x, double y, double w, double h)
        {
            GetWindowRect(hwnd, out var wr);
            double dpi = Dpi;
            return new Services.TaskbarLayoutProbe.PixelRect(
                wr.left + (int)Math.Round(x * dpi), wr.top + (int)Math.Round(y * dpi),
                wr.left + (int)Math.Round((x + w) * dpi), wr.top + (int)Math.Round((y + h) * dpi));
        }

        private void ApplyRegion()
        {
            if (hwnd == IntPtr.Zero)
                return;
            var region = CreateRectRgn(0, 0, 0, 0);
            if (!fullscreenHidden)
            {
                double dpi = Dpi;
                foreach (var (x, y, w, h, r) in shapes)
                {
                    int rr = (int)Math.Round(r * 2 * dpi);
                    var part = CreateRoundRectRgn((int)Math.Floor(x * dpi), (int)Math.Floor(y * dpi),
                        (int)Math.Ceiling((x + w) * dpi) + 1, (int)Math.Ceiling((y + h) * dpi) + 1, rr, rr);
                    CombineRgn(region, region, part, RGN_OR);
                    DeleteObject(part);
                }
            }
            // The system owns the region after SetWindowRgn; do not delete it.
            SetWindowRgn(hwnd, region, true);
        }

        #region app bar

        private void RegisterAppBar()
        {
            appBarMessage = RegisterWindowMessage("VelvetDesktopDockAppBar");
            var abd = NewAppBarData();
            abd.uCallbackMessage = appBarMessage;
            appBarRegistered = SHAppBarMessage(ABM_NEW, ref abd) != IntPtr.Zero;
            PositionAppBar();
        }

        private void UnregisterAppBar()
        {
            if (!appBarRegistered)
                return;
            var abd = NewAppBarData();
            SHAppBarMessage(ABM_REMOVE, ref abd);
            appBarRegistered = false;
        }

        /// <summary>Reserves the bar's thickness on its edge, then sizes the window (bar + pop-up room) to match.</summary>
        private void PositionAppBar()
        {
            int sw = GetSystemMetrics(SM_CXSCREEN), sh = GetSystemMetrics(SM_CYSCREEN);
            // Full depth all the time unless the native blur is in use (it fills the whole window): the region already
            // limits the window to what is visible, and resizing on hover made Windows draw the old content at the
            // top of the taller window (a copy of the Dock mid-screen) for a few frames.
            depthPx = expanded || !blurStyle ? thicknessPx + (int)Math.Round(PopupSpaceDip * Dpi) : thicknessPx;

            var abd = NewAppBarData();
            abd.uEdge = edge switch { "left" => ABE_LEFT, "top" => ABE_TOP, "right" => ABE_RIGHT, _ => ABE_BOTTOM };
            abd.rc = edge switch
            {
                "left" => DockServiceRect(0, 0, thicknessPx, sh),
                "right" => DockServiceRect(sw - thicknessPx, 0, sw, sh),
                "top" => DockServiceRect(0, 0, sw, thicknessPx),
                _ => DockServiceRect(0, sh - thicknessPx, sw, sh)
            };

            if (appBarRegistered && !abd.rc.Equals(lastAppBarRect))
            {
                // No ABM_QUERYPOS: it would push us next to the space the hidden Windows taskbar still holds for a
                // moment after switching to auto-hide. The dock replaces that taskbar, so it takes the very edge.
                // Only when the rectangle really changes: re-sending it on every ABN_POSCHANGED makes the shell
                // recompute the work area (giving the hidden taskbar its strip back) in an endless loop.
                SHAppBarMessage(ABM_SETPOS, ref abd);
                lastAppBarRect = abd.rc;
                abd.rc = edge switch
                {
                    "left" => DockServiceRect(0, 0, thicknessPx, sh),
                    "right" => DockServiceRect(sw - thicknessPx, 0, sw, sh),
                    "top" => DockServiceRect(0, 0, sw, thicknessPx),
                    _ => DockServiceRect(0, sh - thicknessPx, sw, sh)
                };
            }

            var rc = abd.rc;
            int x, y, w, h;
            switch (edge)
            {
                case "left": x = rc.left; y = 0; w = depthPx; h = sh; break;
                case "right": x = rc.right - depthPx; y = 0; w = depthPx; h = sh; break;
                case "top": x = 0; y = rc.top; w = sw; h = depthPx; break;
                default: x = 0; y = rc.bottom - depthPx; w = sw; h = depthPx; break;
            }
            SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
        }

        private IntPtr WndProc(IntPtr hWnd, int msg, IntPtr wParam, IntPtr lParam, ref bool handled)
        {
            const int WM_MOUSEACTIVATE = 0x0021, MA_NOACTIVATE = 3;
            if (msg == WM_MOUSEACTIVATE)
            {
                handled = true;
                return (IntPtr)MA_NOACTIVATE;
            }
            if (appBarMessage != 0 && msg == appBarMessage && wParam.ToInt32() == ABN_POSCHANGED)
            {
                PositionAppBar();
                handled = true;
            }
            const int WM_DPICHANGED = 0x02E0, WM_DISPLAYCHANGE = 0x007E;
            if (msg is WM_DPICHANGED or WM_DISPLAYCHANGE)
                Dispatcher.BeginInvoke(PositionAppBar);
            return IntPtr.Zero;
        }

        private DockService.APPBARDATA NewAppBarData() => new() { cbSize = Marshal.SizeOf<DockService.APPBARDATA>(), hWnd = hwnd };

        private static DockService.RECT DockServiceRect(int l, int t, int r, int b) => new() { left = l, top = t, right = r, bottom = b };

        #endregion

        private bool blurStyle;
        private bool expanded;
        private uint accentTint = 0x80202020;

        private void UpdateAccent() =>
            SetAccent(blurStyle && !expanded && !fullscreenHidden ? ACCENT_ENABLE_ACRYLICBLURBEHIND : ACCENT_DISABLED, accentTint);

        /// <summary>Grows the window to make room for a pop-up, or shrinks it back to the bar.</summary>
        private void SetExpanded(bool value)
        {
            if (expanded == value)
                return;
            expanded = value;
            UpdateAccent();
            PositionAppBar();
        }

        private void SetAccent(int state, uint gradientAbgr)
        {
            var policy = new ACCENT_POLICY { AccentState = state, AccentFlags = 2, GradientColor = gradientAbgr };
            int size = Marshal.SizeOf(policy);
            var ptr = Marshal.AllocHGlobal(size);
            try
            {
                Marshal.StructureToPtr(policy, ptr, false);
                var data = new WINDOWCOMPOSITIONATTRIBDATA { Attribute = WCA_ACCENT_POLICY, Data = ptr, SizeOfData = size };
                SetWindowCompositionAttribute(hwnd, ref data);
            }
            finally
            {
                Marshal.FreeHGlobal(ptr);
            }
        }

        #region pinvoke

        private const int WCA_ACCENT_POLICY = 19, ACCENT_DISABLED = 0, ACCENT_ENABLE_ACRYLICBLURBEHIND = 4;

        [StructLayout(LayoutKind.Sequential)]
        private struct ACCENT_POLICY
        {
            public int AccentState;
            public int AccentFlags;
            public uint GradientColor;
            public int AnimationId;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct WINDOWCOMPOSITIONATTRIBDATA
        {
            public int Attribute;
            public IntPtr Data;
            public int SizeOfData;
        }

        [DllImport("user32.dll")] private static extern int SetWindowCompositionAttribute(IntPtr hwnd, ref WINDOWCOMPOSITIONATTRIBDATA data);

        private const uint ABM_NEW = 0, ABM_REMOVE = 1, ABM_QUERYPOS = 2, ABM_SETPOS = 3;
        private const uint ABE_LEFT = 0, ABE_TOP = 1, ABE_RIGHT = 2, ABE_BOTTOM = 3;
        private const int ABN_POSCHANGED = 1;
        private const int SM_CXSCREEN = 0, SM_CYSCREEN = 1;
        private static readonly IntPtr HWND_TOPMOST = new(-1);
        private const uint SWP_NOACTIVATE = 0x0010, SWP_NOSIZE = 0x0001, SWP_NOMOVE = 0x0002;
        private const int RGN_OR = 2;
        private const int DWMWA_USE_IMMERSIVE_DARK_MODE = 20, DWMWA_WINDOW_CORNER_PREFERENCE = 33, DWMWA_SYSTEMBACKDROP_TYPE = 38;
        private const int DWMWCP_DONOTROUND = 1, DWMSBT_NONE = 1, DWMSBT_TRANSIENTWINDOW = 3;

        [StructLayout(LayoutKind.Sequential)]
        private struct MARGINS
        {
            public int cxLeftWidth, cxRightWidth, cyTopHeight, cyBottomHeight;
        }

        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern uint RegisterWindowMessage(string name);
        [DllImport("shell32.dll")] private static extern IntPtr SHAppBarMessage(uint msg, ref DockService.APPBARDATA data);
        [DllImport("user32.dll")] private static extern int GetSystemMetrics(int index);
        [DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr hwnd, out DockService.RECT rect);
        [DllImport("user32.dll")] private static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int w, int h, uint flags);
        [DllImport("dwmapi.dll")] private static extern int DwmExtendFrameIntoClientArea(IntPtr hwnd, ref MARGINS margins);
        [DllImport("dwmapi.dll")] private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);
        [DllImport("gdi32.dll")] private static extern IntPtr CreateRectRgn(int l, int t, int r, int b);
        [DllImport("gdi32.dll")] private static extern IntPtr CreateRoundRectRgn(int l, int t, int r, int b, int w, int h);
        [DllImport("gdi32.dll")] private static extern int CombineRgn(IntPtr dest, IntPtr a, IntPtr b, int mode);
        [DllImport("gdi32.dll")] private static extern bool DeleteObject(IntPtr obj);
        [DllImport("user32.dll")] private static extern int SetWindowRgn(IntPtr hwnd, IntPtr rgn, bool redraw);

        #endregion
    }
}
