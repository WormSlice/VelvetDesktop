using Lively.Models;
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;

namespace Lively.Services.Mods
{
    /// <summary>
    /// "Explorador translúcido": every File Explorer window turns into tinted glass. Behind each one sits a window of
    /// ours with a blurred, tinted acrylic that follows it (position, size, order, minimise, virtual desktops), and the
    /// Explorer window itself is made partly transparent with the public layered-window API, so the glass shows
    /// through it. Everything is done from our process; turning the mod off gives each window back its old style.
    /// </summary>
    public static class ExplorerBackdropService
    {
        public const string ModId = "wallpaperly.mod.explorer.backdrop";
        private const int GWL_EXSTYLE = -20, WS_EX_LAYERED = 0x80000;
        private const uint EVENT_SYSTEM_FOREGROUND = 0x0003, EVENT_SYSTEM_MINIMIZESTART = 0x0016, EVENT_SYSTEM_MINIMIZEEND = 0x0017,
            EVENT_OBJECT_CREATE = 0x8000, EVENT_OBJECT_DESTROY = 0x8001, EVENT_OBJECT_SHOW = 0x8002,
            EVENT_OBJECT_REORDER = 0x8004, EVENT_OBJECT_LOCATIONCHANGE = 0x800B, EVENT_OBJECT_CLOAKED = 0x8017, EVENT_OBJECT_UNCLOAKED = 0x8018;

        // The glass tints, and how much of the Explorer window stays opaque.
        private static readonly Dictionary<string, Color> tints = new()
        {
            ["Negro"] = Color.FromArgb(150, 8, 8, 10),
            ["Grafito"] = Color.FromArgb(135, 32, 34, 38),
            ["Azul noche"] = Color.FromArgb(140, 10, 20, 48),
            ["Morado"] = Color.FromArgb(140, 36, 14, 52),
            ["Vino"] = Color.FromArgb(140, 48, 10, 20),
        };
        private static readonly Dictionary<string, byte> levels = new() { ["poco"] = 232, ["medio"] = 212, ["muy"] = 188 };

        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private static readonly Dictionary<IntPtr, Glass> windows = new();
        private static readonly List<IntPtr> hooks = new();
        private static WinEventProc proc;
        private static Color tint;
        private static byte alpha;

        public static void Apply(DesktopModModel mod) => OnUi(() =>
        {
            if (!mod.IsEnabled)
            {
                Stop();
                return;
            }
            var theme = mod.SelectedTheme ?? "";
            tint = tints["Grafito"];
            foreach (var (name, color) in tints)
                if (theme.StartsWith(name)) tint = color;
            alpha = levels["medio"];
            foreach (var (word, value) in levels)
                if (theme.Contains(word + " transparente")) alpha = value;

            if (hooks.Count == 0)
            {
                // Out-of-context hooks: the events come to this thread; nothing is loaded into Explorer.
                proc = OnWinEvent;
                foreach (var (min, max) in new[] { (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND), (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
                    (EVENT_OBJECT_CREATE, EVENT_OBJECT_REORDER), (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE), (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED) })
                    hooks.Add(SetWinEventHook(min, max, IntPtr.Zero, proc, 0, 0, 0));
            }
            foreach (var g in windows.Values)
                g.Style(tint, alpha);
            EnumWindows((h, _) => { if (IsExplorer(h)) Track(h); return true; }, IntPtr.Zero);
        });

        public static void Stop() => OnUi(() =>
        {
            foreach (var h in hooks)
                UnhookWinEvent(h);
            hooks.Clear();
            foreach (var g in windows.Values)
                g.Release();
            windows.Clear();
        });

        private static void OnWinEvent(IntPtr hook, uint ev, IntPtr hwnd, int idObject, int idChild, uint thread, uint time)
        {
            if (idObject != 0 || hooks.Count == 0)
                return;
            if (windows.TryGetValue(hwnd, out var glass))
            {
                if (ev == EVENT_OBJECT_DESTROY || !IsWindow(hwnd))
                {
                    glass.Release();
                    windows.Remove(hwnd);
                }
                else
                    glass.Sync();
            }
            else if ((ev == EVENT_OBJECT_SHOW || ev == EVENT_OBJECT_CREATE) && IsExplorer(hwnd, ev == EVENT_OBJECT_SHOW))
                Track(hwnd);
            // Another window came forward: every glass goes back right under its Explorer window.
            if (ev == EVENT_SYSTEM_FOREGROUND || ev == EVENT_OBJECT_REORDER)
                foreach (var g in windows.Values)
                    g.Sync();
        }

        private static void Track(IntPtr hwnd)
        {
            if (windows.ContainsKey(hwnd))
                return;
            try
            {
                var g = new Glass(hwnd);
                windows[hwnd] = g;
                g.Style(tint, alpha);
                g.Sync();
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Explorer glass failed");
            }
        }

        /// <summary>The tinted, blurred window that sits right behind one Explorer window.</summary>
        private sealed class Glass
        {
            private readonly IntPtr target;
            private readonly Window win;
            private readonly IntPtr hwnd;
            private readonly int oldExStyle;
            private readonly bool hadAlpha;
            private readonly byte oldAlpha;

            public Glass(IntPtr target)
            {
                this.target = target;
                oldExStyle = GetWindowLong(target, GWL_EXSTYLE);
                hadAlpha = (oldExStyle & WS_EX_LAYERED) != 0 && GetLayeredWindowAttributes(target, out _, out oldAlpha, out uint flags) && (flags & 2) != 0;
                win = new Window
                {
                    WindowStyle = WindowStyle.None,
                    ResizeMode = ResizeMode.NoResize,
                    ShowInTaskbar = false,
                    ShowActivated = false,
                    Background = Brushes.Transparent,
                    Title = "Velvet Desktop Explorer Glass",
                    Left = -32000,
                    Top = -32000,
                    Width = 10,
                    Height = 10,
                };
                hwnd = new WindowInteropHelper(win).EnsureHandle();
                if (HwndSource.FromHwnd(hwnd)?.CompositionTarget is HwndTarget t)
                    t.BackgroundColor = Colors.Transparent;
                SetWindowLong(hwnd, GWL_EXSTYLE, GetWindowLong(hwnd, GWL_EXSTYLE) | 0x08000000 | 0x80 | 0x20); // NOACTIVATE | TOOLWINDOW | TRANSPARENT
                var m = new MARGINS { l = -1, r = -1, t = -1, b = -1 };
                DwmExtendFrameIntoClientArea(hwnd, ref m);
                int none = unchecked((int)0xFFFFFFFE), round = 2, noBackdrop = 1;
                DwmSetWindowAttribute(hwnd, 34, ref none, sizeof(int));  // no outline: Explorer draws its own
                DwmSetWindowAttribute(hwnd, 33, ref round, sizeof(int)); // round corners like Explorer's
                DwmSetWindowAttribute(hwnd, 38, ref noBackdrop, sizeof(int));
            }

            public void Style(Color c, byte a)
            {
                // Acrylic blur with our tint; unlike the system backdrop it does not depend on the window being active.
                var accent = new ACCENT { State = 4 /* ACRYLICBLURBEHIND */, Flags = 2, Color = (uint)(c.A << 24 | c.B << 16 | c.G << 8 | c.R) };
                int size = Marshal.SizeOf(accent);
                var ptr = Marshal.AllocHGlobal(size);
                try
                {
                    Marshal.StructureToPtr(accent, ptr, false);
                    var data = new WCA_DATA { Attribute = 19, Data = ptr, Size = size };
                    SetWindowCompositionAttribute(hwnd, ref data);
                }
                finally { Marshal.FreeHGlobal(ptr); }
                SetWindowLong(target, GWL_EXSTYLE, GetWindowLong(target, GWL_EXSTYLE) | WS_EX_LAYERED);
                SetLayeredWindowAttributes(target, 0, a, 2 /* LWA_ALPHA */);
            }

            public void Sync()
            {
                bool cloaked = DwmGetWindowAttribute(target, 14, out int cl, sizeof(int)) == 0 && cl != 0;
                if (!IsWindowVisible(target) || IsIconic(target) || cloaked ||
                    DwmGetWindowAttribute(target, 9 /* EXTENDED_FRAME_BOUNDS */, out RECT r, Marshal.SizeOf<RECT>()) != 0)
                {
                    ShowWindow(hwnd, 0);
                    return;
                }
                // Right under its Explorer window, the size of what Explorer draws.
                SetWindowPos(hwnd, target, r.Left, r.Top, r.Right - r.Left, r.Bottom - r.Top, 0x0010 | 0x0040); // NOACTIVATE | SHOWWINDOW
            }

            public void Release()
            {
                if (IsWindow(target))
                {
                    if (hadAlpha)
                        SetLayeredWindowAttributes(target, 0, oldAlpha, 2);
                    else
                        SetWindowLong(target, GWL_EXSTYLE, oldExStyle);
                }
                win.Close();
            }
        }

        private static bool IsExplorer(IntPtr hwnd, bool visible = true)
        {
            var sb = new StringBuilder(32);
            return GetClassName(hwnd, sb, sb.Capacity) > 0 && sb.ToString() == "CabinetWClass" && (!visible || IsWindowVisible(hwnd));
        }

        private static void OnUi(Action action)
        {
            var app = Application.Current;
            if (app == null) return;
            if (app.Dispatcher.CheckAccess()) action(); else app.Dispatcher.BeginInvoke(action);
        }

        [StructLayout(LayoutKind.Sequential)] private struct MARGINS { public int l, r, t, b; }
        [StructLayout(LayoutKind.Sequential)] private struct RECT { public int Left, Top, Right, Bottom; }
        [StructLayout(LayoutKind.Sequential)] private struct ACCENT { public int State, Flags; public uint Color; public int Animation; }
        [StructLayout(LayoutKind.Sequential)] private struct WCA_DATA { public int Attribute; public IntPtr Data; public int Size; }

        private delegate void WinEventProc(IntPtr hook, uint ev, IntPtr hwnd, int idObject, int idChild, uint thread, uint time);
        private delegate bool EnumProc(IntPtr hwnd, IntPtr lParam);
        [DllImport("user32.dll")] private static extern IntPtr SetWinEventHook(uint min, uint max, IntPtr module, WinEventProc proc, uint pid, uint tid, uint flags);
        [DllImport("user32.dll")] private static extern bool UnhookWinEvent(IntPtr hook);
        [DllImport("user32.dll")] private static extern bool EnumWindows(EnumProc proc, IntPtr lParam);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetClassName(IntPtr hwnd, StringBuilder sb, int max);
        [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool IsWindow(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool IsIconic(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool ShowWindow(IntPtr hwnd, int cmd);
        [DllImport("user32.dll")] private static extern int GetWindowLong(IntPtr hwnd, int index);
        [DllImport("user32.dll")] private static extern int SetWindowLong(IntPtr hwnd, int index, int value);
        [DllImport("user32.dll")] private static extern bool SetLayeredWindowAttributes(IntPtr hwnd, uint key, byte alpha, uint flags);
        [DllImport("user32.dll")] private static extern bool GetLayeredWindowAttributes(IntPtr hwnd, out uint key, out byte alpha, out uint flags);
        [DllImport("user32.dll")] private static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
        [DllImport("user32.dll")] private static extern int SetWindowCompositionAttribute(IntPtr hwnd, ref WCA_DATA data);
        [DllImport("dwmapi.dll")] private static extern int DwmExtendFrameIntoClientArea(IntPtr hwnd, ref MARGINS m);
        [DllImport("dwmapi.dll")] private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);
        [DllImport("dwmapi.dll")] private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out int value, int size);
        [DllImport("dwmapi.dll")] private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out RECT value, int size);
    }
}
