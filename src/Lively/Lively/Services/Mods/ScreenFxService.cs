using Lively.Models;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Interop;

namespace Lively.Services.Mods
{
    /// <summary>
    /// "Animaciones de pantalla": a key combination plays an animation over the whole primary screen, taskbar included.
    /// The screen is captured, shown in a topmost window and broken apart on the GPU (page in assets\fx), then the
    /// window closes on the same picture, so the desktop seems to come back by itself. Nothing on the screen is touched.
    ///   Ctrl+Shift+1 (or F1)  sword strokes that shatter the screen like glass;  2  a black hole;  3  embers and ash.
    /// Not Ctrl+Alt: holding Ctrl+Alt puts the desktop widgets in edit mode.
    /// The black hole swallows things one by one, so it also gets the desktop icons, the widgets, our own bars, every
    /// window (each drawn on its own with PrintWindow) and the taskbar as separate layers, plus the wallpaper to show
    /// where they were.
    /// </summary>
    public static class ScreenFxService
    {
        public const string ModId = "wallpaperly.mod.screenfx";
        private const int HotkeyBase = 0x5760;
        private static readonly string[] effects = { "sword", "hole", "dust" };
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private static readonly string shotDir = Path.Combine(Path.GetTempPath(), "VelvetDesktopFx");
        private static HwndSource sink;
        private static bool functionKeys, busy;
        private static FxWindow current;

        public static void Apply(DesktopModModel mod) => Ui.Run(() =>
        {
            if (!mod.IsEnabled)
            {
                Stop();
                return;
            }
            bool fkeys = (mod.SelectedTheme ?? "").Contains("F1");
            if (sink != null && fkeys == functionKeys)
                return;
            if (sink == null)
            {
                sink = new HwndSource(new HwndSourceParameters("VelvetDesktopScreenFx") { ParentWindow = new IntPtr(-3) });
                sink.AddHook(WndProc);
            }
            else
                for (int i = 0; i < effects.Length; i++)
                    UnregisterHotKey(sink.Handle, HotkeyBase + i);
            functionKeys = fkeys;
            for (int i = 0; i < effects.Length; i++)
                if (!RegisterHotKey(sink.Handle, HotkeyBase + i, 0x0002 | 0x0004 | 0x4000 /* CTRL | SHIFT | NOREPEAT */, fkeys ? (uint)(0x70 + i) /* VK_F1.. */ : (uint)('1' + i)))
                    Logger.Warn($"Screen FX: Ctrl+Shift+{(fkeys ? "F" : "")}{i + 1} is taken by another app");
        });

        public static void Stop() => Ui.Run(() =>
        {
            if (sink == null)
                return;
            for (int i = 0; i < effects.Length; i++)
                UnregisterHotKey(sink.Handle, HotkeyBase + i);
            sink.Dispose();
            sink = null;
            current?.Close();
            current = null;
        });

        private static IntPtr WndProc(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam, ref bool handled)
        {
            int i = wParam.ToInt32() - HotkeyBase;
            if (msg != 0x0312 || i < 0 || i >= effects.Length)
                return IntPtr.Zero;
            handled = true;
            if (current == null && !busy)
                _ = Play(effects[i]);
            return IntPtr.Zero;
        }

        private static async Task Play(string effect)
        {
            busy = true;
            var clock = System.Diagnostics.Stopwatch.StartNew();
            try
            {
                int w = GetSystemMetrics(0), h = GetSystemMetrics(1);
                Logger.Info($"Screen FX: {effect} {w}x{h}");
                Directory.CreateDirectory(shotDir);
                foreach (var old in Directory.GetFiles(shotDir))
                    try { File.Delete(old); } catch { }
                var stamp = Environment.TickCount64.ToString();
                // The whole primary screen as it looks now.
                using (var bmp = new Bitmap(w, h, System.Drawing.Imaging.PixelFormat.Format32bppRgb))
                {
                    using (var g = Graphics.FromImage(bmp))
                        g.CopyFromScreen(0, 0, 0, 0, new System.Drawing.Size(w, h), CopyPixelOperation.SourceCopy);
                    SaveJpeg(bmp, Path.Combine(shotDir, $"shot{stamp}.jpg"));
                }
                string layers = null;
                if (effect == "hole")
                {
                    // Our own pieces are read here, on the UI thread; the windows and icons on a worker.
                    var widgets = Views.DesktopWidgetsOverlayWindow.Current?.WidgetRectsPx() ?? new List<Rectangle>();
                    var own = OwnBars(w, h);
                    var wall = GlassWallpaper.For(0, 0) is object o ? (string)JObject.FromObject(o)["url"] : null;
                    var job = Task.Run(() => Layers(stamp, w, h, widgets, own, wall));
                    // Never keep the user waiting: without the layers in time the page cuts the screen alone.
                    layers = await Task.WhenAny(job, Task.Delay(2500)) == job ? await job : null;
                    Logger.Info($"Screen FX: layers {(layers != null ? "ready" : "too slow")} in {clock.ElapsedMilliseconds} ms");
                }
                current = new FxWindow(effect, stamp, layers != null, w, h);
                current.Closed += (s, e) => current = null;
                current.Show();
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Screen FX failed to start");
                current = null;
            }
            finally
            {
                busy = false;
            }
        }

        private static void SaveJpeg(Bitmap bmp, string path)
        {
            var codec = Array.Find(ImageCodecInfo.GetImageEncoders(), c => c.FormatID == ImageFormat.Jpeg.Guid);
            using var p = new EncoderParameters(1);
            p.Param[0] = new EncoderParameter(System.Drawing.Imaging.Encoder.Quality, 92L);
            bmp.Save(path, codec, p);
        }

        /// <summary>The layers the black hole pulls one by one, written to layers.json for the page.</summary>
        private static string Layers(string stamp, int sw, int sh, List<Rectangle> widgets, List<Rectangle> own, string wall)
        {
            var screen = new Rectangle(0, 0, sw, sh);
            var items = new List<object>();
            var windows = new List<Rectangle>();
            int n = 0;
            uint self = (uint)Environment.ProcessId;
            // Windows, front to back (EnumWindows goes in z-order).
            EnumWindows((hwnd, _) =>
            {
                if (!IsWindowVisible(hwnd) || IsIconic(hwnd) || (DwmGetWindowAttribute(hwnd, 14, out int cloaked, 4) == 0 && cloaked != 0))
                    return true;
                GetWindowThreadProcessId(hwnd, out uint pid);
                var cls = new StringBuilder(64);
                GetClassName(hwnd, cls, cls.Capacity);
                var c = cls.ToString();
                if (pid == self || c is "Progman" or "WorkerW")
                    return true;
                if (DwmGetWindowAttribute(hwnd, 9, out RECT fb, Marshal.SizeOf<RECT>()) != 0)
                    return true;
                var r = Rectangle.Intersect(Rectangle.FromLTRB(fb.Left, fb.Top, fb.Right, fb.Bottom), screen);
                if (r.Width < 40 || r.Height < 24)
                    return true;
                bool taskbar = c is "Shell_TrayWnd" or "Shell_SecondaryTrayWnd";
                if (!taskbar && (GetWindowLong(hwnd, -20) & 0x80) != 0 && r.Width * r.Height < sw * sh / 50)
                    return true; // small tool windows (tooltips, flyout shells)
                string tex = taskbar || n >= 12 ? null : Snapshot(hwnd, fb, r, $"win{n}_{stamp}.jpg");
                if (tex != null) n++;
                items.Add(new { kind = taskbar ? "taskbar" : "window", x = r.X, y = r.Y, w = r.Width, h = r.Height, tex });
                if (!taskbar)
                    windows.Add(r);
                return true;
            }, IntPtr.Zero);

            bool Covered(Rectangle r) => windows.Exists(o => o.Contains(r.X + r.Width / 2, r.Y + r.Height / 2));
            foreach (var r in DesktopIcons())
                if (!Covered(r))
                    items.Add(new { kind = "icon", x = r.X, y = r.Y, w = r.Width, h = r.Height });
            foreach (var r in widgets)
                if (r.Width > 4 && r.Height > 4 && !Covered(r))
                    items.Add(new { kind = "widget", x = r.X, y = r.Y, w = r.Width, h = r.Height });
            foreach (var r in own)
                items.Add(new { kind = "velvet", x = r.X, y = r.Y, w = r.Width, h = r.Height });
            File.WriteAllText(Path.Combine(shotDir, $"layers{stamp}.json"), JsonConvert.SerializeObject(new { wall, items }));
            return "ok";
        }

        /// <summary>One window drawn on its own (what is behind other windows too), or null when it comes out black.</summary>
        private static string Snapshot(IntPtr hwnd, RECT frame, Rectangle visible, string name)
        {
            try
            {
                if (!GetWindowRect(hwnd, out var wr))
                    return null;
                int ww = wr.Right - wr.Left, wh = wr.Bottom - wr.Top;
                if (ww <= 0 || wh <= 0 || ww > 8000 || wh > 8000)
                    return null;
                using var full = new Bitmap(ww, wh, System.Drawing.Imaging.PixelFormat.Format32bppRgb);
                using (var g = Graphics.FromImage(full))
                {
                    var dc = g.GetHdc();
                    bool ok = PrintWindow(hwnd, dc, 2 /* PW_RENDERFULLCONTENT */);
                    g.ReleaseHdc(dc);
                    if (!ok)
                        return null;
                }
                // Only the part on screen, without the invisible resize border.
                var crop = new Rectangle(visible.X - wr.Left, visible.Y - wr.Top, visible.Width, visible.Height);
                crop.Intersect(new Rectangle(0, 0, ww, wh));
                if (crop.Width < 8 || crop.Height < 8)
                    return null;
                using var part = full.Clone(crop, full.PixelFormat);
                int dark = 0, samples = 0;
                for (int y = 1; y < 8; y++)
                    for (int x = 1; x < 8; x++, samples++)
                    {
                        var px = part.GetPixel(part.Width * x / 8, part.Height * y / 8);
                        if (px.R + px.G + px.B < 12) dark++;
                    }
                if (dark > samples * 0.9) // apps that cannot draw themselves elsewhere (some video, DRM)
                    return null;
                SaveJpeg(part, Path.Combine(shotDir, name));
                return name;
            }
            catch (Exception ex)
            {
                Logger.Warn($"Screen FX: window snapshot failed: {ex.Message}");
                return null;
            }
        }

        /// <summary>The desktop icons, through UI Automation (the same information a screen reader gets).</summary>
        private static List<Rectangle> DesktopIcons()
        {
            var list = new List<Rectangle>();
            try
            {
                IntPtr lv = IntPtr.Zero;
                EnumWindows((h, _) =>
                {
                    var view = FindWindowEx(h, IntPtr.Zero, "SHELLDLL_DefView", null);
                    if (view != IntPtr.Zero)
                        lv = FindWindowEx(view, IntPtr.Zero, "SysListView32", null);
                    return lv == IntPtr.Zero;
                }, IntPtr.Zero);
                if (lv == IntPtr.Zero || !IsWindowVisible(lv))
                    return list;
                var cache = new CacheRequest { TreeScope = TreeScope.Element | TreeScope.Children };
                cache.Add(AutomationElement.BoundingRectangleProperty);
                using (cache.Activate())
                {
                    var root = AutomationElement.FromHandle(lv);
                    foreach (AutomationElement item in root.CachedChildren)
                    {
                        var r = item.Cached.BoundingRectangle;
                        if (!r.IsEmpty && r.Width > 4 && r.Height > 4 && list.Count < 80)
                            list.Add(new Rectangle((int)r.X, (int)r.Y, (int)r.Width, (int)r.Height));
                    }
                }
            }
            catch (Exception ex)
            {
                Logger.Warn($"Screen FX: desktop icons unavailable: {ex.Message}");
            }
            return list;
        }

        /// <summary>Our own bars and pills (dock, island...): windows of this process cut to a shape.</summary>
        private static List<Rectangle> OwnBars(int sw, int sh)
        {
            var list = new List<Rectangle>();
            foreach (Window win in Application.Current.Windows)
            {
                if (!win.IsVisible || win is FxWindow)
                    continue;
                var h = new WindowInteropHelper(win).Handle;
                if (h == IntPtr.Zero || !GetWindowRect(h, out var wr))
                    continue;
                if (GetWindowRgnBox(h, out var box) is 2 or 3) // simple or complex region: the visible shape
                {
                    var r = Rectangle.Intersect(new Rectangle(wr.Left + box.Left, wr.Top + box.Top, box.Right - box.Left, box.Bottom - box.Top), new Rectangle(0, 0, sw, sh));
                    if (r.Width > 8 && r.Height > 8 && r.Width * r.Height < sw * sh / 3)
                        list.Add(r);
                }
            }
            return list;
        }

        /// <summary>
        /// Our windows that stay above everything (the island lifts itself to the top every moment) are hidden while an
        /// animation plays; it covers the screen with a picture that has them in it anyway.
        /// </summary>
        private static List<IntPtr> HideOwnWindows(IntPtr keep)
        {
            var hidden = new List<IntPtr>();
            uint self = (uint)Environment.ProcessId;
            EnumWindows((h, _) =>
            {
                GetWindowThreadProcessId(h, out uint pid);
                if (pid == self && h != keep && IsWindowVisible(h))
                {
                    ShowWindow(h, 0);
                    hidden.Add(h);
                }
                return true;
            }, IntPtr.Zero);
            return hidden;
        }

        private sealed class FxWindow : Window
        {
            private readonly WebView2 web = new();
            private readonly string effect, stamp;
            private readonly bool layers;
            private readonly int pw, ph;
            private IntPtr hwnd;
            private List<IntPtr> hidden = new();

            public FxWindow(string effect, string stamp, bool layers, int pw, int ph)
            {
                this.effect = effect;
                this.stamp = stamp;
                this.layers = layers;
                this.pw = pw;
                this.ph = ph;
                WindowStyle = WindowStyle.None;
                ResizeMode = ResizeMode.NoResize;
                ShowInTaskbar = false;
                ShowActivated = false;
                Topmost = true;
                Title = "Velvet Desktop Screen FX";
                Background = System.Windows.Media.Brushes.Black;
                // Off screen until the first frame (the screen itself) is drawn, so nothing flashes.
                Left = -32000;
                Top = -32000;
                Width = 400;
                Height = 300;
                Content = web;
                Loaded += async (s, e) =>
                {
                    try
                    {
                        // Full size before the page loads: it cuts the picture to the window's pixels.
                        SetWindowPos(hwnd, new IntPtr(-1), -32000, -32000, pw, ph, 0x0010);
                        await web.EnsureCoreWebView2Async(await Helpers.OverlayWebView.Environment);
                        var core = web.CoreWebView2;
                        core.Settings.AreDefaultContextMenusEnabled = false;
                        core.Settings.IsStatusBarEnabled = false;
                        core.Settings.IsZoomControlEnabled = false;
                        core.SetVirtualHostNameToFolderMapping("fx.wallpaperly", Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "assets", "fx"), CoreWebView2HostResourceAccessKind.Allow);
                        core.SetVirtualHostNameToFolderMapping("fxshot.wallpaperly", shotDir, CoreWebView2HostResourceAccessKind.Allow);
                        // The wallpaper picture the glass uses (where the swallowed things were).
                        Directory.CreateDirectory(StartMenu.StartMenuAppsProvider.CacheDir);
                        core.SetVirtualHostNameToFolderMapping("smcache.wallpaperly", StartMenu.StartMenuAppsProvider.CacheDir, CoreWebView2HostResourceAccessKind.Allow);
                        core.WebMessageReceived += OnMessage;
                        var q = $"effect={effect}&src={Uri.EscapeDataString($"https://fxshot.wallpaperly/shot{stamp}.jpg")}";
                        if (layers)
                            q += $"&layers={Uri.EscapeDataString($"https://fxshot.wallpaperly/layers{stamp}.json")}";
                        core.Navigate($"https://fx.wallpaperly/index.html?{q}");
                    }
                    catch (Exception ex)
                    {
                        Logger.Error(ex, "Screen FX: WebView2 failed to start");
                        Close();
                    }
                };
                // Safety net: never leave the screen covered.
                var guard = new System.Windows.Threading.DispatcherTimer { Interval = TimeSpan.FromSeconds(20) };
                guard.Tick += (s, e) => { guard.Stop(); Close(); };
                guard.Start();
                Closed += (s, e) =>
                {
                    guard.Stop();
                    foreach (var h in hidden)
                        if (IsWindow(h)) ShowWindow(h, 4 /* SHOWNOACTIVATE */);
                    hidden.Clear();
                    web.Dispose();
                };
            }

            protected override void OnSourceInitialized(EventArgs e)
            {
                base.OnSourceInitialized(e);
                hwnd = new WindowInteropHelper(this).Handle;
                SetWindowLong(hwnd, -20, GetWindowLong(hwnd, -20) | 0x08000000 | 0x80); // NOACTIVATE | TOOLWINDOW
                int none = unchecked((int)0xFFFFFFFE), noRound = 1;
                DwmSetWindowAttribute(hwnd, 34, ref none, sizeof(int)); // no Windows 11 outline
                DwmSetWindowAttribute(hwnd, 33, ref noRound, sizeof(int));
            }

            private void OnMessage(object sender, CoreWebView2WebMessageReceivedEventArgs e)
            {
                string action;
                try { action = (string)JObject.Parse(e.TryGetWebMessageAsString())["action"]; }
                catch { return; }
                if (action == "ready")
                {
                    Logger.Info("Screen FX: playing");
                    // Over everything, the taskbar included.
                    SetWindowPos(hwnd, new IntPtr(-1), 0, 0, pw, ph, 0x0010 | 0x0040); // NOACTIVATE | SHOWWINDOW
                    hidden = HideOwnWindows(hwnd);
                    web.CoreWebView2.PostWebMessageAsString("{\"action\":\"go\"}");
                }
                else if (action == "done")
                    Close();
                else if (action == "error")
                    Logger.Error($"Screen FX page: {e.TryGetWebMessageAsString()}");
                else if (action == "log")
                    Logger.Info($"Screen FX page: {e.TryGetWebMessageAsString()}");
            }
        }

        [StructLayout(LayoutKind.Sequential)] private struct RECT { public int Left, Top, Right, Bottom; }
        private delegate bool EnumProc(IntPtr hwnd, IntPtr lParam);
        [DllImport("user32.dll")] private static extern bool RegisterHotKey(IntPtr hwnd, int id, uint mods, uint vk);
        [DllImport("user32.dll")] private static extern bool UnregisterHotKey(IntPtr hwnd, int id);
        [DllImport("user32.dll")] private static extern int GetSystemMetrics(int index);
        [DllImport("user32.dll")] private static extern int GetWindowLong(IntPtr hwnd, int index);
        [DllImport("user32.dll")] private static extern int SetWindowLong(IntPtr hwnd, int index, int value);
        [DllImport("user32.dll")] private static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
        [DllImport("user32.dll")] private static extern bool EnumWindows(EnumProc proc, IntPtr lParam);
        [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool IsWindow(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool IsIconic(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool ShowWindow(IntPtr hwnd, int cmd);
        [DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr hwnd, out RECT r);
        [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetClassName(IntPtr hwnd, StringBuilder sb, int max);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string title);
        [DllImport("user32.dll")] private static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
        [DllImport("user32.dll")] private static extern int GetWindowRgnBox(IntPtr hwnd, out RECT box);
        [DllImport("dwmapi.dll")] private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);
        [DllImport("dwmapi.dll")] private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out int value, int size);
        [DllImport("dwmapi.dll")] private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out RECT value, int size);
    }
}
