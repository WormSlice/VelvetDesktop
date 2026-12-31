using Lively.Common.Helpers;
using Lively.Common.Helpers.Pinvoke;
using Microsoft.Web.WebView2.Core;
using Newtonsoft.Json;
using System;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;

namespace Lively.Views
{
    /// <summary>
    /// Host window of the Velvet Desktop Start menu: a WebView2 page over a native DWM acrylic backdrop.
    /// </summary>
    public partial class StartMenuWindow : Window
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();

        public event Action<string, Newtonsoft.Json.Linq.JObject> MessageReceived;
        /// <summary>Alt+Space while the macOS Tahoe mod is on.</summary>
        public event Action SpotlightHotkeyPressed;
        /// <summary>The menu was closed (reason: "deactivated", "escape", "toggle", "action").</summary>
        public event Action<string> MenuClosed;

        private IntPtr previousForeground;

        private static bool IsOwnWindow(IntPtr h)
        {
            GetWindowThreadProcessIdOut(h, out var pid);
            return pid == Environment.ProcessId;
        }

        private const int SpotlightHotkeyId = 0x5450; // "TP"
        private bool hotkeyRegistered;
        private bool lastRoundedLarge;
        private int lastRadius;
        private bool lastFullScreen;

        public void SetSpotlightHotkey(bool on)
        {
            if (hwnd == IntPtr.Zero || on == hotkeyRegistered)
                return;
            if (on)
                hotkeyRegistered = RegisterHotKey(hwnd, SpotlightHotkeyId, MOD_ALT | MOD_NOREPEAT, 0x20 /* VK_SPACE */);
            else
            {
                UnregisterHotKey(hwnd, SpotlightHotkeyId);
                hotkeyRegistered = false;
            }
            if (on && !hotkeyRegistered)
                Logger.Warn("Start menu: Alt+Space is taken by another app, Spotlight hotkey not registered.");
        }

        private IntPtr WndProc(IntPtr h, int msg, IntPtr wParam, IntPtr lParam, ref bool handled)
        {
            const int WM_HOTKEY = 0x0312;
            if (msg == WM_HOTKEY && wParam.ToInt32() == SpotlightHotkeyId)
            {
                handled = true;
                SpotlightHotkeyPressed?.Invoke();
            }
            return IntPtr.Zero;
        }
        public DateTime LastHidden { get; private set; } = DateTime.MinValue;

        private IntPtr hwnd;
        private Task initTask;
        private string pendingShow;
        private bool pageReady;

        private readonly string assetFolder;

        /// <param name="folder">Page folder under assets: the Start menu, or the macOS Tahoe glass panels.</param>
        public StartMenuWindow(string folder = "start_menu", string title = "Velvet Desktop Start")
        {
            InitializeComponent();
            assetFolder = folder;
            Title = title;
            Deactivated += (s, e) => HideMenu("deactivated");
        }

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

            // Keep it out of Alt+Tab.
            WindowUtil.SetWindowExStyle(hwnd, (long)NativeMethods.WindowStyles.WS_EX_TOOLWINDOW);
        }

        public Task EnsureInitializedAsync()
        {
            return initTask ??= InitializeWebViewAsync();
        }

        private async Task InitializeWebViewAsync()
        {
            var env = await Helpers.OverlayWebView.Environment;
            await MenuWebView.EnsureCoreWebView2Async(env);

            MenuWebView.DefaultBackgroundColor = System.Drawing.Color.Transparent;
            var core = MenuWebView.CoreWebView2;
            core.Settings.AreDefaultContextMenusEnabled = false;
            core.Settings.AreDevToolsEnabled = true;
            core.Settings.IsStatusBarEnabled = false;
            core.Settings.IsZoomControlEnabled = false;

            var assets = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "assets", assetFolder);
            Directory.CreateDirectory(Services.StartMenu.StartMenuAppsProvider.CacheDir);
            core.SetVirtualHostNameToFolderMapping("startmenu.wallpaperly", assets, CoreWebView2HostResourceAccessKind.Allow);
            core.SetVirtualHostNameToFolderMapping("smcache.wallpaperly", Services.StartMenu.StartMenuAppsProvider.CacheDir, CoreWebView2HostResourceAccessKind.Allow);
            core.SetVirtualHostNameToFolderMapping("macos.wallpaperly", Services.Tahoe.TahoeIcons.AssetsDir, CoreWebView2HostResourceAccessKind.Allow);

            core.WebMessageReceived += (s, e) =>
            {
                try
                {
                    var msg = Newtonsoft.Json.Linq.JObject.Parse(e.TryGetWebMessageAsString());
                    var action = (string)msg["action"];
                    if (action == "ready")
                    {
                        pageReady = true;
                        if (pendingShow != null)
                        {
                            core.PostWebMessageAsString(pendingShow);
                            pendingShow = null;
                        }
                        return;
                    }
                    if (action == "hide")
                    {
                        HideMenu("escape");
                        return;
                    }
                    if (action == "height")
                    {
                        // Spotlight grows when results appear and shrinks back to the search field.
                        double h = Math.Clamp((double)msg["h"], 60, 700);
                        if (pendingBounds is Rect pb)
                            pendingBounds = new Rect(pb.X, pb.Y, pb.Width, h); // not shown yet: show at the right size
                        else if (IsOpen && Math.Abs(Height - h) > 1)
                        {
                            Height = h;
                            if (behind == null)
                                ApplyLook(lastRoundedLarge, lastRadius, lastFullScreen);
                        }
                        return;
                    }
                    if (action == "live")
                    {
                        SetLive((bool)msg["on"]);
                        return;
                    }
                    if (action == "presented")
                    {
                        Present();
                        return;
                    }
                    if (action == "js_error")
                    {
                        Logger.Error($"Start menu page error: {msg["error"]}");
                        return;
                    }
                    MessageReceived?.Invoke(action, msg);
                }
                catch (Exception ex)
                {
                    Logger.Error(ex, "Start menu: bad web message");
                }
            };

            core.NavigationCompleted += (s, e) => Logger.Info($"Start menu page loaded: success={e.IsSuccess} status={e.WebErrorStatus}");
            core.Navigate("https://startmenu.wallpaperly/index.html");
        }

        /// <summary>Applies the backdrop and corner style of a template.</summary>
        public void ApplyLook(bool roundedLarge, int largeRadiusDip, bool fullScreen = false)
        {
            if (hwnd == IntPtr.Zero)
                return;
            lastRoundedLarge = roundedLarge;
            lastRadius = largeRadiusDip;
            lastFullScreen = fullScreen;

            int backdrop = DWMSBT_TRANSIENTWINDOW; // acrylic
            DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, ref backdrop, sizeof(int));
            // No system outline: Windows 11 draws a thin dark border around the window, seen as a dark edge on the panels.
            int noBorder = unchecked((int)0xFFFFFFFE); // DWMWA_COLOR_NONE
            DwmSetWindowAttribute(hwnd, 34 /* DWMWA_BORDER_COLOR */, ref noBorder, sizeof(int));

            if (fullScreen)
            {
                // Launchpad: edge to edge, no rounding.
                SetWindowRgn(hwnd, IntPtr.Zero, true);
                int none = DWMWCP_DONOTROUND;
                DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, ref none, sizeof(int));
            }
            else if (roundedLarge)
            {
                // Liquid glass sheets use a bigger radius than DWM offers: clip the window to it.
                int none = DWMWCP_DONOTROUND;
                DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, ref none, sizeof(int));
                var dpi = VisualTreeHelper.GetDpi(this);
                // Width/Height, not ActualWidth: layout has not run yet right after ShowAt resized the window.
                int w = (int)Math.Round(Width * dpi.DpiScaleX), h = (int)Math.Round(Height * dpi.DpiScaleY);
                int r = (int)Math.Round(largeRadiusDip * 2 * dpi.DpiScaleX);
                SetWindowRgn(hwnd, CreateRoundRectRgn(0, 0, w + 1, h + 1, r, r), true);
            }
            else
            {
                SetWindowRgn(hwnd, IntPtr.Zero, true);
                int round = DWMWCP_ROUND;
                DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, ref round, sizeof(int));
            }
        }

        private object behind;
        private int captureCount;

        /// <summary>
        /// Shows the window over a capture of what is behind it. The page paints that capture and blurs it itself
        /// (CSS backdrop-filter), so corners are anti-aliased and the glass does not fall back to a flat grey
        /// rectangle when the window loses activation, as the DWM backdrop does.
        /// </summary>
        public void ShowOverCapture(Rect boundsDip, double captureHeightDip = 0)
        {
            // "Cristal en vivo" on: out of screen captures, so live frames of what is behind it can be taken while it
            // is open (see SetLive); the panel is then missing from screenshots and recordings. Off: it stays
            // visible to them and the glass uses the still capture taken here.
            bool live = Lively.Common.Helpers.GlassSettings.LiveGlass;
            if (live != excludedFromCapture)
            {
                excludedFromCapture = SetWindowDisplayAffinity(hwnd, live ? WDA_EXCLUDEFROMCAPTURE : WDA_NONE) ? live : excludedFromCapture;
                if (live && !excludedFromCapture)
                    Logger.Warn($"Start menu: cannot leave screen captures (error {Marshal.GetLastWin32Error()}), no live glass.");
            }
            double dpi = VisualTreeHelper.GetDpi(this).DpiScaleX;
            double hDip = Math.Max(boundsDip.Height, captureHeightDip);
            int x = (int)Math.Round(boundsDip.Left * dpi), y = (int)Math.Round(boundsDip.Top * dpi);
            int w = (int)Math.Round(boundsDip.Width * dpi);
            int h = Math.Min((int)Math.Round(hDip * dpi), (int)Math.Round(SystemParameters.PrimaryScreenHeight * dpi) - y);
            // Two alternating files: the page may still be showing the previous one.
            var name = $"behind_{captureCount++ % 2}.jpg";
            try
            {
                // The window is parked off screen here, so it is not in the capture.
                using var bmp = Helpers.CaptureScreen.CopyScreen(x, y, w, h);
                bmp.Save(Path.Combine(Services.StartMenu.StartMenuAppsProvider.CacheDir, name), System.Drawing.Imaging.ImageFormat.Jpeg);
                // Average brightness (coarse grid): over light content the page switches to dark text, like macOS.
                double sum = 0;
                int n = 0;
                for (int sy = 0; sy < bmp.Height; sy += Math.Max(1, bmp.Height / 24))
                    for (int sx = 0; sx < bmp.Width; sx += Math.Max(1, bmp.Width / 16), n++)
                    {
                        var c = bmp.GetPixel(sx, sy);
                        sum += (0.2126 * c.R + 0.7152 * c.G + 0.0722 * c.B) / 255;
                    }
                behind = new { url = $"https://smcache.wallpaperly/{name}?n={captureCount}", w = w / dpi, h = h / dpi, light = n > 0 && sum / n > 0.62 };
            }
            catch (Exception ex)
            {
                Logger.Warn($"Start menu: screen capture failed: {ex.Message}");
                behind = null;
            }

            // Stay parked until the page has the capture loaded and its content laid out ("presented"): showing
            // right away flashed the previous content and capture, then the opening animation restarted.
            pendingBounds = boundsDip;
            presentTimer ??= new System.Windows.Threading.DispatcherTimer(TimeSpan.FromMilliseconds(450), System.Windows.Threading.DispatcherPriority.Normal, (s, e) => Present(), Dispatcher);
            presentTimer.Stop();
            presentTimer.Start();
        }

        private bool excludedFromCapture;
        private System.Threading.Timer liveTimer;
        private int liveBusy;

        /// <summary>
        /// Streams what is behind the open window to the page (~20 fps) so its glass shows a playing video, a
        /// scrolling page... instead of the still capture taken when it opened.
        /// </summary>
        private void SetLive(bool on)
        {
            liveTimer?.Dispose();
            liveTimer = null;
            if (!on || !excludedFromCapture || !IsOpen)
                return;
            Interlocked.Exchange(ref liveBusy, 0);
            liveTimer = new System.Threading.Timer(_ => SendLiveFrame(), null, 0, 33);
        }

        private void SendLiveFrame()
        {
            if (Interlocked.Exchange(ref liveBusy, 1) == 1)
                return; // the previous frame is still on its way
            try
            {
                if (!IsOpen || !GetWindowRect(hwnd, out var r) || r.right - r.left < 2 || r.bottom - r.top < 2)
                {
                    Interlocked.Exchange(ref liveBusy, 0); // closing: never leave the flag stuck for the next open
                    return;
                }
                string src;
                using (var bmp = Helpers.CaptureScreen.CopyScreen(r.left, r.top, r.right - r.left, r.bottom - r.top))
                using (var ms = new MemoryStream())
                {
                    var jpeg = System.Drawing.Imaging.ImageCodecInfo.GetImageEncoders().First(c => c.FormatID == System.Drawing.Imaging.ImageFormat.Jpeg.Guid);
                    using var args = new System.Drawing.Imaging.EncoderParameters(1);
                    args.Param[0] = new System.Drawing.Imaging.EncoderParameter(System.Drawing.Imaging.Encoder.Quality, 70L);
                    bmp.Save(ms, jpeg, args);
                    src = "data:image/jpeg;base64," + Convert.ToBase64String(ms.ToArray());
                }
                Dispatcher.BeginInvoke(new Action(() =>
                {
                    if (IsOpen && pageReady)
                        MenuWebView.CoreWebView2?.PostWebMessageAsString(JsonConvert.SerializeObject(new { action = "frame", src }));
                    Interlocked.Exchange(ref liveBusy, 0);
                }));
                return;
            }
            catch (Exception ex)
            {
                Logger.Debug($"Start menu: live frame failed: {ex.Message}");
            }
            Interlocked.Exchange(ref liveBusy, 0);
        }

        private Rect? pendingBounds;
        private System.Windows.Threading.DispatcherTimer presentTimer;

        private void Present()
        {
            presentTimer?.Stop();
            if (pendingBounds is not Rect bounds)
                return;
            pendingBounds = null;
            var captured = behind;
            // Transparent before it is on screen: set after showing, the first frames came out as a black box
            // before the panel's opening animation.
            int none = DWMSBT_NONE;
            DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, ref none, sizeof(int));
            int square = DWMWCP_DONOTROUND;
            DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, ref square, sizeof(int));
            SetWindowRgn(hwnd, IntPtr.Zero, true);
            EnablePerPixelAlpha();
            ShowAt(bounds);
            behind = captured;
            MenuWebView.CoreWebView2?.PostWebMessageAsString("{\"action\":\"visible\"}");
        }

        /// <summary>
        /// Blur-behind with an empty region: blurs nothing, but makes DWM honour the window's per-pixel alpha, so
        /// what the page leaves transparent shows the live desktop instead of black.
        /// </summary>
        private void EnablePerPixelAlpha()
        {
            var region = CreateRectRgn(0, 0, -1, -1);
            var bb = new DWM_BLURBEHIND { dwFlags = DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable = true, hRgnBlur = region };
            DwmEnableBlurBehindWindow(hwnd, ref bb);
            DeleteObject(region);
        }

        public void PostState(string action, object state)
        {
            var json = JsonConvert.SerializeObject(new { action, state, behind });
            if (pageReady && MenuWebView.CoreWebView2 != null)
                MenuWebView.CoreWebView2.PostWebMessageAsString(json);
            else if (action == "show")
                pendingShow = json;
        }

        /// <summary>
        /// True while the menu is on screen. The window itself always stays shown (parked off screen when closed):
        /// WebView2 stops painting after a Hide()/Show() cycle of its host window.
        /// </summary>
        public bool IsOpen { get; private set; }

        private const double ParkedPosition = -32000;

        public void Park()
        {
            Left = ParkedPosition;
            Top = ParkedPosition;
            if (!IsVisible)
            {
                ShowActivated = false;
                Show();
                ShowActivated = true;
            }
        }

        public void ShowAt(Rect boundsDip)
        {
            behind = null;
            Width = boundsDip.Width;
            Height = boundsDip.Height;
            Left = boundsDip.Left;
            Top = boundsDip.Top;
            if (!IsVisible)
                Show();
            // Remember who had the focus: it gets it back when we close (a parked window must never keep it).
            var before = GetForegroundWindow();
            if (before != hwnd && !IsOwnWindow(before))
                previousForeground = before;
            IsOpen = true;
            Services.StartMenu.StartMenuHook.GrantForegroundRights();
            Activate();
            NativeMethods.SetForegroundWindow(hwnd);
            if (GetForegroundWindow() != hwnd)
            {
                // Still refused (the injected key may not be processed yet): share input with the foreground thread.
                var fgThread = GetWindowThreadProcessId(GetForegroundWindow(), IntPtr.Zero);
                var ownThread = GetCurrentThreadId();
                AttachThreadInput(ownThread, fgThread, true);
                NativeMethods.SetForegroundWindow(hwnd);
                Activate();
                AttachThreadInput(ownThread, fgThread, false);
            }
            MenuWebView.Focus();
            Logger.Info($"Start menu opened, foreground={GetForegroundWindow() == hwnd}.");
        }

        public void HideMenu(string reason = "action")
        {
            liveTimer?.Dispose();
            liveTimer = null;
            pendingBounds = null; // closed before it was even shown
            presentTimer?.Stop();
            if (!IsOpen)
                return;
            Logger.Info($"Start menu closed ({reason}).");
            IsOpen = false;
            LastHidden = DateTime.Now;
            // Closed by Esc / toggle / an action while we still have the focus: hand it back, otherwise the
            // parked window keeps the keyboard (and the Windows key never reaches the hook).
            if (reason != "deactivated" && GetForegroundWindow() == hwnd && previousForeground != IntPtr.Zero)
            {
                Services.StartMenu.StartMenuHook.GrantForegroundRights();
                NativeMethods.SetForegroundWindow(previousForeground);
            }
            MenuClosed?.Invoke(reason);
            Park();
            if (pageReady)
                MenuWebView.CoreWebView2?.PostWebMessageAsString("{\"action\":\"hidden\"}");
        }

        #region pinvoke

        private const int DWMWA_USE_IMMERSIVE_DARK_MODE = 20;
        private const int DWMWA_WINDOW_CORNER_PREFERENCE = 33;
        private const int DWMWA_SYSTEMBACKDROP_TYPE = 38;
        private const int DWMWCP_DONOTROUND = 1;
        private const int DWMWCP_ROUND = 2;
        private const int DWMSBT_NONE = 1;
        private const int DWMSBT_TRANSIENTWINDOW = 3;

        [StructLayout(LayoutKind.Sequential)]
        private struct MARGINS
        {
            public int cxLeftWidth;
            public int cxRightWidth;
            public int cyTopHeight;
            public int cyBottomHeight;
        }

        [DllImport("dwmapi.dll")]
        private static extern int DwmExtendFrameIntoClientArea(IntPtr hWnd, ref MARGINS pMarInset);

        [DllImport("dwmapi.dll")]
        private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);

        private const uint MOD_ALT = 0x0001, MOD_NOREPEAT = 0x4000;

        [DllImport("user32.dll")]
        private static extern bool RegisterHotKey(IntPtr hWnd, int id, uint modifiers, uint vk);

        [DllImport("user32.dll")]
        private static extern bool UnregisterHotKey(IntPtr hWnd, int id);

        [DllImport("user32.dll")]
        private static extern IntPtr GetForegroundWindow();

        [DllImport("user32.dll")]
        private static extern uint GetWindowThreadProcessId(IntPtr hWnd, IntPtr lpdwProcessId);

        [DllImport("user32.dll", EntryPoint = "GetWindowThreadProcessId")]
        private static extern uint GetWindowThreadProcessIdOut(IntPtr hWnd, out int processId);

        [DllImport("kernel32.dll")]
        private static extern uint GetCurrentThreadId();

        [DllImport("user32.dll")]
        private static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool fAttach);

        [DllImport("gdi32.dll")]
        private static extern IntPtr CreateRoundRectRgn(int x1, int y1, int x2, int y2, int w, int h);

        [DllImport("user32.dll")]
        private static extern int SetWindowRgn(IntPtr hWnd, IntPtr hRgn, bool bRedraw);

        private const uint DWM_BB_ENABLE = 0x1, DWM_BB_BLURREGION = 0x2;
        private const uint WDA_NONE = 0x0, WDA_EXCLUDEFROMCAPTURE = 0x11;

        [DllImport("user32.dll", SetLastError = true)]
        private static extern bool SetWindowDisplayAffinity(IntPtr hWnd, uint affinity);

        [StructLayout(LayoutKind.Sequential)]
        private struct RECT { public int left, top, right, bottom; }

        [DllImport("user32.dll")]
        private static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);

        [StructLayout(LayoutKind.Sequential)]
        private struct DWM_BLURBEHIND
        {
            public uint dwFlags;
            public bool fEnable;
            public IntPtr hRgnBlur;
            public bool fTransitionOnMaximized;
        }

        [DllImport("dwmapi.dll")]
        private static extern int DwmEnableBlurBehindWindow(IntPtr hWnd, ref DWM_BLURBEHIND blurBehind);

        [DllImport("gdi32.dll")]
        private static extern IntPtr CreateRectRgn(int x1, int y1, int x2, int y2);

        [DllImport("gdi32.dll")]
        private static extern bool DeleteObject(IntPtr obj);


        #endregion
    }
}
