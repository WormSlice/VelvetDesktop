using ImageMagick;
using Lively.Common.Helpers.Pinvoke;
using Lively.Common.Services;
using Lively.Models.Enums;
using Microsoft.Win32;
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace Lively.Services
{
    /// <summary>
    /// Native taskbar styling (no external programs): applies a DWM accent policy to every taskbar window
    /// and keeps it applied, since Explorer resets it when the Start menu opens, a window maximizes,
    /// the theme changes or Explorer restarts.
    /// </summary>
    //ref:
    //https://gist.github.com/riverar/fd6525579d6bbafc6e48
    public class TaskbarThemeService : ITransparentTbService
    {
        public bool IsRunning { get; private set; } = false;
        private Color accentColor = Color.FromArgb(0, 0, 0);
        private TaskbarTheme taskbarTheme = TaskbarTheme.none;
        private AccentPolicy accentPolicyRegular = new AccentPolicy();
        private bool disposedValue;

        private readonly object syncLock = new();
        private readonly System.Timers.Timer reapplyTimer = new System.Timers.Timer(500) { AutoReset = true };
        private HashSet<IntPtr> lastTaskbars = new();
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private readonly static IDictionary<string, string> incompatiblePrograms = new Dictionary<string, string>() {
            {"TaskbarX", null}, //don't have mutex
            {"TranslucentTB", null}, //would fight over the same accent policy
        };

        public TaskbarThemeService()
        {
            // Re-setting the same accent policy is cheap and does not repaint; only a new taskbar
            // window (Explorer restart, new monitor) gets a full composition refresh.
            reapplyTimer.Elapsed += (s, e) => {
                lock (syncLock)
                {
                    if (IsRunning)
                        ApplyAccentPolicy(forceRefresh: false);
                }
            };
            SystemEvents.SessionSwitch += (s, e) => {
                if (e.Reason == SessionSwitchReason.SessionUnlock)
                    Reapply();
            };
            SystemEvents.UserPreferenceChanged += (s, e) => Reapply();
            SystemEvents.DisplaySettingsChanged += (s, e) => Reapply();
        }

        public void Start(TaskbarTheme theme)
        {
            if (theme == TaskbarTheme.none)
            {
                Stop();
                return;
            }

            lock (syncLock)
            {
                bool changed = !IsRunning || theme != taskbarTheme || theme == TaskbarTheme.color;
                SetTheme(theme);
                ApplyAccentPolicy(forceRefresh: changed);
                IsRunning = true;
                reapplyTimer.Start();
                if (changed)
                    Logger.Info("Taskbar theme service started: " + theme);
            }
        }

        public void Stop()
        {
            lock (syncLock)
            {
                if (!IsRunning)
                    return;

                reapplyTimer.Stop();
                ResetTaskbar();
                lastTaskbars.Clear();
                IsRunning = false;
                Logger.Info("Taskbar theme service stopped.");
            }
        }

        private void Reapply()
        {
            lock (syncLock)
            {
                if (IsRunning)
                    ApplyAccentPolicy(forceRefresh: true);
            }
        }

        private void SetTheme(TaskbarTheme theme)
        {
            taskbarTheme = theme;
            switch (taskbarTheme)
            {
                case TaskbarTheme.none:
                    break;
                case TaskbarTheme.clear:
                    accentPolicyRegular.GradientColor = 0x00000000;
                    accentPolicyRegular.AccentFlags = 2;
                    accentPolicyRegular.AccentState = AccentState.ACCENT_ENABLE_TRANSPARENTGRADIENT;
                    break;
                case TaskbarTheme.blur:
                    accentPolicyRegular.GradientColor = 0;
                    accentPolicyRegular.AccentFlags = 2;
                    accentPolicyRegular.AccentState = AccentState.ACCENT_ENABLE_BLURBEHIND;
                    break;
                case TaskbarTheme.color:
                    accentPolicyRegular.GradientColor = Convert.ToUInt32(string.Format("{0:X2}{1:X2}{2:X2}{3:X2}", 180, accentColor.B, accentColor.G, accentColor.R), 16);
                    accentPolicyRegular.AccentFlags = 2;
                    accentPolicyRegular.AccentState = AccentState.ACCENT_ENABLE_TRANSPARENTGRADIENT;
                    break;
                case TaskbarTheme.fluent:
                    accentPolicyRegular.GradientColor = 0x30FFFFFF;
                    accentPolicyRegular.AccentFlags = 0x20 | 2;
                    accentPolicyRegular.AccentState = AccentState.ACCENT_ENABLE_FLUENT;
                    break;
                case TaskbarTheme.wallpaper:
                    accentPolicyRegular.GradientColor = 0x38FFFFFF;
                    accentPolicyRegular.AccentFlags = 2;
                    accentPolicyRegular.AccentState = AccentState.ACCENT_ENABLE_TRANSPARENTGRADIENT;
                    break;
                case TaskbarTheme.wallpaperFluent:
                    accentPolicyRegular.GradientColor = 0x35FFFFFF;
                    accentPolicyRegular.AccentFlags = 0x20 | 2;
                    accentPolicyRegular.AccentState = AccentState.ACCENT_ENABLE_FLUENT;
                    break;
            }
        }

        public void SetAccentColor(Color color)
        {
            accentColor = color;
            Start(taskbarTheme);
        }

        private void ApplyAccentPolicy(bool forceRefresh)
        {
            var taskbars = GetTaskbars();
            if (taskbars.Count == 0)
                return;

            var accentPtr = IntPtr.Zero;
            try
            {
                var accentStructSize = Marshal.SizeOf(accentPolicyRegular);
                accentPtr = Marshal.AllocHGlobal(accentStructSize);
                Marshal.StructureToPtr(accentPolicyRegular, accentPtr, false);
                var data = new WindowCompositionAttributeData
                {
                    Attribute = WindowCompositionAttribute.WCA_ACCENT_POLICY,
                    SizeOfData = accentStructSize,
                    Data = accentPtr
                };

                foreach (var taskbar in taskbars)
                {
                    SetWindowCompositionAttribute(taskbar, ref data);
                    if (forceRefresh || !lastTaskbars.Contains(taskbar))
                        NativeMethods.SendMessage(taskbar, 0x031E /* WM_DWMCOMPOSITIONCHANGED */, IntPtr.Zero, IntPtr.Zero);
                }
                lastTaskbars = new HashSet<IntPtr>(taskbars);
            }
            catch (Exception e)
            {
                Logger.Error(e.ToString());
            }
            finally
            {
                if (accentPtr != IntPtr.Zero)
                    Marshal.FreeHGlobal(accentPtr);
            }
        }

        protected virtual void Dispose(bool disposing)
        {
            if (!disposedValue)
            {
                if (disposing)
                {
                    Stop();
                    reapplyTimer.Dispose();
                }
                disposedValue = true;
            }
        }

        public void Dispose()
        {
            // Do not change this code. Put cleanup code in 'Dispose(bool disposing)' method
            Dispose(disposing: true);
            GC.SuppressFinalize(this);
        }

        #region helpers

        private List<IntPtr> GetTaskbars()
        {
            var taskbars = new List<IntPtr>(2);
            IntPtr taskbar;

            // 1. Try standard FindWindow
            if ((taskbar = NativeMethods.FindWindow("Shell_TrayWnd", null)) != IntPtr.Zero)
            {
                taskbars.Add(taskbar);
            }
            if ((taskbar = NativeMethods.FindWindow("Shell_SecondaryTrayWnd", null)) != IntPtr.Zero)
            {
                taskbars.Add(taskbar);
                while ((taskbar = NativeMethods.FindWindowEx(IntPtr.Zero, taskbar, "Shell_SecondaryTrayWnd", IntPtr.Zero)) != IntPtr.Zero)
                {
                    taskbars.Add(taskbar);
                }
            }

            // 2. Fallback to EnumDesktopWindows on Default desktop (reliable across desktop barriers)
            if (taskbars.Count == 0)
            {
                try
                {
                    IntPtr hDesk = OpenDesktop("Default", 0, false, 0x01FF);
                    if (hDesk != IntPtr.Zero)
                    {
                        EnumDesktopWindows(hDesk, (hWnd, lParam) =>
                        {
                            var sb = new StringBuilder(256);
                            GetClassName(hWnd, sb, 256);
                            var cls = sb.ToString();
                            if (cls == "Shell_TrayWnd" || cls == "Shell_SecondaryTrayWnd")
                            {
                                taskbars.Add(hWnd);
                            }
                            return true;
                        }, IntPtr.Zero);
                        CloseDesktop(hDesk);
                    }
                }
                catch { }
            }

            return taskbars;
        }

        private void ResetTaskbar()
        {
            var defaultPolicy = new AccentPolicy
            {
                AccentState = AccentState.ACCENT_DISABLED,
                AccentFlags = 0,
                GradientColor = 0,
                AnimationId = 0
            };

            var accentStructSize = Marshal.SizeOf(defaultPolicy);
            var accentPtr = Marshal.AllocHGlobal(accentStructSize);
            Marshal.StructureToPtr(defaultPolicy, accentPtr, false);
            var data = new WindowCompositionAttributeData
            {
                Attribute = WindowCompositionAttribute.WCA_ACCENT_POLICY,
                SizeOfData = accentStructSize,
                Data = accentPtr
            };

            try
            {
                foreach (var taskbar in GetTaskbars())
                {
                    SetWindowCompositionAttribute(taskbar, ref data);
                    NativeMethods.SendMessage(taskbar, 0x031E /* WM_DWMCOMPOSITIONCHANGED */, IntPtr.Zero, IntPtr.Zero);
                    RedrawWindow(taskbar, IntPtr.Zero, IntPtr.Zero, 0x0400 | 0x0001 | 0x0002 | 0x0080);
                }
            }
            finally
            {
                Marshal.FreeHGlobal(accentPtr);
            }
        }

        public string CheckIncompatiblePrograms()
        {
            foreach (var item in incompatiblePrograms)
            {
                if (item.Value != null)
                {
                    try
                    {
                        Mutex mutex = null;
                        try
                        {
                            if (Mutex.TryOpenExisting(item.Value, out mutex))
                            {
                                return item.Key;
                            }
                        }
                        finally
                        {
                            mutex?.Dispose();
                        }
                    }
                    catch { } //skipping
                }
                else
                {
                    try
                    {
                        var proc = Process.GetProcessesByName(item.Key);
                        if (proc.Count() != 0)
                        {
                            return item.Key;
                        }
                    }
                    catch { } //skipping
                }
            }
            return null;
        }

        /// <summary>
        /// Quickly computes the average color of image file.
        /// </summary>
        /// <param name="imgPath">Image file path.</param>
        /// <returns></returns>
        public Color GetAverageColor(string imgPath)
        {
            //avg of colors by resizing to 1x1..
            using var image = new MagickImage(imgPath);
            //same as resize with box filter, Sample(1,1) was unreliable although faster..
            image.Scale(1, 1);

            //take the new pixel..
            using var pixels = image.GetPixels();
            var color = pixels.GetPixel(0, 0).ToColor();

            //ImageMagick Q16 color range is 0 - 65535.
            //ImageMagick Q8 color range is 0 - 255.
            return Color.FromArgb(255 * color.R / 255, 255 * color.G / 255, 255 * color.B / 255);
        }

        #endregion //helpers

        #region pinvoke {undocumented}

        [DllImport("user32.dll")]
        internal static extern int SetWindowCompositionAttribute(IntPtr hwnd, ref WindowCompositionAttributeData data);

        [StructLayout(LayoutKind.Sequential)]
        internal struct WindowCompositionAttributeData
        {
            public WindowCompositionAttribute Attribute;
            public IntPtr Data;
            public int SizeOfData;
        }

        internal enum WindowCompositionAttribute
        {
            // ...
            WCA_ACCENT_POLICY = 19
            // ...
        }

        internal enum AccentState
        {
            ACCENT_DISABLED = 0,
            ACCENT_ENABLE_GRADIENT = 1,
            ACCENT_ENABLE_TRANSPARENTGRADIENT = 2,
            ACCENT_ENABLE_BLURBEHIND = 3,
            ACCENT_ENABLE_FLUENT = 4 //don't like alpha = 0
        }

        [StructLayout(LayoutKind.Sequential)]
        internal struct AccentPolicy
        {
            public AccentState AccentState;
            public int AccentFlags;
            public uint GradientColor; //AABBGGRR
            public int AnimationId;
        }

        [DllImport("user32.dll", SetLastError = true)]
        private static extern IntPtr OpenDesktop(string lpszDesktop, uint dwFlags, bool fInherit, uint dwDesiredAccess);

        [DllImport("user32.dll", SetLastError = true)]
        private static extern bool CloseDesktop(IntPtr hDesktop);

        private delegate bool EnumDesktopWindowsProc(IntPtr hWnd, IntPtr lParam);

        [DllImport("user32.dll")]
        private static extern bool EnumDesktopWindows(IntPtr hDesktop, EnumDesktopWindowsProc lpfn, IntPtr lParam);

        [DllImport("user32.dll")]
        private static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);

        [DllImport("user32.dll")]
        private static extern bool RedrawWindow(IntPtr hWnd, IntPtr lprcUpdate, IntPtr hrgnUpdate, uint flags);

        #endregion //pinvoke {undocumented}
    }
}
