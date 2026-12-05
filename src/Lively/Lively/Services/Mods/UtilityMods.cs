using Lively.Models;
using Lively.Services.StartMenu;
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Threading;

namespace Lively.Services.Mods
{
    /// <summary>"Mantener encendido": the PC (and optionally the screen) does not go to sleep while the mod is on.</summary>
    public static class KeepAwakeService
    {
        public const string ModId = "wallpaperly.mod.keepawake";
        private const uint ES_CONTINUOUS = 0x80000000, ES_SYSTEM_REQUIRED = 0x1, ES_DISPLAY_REQUIRED = 0x2;

        // The request belongs to the calling thread, so it is always made on the UI thread.
        public static void Apply(DesktopModModel mod) => Ui.Run(() =>
            SetThreadExecutionState(!mod.IsEnabled ? ES_CONTINUOUS
                : ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ((mod.SelectedTheme ?? "").Contains("pantalla") ? ES_DISPLAY_REQUIRED : 0)));

        public static void Stop() => Ui.Run(() => SetThreadExecutionState(ES_CONTINUOUS));

        [DllImport("kernel32.dll")] private static extern uint SetThreadExecutionState(uint flags);
    }

    /// <summary>"Siempre visible": Win+Ctrl+T pins the window in front above all others (again to unpin).</summary>
    public static class AlwaysOnTopService
    {
        public const string ModId = "wallpaperly.mod.alwaysontop";
        private const int HotkeyId = 0x5751;
        private static HwndSource sink;
        private static readonly HashSet<IntPtr> pinned = new();

        public static void Apply(DesktopModModel mod) => Ui.Run(() =>
        {
            if (!mod.IsEnabled)
            {
                Stop();
                return;
            }
            if (sink != null)
                return;
            // A message-only window receives the hotkey.
            sink = new HwndSource(new HwndSourceParameters("VelvetDesktopAlwaysOnTop") { ParentWindow = new IntPtr(-3) });
            sink.AddHook(WndProc);
            RegisterHotKey(sink.Handle, HotkeyId, 0x0008 | 0x0002 | 0x4000 /* WIN | CTRL | NOREPEAT */, 'T');
        });

        public static void Stop() => Ui.Run(() =>
        {
            if (sink == null)
                return;
            UnregisterHotKey(sink.Handle, HotkeyId);
            sink.Dispose();
            sink = null;
            // Turning the mod off unpins what it pinned.
            foreach (var h in pinned)
                if (IsWindow(h)) SetWindowPos(h, new IntPtr(-2), 0, 0, 0, 0, 0x0013);
            pinned.Clear();
        });

        private static IntPtr WndProc(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam, ref bool handled)
        {
            if (msg != 0x0312 || wParam.ToInt32() != HotkeyId)
                return IntPtr.Zero;
            handled = true;
            var fg = GetForegroundWindow();
            var cls = new StringBuilder(64);
            GetClassName(fg, cls, cls.Capacity);
            if (fg == IntPtr.Zero || cls.ToString() is "Progman" or "WorkerW" or "Shell_TrayWnd")
                return IntPtr.Zero;
            bool on = (GetWindowLong(fg, -20) & 0x8) == 0; // WS_EX_TOPMOST
            SetWindowPos(fg, new IntPtr(on ? -1 : -2), 0, 0, 0, 0, 0x0013 /* NOSIZE | NOMOVE | NOACTIVATE */);
            if (on) pinned.Add(fg); else pinned.Remove(fg);
            Osd.Show(on ? "\U0001F4CC  Siempre visible: activado" : "Siempre visible: desactivado");
            return IntPtr.Zero;
        }

        [DllImport("user32.dll")] private static extern bool RegisterHotKey(IntPtr hwnd, int id, uint mods, uint vk);
        [DllImport("user32.dll")] private static extern bool UnregisterHotKey(IntPtr hwnd, int id);
        [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
        [DllImport("user32.dll")] private static extern int GetWindowLong(IntPtr hwnd, int index);
        [DllImport("user32.dll")] private static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
        [DllImport("user32.dll")] private static extern bool IsWindow(IntPtr hwnd);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetClassName(IntPtr hwnd, StringBuilder sb, int max);
    }

    /// <summary>
    /// "Guía de atajos": holding the Windows key for a moment shows the most useful keyboard shortcuts; letting go
    /// hides them. The keyboard hook only watches keys (nothing is blocked) and runs in our process.
    /// </summary>
    public static class ShortcutGuideService
    {
        public const string ModId = "wallpaperly.mod.shortcut.guide";
        private const int WH_KEYBOARD_LL = 13, VK_LWIN = 0x5B, VK_RWIN = 0x5C;
        private static IntPtr hook;
        private static LowLevelProc proc;
        private static DispatcherTimer holdTimer;
        private static bool winDown, otherKey;
        private static GuideWindow guide;

        public static void Apply(DesktopModModel mod) => Ui.Run(() =>
        {
            if (!mod.IsEnabled)
            {
                Stop();
                return;
            }
            if (hook != IntPtr.Zero)
                return;
            proc = OnKey;
            hook = SetWindowsHookEx(WH_KEYBOARD_LL, proc, GetModuleHandle(null), 0);
            holdTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(850) };
            holdTimer.Tick += (s, e) =>
            {
                holdTimer.Stop();
                if (!winDown || otherKey)
                    return;
                // A harmless key press makes Windows treat this as a Win+key combination, so the Start menu does
                // not open when the Windows key is released.
                keybd_event(0xFF, 0, 0, StartMenuHook.OwnInputMarker);
                keybd_event(0xFF, 0, 2, StartMenuHook.OwnInputMarker);
                guide ??= new GuideWindow();
                guide.ShowGuide();
            };
        });

        public static void Stop() => Ui.Run(() =>
        {
            if (hook != IntPtr.Zero) UnhookWindowsHookEx(hook);
            hook = IntPtr.Zero;
            holdTimer?.Stop();
            guide?.Close();
            guide = null;
        });

        private static IntPtr OnKey(int code, IntPtr wParam, IntPtr lParam)
        {
            if (code >= 0)
            {
                var data = Marshal.PtrToStructure<KBDLLHOOKSTRUCT>(lParam);
                if (data.dwExtraInfo != StartMenuHook.OwnInputMarker)
                {
                    bool down = wParam.ToInt32() is 0x100 or 0x104, isWin = data.vkCode is VK_LWIN or VK_RWIN;
                    if (isWin && down && !winDown)
                    {
                        winDown = true;
                        otherKey = false;
                        holdTimer.Start();
                    }
                    else if (isWin && !down)
                    {
                        winDown = false;
                        holdTimer.Stop();
                        guide?.HideGuide();
                    }
                    else if (!isWin && down && winDown)
                    {
                        // Win+E, Win+D...: a real shortcut, the guide steps aside.
                        otherKey = true;
                        holdTimer.Stop();
                        guide?.HideGuide();
                    }
                }
            }
            return CallNextHookEx(hook, code, wParam, lParam);
        }

        private sealed class GuideWindow : Window
        {
            private static readonly (string group, (string keys, string what)[] items)[] Groups =
            {
                ("Ventanas", new[] { ("Win + ← → ↑ ↓", "Ajustar la ventana a un lado"), ("Win + Z", "Diseños de ajuste"), ("Alt + Tab", "Cambiar de aplicación"),
                    ("Win + Tab", "Vista de tareas"), ("Win + D", "Mostrar el escritorio"), ("Win + M", "Minimizar todo"), ("Win + Ctrl + T", "Siempre visible (Velvet Desktop)") }),
                ("Escritorios", new[] { ("Win + Ctrl + D", "Nuevo escritorio virtual"), ("Win + Ctrl + ← →", "Cambiar de escritorio"), ("Win + Ctrl + F4", "Cerrar este escritorio"),
                    ("Win + E", "Explorador de archivos"), ("Win + R", "Ejecutar"), ("Win + X", "Menú de inicio rápido") }),
                ("Sistema", new[] { ("Win + I", "Configuración"), ("Win + A", "Configuración rápida"), ("Win + N", "Notificaciones y calendario"), ("Win + L", "Bloquear el equipo"),
                    ("Ctrl + Mayús + Esc", "Administrador de tareas"), ("Win + P", "Proyectar en otra pantalla"), ("Win + K", "Transmitir") }),
                ("Texto y capturas", new[] { ("Win + Mayús + S", "Recortar la pantalla"), ("Win + Impr Pant", "Captura completa"), ("Win + V", "Historial del portapapeles"),
                    ("Win + .", "Emojis y símbolos"), ("Win + H", "Dictado por voz"), ("Win + G", "Barra de juegos"), ("Ctrl + Mayús + Espacio", "Asistente IA (Velvet Desktop)") }),
            };

            public GuideWindow()
            {
                WindowStyle = WindowStyle.None;
                AllowsTransparency = true;
                Background = new SolidColorBrush(Color.FromArgb(0x80, 0, 0, 0));
                ShowInTaskbar = false;
                Topmost = true;
                ShowActivated = false;
                ResizeMode = ResizeMode.NoResize;
                var wa = SystemParameters.WorkArea;
                Left = wa.Left; Top = wa.Top; Width = wa.Width; Height = wa.Height;

                var cols = new UniformGrid4();
                foreach (var (group, items) in Groups)
                {
                    var col = new StackPanel { Margin = new Thickness(18, 0, 18, 0) };
                    col.Children.Add(new TextBlock { Text = group.ToUpperInvariant(), Foreground = new SolidColorBrush(Color.FromRgb(0x8A, 0xB4, 0xFF)), FontSize = 12, FontWeight = FontWeights.Bold, Margin = new Thickness(0, 0, 0, 12) });
                    foreach (var (keys, what) in items)
                    {
                        var row = new StackPanel { Margin = new Thickness(0, 0, 0, 10) };
                        var caps = new WrapPanel();
                        foreach (var k in keys.Split(" + "))
                            caps.Children.Add(new Border
                            {
                                Background = new SolidColorBrush(Color.FromArgb(0x26, 0xFF, 0xFF, 0xFF)),
                                BorderBrush = new SolidColorBrush(Color.FromArgb(0x40, 0xFF, 0xFF, 0xFF)),
                                BorderThickness = new Thickness(1, 1, 1, 2),
                                CornerRadius = new CornerRadius(5),
                                Padding = new Thickness(7, 2, 7, 2),
                                Margin = new Thickness(0, 0, 4, 0),
                                Child = new TextBlock { Text = k, Foreground = Brushes.White, FontSize = 12, FontFamily = new FontFamily("Segoe UI Variable Text, Segoe UI") }
                            });
                        row.Children.Add(caps);
                        row.Children.Add(new TextBlock { Text = what, Foreground = new SolidColorBrush(Color.FromArgb(0xC8, 0xFF, 0xFF, 0xFF)), FontSize = 12.5, Margin = new Thickness(1, 4, 0, 0) });
                        col.Children.Add(row);
                    }
                    cols.Children.Add(col);
                }
                Content = new Border
                {
                    HorizontalAlignment = HorizontalAlignment.Center,
                    VerticalAlignment = VerticalAlignment.Center,
                    Background = new SolidColorBrush(Color.FromArgb(0xEE, 0x16, 0x17, 0x1E)),
                    BorderBrush = new SolidColorBrush(Color.FromArgb(0x30, 0xFF, 0xFF, 0xFF)),
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(16),
                    Padding = new Thickness(18, 24, 18, 14),
                    Child = new StackPanel
                    {
                        Children =
                        {
                            new TextBlock { Text = "Atajos de teclado", Foreground = Brushes.White, FontSize = 20, FontWeight = FontWeights.SemiBold, Margin = new Thickness(18, 0, 0, 18) },
                            cols,
                            new TextBlock { Text = "Suelta la tecla Windows para cerrar", Foreground = new SolidColorBrush(Color.FromArgb(0x90, 0xFF, 0xFF, 0xFF)), FontSize = 11.5, Margin = new Thickness(18, 8, 0, 0) }
                        }
                    }
                };
                Opacity = 0;
            }

            protected override void OnSourceInitialized(EventArgs e)
            {
                base.OnSourceInitialized(e);
                var hwnd = new WindowInteropHelper(this).Handle;
                SetWindowLong(hwnd, -20, GetWindowLong(hwnd, -20) | 0x08000000 | 0x80 | 0x20 /* NOACTIVATE | TOOLWINDOW | TRANSPARENT */);
            }

            public void ShowGuide()
            {
                if (!IsVisible) Show();
                BeginAnimation(OpacityProperty, new DoubleAnimation(1, TimeSpan.FromMilliseconds(140)));
            }

            public void HideGuide()
            {
                if (!IsVisible) return;
                var fade = new DoubleAnimation(0, TimeSpan.FromMilliseconds(110));
                fade.Completed += (s, e) => { if (Opacity == 0) Hide(); };
                BeginAnimation(OpacityProperty, fade);
            }
        }

        /// <summary>Four columns side by side.</summary>
        private sealed class UniformGrid4 : System.Windows.Controls.Primitives.UniformGrid
        {
            public UniformGrid4() { Columns = 4; }
        }

        private delegate IntPtr LowLevelProc(int code, IntPtr wParam, IntPtr lParam);
        [StructLayout(LayoutKind.Sequential)]
        private struct KBDLLHOOKSTRUCT { public int vkCode, scanCode, flags, time; public UIntPtr dwExtraInfo; }
        [DllImport("user32.dll")] private static extern IntPtr SetWindowsHookEx(int id, LowLevelProc proc, IntPtr module, uint thread);
        [DllImport("user32.dll")] private static extern bool UnhookWindowsHookEx(IntPtr hook);
        [DllImport("user32.dll")] private static extern IntPtr CallNextHookEx(IntPtr hook, int code, IntPtr wParam, IntPtr lParam);
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] private static extern IntPtr GetModuleHandle(string name);
        [DllImport("user32.dll")] private static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
        [DllImport("user32.dll")] private static extern int GetWindowLong(IntPtr hwnd, int index);
        [DllImport("user32.dll")] private static extern int SetWindowLong(IntPtr hwnd, int index, int value);
    }

    /// <summary>A short message at the top of the screen that fades away.</summary>
    internal static class Osd
    {
        private static Window win;
        private static TextBlock text;

        public static void Show(string message)
        {
            if (win == null)
            {
                text = new TextBlock { Foreground = Brushes.White, FontSize = 14, FontWeight = FontWeights.SemiBold };
                win = new Window
                {
                    WindowStyle = WindowStyle.None,
                    AllowsTransparency = true,
                    Background = Brushes.Transparent,
                    ShowInTaskbar = false,
                    Topmost = true,
                    ShowActivated = false,
                    SizeToContent = SizeToContent.WidthAndHeight,
                    Content = new Border { Background = new SolidColorBrush(Color.FromArgb(0xE6, 0x1C, 0x1D, 0x26)), CornerRadius = new CornerRadius(12), Padding = new Thickness(18, 10, 18, 10), Child = text }
                };
            }
            text.Text = message;
            win.Opacity = 1;
            win.Show();
            win.UpdateLayout();
            var wa = SystemParameters.WorkArea;
            win.Left = wa.Left + (wa.Width - win.ActualWidth) / 2;
            win.Top = wa.Top + 40;
            var fade = new DoubleAnimation(1, 0, TimeSpan.FromMilliseconds(400)) { BeginTime = TimeSpan.FromMilliseconds(1100) };
            fade.Completed += (s, e) => { if (win.Opacity == 0) win.Hide(); };
            win.BeginAnimation(UIElement.OpacityProperty, fade);
        }
    }

    internal static class Ui
    {
        public static void Run(Action action)
        {
            var app = Application.Current;
            if (app == null) return;
            if (app.Dispatcher.CheckAccess()) action(); else app.Dispatcher.BeginInvoke(action);
        }
    }
}
