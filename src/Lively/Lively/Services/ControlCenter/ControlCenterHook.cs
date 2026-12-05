using Lively.Services.StartMenu;
using System;
using System.Runtime.InteropServices;
using System.Threading;

namespace Lively.Services.ControlCenter
{
    /// <summary>
    /// Takes Win+A and clicks on the quick settings button of the Windows taskbar (network / volume / battery)
    /// away from Windows. Own thread and message loop, like <see cref="StartMenuHook"/>.
    /// </summary>
    internal sealed class ControlCenterHook : IDisposable
    {
        /// <summary>Raised with what was clicked (physical pixels), or null for Win+A.</summary>
        public event Action<TaskbarLayoutProbe.PixelRect?> Triggered;

        /// <summary>Quick settings button of the Windows taskbar, physical pixels (empty: none on screen).</summary>
        public TaskbarLayoutProbe.PixelRect Button { get; set; }

        private const int WH_KEYBOARD_LL = 13, WH_MOUSE_LL = 14;
        private const int WM_KEYDOWN = 0x0100, WM_KEYUP = 0x0101, WM_SYSKEYDOWN = 0x0104, WM_SYSKEYUP = 0x0105;
        private const int WM_LBUTTONDOWN = 0x0201, WM_LBUTTONUP = 0x0202, WM_QUIT = 0x0012, WM_TIMER = 0x0113;
        private const int VK_LWIN = 0x5B, VK_RWIN = 0x5C, VK_A = 0x41;

        private readonly HookProc keyboardProc, mouseProc;
        private Thread thread;
        private uint threadId;
        private IntPtr keyboardHook, mouseHook;
        private bool winDown, swallowKeyUp, swallowMouseUp;

        public ControlCenterHook()
        {
            keyboardProc = KeyboardProc;
            mouseProc = MouseProc;
        }

        public void Start()
        {
            if (thread != null)
                return;
            using var ready = new ManualResetEventSlim();
            thread = new Thread(() =>
            {
                threadId = GetCurrentThreadId();
                // JIT the callbacks now: a slow first call makes Windows silently drop the hook.
                foreach (var name in new[] { nameof(KeyboardProc), nameof(MouseProc) })
                    System.Runtime.CompilerServices.RuntimeHelpers.PrepareMethod(typeof(ControlCenterHook).GetMethod(name, System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Instance).MethodHandle);
                InstallHooks();
                ready.Set();
                // Windows can drop a low-level hook that once ran late: reinstall every 10 s.
                SetTimer(IntPtr.Zero, IntPtr.Zero, 10000, IntPtr.Zero);
                while (GetMessage(out var msg, IntPtr.Zero, 0, 0) > 0)
                {
                    if (msg.message == WM_TIMER && msg.hwnd == IntPtr.Zero)
                        InstallHooks();
                }
                if (keyboardHook != IntPtr.Zero) UnhookWindowsHookEx(keyboardHook);
                if (mouseHook != IntPtr.Zero) UnhookWindowsHookEx(mouseHook);
                keyboardHook = mouseHook = IntPtr.Zero;
            })
            { IsBackground = true, Name = "ControlCenterHook", Priority = ThreadPriority.AboveNormal };
            thread.Start();
            ready.Wait(2000);
        }

        private void InstallHooks()
        {
            if (keyboardHook != IntPtr.Zero) UnhookWindowsHookEx(keyboardHook);
            if (mouseHook != IntPtr.Zero) UnhookWindowsHookEx(mouseHook);
            var module = GetModuleHandle(null);
            keyboardHook = SetWindowsHookEx(WH_KEYBOARD_LL, keyboardProc, module, 0);
            mouseHook = SetWindowsHookEx(WH_MOUSE_LL, mouseProc, module, 0);
            if (keyboardHook == IntPtr.Zero || mouseHook == IntPtr.Zero)
            {
                int err = Marshal.GetLastWin32Error();
                ThreadPool.QueueUserWorkItem(_ => Logger.Warn($"Control Center: hook install failed (error {err})."));
            }
        }

        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();

        public void Dispose()
        {
            if (thread == null)
                return;
            PostThreadMessage(threadId, WM_QUIT, IntPtr.Zero, IntPtr.Zero);
            thread.Join(2000);
            thread = null;
        }

        private IntPtr KeyboardProc(int nCode, IntPtr wParam, IntPtr lParam)
        {
            if (nCode >= 0)
            {
                var data = Marshal.PtrToStructure<KBDLLHOOKSTRUCT>(lParam);
                int msg = wParam.ToInt32();
                bool down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN, up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
                // Win state from every event: the Start menu hook replays the Win release as its own input.
                if (data.vkCode == VK_LWIN || data.vkCode == VK_RWIN)
                    winDown = down || (!up && winDown);
                else if (data.dwExtraInfo != StartMenuHook.OwnInputMarker)
                {
                    if (data.vkCode == VK_A && down && winDown)
                    {
                        // Our shortcut now: the Windows key alone must not open any Start menu when released.
                        StartMenuHook.ComboHandledElsewhere = true;
                        StartMenuHook.GrantForegroundRights();
                        swallowKeyUp = true;
                        Raise("Win+A", null);
                        return (IntPtr)1;
                    }
                    else if (data.vkCode == VK_A && up && swallowKeyUp)
                    {
                        swallowKeyUp = false;
                        return (IntPtr)1;
                    }
                }
            }
            return CallNextHookEx(IntPtr.Zero, nCode, wParam, lParam);
        }

        private IntPtr MouseProc(int nCode, IntPtr wParam, IntPtr lParam)
        {
            if (nCode >= 0)
            {
                var data = Marshal.PtrToStructure<MSLLHOOKSTRUCT>(lParam);
                int msg = wParam.ToInt32();
                if (msg == WM_LBUTTONDOWN && Button.Contains(data.pt.x, data.pt.y))
                {
                    swallowMouseUp = true;
                    Raise("taskbar button", new TaskbarLayoutProbe.PixelRect(data.pt.x, data.pt.y, data.pt.x + 1, data.pt.y + 1));
                    return (IntPtr)1;
                }
                if (msg == WM_LBUTTONUP && swallowMouseUp)
                {
                    swallowMouseUp = false;
                    return (IntPtr)1;
                }
            }
            return CallNextHookEx(IntPtr.Zero, nCode, wParam, lParam);
        }

        // Never run handlers inside the hook callback: Windows drops hooks that take too long.
        private void Raise(string source, TaskbarLayoutProbe.PixelRect? at) => ThreadPool.QueueUserWorkItem(_ =>
        {
            Logger.Info($"Control Center trigger: {source}");
            Triggered?.Invoke(at);
        });

        #region pinvoke

        private delegate IntPtr HookProc(int nCode, IntPtr wParam, IntPtr lParam);

        [StructLayout(LayoutKind.Sequential)]
        private struct KBDLLHOOKSTRUCT { public uint vkCode, scanCode, flags, time; public UIntPtr dwExtraInfo; }

        [StructLayout(LayoutKind.Sequential)]
        private struct POINT { public int x, y; }

        [StructLayout(LayoutKind.Sequential)]
        private struct MSLLHOOKSTRUCT { public POINT pt; public uint mouseData, flags, time; public UIntPtr dwExtraInfo; }

        [StructLayout(LayoutKind.Sequential)]
        private struct MSG { public IntPtr hwnd; public uint message; public IntPtr wParam, lParam; public uint time; public POINT pt; }

        [DllImport("user32.dll", SetLastError = true)] private static extern IntPtr SetWindowsHookEx(int idHook, HookProc lpfn, IntPtr hMod, uint dwThreadId);
        [DllImport("user32.dll")] private static extern bool UnhookWindowsHookEx(IntPtr hhk);
        [DllImport("user32.dll")] private static extern UIntPtr SetTimer(IntPtr hWnd, IntPtr nIDEvent, uint uElapse, IntPtr lpTimerFunc);
        [DllImport("user32.dll")] private static extern IntPtr CallNextHookEx(IntPtr hhk, int nCode, IntPtr wParam, IntPtr lParam);
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] private static extern IntPtr GetModuleHandle(string lpModuleName);
        [DllImport("kernel32.dll")] private static extern uint GetCurrentThreadId();
        [DllImport("user32.dll")] private static extern int GetMessage(out MSG lpMsg, IntPtr hWnd, uint min, uint max);
        [DllImport("user32.dll")] private static extern bool PostThreadMessage(uint idThread, uint msg, IntPtr wParam, IntPtr lParam);

        #endregion
    }
}
