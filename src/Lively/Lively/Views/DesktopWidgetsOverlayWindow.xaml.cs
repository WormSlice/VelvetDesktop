using Lively.Common.Helpers;
using Lively.Common.Helpers.Pinvoke;
using Lively.Common.Services;
using Lively.Models;
using Newtonsoft.Json;
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using System.Threading;

using System.Runtime.InteropServices;

namespace Lively.Views
{
    public partial class DesktopWidgetsOverlayWindow : Window
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private readonly List<DesktopWidgetModel> loadedWidgets = new();
        private IntPtr hwnd = IntPtr.Zero;
        private bool isWebViewInitialized = false;
        private string currentTaskbarIslandMode = null;
        private TaskbarInfo cachedTaskbarInfo = null;

        public class TaskbarInfo
        {
            public string Edge { get; set; } = "bottom";
            public double X { get; set; }
            public double Y { get; set; }
            public double Width { get; set; }
            public double Height { get; set; }
            public int PhysicalX { get; set; }
            public int PhysicalY { get; set; }
            public int PhysicalWidth { get; set; }
            public int PhysicalHeight { get; set; }
        }

        [DllImport("user32.dll", SetLastError = true)]
        private static extern IntPtr OpenDesktop(string lpszDesktop, uint dwFlags, bool fInherit, uint dwDesiredAccess);

        private delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

        [DllImport("user32.dll", SetLastError = true)]
        private static extern bool EnumDesktopWindows(IntPtr hDesktop, EnumWindowsProc lpfn, IntPtr lParam);

        [DllImport("user32.dll", SetLastError = true)]
        private static extern bool CloseDesktop(IntPtr hDesktop);

        [DllImport("user32.dll", CharSet = CharSet.Auto, SetLastError = true)]
        private static extern int GetClassName(IntPtr hWnd, System.Text.StringBuilder lpClassName, int nMaxCount);

        public TaskbarInfo GetTaskbarInfo()
        {
            var info = new TaskbarInfo();
            double dpiX = 1.0;
            double dpiY = 1.0;
            try
            {
                var source = PresentationSource.FromVisual(this);
                dpiX = source?.CompositionTarget?.TransformToDevice.M11 ?? 1.0;
                dpiY = source?.CompositionTarget?.TransformToDevice.M22 ?? 1.0;
            }
            catch { }

            // 1. Primary Strategy: WPF SystemParameters.WorkArea vs Screen Bounds (100% reliable across all Windows configurations)
            try
            {
                var wa = SystemParameters.WorkArea;
                var sw = SystemParameters.PrimaryScreenWidth;
                var sh = SystemParameters.PrimaryScreenHeight;

                if (wa.Left > 1)
                {
                    // Taskbar is docked on the LEFT
                    info.Edge = "left";
                    info.X = 0;
                    info.Y = 0;
                    info.Width = wa.Left;
                    info.Height = sh;
                    info.PhysicalX = 0;
                    info.PhysicalY = 0;
                    info.PhysicalWidth = (int)Math.Round(info.Width * dpiX);
                    info.PhysicalHeight = (int)Math.Round(info.Height * dpiY);
                    return info;
                }
                else if (wa.Top > 1)
                {
                    // Taskbar is docked on the TOP
                    info.Edge = "top";
                    info.X = 0;
                    info.Y = 0;
                    info.Width = sw;
                    info.Height = wa.Top;
                    info.PhysicalX = 0;
                    info.PhysicalY = 0;
                    info.PhysicalWidth = (int)Math.Round(info.Width * dpiX);
                    info.PhysicalHeight = (int)Math.Round(info.Height * dpiY);
                    return info;
                }
                else if (wa.Width < sw - 1)
                {
                    // Taskbar is docked on the RIGHT
                    info.Edge = "right";
                    info.X = wa.Width;
                    info.Y = 0;
                    info.Width = sw - wa.Width;
                    info.Height = sh;
                    info.PhysicalX = (int)Math.Round(info.X * dpiX);
                    info.PhysicalY = 0;
                    info.PhysicalWidth = (int)Math.Round(info.Width * dpiX);
                    info.PhysicalHeight = (int)Math.Round(info.Height * dpiY);
                    return info;
                }
                else if (wa.Height < sh - 1)
                {
                    // Taskbar is docked on the BOTTOM
                    info.Edge = "bottom";
                    info.X = 0;
                    info.Y = wa.Height;
                    info.Width = sw;
                    info.Height = sh - wa.Height;
                    info.PhysicalX = 0;
                    info.PhysicalY = (int)Math.Round(info.Y * dpiY);
                    info.PhysicalWidth = (int)Math.Round(info.Width * dpiX);
                    info.PhysicalHeight = (int)Math.Round(info.Height * dpiY);
                    return info;
                }
            }
            catch { }

            // 2. Secondary Strategy: Find Shell_TrayWnd directly or via Default Desktop Enumeration
            try
            {
                IntPtr hTray = NativeMethods.FindWindow("Shell_TrayWnd", null);
                if (hTray == IntPtr.Zero)
                {
                    IntPtr hDesk = OpenDesktop("Default", 0, false, 0x01FF);
                    if (hDesk != IntPtr.Zero)
                    {
                        EnumDesktopWindows(hDesk, (hWnd, lParam) =>
                        {
                            var sb = new System.Text.StringBuilder(256);
                            GetClassName(hWnd, sb, 256);
                            if (sb.ToString() == "Shell_TrayWnd")
                            {
                                hTray = hWnd;
                                return false;
                            }
                            return true;
                        }, IntPtr.Zero);
                        CloseDesktop(hDesk);
                    }
                }

                if (hTray != IntPtr.Zero && NativeMethods.GetWindowRect(hTray, out var rc) != 0 && (rc.Right - rc.Left) > 10 && (rc.Bottom - rc.Top) > 10)
                {
                    info.PhysicalX = rc.Left;
                    info.PhysicalY = rc.Top;
                    info.PhysicalWidth = rc.Right - rc.Left;
                    info.PhysicalHeight = rc.Bottom - rc.Top;

                    info.X = info.PhysicalX / dpiX;
                    info.Y = info.PhysicalY / dpiY;
                    info.Width = info.PhysicalWidth / dpiX;
                    info.Height = info.PhysicalHeight / dpiY;

                    var screenW = (int)Math.Round(SystemParameters.PrimaryScreenWidth * dpiX);
                    var screenH = (int)Math.Round(SystemParameters.PrimaryScreenHeight * dpiY);
                    if (info.PhysicalWidth < info.PhysicalHeight)
                    {
                        info.Edge = rc.Left > (screenW / 2) ? "right" : "left";
                    }
                    else
                    {
                        info.Edge = rc.Top > (screenH / 2) ? "bottom" : "top";
                    }
                    return info;
                }
            }
            catch { }

            // 3. Fallback: SHAppBarMessage
            try
            {
                var abd = new NativeMethods.APPBARDATA();
                abd.cbSize = (uint)Marshal.SizeOf(abd);
                IntPtr res = NativeMethods.SHAppBarMessage(NativeMethods.ABM_GETTASKBARPOS, ref abd);
                if (res != IntPtr.Zero)
                {
                    switch (abd.uEdge)
                    {
                        case NativeMethods.ABE_LEFT: info.Edge = "left"; break;
                        case NativeMethods.ABE_TOP: info.Edge = "top"; break;
                        case NativeMethods.ABE_RIGHT: info.Edge = "right"; break;
                        case NativeMethods.ABE_BOTTOM:
                        default:
                            info.Edge = "bottom"; break;
                    }
                    info.PhysicalX = (int)abd.rc.Left;
                    info.PhysicalY = (int)abd.rc.Top;
                    info.PhysicalWidth = (int)(abd.rc.Right - abd.rc.Left);
                    info.PhysicalHeight = (int)(abd.rc.Bottom - abd.rc.Top);

                    info.X = info.PhysicalX / dpiX;
                    info.Y = info.PhysicalY / dpiY;
                    info.Width = info.PhysicalWidth / dpiX;
                    info.Height = info.PhysicalHeight / dpiY;
                    return info;
                }
            }
            catch { }

            return info;
        }

        /// <summary>The overlay on screen, for the screen animations (which pull each widget on its own).</summary>
        public static DesktopWidgetsOverlayWindow Current { get; private set; }

        /// <summary>Each widget (and the taskbar island) on screen, in physical pixels. UI thread only.</summary>
        public List<System.Drawing.Rectangle> WidgetRectsPx()
        {
            var list = new List<System.Drawing.Rectangle>();
            if (!IsVisible || hwnd == IntPtr.Zero || !OverlayGetWindowRect(hwnd, out var wr))
                return list;
            var dpi = System.Windows.Media.VisualTreeHelper.GetDpi(this);
            List<HitRect> rects;
            lock (hitRectLock)
                rects = cachedHitRects.ToList();
            foreach (var r in rects)
                list.Add(new System.Drawing.Rectangle((int)(wr.Left + r.x * dpi.DpiScaleX), (int)(wr.Top + r.y * dpi.DpiScaleY), (int)(r.width * dpi.DpiScaleX), (int)(r.height * dpi.DpiScaleY)));
            var tb = string.IsNullOrEmpty(currentTaskbarIslandMode) ? null : cachedTaskbarInfo;
            if (tb != null)
                list.Add(new System.Drawing.Rectangle((int)tb.PhysicalX, (int)tb.PhysicalY, (int)tb.PhysicalWidth, (int)tb.PhysicalHeight));
            return list;
        }

        public DesktopWidgetsOverlayWindow()
        {
            InitializeComponent();
            Current = this;

            Microsoft.Win32.SystemEvents.DisplaySettingsChanged += (s, ev) =>
            {
                Dispatcher.Invoke(() => RequestHitRegionsFromWeb());
            };
        }

        [StructLayout(LayoutKind.Sequential)]
        public struct MARGINS
        {
            public int cxLeftWidth;
            public int cxRightWidth;
            public int cyTopHeight;
            public int cyBottomHeight;
        }

        [DllImport("dwmapi.dll")]
        public static extern int DwmExtendFrameIntoClientArea(IntPtr hWnd, ref MARGINS pMarInset);
        [DllImport("dwmapi.dll")]
        private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);

        [DllImport("user32.dll")]
        private static extern short GetAsyncKeyState(int vKey);

        [DllImport("gdi32.dll", SetLastError = true)]
        public static extern IntPtr CreateRectRgn(int nLeftRect, int nTopRect, int nRightRect, int nBottomRect);

        [DllImport("gdi32.dll", SetLastError = true)]
        public static extern int CombineRgn(IntPtr hrgnDest, IntPtr hrgnSrc1, IntPtr hrgnSrc2, int fnCombineMode);

        [DllImport("gdi32.dll", SetLastError = true)]
        public static extern bool DeleteObject(IntPtr hObject);

        [DllImport("user32.dll", SetLastError = true)]
        public static extern int SetWindowRgn(IntPtr hWnd, IntPtr hRgn, bool bRedraw);

        public const int RGN_AND = 1;
        public const int RGN_OR = 2;
        public const int RGN_XOR = 3;
        public const int RGN_DIFF = 4;
        public const int RGN_COPY = 5;

        public class HitRect
        {
            public double x { get; set; }
            public double y { get; set; }
            public double width { get; set; }
            public double height { get; set; }
        }

        private List<HitRect> cachedHitRects = new();
        // Locked widgets: the window lets clicks through while the pointer is on one (unless Alt is held).
        private List<HitRect> lockedRects = new();
        private bool altHeld, passThrough;
        private System.Windows.Threading.DispatcherTimer lockedTimer;
        private bool isDragging = false;
        private bool isMenuOpen = false;
        /// <summary>A widget's text box has the focus: the window may take the keyboard until it is left.</summary>
        private bool typing;

        /// <summary>
        /// The overlay never takes focus (clicks on widgets leave the app in front as it was), except while the user
        /// types in a widget (tasks, notes, converters): then it activates to receive the keys, and goes back after.
        /// </summary>
        private void SetTyping(bool on)
        {
            if (hwnd == IntPtr.Zero || typing == on)
                return;
            typing = on;
            const int GWL_EXSTYLE = -20, WS_EX_NOACTIVATE = 0x08000000;
            int ex = OverlayGetWindowLong(hwnd, GWL_EXSTYLE);
            OverlaySetWindowLong(hwnd, GWL_EXSTYLE, on ? ex & ~WS_EX_NOACTIVATE : ex | WS_EX_NOACTIVATE);
            if (on)
            {
                NativeMethods.SetForegroundWindow(hwnd);
                WidgetsWebView.Focus();
            }
            else
                SendToDesktopLayer();
        }
        private readonly object hitRectLock = new();
        private System.Windows.Threading.DispatcherTimer dragSafetyTimer;

        protected override void OnSourceInitialized(EventArgs e)
        {
            base.OnSourceInitialized(e);
            hwnd = new WindowInteropHelper(this).Handle;

            try
            {
                var margins = new MARGINS { cxLeftWidth = -1, cxRightWidth = -1, cyTopHeight = -1, cyBottomHeight = -1 };
                DwmExtendFrameIntoClientArea(hwnd, ref margins);
                int noBorder = unchecked((int)0xFFFFFFFE); // DWMWA_COLOR_NONE: no system outline around the widgets
                DwmSetWindowAttribute(hwnd, 34, ref noBorder, sizeof(int));
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Failed to extend DWM frame into client area");
            }

            // Extended styles: toolwindow to hide from alt-tab, noactivate
            WindowUtil.SetWindowExStyle(hwnd, (long)(NativeMethods.WindowStyles.WS_EX_TOOLWINDOW | 
                                                   NativeMethods.WindowStyles.WS_EX_NOACTIVATE));

            // Start with an empty clipping region (0, 0, 0, 0) so the desktop and taskbar are 100% responsive immediately
            try
            {
                IntPtr initRgn = CreateRectRgn(0, 0, 0, 0);
                SetWindowRgn(hwnd, initRgn, true);
                DeleteObject(initRgn);
            }
            catch { }

            var source = HwndSource.FromHwnd(hwnd);
            source?.AddHook(WndProc);

            // Safety monitor: If dragging state gets stuck, auto-release when left mouse button is up
            dragSafetyTimer = new System.Windows.Threading.DispatcherTimer(System.Windows.Threading.DispatcherPriority.Background)
            {
                Interval = TimeSpan.FromMilliseconds(250)
            };
            dragSafetyTimer.Tick += (s, ev) =>
            {
                if (isDragging)
                {
                    short lbtn = GetAsyncKeyState(0x01);
                    if ((lbtn & 0x8000) == 0) // Left mouse button released
                    {
                        isDragging = false;
                        ApplyHitRegions(cachedHitRects);
                    }
                }
            };
            dragSafetyTimer.Start();

            // Click-through for locked widgets: a layered window (fully opaque) can let the mouse through with
            // WS_EX_TRANSPARENT, which is switched on only while the pointer is over a locked widget.
            OverlaySetWindowLong(hwnd, -20, OverlayGetWindowLong(hwnd, -20) | 0x80000);
            SetLayeredWindowAttributes(hwnd, 0, 255, 0x2);
            lockedTimer = new System.Windows.Threading.DispatcherTimer(System.Windows.Threading.DispatcherPriority.Background)
            {
                Interval = TimeSpan.FromMilliseconds(60)
            };
            lockedTimer.Tick += (s, ev) => WatchLockedWidgets();
            lockedTimer.Start();
        }

        private const int ShadowPad = 56, GrabPad = 16;

        private void WatchLockedWidgets()
        {
            if (hwnd == IntPtr.Zero)
                return;
            // Alt held: locked widgets can be moved, unlocked or used (the page outlines them meanwhile).
            bool alt = (GetAsyncKeyState(0x12) & 0x8000) != 0;
            if (alt != altHeld)
            {
                altHeld = alt;
                WidgetsWebView.CoreWebView2?.PostWebMessageAsString(alt ? "{\"action\":\"modifier\",\"alt\":true}" : "{\"action\":\"modifier\",\"alt\":false}");
            }
            bool through = false;
            List<HitRect> locked;
            lock (hitRectLock)
                locked = lockedRects;
            if (!alt && !isDragging && !isMenuOpen && locked.Count > 0 && OverlayGetCursorPos(out var p) && OverlayGetWindowRect(hwnd, out var wr))
            {
                var dpi = System.Windows.Media.VisualTreeHelper.GetDpi(this);
                double x = (p.X - wr.Left) / dpi.DpiScaleX, y = (p.Y - wr.Top) / dpi.DpiScaleY;
                through = locked.Any(r => x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height);
            }
            // The shadow margin around a widget is only drawn: clicks there go to the desktop.
            if (!through && !alt && !isDragging && !isMenuOpen && OverlayGetCursorPos(out var c) && OverlayGetWindowRect(hwnd, out var w2))
            {
                List<HitRect> rects;
                lock (hitRectLock)
                    rects = cachedHitRects.ToList();
                var dpi = System.Windows.Media.VisualTreeHelper.GetDpi(this);
                double x = (c.X - w2.Left) / dpi.DpiScaleX, y = (c.Y - w2.Top) / dpi.DpiScaleY;
                bool nearWidget = rects.Any(r => x >= r.x - GrabPad && x < r.x + r.width + GrabPad && y >= r.y - GrabPad && y < r.y + r.height + GrabPad);
                var tb = string.IsNullOrEmpty(currentTaskbarIslandMode) ? null : cachedTaskbarInfo;
                bool onIsland = tb != null && c.X >= tb.PhysicalX && c.X < tb.PhysicalX + tb.PhysicalWidth && c.Y >= tb.PhysicalY && c.Y < tb.PhysicalY + tb.PhysicalHeight;
                through = rects.Count > 0 && !nearWidget && !onIsland;
            }
            if (through == passThrough)
                return;
            passThrough = through;
            int ex = OverlayGetWindowLong(hwnd, -20);
            OverlaySetWindowLong(hwnd, -20, through ? ex | 0x20 : ex & ~0x20);
        }

        [StructLayout(LayoutKind.Sequential)] private struct OverlayPoint { public int X, Y; }
        [StructLayout(LayoutKind.Sequential)] private struct OverlayRect { public int Left, Top, Right, Bottom; }
        [DllImport("user32.dll", EntryPoint = "GetCursorPos")] private static extern bool OverlayGetCursorPos(out OverlayPoint p);
        [DllImport("user32.dll", EntryPoint = "GetWindowRect")] private static extern bool OverlayGetWindowRect(IntPtr hwnd, out OverlayRect r);
        [DllImport("user32.dll", EntryPoint = "GetWindowLongW")] private static extern int OverlayGetWindowLong(IntPtr hwnd, int index);
        [DllImport("user32.dll", EntryPoint = "SetWindowLongW")] private static extern int OverlaySetWindowLong(IntPtr hwnd, int index, int value);
        [DllImport("user32.dll")] private static extern bool SetLayeredWindowAttributes(IntPtr hwnd, uint key, byte alpha, uint flags);

        private IntPtr WndProc(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam, ref bool handled)
        {
            const int WM_MOUSEACTIVATE = 0x0021;
            const int MA_NOACTIVATE = 3;
            if (msg == WM_MOUSEACTIVATE && !typing)
            {
                handled = true;
                return (IntPtr)MA_NOACTIVATE;
            }

            const int WM_NCHITTEST = 0x0084;
            const int HTTRANSPARENT = -1;
            if (msg == WM_NCHITTEST)
            {
                if (!string.IsNullOrEmpty(currentTaskbarIslandMode))
                {
                    int screenX = unchecked((short)(lParam.ToInt32() & 0xFFFF));
                    int screenY = unchecked((short)((lParam.ToInt32() >> 16) & 0xFFFF));
                    var tb = cachedTaskbarInfo ?? GetTaskbarInfo();
                    if (tb != null && screenX >= tb.PhysicalX && screenX <= (tb.PhysicalX + tb.PhysicalWidth) &&
                        screenY >= tb.PhysicalY && screenY <= (tb.PhysicalY + tb.PhysicalHeight))
                    {
                        handled = true;
                        return (IntPtr)HTTRANSPARENT;
                    }
                }
            }

            const int WM_WINDOWPOSCHANGING = 0x0046;
            if (msg == WM_WINDOWPOSCHANGING && lParam != IntPtr.Zero)
            {
                try
                {
                    var wp = Marshal.PtrToStructure<NativeMethods.WINDOWPOS>(lParam);
                    // Prevent Win+D or shell actions from hiding the widgets overlay
                    wp.flags &= ~(int)NativeMethods.SetWindowPosFlags.SWP_HIDEWINDOW;
                    Marshal.StructureToPtr(wp, lParam, false);
                }
                catch { }
            }
            return IntPtr.Zero;
        }

        private Point GetClientPointFromScreen(int screenX, int screenY)
        {
            try
            {
                return this.PointFromScreen(new Point(screenX, screenY));
            }
            catch
            {
                double dpiX = 1.0;
                double dpiY = 1.0;
                try
                {
                    var dpi = System.Windows.Media.VisualTreeHelper.GetDpi(this);
                    dpiX = dpi.DpiScaleX;
                    dpiY = dpi.DpiScaleY;
                }
                catch { }

                double winLeft = double.IsNaN(this.Left) ? 0 : this.Left;
                double winTop = double.IsNaN(this.Top) ? 0 : this.Top;
                return new Point((screenX / dpiX) - winLeft, (screenY / dpiY) - winTop);
            }
        }

        private async void Window_Loaded(object sender, RoutedEventArgs e)
        {
            hwnd = new WindowInteropHelper(this).Handle;

            // Set screen coordinates across all displays in WPF DIP units
            this.Left = SystemParameters.VirtualScreenLeft;
            this.Top = SystemParameters.VirtualScreenTop;
            this.Width = SystemParameters.VirtualScreenWidth;
            this.Height = SystemParameters.VirtualScreenHeight;

            // Keep in desktop layer (HWND_NOTOPMOST ensures widgets sit right above wallpaper/icons and behind normal active apps)
            SendToDesktopLayer();
            this.Deactivated += (s, ev) => SendToDesktopLayer();

            // Pre-load active widgets from disk
            loadedWidgets.Clear();
            var initialList = DesktopWidgetsService.LoadWidgets();
            if (initialList != null)
            {
                loadedWidgets.AddRange(initialList);
                lock (hitRectLock)
                {
                    cachedHitRects.Clear();
                    foreach (var w in loadedWidgets.Where(item => item.IsActive))
                    {
                        cachedHitRects.Add(new HitRect
                        {
                            x = w.PosX,
                            y = w.PosY,
                            width = 300 * (w.Scale > 0 ? w.Scale : 1.0),
                            height = 180 * (w.Scale > 0 ? w.Scale : 1.0)
                        });
                    }
                }
            }

            // Initialize WebView2
            try
            {
                var assetsPath = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "assets", "web_widgets", "index.html");
                if (!File.Exists(assetsPath))
                {
                    assetsPath = @"d:\MyLileWallpaper\src\Lively\Lively\assets\web_widgets\index.html";
                }

                var env = await Helpers.OverlayWebView.Environment;
                await WidgetsWebView.EnsureCoreWebView2Async(env);
                WidgetsWebView.DefaultBackgroundColor = System.Drawing.Color.Transparent;
                WidgetsWebView.CoreWebView2.Settings.IsWebMessageEnabled = true;
                WidgetsWebView.CoreWebView2.Settings.AreDevToolsEnabled = true;
                WidgetsWebView.CoreWebView2.Settings.AreDefaultContextMenusEnabled = false;
                WidgetsWebView.CoreWebView2.WebMessageReceived += OnWebMessageReceived;
                // Shared Liquid Glass (macos.wallpaperly/liquidglass.*) and the wallpaper it refracts (smcache).
                WidgetsWebView.CoreWebView2.SetVirtualHostNameToFolderMapping("macos.wallpaperly",
                    Services.Tahoe.TahoeIcons.AssetsDir, Microsoft.Web.WebView2.Core.CoreWebView2HostResourceAccessKind.Allow);
                Directory.CreateDirectory(Services.StartMenu.StartMenuAppsProvider.CacheDir);
                WidgetsWebView.CoreWebView2.SetVirtualHostNameToFolderMapping("smcache.wallpaperly",
                    Services.StartMenu.StartMenuAppsProvider.CacheDir, Microsoft.Web.WebView2.Core.CoreWebView2HostResourceAccessKind.Allow);
                Services.GlassWallpaper.Changed += () => Dispatcher.BeginInvoke(new Action(SendWallpaperToWeb));
                // Weather widgets set to "Local" use the Windows location service; there is no UI to show the prompt.
                WidgetsWebView.CoreWebView2.PermissionRequested += (s, ev) =>
                {
                    if (ev.PermissionKind == Microsoft.Web.WebView2.Core.CoreWebView2PermissionKind.Geolocation)
                        ev.State = Microsoft.Web.WebView2.Core.CoreWebView2PermissionState.Allow;
                };
                WidgetsWebView.NavigationCompleted += (s, ev) =>
                {
                    if (ev.IsSuccess)
                    {
                        SendAllWidgetsToWeb();
                        SendTaskbarIslandToWeb();
                    }
                };

                isWebViewInitialized = true;
                Logger.Info($"Navigating WebView2 to widgets page: {assetsPath}");
                WidgetsWebView.CoreWebView2.Navigate(new Uri(assetsPath).AbsoluteUri);
            }
            catch (Exception ex)
            {
                Logger.Error(ex, $"Failed to initialize WebView2 widgets canvas: {ex.Message}");
            }
        }

        private string mediaFolder;

        private System.Threading.Timer liveDataTimer;

        private Lively.Common.Services.NAudioVisualizerService audio;
        private long audioSentAt;

        /// <summary>
        /// The audio bars widget: the system sound spectrum (loopback capture), ~30 times a second, only while one is
        /// on the desktop.
        /// </summary>
        private void SetAudioStream(bool on)
        {
            try
            {
                if (on && audio == null)
                {
                    audio = new Lively.Common.Services.NAudioVisualizerService();
                    audio.AudioDataAvailable += OnAudioData;
                    audio.Start();
                }
                else if (!on && audio != null)
                {
                    audio.AudioDataAvailable -= OnAudioData;
                    audio.Stop();
                    audio.Dispose();
                    audio = null;
                }
            }
            catch (Exception ex)
            {
                Logger.Warn($"Widgets: audio capture failed: {ex.Message}");
            }
        }

        private void OnAudioData(object sender, double[] values)
        {
            long now = Environment.TickCount64;
            if (now - audioSentAt < 33)
                return;
            audioSentAt = now;
            var json = JsonConvert.SerializeObject(new { action = "audio", data = values.Take(100).Select(v => Math.Round(v, 4)) });
            Dispatcher.BeginInvoke(new Action(() =>
            {
                if (isWebViewInitialized)
                    WidgetsWebView.CoreWebView2?.PostWebMessageAsString(json);
            }));
        }

        /// <summary>What a "neofetch" widget shows: read once, it does not change while the app runs.</summary>
        private static readonly Lazy<object> PcInfo = new(() =>
        {
            string Reg(string key, string name) { try { return Microsoft.Win32.Registry.LocalMachine.OpenSubKey(key)?.GetValue(name)?.ToString()?.Trim(); } catch { return null; } }
            const string nt = @"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
            int.TryParse(Reg(nt, "CurrentBuildNumber"), out int build);
            // ProductName still says "Windows 10" on Windows 11: the build number tells them apart.
            var os = (Reg(nt, "ProductName") ?? "Windows").Replace("Windows 10", build >= 22000 ? "Windows 11" : "Windows 10");
            var gpu = Reg(@"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000", "DriverDesc");
            return new
            {
                Os = $"{os} {Reg(nt, "DisplayVersion")}".Trim(),
                Kernel = $"{build}.{Reg(nt, "UBR")}",
                Host = Environment.MachineName,
                Cpu = Reg(@"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString"),
                Gpu = gpu,
                // Physical pixels: the process is DPI aware.
                Resolution = $"{GetSystemMetrics(0)}x{GetSystemMetrics(1)}"
            };
        });

        [DllImport("user32.dll")] private static extern int GetSystemMetrics(int index);

        private async System.Threading.Tasks.Task SendLiveDataAsync()
        {
            try
            {
                var media = await Services.Tahoe.TahoeSystem.ReadMediaInfoAsync();
                var (count, size) = Services.Tahoe.TahoeSystem.ReadRecycleBin();
                var sys = Services.Tahoe.TahoeSystem.ReadSystem();
                _ = Services.StartMenu.UserAccount.LoadAsync();
                var user = new { Name = Services.StartMenu.UserAccount.Name, Avatar = Services.StartMenu.UserAccount.Avatar, Login = Environment.UserName };
                var json = JsonConvert.SerializeObject(new { action = "live_data", media, bin = new { Count = count, Size = size }, sys, user, info = PcInfo.Value });
                _ = Dispatcher.BeginInvoke(new Action(() =>
                {
                    if (isWebViewInitialized)
                        WidgetsWebView.CoreWebView2?.PostWebMessageAsString(json);
                }));
            }
            catch (Exception ex)
            {
                Logger.Debug($"Widgets: live data failed: {ex.Message}");
            }
        }

        #region live glass

        // Liquid Glass widgets refract what is behind them live (a video or web wallpaper playing): the window is
        // left out of screen captures and the areas behind each glass widget are captured ~15 times a second.
        // Only while such widgets exist, so normally widgets still show in screenshots.
        private List<Rect> glassRects = new();
        private System.Threading.Timer liveTimer;
        private int liveBusy;
        private double liveDpi = 1;

        private System.Threading.Timer liveSettingTimer;
        private bool liveOn;

        private void SetGlassRects(List<Rect> rects)
        {
            glassRects = rects;
            liveDpi = VisualTreeHelper.GetDpi(this).DpiScaleX;
            // Follow the "Cristal en vivo" switch even when the widgets do not move.
            liveSettingTimer ??= new System.Threading.Timer(_ => Dispatcher.BeginInvoke(new Action(() => ApplyLiveGlass())), null, 2000, 2000);
            ApplyLiveGlass();
        }

        private void ApplyLiveGlass()
        {
            bool on = glassRects.Count > 0 && Lively.Common.Helpers.GlassSettings.LiveGlass && Services.GlassWallpaper.NeedsCapture;
            if (on == liveOn && (on == (liveTimer != null)))
                return;
            liveOn = on;
            if (on && liveTimer == null)
                liveTimer = new System.Threading.Timer(_ => SendGlassFrames(), null, 0, Helpers.LiveGlassFrames.FrameMs);
            else if (!on && liveTimer != null)
            {
                liveTimer.Dispose();
                liveTimer = null;
                if (isWebViewInitialized)
                    WidgetsWebView.CoreWebView2?.PostWebMessageAsString("{\"action\":\"frames\",\"items\":[]}");
            }
        }

        private void SendGlassFrames()
        {
            if (System.Threading.Interlocked.Exchange(ref liveBusy, 1) == 1)
                return;
            try
            {
                var rects = glassRects;
                double left = 0, top = 0;
                Dispatcher.Invoke(() => { left = Left; top = Top; });
                var items = Helpers.LiveGlassFrames.Capture(rects, left * liveDpi, top * liveDpi, liveDpi);
                var json = JsonConvert.SerializeObject(new { action = "frames", items });
                Dispatcher.BeginInvoke(new Action(() =>
                {
                    if (isWebViewInitialized)
                        WidgetsWebView.CoreWebView2?.PostWebMessageAsString(json);
                    System.Threading.Interlocked.Exchange(ref liveBusy, 0);
                }));
                return;
            }
            catch (Exception ex)
            {
                Logger.Debug($"Widgets: live glass frame failed: {ex.Message}");
            }
            System.Threading.Interlocked.Exchange(ref liveBusy, 0);
        }

        #endregion

        /// <summary>Where the wallpaper lies under this window, for the Liquid Glass theme to refract.</summary>
        private void SendWallpaperToWeb()
        {
            if (!isWebViewInitialized || WidgetsWebView.CoreWebView2 == null)
                return;
            var info = Services.GlassWallpaper.For(Left, Top);
            Services.GlassWallpaper.MapMedia(WidgetsWebView.CoreWebView2, ref mediaFolder);
            var msg = new { action = "wallpaper", wallpaper = info };
            WidgetsWebView.CoreWebView2.PostWebMessageAsString(JsonConvert.SerializeObject(msg));
        }

        private void OnWebMessageReceived(object sender, Microsoft.Web.WebView2.Core.CoreWebView2WebMessageReceivedEventArgs e)
        {
            try
            {
                var json = e.TryGetWebMessageAsString();
                if (string.IsNullOrWhiteSpace(json))
                {
                    json = e.WebMessageAsJson;
                }
                if (string.IsNullOrWhiteSpace(json)) return;

                var data = JsonConvert.DeserializeObject<Dictionary<string, object>>(json);
                if (data == null || !data.TryGetValue("action", out var actionObj)) return;

                var action = actionObj?.ToString();
                if (action == "ready")
                {
                    loadedWidgets.Clear();
                    var list = DesktopWidgetsService.LoadWidgets();
                    if (list != null)
                    {
                        loadedWidgets.AddRange(list);
                    }
                    SendAllWidgetsToWeb();
                    SendTaskbarIslandToWeb();
                    SendWallpaperToWeb();
                }
                else if (action == "live_data")
                {
                    // Music and Recycle Bin widgets: refresh their data every second while they exist.
                    liveDataTimer ??= new System.Threading.Timer(async _ => await SendLiveDataAsync(), null, 0, 1000);
                }
                else if (action == "media" && data.TryGetValue("op", out var opObj))
                {
                    var op = opObj?.ToString();
                    if (op is "prev" or "next" or "playpause")
                        _ = Services.Tahoe.TahoeSystem.MediaAsync(op);
                }
                else if (action == "audio" && data.TryGetValue("on", out var onObj))
                {
                    SetAudioStream(onObj is bool b ? b : onObj?.ToString() == "True");
                }
                else if (action == "power" && data.TryGetValue("kind", out var kindObj))
                {
                    // Power menu widget (the page asks for a second click before restart / shut down / sleep).
                    if (kindObj?.ToString() is "lock" or "sleep" or "restart" or "shutdown")
                        Services.StartMenu.StartMenuService.Power(kindObj.ToString());
                }
                else if (action == "open_shell" && data.TryGetValue("target", out var targetObj))
                {
                    // Only known shell folders: the page must not be able to launch arbitrary commands.
                    if (targetObj?.ToString() == "shell:RecycleBinFolder")
                        Process.Start(new ProcessStartInfo("explorer.exe", "shell:RecycleBinFolder") { UseShellExecute = true });
                }
                else if (action == "glass_rects")
                {
                    var list = new List<Rect>();
                    if (data.TryGetValue("rects", out var rectsObj) && rectsObj is Newtonsoft.Json.Linq.JArray arr)
                        foreach (var r in arr)
                            list.Add(new Rect((double)r["x"], (double)r["y"], (double)r["w"], (double)r["h"]));
                    SetGlassRects(list);
                }
                else if (action == "update_position")
                {
                    if (data.TryGetValue("id", out var idObj) &&
                        data.TryGetValue("x", out var xObj) &&
                        data.TryGetValue("y", out var yObj))
                    {
                        var id = idObj?.ToString();
                        var x = Convert.ToInt32(xObj);
                        var y = Convert.ToInt32(yObj);

                        var widget = loadedWidgets.FirstOrDefault(w => w.Id == id);
                        if (widget != null)
                        {
                            widget.PosX = x;
                            widget.PosY = y;
                            DesktopWidgetsService.UpdateSingleWidget(widget);
                        }
                    }
                }
                else if (action == "update_hit_regions")
                {
                    if (data.TryGetValue("rects", out var rectsObj) && rectsObj != null)
                    {
                        List<HitRect> rects = null;
                        if (rectsObj is Newtonsoft.Json.Linq.JArray jArr)
                        {
                            rects = jArr.ToObject<List<HitRect>>();
                        }
                        else
                        {
                            rects = JsonConvert.DeserializeObject<List<HitRect>>(rectsObj.ToString());
                        }
                        Logger.Info($"Received update_hit_regions with {rects?.Count ?? 0} rects from WebView2.");
                        var locked = data.TryGetValue("locked", out var lockedObj) && lockedObj is Newtonsoft.Json.Linq.JArray lArr
                            ? lArr.ToObject<List<HitRect>>() : new List<HitRect>();
                        lock (hitRectLock)
                            lockedRects = locked ?? new List<HitRect>();
                        ApplyHitRegions(rects);
                    }
                }
                else if (action == "js_error")
                {
                    if (data.TryGetValue("error", out var errObj))
                    {
                        Logger.Error($"[WebView2 JS Error] {errObj}");
                    }
                }
                else if (action == "drag_start")
                {
                    isDragging = true;
                    // Expand region to full screen during drag for fluid mouse movement across screen
                    SetWindowRgn(hwnd, IntPtr.Zero, true);
                }
                else if (action == "drag_end")
                {
                    isDragging = false;
                    List<HitRect> rects = null;
                    if (data.TryGetValue("rects", out var rectsObj) && rectsObj != null)
                    {
                        if (rectsObj is Newtonsoft.Json.Linq.JArray jArr)
                        {
                            rects = jArr.ToObject<List<HitRect>>();
                        }
                        else
                        {
                            rects = JsonConvert.DeserializeObject<List<HitRect>>(rectsObj.ToString());
                        }
                    }
                    ApplyHitRegions(rects);
                }
                else if (action == "context_menu_open")
                {
                    isMenuOpen = true;
                }
                else if (action == "context_menu_close")
                {
                    isMenuOpen = false;
                }
                else if (action == "save_widget_config")
                {
                    if (data.TryGetValue("widget", out var wObj) && wObj != null)
                    {
                        DesktopWidgetModel updated = null;
                        if (wObj is Newtonsoft.Json.Linq.JObject jObj)
                        {
                            updated = jObj.ToObject<DesktopWidgetModel>();
                        }
                        else
                        {
                            updated = JsonConvert.DeserializeObject<DesktopWidgetModel>(wObj.ToString());
                        }

                        if (updated != null)
                        {
                            var existing = loadedWidgets.FirstOrDefault(w => w.Id == updated.Id);
                            if (existing != null)
                            {
                                existing.FolderTitle = updated.FolderTitle;
                                existing.FolderStyle = updated.FolderStyle;
                                existing.VisualTheme = updated.VisualTheme;
                                existing.GlassBlur = updated.GlassBlur;
                                existing.Scale = updated.Scale;
                                existing.Rotation = updated.Rotation;
                                existing.VizLength = updated.VizLength;
                                existing.Opacity = updated.Opacity;
                                existing.AccentColor = updated.AccentColor;
                                existing.FolderApps = updated.FolderApps;
                                existing.Language = updated.Language;
                                existing.Is24Hour = updated.Is24Hour;
                                existing.ShowSeconds = updated.ShowSeconds;
                                existing.TemperatureUnit = updated.TemperatureUnit;
                                existing.CityName = updated.CityName;
                                DesktopWidgetsService.UpdateSingleWidget(existing);
                            }
                            else
                            {
                                DesktopWidgetsService.UpdateSingleWidget(updated);
                            }
                            SendAllWidgetsToWeb();
                        }
                    }
                }
                else if (action == "toggle_lock")
                {
                    if (data.TryGetValue("id", out var idObj) && idObj != null)
                    {
                        var id = idObj.ToString();
                        var widget = loadedWidgets.FirstOrDefault(w => w.Id == id);
                        if (widget != null)
                        {
                            widget.IsLocked = !widget.IsLocked;
                            DesktopWidgetsService.UpdateSingleWidget(widget);
                            SendAllWidgetsToWeb();
                        }
                    }
                }
                else if (action == "change_theme")
                {
                    if (data.TryGetValue("id", out var idObj) && data.TryGetValue("theme", out var themeObj))
                    {
                        var id = idObj?.ToString();
                        var theme = themeObj?.ToString();
                        var widget = loadedWidgets.FirstOrDefault(w => w.Id == id);
                        if (widget != null && !string.IsNullOrEmpty(theme))
                        {
                            widget.VisualTheme = theme;
                            DesktopWidgetsService.UpdateSingleWidget(widget);
                            SendAllWidgetsToWeb();
                        }
                    }
                }
                else if (action == "change_scale")
                {
                    if (data.TryGetValue("id", out var idObj) && data.TryGetValue("scale", out var scaleObj))
                    {
                        var id = idObj?.ToString();
                        var scale = Convert.ToDouble(scaleObj);
                        var widget = loadedWidgets.FirstOrDefault(w => w.Id == id);
                        if (widget != null && scale > 0.1)
                        {
                            widget.Scale = scale;
                            DesktopWidgetsService.UpdateSingleWidget(widget);
                            SendAllWidgetsToWeb();
                        }
                    }
                }
                else if (action == "remove_widget")
                {
                    if (data.TryGetValue("id", out var idObj) && idObj != null)
                    {
                        var id = idObj.ToString();
                        var widget = loadedWidgets.FirstOrDefault(w => w.Id == id);
                        if (widget != null)
                        {
                            widget.IsActive = false;
                            DesktopWidgetsService.UpdateSingleWidget(widget);
                            loadedWidgets.Remove(widget);
                            SendAllWidgetsToWeb();
                        }
                    }
                }
                else if (action == "keyboard")
                {
                    SetTyping(data.TryGetValue("on", out var kbObj) && (kbObj is bool kb ? kb : kbObj?.ToString() == "True"));
                }
                else if (action == "launch_app")
                {
                    if (data.TryGetValue("app", out var appObj))
                    {
                        var app = appObj?.ToString();
                        LaunchApplication(app);
                    }
                }
                else if (action == "search")
                {
                    if (data.TryGetValue("query", out var qObj))
                    {
                        var query = qObj?.ToString();
                        if (!string.IsNullOrWhiteSpace(query))
                        {
                            Process.Start(new ProcessStartInfo($"https://www.google.com/search?q={Uri.EscapeDataString(query)}")
                            {
                                UseShellExecute = true
                            });
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"Error handling web widget message: {ex.Message}");
            }
        }

        private void LaunchApplication(string app)
        {
            if (string.IsNullOrWhiteSpace(app)) return;
            try
            {
                switch (app.ToLowerInvariant())
                {
                    case "terminal":
                        Process.Start(new ProcessStartInfo("wt.exe") { UseShellExecute = true });
                        break;
                    case "browser":
                        Process.Start(new ProcessStartInfo("https://www.google.com") { UseShellExecute = true });
                        break;
                    case "code":
                        try { Process.Start(new ProcessStartInfo("code") { UseShellExecute = true }); }
                        catch { Process.Start(new ProcessStartInfo("notepad.exe") { UseShellExecute = true }); }
                        break;
                    case "music":
                        Process.Start(new ProcessStartInfo("spotify.exe") { UseShellExecute = true });
                        break;
                    case "settings":
                        Process.Start(new ProcessStartInfo("ms-settings:") { UseShellExecute = true });
                        break;
                    case "explorer":
                        Process.Start(new ProcessStartInfo("explorer.exe") { UseShellExecute = true });
                        break;
                    default:
                        // Execute custom command, path or URL directly
                        Process.Start(new ProcessStartInfo(app) { UseShellExecute = true });
                        break;
                }
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"Failed to launch app '{app}': {ex.Message}");
            }
        }

        public void SendToDesktopLayer()
        {
            if (hwnd != IntPtr.Zero)
            {
                var flags = (int)(NativeMethods.SetWindowPosFlags.SWP_NOMOVE |
                                  NativeMethods.SetWindowPosFlags.SWP_NOSIZE |
                                  NativeMethods.SetWindowPosFlags.SWP_NOACTIVATE);
                // HWND_NOTOPMOST (-2) ensures widgets sit in the non-topmost desktop layer above wallpaper/icons and behind normal active apps
                NativeMethods.SetWindowPos(hwnd, -2, 0, 0, 0, 0, flags);
            }
        }

        public void ApplyHitRegions(List<HitRect> rects)
        {
            Dispatcher.Invoke(() =>
            {
                if (hwnd == IntPtr.Zero) return;

                if (rects != null)
                {
                    lock (hitRectLock)
                    {
                        cachedHitRects = new List<HitRect>(rects);
                    }
                }

                if (isDragging)
                {
                    // While actively dragging, keep full-screen region so cursor motion never drops
                    return;
                }

                List<HitRect> toApply;
                lock (hitRectLock)
                {
                    toApply = new List<HitRect>(cachedHitRects);
                }

                bool hasTaskbarIsland = !string.IsNullOrEmpty(currentTaskbarIslandMode);
                if ((toApply == null || toApply.Count == 0) && !hasTaskbarIsland)
                {
                    IntPtr emptyRgn = CreateRectRgn(0, 0, 0, 0);
                    SetWindowRgn(hwnd, emptyRgn, true);
                    DeleteObject(emptyRgn);
                    Logger.Info("ApplyHitRegions: No active widgets and no taskbar island, overlay is completely click-through.");
                    return;
                }

                double dpiX = 1.0;
                double dpiY = 1.0;
                try
                {
                    var source = PresentationSource.FromVisual(this);
                    dpiX = source?.CompositionTarget?.TransformToDevice.M11 ?? 1.0;
                    dpiY = source?.CompositionTarget?.TransformToDevice.M22 ?? 1.0;
                }
                catch
                {
                    try
                    {
                        var dpi = System.Windows.Media.VisualTreeHelper.GetDpi(this);
                        dpiX = dpi.DpiScaleX;
                        dpiY = dpi.DpiScaleY;
                    }
                    catch { }
                }

                IntPtr totalRgn = CreateRectRgn(0, 0, 0, 0);
                // Room for the widgets' shadows: cut at the window's edge they showed as dark squares. Only the inner
                // GrabPad of it takes the mouse (WatchLockedWidgets lets clicks through the rest).
                int pad = ShadowPad;

                if (toApply != null)
                {
                    foreach (var r in toApply)
                    {
                        if (r.width <= 0 || r.height <= 0) continue;

                        int left = Math.Max(0, (int)Math.Floor((r.x - pad) * dpiX));
                        int top = Math.Max(0, (int)Math.Floor((r.y - pad) * dpiY));
                        int right = (int)Math.Ceiling((r.x + r.width + pad) * dpiX);
                        int bottom = (int)Math.Ceiling((r.y + r.height + pad) * dpiY);

                        IntPtr rgn = CreateRectRgn(left, top, right, bottom);
                        CombineRgn(totalRgn, totalRgn, rgn, RGN_OR);
                        DeleteObject(rgn);
                    }
                }

                if (hasTaskbarIsland)
                {
                    var tb = cachedTaskbarInfo ?? GetTaskbarInfo();
                    cachedTaskbarInfo = tb;
                    if (tb != null && tb.PhysicalWidth > 10 && tb.PhysicalHeight > 10)
                    {
                        IntPtr tbRgn = CreateRectRgn(tb.PhysicalX, tb.PhysicalY, tb.PhysicalX + tb.PhysicalWidth, tb.PhysicalY + tb.PhysicalHeight);
                        CombineRgn(totalRgn, totalRgn, tbRgn, RGN_OR);
                        DeleteObject(tbRgn);
                    }
                }

                SetWindowRgn(hwnd, totalRgn, true);
                var details = toApply != null ? string.Join("; ", toApply.Select(r => $"({r.x},{r.y} {r.width}x{r.height})")) : "none";
                Logger.Info($"ApplyHitRegions applied successfully: {toApply?.Count ?? 0} widget rects, TaskbarIsland={hasTaskbarIsland} (DPI: {dpiX:0.00}x{dpiY:0.00}) -> {details}");
            });
        }

        public void RequestHitRegionsFromWeb()
        {
            Dispatcher.Invoke(() =>
            {
                if (isWebViewInitialized && WidgetsWebView?.CoreWebView2 != null)
                {
                    var msg = new { action = "request_hit_regions" };
                    WidgetsWebView.CoreWebView2.PostWebMessageAsString(JsonConvert.SerializeObject(msg));
                }
            });
        }

        public void ClearHitRegion()
        {
            Dispatcher.Invoke(() =>
            {
                if (hwnd != IntPtr.Zero)
                {
                    IntPtr emptyRgn = CreateRectRgn(0, 0, 0, 0);
                    SetWindowRgn(hwnd, emptyRgn, true);
                    DeleteObject(emptyRgn);
                }
            });
        }

        private void Window_Closing(object sender, System.ComponentModel.CancelEventArgs e)
        {
        }

        public void RefreshWidgets()
        {
            Dispatcher.Invoke(() =>
            {
                loadedWidgets.Clear();
                var list = DesktopWidgetsService.LoadWidgets();
                if (list != null)
                {
                    loadedWidgets.AddRange(list);
                }

                if (isWebViewInitialized)
                {
                    SendAllWidgetsToWeb();
                    SendTaskbarIslandToWeb();
                }
            });
        }

        private int islandBlur = 50;
        private bool islandFit, islandTray;
        private System.Windows.Threading.DispatcherTimer islandFitTimer;
        private Services.TaskbarLayoutProbe.Layout lastIslandLayout;
        private int islandProbeBusy;

        public void SetTaskbarIslandMode(string mode, int blurPct = 50, bool fit = false, bool trayIsland = false)
        {
            currentTaskbarIslandMode = mode;
            islandBlur = blurPct;
            islandFit = fit && mode != null;
            islandTray = trayIsland && islandFit;

            Dispatcher.Invoke(() =>
            {
                // On the UI thread: off it PresentationSource is unavailable, the DPI falls back to 1.0 and the
                // island's window region came out 20% short on scaled displays.
                cachedTaskbarInfo = GetTaskbarInfo();
                if (islandFit)
                {
                    // Fitted islands follow the icons: apps opening/closing change where the last one is.
                    lastIslandLayout = null;
                    islandFitTimer ??= new System.Windows.Threading.DispatcherTimer(TimeSpan.FromSeconds(1), System.Windows.Threading.DispatcherPriority.Background, (s, e) => ProbeIslandLayout(), Dispatcher);
                    islandFitTimer.Start();
                    ProbeIslandLayout();
                }
                else
                {
                    islandFitTimer?.Stop();
                    PostTaskbarIsland(null);
                }
                ApplyHitRegions(null);
            });
        }

        private void ProbeIslandLayout()
        {
            if (Interlocked.Exchange(ref islandProbeBusy, 1) == 1)
                return;

            // UI Automation must not run on the UI thread.
            System.Threading.Tasks.Task.Run(() =>
            {
                try
                {
                    var layout = Services.TaskbarLayoutProbe.Probe();
                    if (layout == null || layout.Icons.IsEmpty)
                        return;

                    var last = lastIslandLayout;
                    if (last != null && last.Icons.Equals(layout.Icons) && last.Tray.Equals(layout.Tray))
                        return;

                    lastIslandLayout = layout;
                    Dispatcher.BeginInvoke(() =>
                    {
                        if (islandFit)
                            PostTaskbarIsland(layout);
                    });
                }
                finally
                {
                    Interlocked.Exchange(ref islandProbeBusy, 0);
                }
            });
        }

        private void PostTaskbarIsland(Services.TaskbarLayoutProbe.Layout layout)
        {
            if (!isWebViewInitialized || WidgetsWebView?.CoreWebView2 == null)
                return;

            var tb = cachedTaskbarInfo ?? GetTaskbarInfo();
            double x = tb.X, y = tb.Y, w = tb.Width, h = tb.Height;
            object tray = null;

            if (layout != null)
            {
                var dpi = VisualTreeHelper.GetDpi(this);
                // Physical screen pixels -> DIP relative to this overlay (which starts at the virtual screen origin).
                (double X, double Y, double W, double H) ToDip(Services.TaskbarLayoutProbe.PixelRect r) =>
                    (r.Left / dpi.DpiScaleX - Left, r.Top / dpi.DpiScaleY - Top, r.Width / dpi.DpiScaleX, r.Height / dpi.DpiScaleY);

                var icons = ToDip(layout.Icons);
                // Keep the island as thick as the taskbar; only its length follows the icons.
                if (tb.Edge is "left" or "right")
                {
                    y = icons.Y; h = icons.H;
                }
                else
                {
                    x = icons.X; w = icons.W;
                }

                if (islandTray && !layout.Tray.IsEmpty)
                {
                    var t = ToDip(layout.Tray);
                    tray = tb.Edge is "left" or "right"
                        ? new { x = tb.X, y = t.Y, width = tb.Width, height = t.H }
                        : new { x = t.X, y = tb.Y, width = t.W, height = tb.Height };
                }
            }

            var msg = new
            {
                action = "set_taskbar_island",
                mode = currentTaskbarIslandMode,
                edge = tb.Edge,
                x,
                y,
                width = w,
                height = h,
                blurPct = islandBlur,
                fit = layout != null,
                tray
            };
            WidgetsWebView.CoreWebView2.PostWebMessageAsString(JsonConvert.SerializeObject(msg));
        }

        public void SendTaskbarIslandToWeb()
        {
            // The taskbar mod is drawn by the Velvet Desktop dock now; the island behind the Windows taskbar is unused.
            SetTaskbarIslandMode(null);
        }

        public void UpdateWidget(DesktopWidgetModel widget)
        {
            if (widget == null) return;
            Dispatcher.Invoke(() =>
            {
                var idx = loadedWidgets.FindIndex(w => w.Id == widget.Id);
                if (idx >= 0) loadedWidgets[idx] = widget;
                else loadedWidgets.Add(widget);

                EnrichFolderAppsIcons(new[] { widget });

                if (isWebViewInitialized && WidgetsWebView?.CoreWebView2 != null)
                {
                    var msg = new
                    {
                        action = "update_widget",
                        widget = widget
                    };
                    WidgetsWebView.CoreWebView2.PostWebMessageAsString(JsonConvert.SerializeObject(msg));
                }
            });
        }

        private void SendAllWidgetsToWeb()
        {
            if (WidgetsWebView?.CoreWebView2 == null) return;
            var list = DesktopWidgetsService.LoadWidgets();
            if (list != null)
            {
                loadedWidgets.Clear();
                loadedWidgets.AddRange(list);
            }
            EnrichFolderAppsIcons(loadedWidgets);
            Logger.Info($"Posting load_widgets message to WebView2: {loadedWidgets.Count(w => w.IsActive)} active out of {loadedWidgets.Count} total widgets.");
            var msg = new
            {
                action = "load_widgets",
                widgets = loadedWidgets
            };
            WidgetsWebView.CoreWebView2.PostWebMessageAsString(JsonConvert.SerializeObject(msg));
        }

        private static void EnrichFolderAppsIcons(IEnumerable<DesktopWidgetModel> widgets)
        {
            if (widgets == null) return;
            foreach (var w in widgets)
            {
                if (w?.FolderApps != null)
                {
                    foreach (var app in w.FolderApps)
                    {
                        if (string.IsNullOrEmpty(app.IconBase64))
                        {
                            app.IconBase64 = ResolveAppIconBase64(app.ExePath, app.Name);
                        }
                    }
                }
            }
        }

        private static string ResolveAppIconBase64(string exePath, string appName = null)
        {
            try
            {
                string targetPath = exePath;
                var desktop = Environment.GetFolderPath(Environment.SpecialFolder.Desktop);

                // If file doesn't exist directly, search desktop by loose name
                if ((string.IsNullOrWhiteSpace(targetPath) || !File.Exists(targetPath)) && Directory.Exists(desktop))
                {
                    var queryName = !string.IsNullOrWhiteSpace(appName) ? appName : Path.GetFileNameWithoutExtension(exePath);
                    if (!string.IsNullOrWhiteSpace(queryName))
                    {
                        var cleanWords = queryName.Split(new[] { ' ', '.', '_', '-', '®', '™' }, StringSplitOptions.RemoveEmptyEntries)
                                                  .Where(w => w.Length >= 2).ToArray();
                        var files = Directory.GetFiles(desktop, "*.*");
                        foreach (var f in files)
                        {
                            var fname = Path.GetFileNameWithoutExtension(f);
                            if (cleanWords.Length > 0 && cleanWords.All(w => fname.IndexOf(w, StringComparison.OrdinalIgnoreCase) >= 0))
                            {
                                targetPath = f;
                                break;
                            }
                        }
                    }
                }

                if (string.IsNullOrWhiteSpace(targetPath)) return null;

                string iconFile = null;
                if (targetPath.EndsWith(".url", StringComparison.OrdinalIgnoreCase))
                {
                    if (File.Exists(targetPath))
                    {
                        var lines = File.ReadAllLines(targetPath);
                        foreach (var l in lines)
                        {
                            if (l.StartsWith("IconFile=", StringComparison.OrdinalIgnoreCase))
                            {
                                var cand = l.Substring("IconFile=".Length).Trim();
                                if (cand.Contains(","))
                                {
                                    cand = cand.Substring(0, cand.IndexOf(',')).Trim();
                                }
                                if (File.Exists(cand))
                                {
                                    iconFile = cand;
                                    break;
                                }
                            }
                        }
                    }
                }
                else if (targetPath.EndsWith(".ico", StringComparison.OrdinalIgnoreCase) && File.Exists(targetPath))
                {
                    iconFile = targetPath;
                }

                if (iconFile != null && File.Exists(iconFile))
                {
                    if (iconFile.EndsWith(".ico", StringComparison.OrdinalIgnoreCase))
                    {
                        using var ico = new System.Drawing.Icon(iconFile, 64, 64);
                        using var bmp = ico.ToBitmap();
                        using var ms = new MemoryStream();
                        bmp.Save(ms, System.Drawing.Imaging.ImageFormat.Png);
                        return "data:image/png;base64," + Convert.ToBase64String(ms.ToArray());
                    }
                    else
                    {
                        using var ico = System.Drawing.Icon.ExtractAssociatedIcon(iconFile);
                        if (ico != null)
                        {
                            using var bmp = ico.ToBitmap();
                            using var ms = new MemoryStream();
                            bmp.Save(ms, System.Drawing.Imaging.ImageFormat.Png);
                            return "data:image/png;base64," + Convert.ToBase64String(ms.ToArray());
                        }
                    }
                }

                if (File.Exists(targetPath))
                {
                    using var ico = System.Drawing.Icon.ExtractAssociatedIcon(targetPath);
                    if (ico != null)
                    {
                        using var bmp = ico.ToBitmap();
                        using var ms = new MemoryStream();
                        bmp.Save(ms, System.Drawing.Imaging.ImageFormat.Png);
                        return "data:image/png;base64," + Convert.ToBase64String(ms.ToArray());
                    }
                }
            }
            catch { }
            return null;
        }
    }
}
