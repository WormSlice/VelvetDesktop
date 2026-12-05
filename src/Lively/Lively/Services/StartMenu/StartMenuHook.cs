using System;
using System.Runtime.InteropServices;
using System.Threading;

namespace Lively.Services.StartMenu
{
    /// <summary>
    /// Low-level keyboard/mouse hook that takes over the Windows key and the taskbar Start button.
    /// Runs on its own thread with a message loop so input never waits on the app's UI thread.
    /// </summary>
    internal sealed class StartMenuHook : IDisposable
    {
        public event Action Triggered;

        private const int WH_KEYBOARD_LL = 13;
        private const int WH_MOUSE_LL = 14;
        private const int WM_KEYDOWN = 0x0100, WM_KEYUP = 0x0101, WM_SYSKEYDOWN = 0x0104, WM_SYSKEYUP = 0x0105;
        private const int WM_LBUTTONDOWN = 0x0201, WM_LBUTTONUP = 0x0202, WM_RBUTTONDOWN = 0x0204, WM_MBUTTONDOWN = 0x0207;
        private const int WM_QUIT = 0x0012;
        private const int WM_TIMER = 0x0113;
        private const int VK_LWIN = 0x5B, VK_RWIN = 0x5C;
        // Unassigned virtual key: pressed between Win down/up it makes Windows treat the press as a shortcut,
        // so the system Start menu does not open (same technique keyboard remappers use).
        private const byte VK_MASK = 0xE8;
        private const uint KEYEVENTF_KEYUP = 0x0002;
        // Tags the mask key we inject so the hook can tell it apart. Other injected input (on-screen keyboard,
        // Remote Desktop, accessibility tools) is handled like a real key press.
        internal static readonly UIntPtr OwnInputMarker = new(0x57504C59); // "WPLY"

        /// <summary>Set by another hook that took the current Win+key shortcut (Win+A: Control Center mod).</summary>
        internal static volatile bool ComboHandledElsewhere;

        /// <summary>
        /// Injects a harmless key press tagged as our own. Windows only lets the process that received the last
        /// input bring a window to the front; after a swallowed Start button click, that is nobody.
        /// </summary>
        internal static void GrantForegroundRights()
        {
            keybd_event(VK_MASK, 0, 0, OwnInputMarker);
            keybd_event(VK_MASK, 0, KEYEVENTF_KEYUP, OwnInputMarker);
        }

        private readonly HookProc keyboardProc;
        private readonly HookProc mouseProc;
        private Thread thread;
        private uint threadId;
        private IntPtr keyboardHook, mouseHook;

        private bool winDown, otherInputWhileWin, swallowMouseUp;
        private TaskbarLayoutProbe.PixelRect startButton;

        public StartMenuHook()
        {
            keyboardProc = KeyboardProc;
            mouseProc = MouseProc;
        }

        /// <summary>Where the taskbar Start button is, in physical pixels; refreshed by the owner.</summary>
        public TaskbarLayoutProbe.PixelRect StartButton
        {
            get => startButton;
            set => startButton = value;
        }

        public void Start()
        {
            if (thread != null)
                return;

            using var ready = new ManualResetEventSlim();
            thread = new Thread(() =>
            {
                threadId = GetCurrentThreadId();
                // JIT the callbacks now: a slow first call (busy startup) makes Windows silently drop the hook.
                System.Runtime.CompilerServices.RuntimeHelpers.PrepareMethod(typeof(StartMenuHook).GetMethod(nameof(KeyboardProc), System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Instance).MethodHandle);
                System.Runtime.CompilerServices.RuntimeHelpers.PrepareMethod(typeof(StartMenuHook).GetMethod(nameof(MouseProc), System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Instance).MethodHandle);
                InstallHooks();
                ready.Set();

                // Windows can still remove a low-level hook that once ran late, without telling us: reinstall
                // both every 10 s so the Windows key never stays broken.
                SetTimer(IntPtr.Zero, IntPtr.Zero, 10000, IntPtr.Zero);
                while (GetMessage(out var msg, IntPtr.Zero, 0, 0) > 0)
                {
                    if (msg.message == WM_TIMER && msg.hwnd == IntPtr.Zero)
                    {
                        InstallHooks();
                        continue;
                    }
                    TranslateMessage(ref msg);
                    DispatchMessage(ref msg);
                }

                if (keyboardHook != IntPtr.Zero) UnhookWindowsHookEx(keyboardHook);
                if (mouseHook != IntPtr.Zero) UnhookWindowsHookEx(mouseHook);
                keyboardHook = mouseHook = IntPtr.Zero;
            })
            {
                IsBackground = true,
                Name = "StartMenuHook",
                Priority = ThreadPriority.AboveNormal
            };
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
                ThreadPool.QueueUserWorkItem(_ => Logger.Warn($"Start menu: hook install failed (error {err})."));
            }
        }

        public void Stop()
        {
            if (thread == null)
                return;

            PostThreadMessage(threadId, WM_QUIT, IntPtr.Zero, IntPtr.Zero);
            thread.Join(2000);
            thread = null;
            winDown = otherInputWhileWin = swallowMouseUp = false;
        }

        public void Dispose() => Stop();

        private IntPtr KeyboardProc(int nCode, IntPtr wParam, IntPtr lParam)
        {
            if (nCode >= 0)
            {
                var data = Marshal.PtrToStructure<KBDLLHOOKSTRUCT>(lParam);
                if (data.dwExtraInfo != OwnInputMarker)
                {
                    int msg = wParam.ToInt32();
                    bool isWin = data.vkCode == VK_LWIN || data.vkCode == VK_RWIN;
                    bool down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
                    bool up = msg == WM_KEYUP || msg == WM_SYSKEYUP;

                    if (isWin && down)
                    {
                        if (!winDown)
                        {
                            otherInputWhileWin = false;
                            ComboHandledElsewhere = false;
                            // Mask now, not on release: Windows decides to open its Start menu as the Win key goes
                            // up, before a mask injected from the key-up callback is processed. Win+E etc. still
                            // work because Win stays down.
                            keybd_event(VK_MASK, 0, 0, OwnInputMarker);
                            keybd_event(VK_MASK, 0, KEYEVENTF_KEYUP, OwnInputMarker);
                        }
                        winDown = true;
                    }
                    else if (isWin && up)
                    {
                        if (!winDown || otherInputWhileWin)
                        {
                            bool sawDown = winDown, combo = otherInputWhileWin;
                            ThreadPool.QueueUserWorkItem(_ => Logger.Info($"Start menu: Windows key released, not handled (down seen={sawDown}, combo={combo})."));
                        }
                        bool ours = winDown && !otherInputWhileWin && !ComboHandledElsewhere;
                        winDown = false;
                        if (ours)
                        {
                            Raise("windows key");
                            // The mask pressed with Win down is not always enough (newer Windows builds still opened
                            // their Start menu too): hold this release back and replay it after a second mask, so
                            // Windows sees Win+<mask> and never a lone Win press.
                            keybd_event(VK_MASK, 0, 0, OwnInputMarker);
                            keybd_event(VK_MASK, 0, KEYEVENTF_KEYUP, OwnInputMarker);
                            keybd_event((byte)data.vkCode, (byte)data.scanCode, KEYEVENTF_KEYUP | (data.flags & 1) /* extended */, OwnInputMarker);
                            return (IntPtr)1;
                        }
                    }
                    else if (down && winDown)
                    {
                        // Win+E, Win+D...: a real shortcut, leave it to Windows.
                        otherInputWhileWin = true;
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
                if (winDown && (msg == WM_LBUTTONDOWN || msg == WM_RBUTTONDOWN || msg == WM_MBUTTONDOWN))
                    otherInputWhileWin = true;

                if (msg == WM_LBUTTONDOWN && !winDown && startButton.Contains(data.pt.x, data.pt.y))
                {
                    swallowMouseUp = true;
                    Raise("start button");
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

        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();

        private void Raise(string source)
        {
            // Never run handlers (or logging) inside the hook callback: Windows drops hooks that take too long.
            ThreadPool.QueueUserWorkItem(_ =>
            {
                Logger.Info($"Start menu trigger: {source}");
                Triggered?.Invoke();
            });
        }

        #region pinvoke

        private delegate IntPtr HookProc(int nCode, IntPtr wParam, IntPtr lParam);

        [StructLayout(LayoutKind.Sequential)]
        private struct KBDLLHOOKSTRUCT
        {
            public uint vkCode;
            public uint scanCode;
            public uint flags;
            public uint time;
            public UIntPtr dwExtraInfo;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct POINT
        {
            public int x;
            public int y;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct MSLLHOOKSTRUCT
        {
            public POINT pt;
            public uint mouseData;
            public uint flags;
            public uint time;
            public UIntPtr dwExtraInfo;
        }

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

        [DllImport("user32.dll", SetLastError = true)]
        private static extern IntPtr SetWindowsHookEx(int idHook, HookProc lpfn, IntPtr hMod, uint dwThreadId);

        [DllImport("user32.dll", SetLastError = true)]
        private static extern bool UnhookWindowsHookEx(IntPtr hhk);

        [DllImport("user32.dll")]
        private static extern UIntPtr SetTimer(IntPtr hWnd, IntPtr nIDEvent, uint uElapse, IntPtr lpTimerFunc);

        [DllImport("user32.dll")]
        private static extern IntPtr CallNextHookEx(IntPtr hhk, int nCode, IntPtr wParam, IntPtr lParam);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
        private static extern IntPtr GetModuleHandle(string lpModuleName);

        [DllImport("kernel32.dll")]
        private static extern uint GetCurrentThreadId();

        [DllImport("user32.dll")]
        private static extern int GetMessage(out MSG lpMsg, IntPtr hWnd, uint wMsgFilterMin, uint wMsgFilterMax);

        [DllImport("user32.dll")]
        private static extern bool TranslateMessage(ref MSG lpMsg);

        [DllImport("user32.dll")]
        private static extern IntPtr DispatchMessage(ref MSG lpMsg);

        [DllImport("user32.dll")]
        private static extern bool PostThreadMessage(uint idThread, uint msg, IntPtr wParam, IntPtr lParam);

        [DllImport("user32.dll")]
        private static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);

        #endregion
    }
}
