using Lively.Services.StartMenu;
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace Lively.Services.Dock
{
    /// <summary>
    /// Knows which windows belong on a taskbar (same rules as Windows), groups them by app and reports changes.
    /// Window events use an out-of-context WinEvent hook: the callbacks run in our process, nothing is loaded
    /// into other applications.
    /// </summary>
    internal sealed class DockWindowTracker : IDisposable
    {
        public sealed class WindowItem
        {
            public long Hwnd { get; init; }
            public string Title { get; init; }
            public bool Minimized { get; init; }
        }

        public sealed class RunningApp
        {
            public string Key { get; init; }
            public string ExePath { get; init; }
            public string Aumid { get; init; }
            public string Name { get; set; }
            public string Icon { get; set; }
            public List<WindowItem> Windows { get; } = new();
            public bool IsActive { get; set; }
        }

        public event Action Changed;
        /// <summary>Raised (on the tracker thread) when another window comes to the front.</summary>
        public event Action ForegroundChanged;

        /// <summary>A top-level window was just shown (raised on the tracker thread).</summary>
        public event Action<IntPtr> WindowShown;

        /// <summary>The window in front moved or changed size (raised on the tracker thread).</summary>
        public event Action ForegroundResized;

        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private readonly WinEventProc eventProc;
        private Thread thread;
        private uint threadId;
        private Timer debounce;
        // First time each app was seen, so running apps keep a stable order like on the Windows taskbar.
        private readonly Dictionary<string, long> firstSeen = new(StringComparer.OrdinalIgnoreCase);
        private long seenCounter;
        private readonly int ownPid = Environment.ProcessId;

        public DockWindowTracker()
        {
            eventProc = OnWinEvent;
        }

        public void Start()
        {
            if (thread != null)
                return;

            debounce = new Timer(_ => Changed?.Invoke(), null, Timeout.Infinite, Timeout.Infinite);
            using var ready = new ManualResetEventSlim();
            thread = new Thread(() =>
            {
                threadId = GetCurrentThreadId();
                var hooks = new[]
                {
                    SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, IntPtr.Zero, eventProc, 0, 0, WINEVENT_OUTOFCONTEXT),
                    SetWinEventHook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND, IntPtr.Zero, eventProc, 0, 0, WINEVENT_OUTOFCONTEXT),
                    SetWinEventHook(EVENT_OBJECT_CREATE, EVENT_OBJECT_HIDE, IntPtr.Zero, eventProc, 0, 0, WINEVENT_OUTOFCONTEXT),
                    SetWinEventHook(EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE, IntPtr.Zero, eventProc, 0, 0, WINEVENT_OUTOFCONTEXT),
                    SetWinEventHook(EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED, IntPtr.Zero, eventProc, 0, 0, WINEVENT_OUTOFCONTEXT),
                    SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, IntPtr.Zero, eventProc, 0, 0, WINEVENT_OUTOFCONTEXT),
                };
                ready.Set();
                while (GetMessage(out var msg, IntPtr.Zero, 0, 0) > 0)
                {
                    TranslateMessage(ref msg);
                    DispatchMessage(ref msg);
                }
                foreach (var h in hooks)
                {
                    if (h != IntPtr.Zero)
                        UnhookWinEvent(h);
                }
            })
            { IsBackground = true, Name = "DockWindowTracker" };
            thread.Start();
            ready.Wait(2000);
        }

        public void Stop()
        {
            if (thread == null)
                return;
            PostThreadMessage(threadId, WM_QUIT, IntPtr.Zero, IntPtr.Zero);
            thread.Join(2000);
            thread = null;
            debounce?.Dispose();
            debounce = null;
        }

        public void Dispose() => Stop();

        private void OnWinEvent(IntPtr hook, uint evt, IntPtr hwnd, int idObject, int idChild, uint thread, uint time)
        {
            // Only whole windows; caret, cursor and control events would flood the dock.
            if (idObject != OBJID_WINDOW || idChild != 0 || hwnd == IntPtr.Zero)
                return;
            if (evt == EVENT_OBJECT_LOCATIONCHANGE)
            {
                // F11 or a video player going full screen only resizes the window in front: no other event fires.
                if (hwnd == GetForegroundWindow())
                    ForegroundResized?.Invoke();
                return;
            }
            if (evt == EVENT_SYSTEM_FOREGROUND)
                ForegroundChanged?.Invoke();
            if (evt == EVENT_OBJECT_SHOW)
                WindowShown?.Invoke(hwnd);
            if (evt != EVENT_SYSTEM_FOREGROUND && GetAncestor(hwnd, GA_ROOT) != hwnd)
                return;
            debounce?.Change(120, Timeout.Infinite);
        }

        /// <summary>All apps with taskbar windows right now, in order of appearance.</summary>
        public List<RunningApp> Snapshot()
        {
            var apps = new Dictionary<string, RunningApp>(StringComparer.OrdinalIgnoreCase);
            var foreground = GetForegroundWindow();

            EnumWindows((hwnd, _) =>
            {
                try
                {
                    if (!IsTaskbarWindow(hwnd))
                        return true;

                    GetWindowThreadProcessId(hwnd, out var pid);
                    if (pid == ownPid && !IsAppWindow(hwnd))
                        return true;

                    var exe = GetProcessPath(pid);
                    var aumid = GetWindowAumid(hwnd);
                    // Store apps run inside ApplicationFrameHost: their identity is the AUMID, never the host exe.
                    var key = aumid ?? exe ?? $"pid:{pid}";

                    if (!apps.TryGetValue(key, out var app))
                    {
                        app = new RunningApp { Key = key, ExePath = exe, Aumid = aumid };
                        apps[key] = app;
                        if (!firstSeen.ContainsKey(key))
                            firstSeen[key] = Interlocked.Increment(ref seenCounter);
                    }

                    app.Windows.Add(new WindowItem
                    {
                        Hwnd = hwnd.ToInt64(),
                        Title = GetTitle(hwnd),
                        Minimized = IsIconic(hwnd)
                    });
                    if (hwnd == foreground)
                        app.IsActive = true;
                }
                catch (Exception ex)
                {
                    Logger.Warn($"Dock: skipped a window: {ex.Message}");
                }
                return true;
            }, IntPtr.Zero);

            foreach (var app in apps.Values)
            {
                try
                {
                    Describe(app);
                }
                catch (Exception ex)
                {
                    Logger.Warn($"Dock: could not name {app.Key}: {ex.Message}");
                    app.Name ??= app.Windows.FirstOrDefault()?.Title ?? "App";
                }
            }

            return apps.Values.OrderBy(a => firstSeen.TryGetValue(a.Key, out var n) ? n : long.MaxValue).ToList();
        }

        /// <summary>Display name and icon: from the Start menu app index when possible, else from the exe.</summary>
        private static void Describe(RunningApp app)
        {
            var indexed = StartMenuAppsProvider.Apps;
            StartMenuAppsProvider.AppEntry match = null;
            if (app.Aumid != null)
                match = indexed.FirstOrDefault(a => a.Id.Equals(app.Aumid, StringComparison.OrdinalIgnoreCase));
            if (match == null && app.ExePath != null)
                match = indexed.FirstOrDefault(a => a.Id.Equals(app.ExePath, StringComparison.OrdinalIgnoreCase));
            if (match == null)
            {
                // Windows usually end their title with the app name ("Sin título: Bloc de notas", "Doc - Word"):
                // this names Store apps whose windows expose no AUMID.
                var title = app.Windows.FirstOrDefault()?.Title ?? string.Empty;
                match = indexed
                    .Where(a => a.Name.Length > 2 &&
                                (title.Equals(a.Name, StringComparison.OrdinalIgnoreCase) ||
                                 title.EndsWith(" - " + a.Name, StringComparison.OrdinalIgnoreCase) ||
                                 title.EndsWith(": " + a.Name, StringComparison.OrdinalIgnoreCase) ||
                                 title.EndsWith(" — " + a.Name, StringComparison.OrdinalIgnoreCase)))
                    .OrderByDescending(a => a.Name.Length)
                    .FirstOrDefault();
            }

            if (match != null)
            {
                app.Name = match.Name;
                app.Icon = match.Icon;
                return;
            }

            if (app.ExePath != null)
            {
                try
                {
                    var info = FileVersionInfo.GetVersionInfo(app.ExePath);
                    app.Name = !string.IsNullOrWhiteSpace(info.FileDescription) ? info.FileDescription : Path.GetFileNameWithoutExtension(app.ExePath);
                }
                catch
                {
                    app.Name = Path.GetFileNameWithoutExtension(app.ExePath);
                }
                app.Icon = StartMenuAppsProvider.GetIcon(app.ExePath);
            }
            else if (app.Aumid != null)
            {
                app.Icon = StartMenuAppsProvider.GetIcon("shell:AppsFolder\\" + app.Aumid);
            }
            app.Name ??= app.Windows.FirstOrDefault()?.Title ?? "App";
        }

        #region window rules

        private static bool IsTaskbarWindow(IntPtr hwnd)
        {
            if (!IsWindowVisible(hwnd))
                return false;

            // Store apps keep hidden windows around "cloaked".
            if (DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, out int cloaked, sizeof(int)) == 0 && cloaked != 0)
                return false;

            long ex = GetWindowLongPtr(hwnd, GWL_EXSTYLE).ToInt64();
            bool appWindow = (ex & WS_EX_APPWINDOW) != 0;
            if (!appWindow)
            {
                if ((ex & WS_EX_TOOLWINDOW) != 0 || (ex & WS_EX_NOACTIVATE) != 0)
                    return false;
                if (GetWindow(hwnd, GW_OWNER) != IntPtr.Zero)
                    return false;
            }

            return GetWindowTextLength(hwnd) > 0;
        }

        private static bool IsAppWindow(IntPtr hwnd) =>
            (GetWindowLongPtr(hwnd, GWL_EXSTYLE).ToInt64() & WS_EX_APPWINDOW) != 0;

        private static string GetTitle(IntPtr hwnd)
        {
            var sb = new StringBuilder(GetWindowTextLength(hwnd) + 1);
            GetWindowText(hwnd, sb, sb.Capacity);
            return sb.ToString();
        }

        private static string GetProcessPath(int pid)
        {
            var handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
            if (handle == IntPtr.Zero)
                return null;
            try
            {
                var sb = new StringBuilder(1024);
                int size = sb.Capacity;
                return QueryFullProcessImageName(handle, 0, sb, ref size) ? sb.ToString() : null;
            }
            finally
            {
                CloseHandle(handle);
            }
        }

        private static string GetWindowAumid(IntPtr hwnd)
        {
            var iid = typeof(IPropertyStore).GUID;
            if (SHGetPropertyStoreForWindow(hwnd, ref iid, out var store) != 0 || store == null)
                return null;
            try
            {
                var key = PKEY_AppUserModel_ID;
                if (store.GetValue(ref key, out var pv) != 0)
                    return null;
                try
                {
                    return pv.vt == VT_LPWSTR && pv.ptr != IntPtr.Zero ? Marshal.PtrToStringUni(pv.ptr) : null;
                }
                finally
                {
                    PropVariantClear(ref pv);
                }
            }
            finally
            {
                Marshal.ReleaseComObject(store);
            }
        }

        #endregion

        #region window actions

        public static void Activate(long hwndValue)
        {
            var hwnd = new IntPtr(hwndValue);
            // The click on the dock landed in WebView2's own process, so Windows may not let us bring a window to
            // the front: the window stayed behind (with the Windows taskbar hidden, nothing even blinked).
            StartMenuHook.GrantForegroundRights();
            if (IsIconic(hwnd))
                ShowWindow(hwnd, SW_RESTORE);
            if (!SetForegroundWindow(hwnd) || GetForegroundWindow() != hwnd)
                SwitchToThisWindow(hwnd, true);
        }

        /// <summary>Lets an app we are about to start come to the front (it inherits our right to do so).</summary>
        public static void AllowNextAppToFront()
        {
            StartMenuHook.GrantForegroundRights();
            AllowSetForegroundWindow(-1 /* ASFW_ANY */);
        }

        public static void Minimize(long hwndValue) => ShowWindow(new IntPtr(hwndValue), SW_MINIMIZE);

        public static void Close(long hwndValue) => PostMessage(new IntPtr(hwndValue), WM_CLOSE, IntPtr.Zero, IntPtr.Zero);

        public static bool IsForeground(long hwndValue) => GetForegroundWindow() == new IntPtr(hwndValue);

        #endregion

        #region pinvoke

        private delegate void WinEventProc(IntPtr hook, uint evt, IntPtr hwnd, int idObject, int idChild, uint thread, uint time);
        private delegate bool EnumWindowsProc(IntPtr hwnd, IntPtr lParam);

        private const uint EVENT_SYSTEM_FOREGROUND = 0x0003;
        private const uint EVENT_SYSTEM_MINIMIZESTART = 0x0016, EVENT_SYSTEM_MINIMIZEEND = 0x0017;
        private const uint EVENT_OBJECT_CREATE = 0x8000, EVENT_OBJECT_SHOW = 0x8002, EVENT_OBJECT_HIDE = 0x8003;
        private const uint EVENT_OBJECT_NAMECHANGE = 0x800C, EVENT_OBJECT_LOCATIONCHANGE = 0x800B;
        private const uint EVENT_OBJECT_CLOAKED = 0x8017, EVENT_OBJECT_UNCLOAKED = 0x8018;
        private const uint WINEVENT_OUTOFCONTEXT = 0x0000;
        private const int OBJID_WINDOW = 0;
        private const uint GA_ROOT = 2;
        private const int GWL_EXSTYLE = -20;
        private const long WS_EX_TOOLWINDOW = 0x80, WS_EX_APPWINDOW = 0x40000, WS_EX_NOACTIVATE = 0x08000000;
        private const uint GW_OWNER = 4;
        private const int DWMWA_CLOAKED = 14;
        private const uint PROCESS_QUERY_LIMITED_INFORMATION = 0x1000;
        private const int SW_RESTORE = 9, SW_MINIMIZE = 6;
        private const uint WM_CLOSE = 0x0010, WM_QUIT = 0x0012;
        private const ushort VT_LPWSTR = 31;

        private static PROPERTYKEY PKEY_AppUserModel_ID = new() { fmtid = new Guid("9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3"), pid = 5 };

        [StructLayout(LayoutKind.Sequential)]
        private struct PROPERTYKEY
        {
            public Guid fmtid;
            public uint pid;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct PROPVARIANT
        {
            public ushort vt;
            public ushort r1, r2, r3;
            public IntPtr ptr;
            public IntPtr ptr2;
        }

        [ComImport]
        [Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99")]
        [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IPropertyStore
        {
            [PreserveSig] int GetCount(out uint cProps);
            [PreserveSig] int GetAt(uint iProp, out PROPERTYKEY pkey);
            [PreserveSig] int GetValue(ref PROPERTYKEY key, out PROPVARIANT pv);
            [PreserveSig] int SetValue(ref PROPERTYKEY key, ref PROPVARIANT pv);
            [PreserveSig] int Commit();
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct POINT { public int x, y; }

        [StructLayout(LayoutKind.Sequential)]
        private struct MSG
        {
            public IntPtr hwnd;
            public uint message;
            public IntPtr wParam;
            public IntPtr lParam;
            public uint time;
            public POINT pt;
        }

        [DllImport("user32.dll")] private static extern IntPtr SetWinEventHook(uint eventMin, uint eventMax, IntPtr hmod, WinEventProc proc, uint idProcess, uint idThread, uint flags);
        [DllImport("user32.dll")] private static extern bool UnhookWinEvent(IntPtr hook);
        [DllImport("user32.dll")] private static extern int GetMessage(out MSG msg, IntPtr hwnd, uint min, uint max);
        [DllImport("user32.dll")] private static extern bool TranslateMessage(ref MSG msg);
        [DllImport("user32.dll")] private static extern IntPtr DispatchMessage(ref MSG msg);
        [DllImport("user32.dll")] private static extern bool PostThreadMessage(uint idThread, uint msg, IntPtr wParam, IntPtr lParam);
        [DllImport("kernel32.dll")] private static extern uint GetCurrentThreadId();
        [DllImport("user32.dll")] private static extern bool EnumWindows(EnumWindowsProc proc, IntPtr lParam);
        [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern bool IsIconic(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern IntPtr GetAncestor(IntPtr hwnd, uint flags);
        [DllImport("user32.dll")] private static extern IntPtr GetWindow(IntPtr hwnd, uint cmd);
        [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")] private static extern IntPtr GetWindowLongPtr(IntPtr hwnd, int index);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetWindowTextLength(IntPtr hwnd);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetWindowText(IntPtr hwnd, StringBuilder sb, int max);
        [DllImport("user32.dll")] private static extern int GetWindowThreadProcessId(IntPtr hwnd, out int pid);
        [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
        [DllImport("user32.dll")] private static extern bool SetForegroundWindow(IntPtr hwnd);
        [DllImport("user32.dll")] private static extern void SwitchToThisWindow(IntPtr hwnd, bool altTab);
        [DllImport("user32.dll")] private static extern bool AllowSetForegroundWindow(int processId);
        [DllImport("user32.dll")] private static extern bool ShowWindow(IntPtr hwnd, int cmd);
        [DllImport("user32.dll")] private static extern bool PostMessage(IntPtr hwnd, uint msg, IntPtr wParam, IntPtr lParam);
        [DllImport("dwmapi.dll")] private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out int value, int size);
        [DllImport("kernel32.dll")] private static extern IntPtr OpenProcess(uint access, bool inherit, int pid);
        [DllImport("kernel32.dll")] private static extern bool CloseHandle(IntPtr handle);
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] private static extern bool QueryFullProcessImageName(IntPtr process, int flags, StringBuilder name, ref int size);
        [DllImport("shell32.dll")] private static extern int SHGetPropertyStoreForWindow(IntPtr hwnd, ref Guid iid, [MarshalAs(UnmanagedType.Interface)] out IPropertyStore store);
        [DllImport("ole32.dll")] private static extern int PropVariantClear(ref PROPVARIANT pv);

        #endregion
    }
}
