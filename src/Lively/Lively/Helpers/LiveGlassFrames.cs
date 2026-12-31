using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Windows;
using Microsoft.Extensions.DependencyInjection;

namespace Lively.Helpers
{
    /// <summary>
    /// "Cristal en vivo" for windows floating over the desktop (widgets, Dock, menu bar): the moving wallpaper behind
    /// each glass area, as a JPEG data URL for the page's Liquid Glass (LiquidGlass.setLiveRegions).
    /// It reads the wallpaper window itself (PrintWindow with PW_RENDERFULLCONTENT, which also renders GPU content
    /// such as mpv and WebView2), not the screen: the glass windows stay in screenshots and recordings, where hiding
    /// them from capture (WDA_EXCLUDEFROMCAPTURE) cut them out of every screenshot, OBS stream and video call.
    /// </summary>
    public static class LiveGlassFrames
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private static readonly ImageCodecInfo Jpeg = ImageCodecInfo.GetImageEncoders().First(c => c.FormatID == ImageFormat.Jpeg.Guid);
        /// <summary>One read of a wallpaper serves every glass window for this long (~15 fps; the read waits on the GPU).</summary>
        public const int FrameMs = 66;

        private static readonly object gate = new();
        private static readonly Dictionary<IntPtr, (Bitmap bmp, RECT rect, long at)> frames = new();

        /// <param name="rects">Glass areas in DIP, relative to the window.</param>
        /// <param name="originX">Window left, physical pixels.</param>
        /// <param name="originY">Window top, physical pixels.</param>
        /// <returns>{ x, y, w, h, src } per area, in the page's coordinates; areas with nothing readable under them are left out.</returns>
        public static List<object> Capture(IEnumerable<Rect> rects, double originX, double originY, double dpi)
        {
            using var args = new EncoderParameters(1);
            args.Param[0] = new EncoderParameter(System.Drawing.Imaging.Encoder.Quality, 70L);
            var items = new List<object>();
            var walls = WallpaperWindows();
            var stack = WindowsTopToBottom();
            foreach (var r in rects)
            {
                int x = (int)Math.Round(originX + r.X * dpi), y = (int)Math.Round(originY + r.Y * dpi);
                int w = Math.Max(2, (int)Math.Round(r.Width * dpi)), h = Math.Max(2, (int)Math.Round(r.Height * dpi));
                int cx = x + w / 2, cy = y + h / 2;
                using var bmp = new Bitmap(w, h, PixelFormat.Format24bppRgb);
                bool drawn = false;
                using (var g = Graphics.FromImage(bmp))
                {
                    // The wallpaper first, then the app window that covers this spot (the island sits over apps).
                    var top = stack.FirstOrDefault(wh => Contains(wh, cx, cy));
                    // A full-screen window (a game, a video) is read only through the GPU capture, which does not
                    // stall it; PrintWindow would cost it frames, so without it the glass shows a neutral dark tint.
                    if (top != IntPtr.Zero && IsFullScreen(top) && CaptureOf(top) == null)
                    {
                        g.Clear(System.Drawing.Color.FromArgb(28, 28, 32));
                        drawn = true;
                        top = IntPtr.Zero;
                        goto done;
                    }
                    // A window that covers the whole area hides the wallpaper: no need to read it.
                    bool covered = top != IntPtr.Zero && VisibleRect(top, out var tr) && tr.L <= x && tr.T <= y && tr.R >= x + w && tr.B >= y + h;
                    var wall = covered ? IntPtr.Zero : walls.FirstOrDefault(wh => Contains(wh, cx, cy));
                    if (wall != IntPtr.Zero)
                        drawn |= DrawFrom(wall, g, x, y, w, h);
                    if (top != IntPtr.Zero)
                        drawn |= DrawFrom(top, g, x, y, w, h);
                    done:;
                }
                if (!drawn)
                    continue;
                using var ms = new MemoryStream();
                bmp.Save(ms, Jpeg, args);
                items.Add(new { x = r.X, y = r.Y, w = r.Width, h = r.Height, lum = Luminance(bmp), src = "data:image/jpeg;base64," + Convert.ToBase64String(ms.ToArray()) });
            }
            return items;
        }

        /// <summary>Average brightness (0-1) of what is behind a piece: its text goes dark over light content.</summary>
        private static double Luminance(Bitmap bmp)
        {
            double sum = 0;
            int n = 0;
            for (int i = 1; i <= 6; i++)
                for (int j = 1; j <= 3; j++)
                {
                    var c = bmp.GetPixel(bmp.Width * i / 7, bmp.Height * j / 4);
                    sum += (0.2126 * c.R + 0.7152 * c.G + 0.0722 * c.B) / 255;
                    n++;
                }
            return Math.Round(sum / n, 3);
        }

        private static bool IsFullScreen(IntPtr hwnd)
        {
            if (!GetWindowRect(hwnd, out var r))
                return false;
            var mon = System.Windows.Forms.Screen.FromHandle(hwnd).Bounds;
            return r.L <= mon.Left && r.T <= mon.Top && r.R >= mon.Right && r.B >= mon.Bottom;
        }

        /// <summary>The window's visible bounds: without the invisible resize border, which nothing draws.</summary>
        private static bool VisibleRect(IntPtr hwnd, out RECT r) =>
            DwmGetWindowAttribute(hwnd, 9 /* DWMWA_EXTENDED_FRAME_BOUNDS */, out r, Marshal.SizeOf<RECT>()) == 0 || GetWindowRect(hwnd, out r);

        private static bool Contains(IntPtr hwnd, int x, int y) => GetWindowRect(hwnd, out var r) && x >= r.L && x < r.R && y >= r.T && y < r.B;

        /// <summary>
        /// Visible app windows from the front to the back, without Velvet Desktop's own (island, Dock, widgets), the
        /// desktop and click-through overlays: what a glass piece over the screen actually has behind it.
        /// </summary>
        private static List<IntPtr> WindowsTopToBottom()
        {
            var list = new List<IntPtr>();
            int self = Environment.ProcessId;
            EnumWindows((h, _) =>
            {
                if (!IsWindowVisible(h) || IsIconic(h))
                    return true;
                GetWindowThreadProcessId(h, out int pid);
                if (pid == self)
                    return true;
                long ex = GetWindowLongPtr(h, GWL_EXSTYLE).ToInt64();
                // Click-through overlays, tool windows and always-on-top layers (the screenshot tool's frozen
                // screen, flyouts...) are not "behind" the glass, and reading them again and again stalls them.
                if ((ex & (WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST)) != 0)
                    return true;
                string name;
                lock (processNames)
                {
                    if (!processNames.TryGetValue(pid, out name))
                    {
                        try { name = System.Diagnostics.Process.GetProcessById(pid).ProcessName; } catch { name = ""; }
                        if (processNames.Count > 512) processNames.Clear();
                        processNames[pid] = name;
                    }
                }
                if (name.Length == 0 || ShellProcesses.Contains(name))
                    return true;
                if (DwmGetWindowAttribute(h, DWMWA_CLOAKED, out int cloaked, sizeof(int)) == 0 && cloaked != 0)
                    return true;
                var cls = new System.Text.StringBuilder(64);
                GetClassName(h, cls, 64);
                var c = cls.ToString();
                if (c is "Progman" or "WorkerW" or "Shell_TrayWnd" or "Shell_SecondaryTrayWnd")
                    return true;
                list.Add(h);
                return true;
            }, IntPtr.Zero);
            return list;
        }

        private static readonly Dictionary<IntPtr, WgcCapture> captures = new();
        private static readonly HashSet<IntPtr> uncapturable = new();

        /// <summary>
        /// The GPU capture of a window (the wallpaper through the desktop window that holds it): frames at the
        /// content's own rate. Null where it is not available; PrintWindow is used then.
        /// </summary>
        private static WgcCapture CaptureOf(IntPtr hwnd)
        {
            var root = GetAncestor(hwnd, GA_ROOT);
            if (root == IntPtr.Zero)
                root = hwnd;
            lock (captures)
            {
                long now = Environment.TickCount64;
                foreach (var k in captures.Where(k => now - k.Value.LastUsed > 3000 || !IsWindow(k.Key)).Select(k => k.Key).ToArray())
                {
                    captures[k].Dispose();
                    captures.Remove(k);
                }
                if (captures.TryGetValue(root, out var c))
                    return c;
                if (uncapturable.Contains(root))
                    return null;
                c = WgcCapture.TryCreate(root);
                if (c == null)
                {
                    if (uncapturable.Count > 256) uncapturable.Clear();
                    uncapturable.Add(root);
                    return null;
                }
                captures[root] = c;
                return c;
            }
        }

        /// <summary>Draws the part of a window under a screen area (physical pixels), from its latest read.</summary>
        private static bool DrawFrom(IntPtr hwnd, Graphics g, int x, int y, int w, int h)
        {
            var cap = CaptureOf(hwnd);
            if (cap != null)
            {
                var area = new Rectangle(x, y, w, h);
                cap.Want(area);
                lock (cap.Sync)
                {
                    if (cap.Frame != null)
                    {
                        var fr = cap.FrameRect;
                        var part = Rectangle.Intersect(area, fr);
                        if (part.Width > 0 && part.Height > 0)
                        {
                            g.DrawImage(cap.Frame, new Rectangle(part.X - x, part.Y - y, part.Width, part.Height),
                                new Rectangle(part.X - fr.X, part.Y - fr.Y, part.Width, part.Height), GraphicsUnit.Pixel);
                            return true;
                        }
                    }
                }
                // The first frame is on its way (a few ms). No PrintWindow meanwhile: on a game it would stall it.
                return false;
            }
            lock (gate)
            {
                if (!Refresh(hwnd, out var f))
                    return false;
                var area = new Rectangle(x, y, w, h);
                area.Intersect(new Rectangle(f.rect.L, f.rect.T, f.bmp.Width, f.bmp.Height));
                if (area.Width < 1 || area.Height < 1)
                    return false;
                g.DrawImage(f.bmp, new Rectangle(area.X - x, area.Y - y, area.Width, area.Height),
                    new Rectangle(area.X - f.rect.L, area.Y - f.rect.T, area.Width, area.Height), GraphicsUnit.Pixel);
                return true;
            }
        }

        private static IntPtr[] WallpaperWindows()
        {
            try
            {
                return App.Services.GetRequiredService<Core.IDesktopCore>().Wallpapers.ToArray()
                    .Select(wp => wp.Handle).Where(h => h != IntPtr.Zero).ToArray();
            }
            catch
            {
                return Array.Empty<IntPtr>();
            }
        }

        /// <summary>The window's latest read (at most <see cref="FrameMs"/> old); call under <see cref="gate"/>.</summary>
        private static bool Refresh(IntPtr hwnd, out (Bitmap bmp, RECT rect, long at) f)
        {
            {
                long now = Environment.TickCount64;
                if (!frames.TryGetValue(hwnd, out f) || now - f.at >= FrameMs)
                {
                    if (!GetWindowRect(hwnd, out var wr) || wr.R - wr.L < 2 || wr.B - wr.T < 2)
                        return false;
                    var bmp = f.bmp != null && f.bmp.Width == wr.R - wr.L && f.bmp.Height == wr.B - wr.T
                        ? f.bmp : new Bitmap(wr.R - wr.L, wr.B - wr.T, PixelFormat.Format32bppRgb);
                    bool ok;
                    using (var g = Graphics.FromImage(bmp))
                    {
                        var dc = g.GetHdc();
                        ok = PrintWindow(hwnd, dc, PW_RENDERFULLCONTENT);
                        g.ReleaseHdc(dc);
                    }
                    if (!ok)
                    {
                        if (bmp != f.bmp) bmp.Dispose();
                        return false;
                    }
                    if (f.bmp != null && f.bmp != bmp)
                        f.bmp.Dispose();
                    // Windows that closed or are no longer behind any glass: drop their frames (each is a full window).
                    foreach (var stale in frames.Where(k => k.Key != hwnd && (!IsWindow(k.Key) || now - k.Value.at > 3000)).Select(k => k.Key).ToArray())
                    {
                        frames[stale].bmp?.Dispose();
                        frames.Remove(stale);
                    }
                    f = (bmp, wr, now);
                    frames[hwnd] = f;
                }
                return f.bmp != null;
            }
        }

        private const uint PW_RENDERFULLCONTENT = 0x2;
        [StructLayout(LayoutKind.Sequential)] private struct RECT { public int L, T, R, B; }
        [DllImport("user32.dll")] private static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
        [DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
        [DllImport("user32.dll")] private static extern bool IsWindow(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern IntPtr GetAncestor(IntPtr hwnd, uint flags);
        private const uint GA_ROOT = 2;
        private delegate bool EnumProc(IntPtr hwnd, IntPtr lParam);
        [DllImport("user32.dll")] private static extern bool EnumWindows(EnumProc proc, IntPtr lParam);
        [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool IsIconic(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern int GetWindowThreadProcessId(IntPtr hwnd, out int pid);
        [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")] private static extern IntPtr GetWindowLongPtr(IntPtr hwnd, int index);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetClassName(IntPtr hwnd, System.Text.StringBuilder name, int max);
        [DllImport("dwmapi.dll")] private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out int value, int size);
        [DllImport("dwmapi.dll")] private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out RECT value, int size);
        private const int GWL_EXSTYLE = -20, DWMWA_CLOAKED = 14;
        private const long WS_EX_TRANSPARENT = 0x20, WS_EX_TOOLWINDOW = 0x80, WS_EX_TOPMOST = 0x8;
        private static readonly HashSet<string> ShellProcesses = new(StringComparer.OrdinalIgnoreCase)
        {
            "ScreenClippingHost", "SnippingTool", "ShellExperienceHost", "StartMenuExperienceHost", "SearchHost",
            "TextInputHost", "ShellHost", "LockApp"
        };
        private static readonly Dictionary<int, string> processNames = new();
    }
}
