using Lively.Models;
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows;
using System.Windows.Threading;

namespace Lively.Services.Mods
{
    /// <summary>
    /// "Explorador translúcido": gives File Explorer windows an acrylic / Mica backdrop through the public DWM API,
    /// called from our process (nothing runs inside Explorer). Explorer paints its header (tabs, address bar,
    /// command bar) over the system backdrop, so that part turns see-through. Each window gets its own original
    /// backdrop back when the mod is turned off.
    /// </summary>
    public static class ExplorerBackdropService
    {
        public const string ModId = "wallpaperly.mod.explorer.backdrop";
        private const int DWMWA_SYSTEMBACKDROP_TYPE = 38;
        private const uint EVENT_OBJECT_SHOW = 0x8002, EVENT_SYSTEM_FOREGROUND = 0x0003, WINEVENT_OUTOFCONTEXT = 0;

        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private static readonly Dictionary<IntPtr, int> original = new();
        private static WinEventProc proc;
        private static IntPtr showHook, fgHook;
        private static int backdrop;
        private static bool loggedFailure;

        public static void Apply(DesktopModModel mod) => OnUi(() =>
        {
            int wanted = !mod.IsEnabled ? 0 : (mod.SelectedTheme ?? "").Contains("Mica Alt") ? 4 : (mod.SelectedTheme ?? "").StartsWith("Mica") ? 2 : 3;
            if (wanted == 0)
            {
                Stop();
                return;
            }
            backdrop = wanted;
            if (showHook == IntPtr.Zero)
            {
                // Out-of-context hooks: the events are delivered to this thread, nothing is loaded into Explorer.
                proc = OnWinEvent;
                showHook = SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, IntPtr.Zero, proc, 0, 0, WINEVENT_OUTOFCONTEXT);
                fgHook = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, IntPtr.Zero, proc, 0, 0, WINEVENT_OUTOFCONTEXT);
            }
            EnumWindows((h, _) => { if (IsExplorer(h)) Set(h); return true; }, IntPtr.Zero);
        });

        public static void Stop() => OnUi(() =>
        {
            if (showHook != IntPtr.Zero) UnhookWinEvent(showHook);
            if (fgHook != IntPtr.Zero) UnhookWinEvent(fgHook);
            showHook = fgHook = IntPtr.Zero;
            foreach (var (h, value) in original)
            {
                int v = value;
                if (IsWindow(h))
                    DwmSetWindowAttribute(h, DWMWA_SYSTEMBACKDROP_TYPE, ref v, sizeof(int));
            }
            original.Clear();
        });

        private static void OnWinEvent(IntPtr hook, uint ev, IntPtr hwnd, int idObject, int idChild, uint thread, uint time)
        {
            if (idObject != 0 || !IsExplorer(hwnd))
                return;
            Set(hwnd);
            // A new window sets up its own look while it opens: apply again once it has settled.
            if (ev == EVENT_OBJECT_SHOW)
            {
                var timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(900) };
                timer.Tick += (s, e) => { timer.Stop(); if (showHook != IntPtr.Zero) Set(hwnd); };
                timer.Start();
            }
        }

        private static void Set(IntPtr hwnd)
        {
            if (!original.ContainsKey(hwnd))
            {
                original[hwnd] = DwmGetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, out int current, sizeof(int)) == 0 ? current : 0;
                // Forget windows that are gone so the table does not grow forever.
                foreach (var h in new List<IntPtr>(original.Keys))
                    if (!IsWindow(h)) original.Remove(h);
            }
            int v = backdrop;
            int hr = DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, ref v, sizeof(int));
            if (hr != 0 && !loggedFailure)
            {
                loggedFailure = true;
                Logger.Warn($"Explorer backdrop: DwmSetWindowAttribute failed (0x{hr:X8}).");
            }
        }

        private static bool IsExplorer(IntPtr hwnd)
        {
            var sb = new StringBuilder(32);
            return GetClassName(hwnd, sb, sb.Capacity) > 0 && sb.ToString() == "CabinetWClass" && IsWindowVisible(hwnd);
        }

        private static void OnUi(Action action)
        {
            var app = Application.Current;
            if (app == null) return;
            if (app.Dispatcher.CheckAccess()) action(); else app.Dispatcher.BeginInvoke(action);
        }

        private delegate void WinEventProc(IntPtr hook, uint ev, IntPtr hwnd, int idObject, int idChild, uint thread, uint time);
        private delegate bool EnumProc(IntPtr hwnd, IntPtr lParam);
        [DllImport("user32.dll")] private static extern IntPtr SetWinEventHook(uint min, uint max, IntPtr module, WinEventProc proc, uint pid, uint tid, uint flags);
        [DllImport("user32.dll")] private static extern bool UnhookWinEvent(IntPtr hook);
        [DllImport("user32.dll")] private static extern bool EnumWindows(EnumProc proc, IntPtr lParam);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetClassName(IntPtr hwnd, StringBuilder sb, int max);
        [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool IsWindow(IntPtr hwnd);
        [DllImport("dwmapi.dll")] private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);
        [DllImport("dwmapi.dll")] private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out int value, int size);
    }
}
