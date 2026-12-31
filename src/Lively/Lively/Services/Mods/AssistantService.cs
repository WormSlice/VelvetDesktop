using Lively.Models;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;
using Newtonsoft.Json;
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Effects;
using System.Windows.Shell;

namespace Lively.Services.Mods
{
    /// <summary>
    /// "Asistente IA flotante": a round button that floats over everything (drag it anywhere) and opens a chat
    /// panel with the AI service chosen in the template (the site itself, so the user signs in once and the
    /// session stays in its own WebView2 profile). Ctrl+Shift+Space shows / hides the panel too.
    /// </summary>
    public static class AssistantService
    {
        public const string ModId = "wallpaperly.mod.ai.assistant";
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private static readonly string StatePath = Path.Combine(Lively.Common.Constants.CommonPaths.AppDataDir, "assistant.json");
        private static AssistantButton button;
        private static AssistantPanel panel;
        private static string service = "ChatGPT";

        public static (string name, string url) Site(string theme) => (theme ?? "") switch
        {
            var t when t.Contains("Claude") => ("Claude", "https://claude.ai/new"),
            var t when t.Contains("Gemini") => ("Gemini", "https://gemini.google.com/app"),
            var t when t.Contains("Copilot") => ("Copilot", "https://copilot.microsoft.com/"),
            var t when t.Contains("Perplexity") => ("Perplexity", "https://www.perplexity.ai/"),
            _ => ("ChatGPT", "https://chatgpt.com/")
        };

        public static void Apply(DesktopModModel mod) => OnUi(() =>
        {
            if (!mod.IsEnabled)
            {
                Stop();
                return;
            }
            var site = Site(mod.SelectedTheme);
            if (site.name != service)
            {
                service = site.name;
                panel?.Load(site.name, site.url);
            }
            if (button == null)
            {
                button = new AssistantButton();
                var pos = LoadPosition();
                var wa = SystemParameters.WorkArea;
                button.Left = pos?.X ?? wa.Right - 76;
                button.Top = pos?.Y ?? wa.Top + wa.Height * 0.62;
                button.Clicked += Toggle;
                button.Moved += () => SavePosition(button.Left, button.Top);
                button.Show();
            }
        });

        public static void Stop() => OnUi(() =>
        {
            button?.Close();
            button = null;
            panel?.Close();
            panel = null;
        });

        private static void Toggle()
        {
            if (panel != null && panel.IsVisible)
            {
                panel.Hide();
                return;
            }
            if (panel == null)
            {
                panel = new AssistantPanel();
                var site = Site(service);
                panel.Load(site.name, site.url);
            }
            // Next to the button, on the side with room, kept inside the work area.
            var wa = SystemParameters.WorkArea;
            double w = panel.Width, h = panel.Height;
            double x = button.Left + button.Width / 2 > wa.Left + wa.Width / 2 ? button.Left - w - 10 : button.Left + button.Width + 10;
            double y = button.Top + button.Height / 2 - h / 2;
            panel.Left = Math.Clamp(x, wa.Left + 8, wa.Right - w - 8);
            panel.Top = Math.Clamp(y, wa.Top + 8, wa.Bottom - h - 8);
            panel.Show();
            panel.Activate();
        }

        private static Point? LoadPosition()
        {
            try
            {
                if (!File.Exists(StatePath)) return null;
                var p = JsonConvert.DeserializeObject<Point>(File.ReadAllText(StatePath));
                var vs = new Rect(SystemParameters.VirtualScreenLeft, SystemParameters.VirtualScreenTop, SystemParameters.VirtualScreenWidth, SystemParameters.VirtualScreenHeight);
                // A monitor that is gone would leave the button off screen.
                return vs.Contains(p) ? p : null;
            }
            catch { return null; }
        }

        private static void SavePosition(double x, double y)
        {
            try { File.WriteAllText(StatePath, JsonConvert.SerializeObject(new Point(x, y))); }
            catch (Exception ex) { Logger.Warn($"Assistant: could not save the button position: {ex.Message}"); }
        }

        internal static void TogglePanelFromHotkey() => OnUi(() => { if (button != null) Toggle(); });

        private static void OnUi(Action action)
        {
            var app = Application.Current;
            if (app == null) return;
            if (app.Dispatcher.CheckAccess()) action(); else app.Dispatcher.BeginInvoke(action);
        }

        /// <summary>The floating round button: never takes focus, can be dragged, a click opens the panel.</summary>
        private sealed class AssistantButton : Window
        {
            public event Action Clicked, Moved;
            private const int HotkeyId = 0x5750;
            private Point downAt;

            public AssistantButton()
            {
                Width = Height = 60;
                WindowStyle = WindowStyle.None;
                AllowsTransparency = true;
                Background = Brushes.Transparent;
                ShowInTaskbar = false;
                Topmost = true;
                ShowActivated = false;
                ResizeMode = ResizeMode.NoResize;
                ToolTip = "Asistente IA (Ctrl+Mayús+Espacio)";
                var face = new Border
                {
                    Width = 48,
                    Height = 48,
                    CornerRadius = new CornerRadius(24),
                    Background = new LinearGradientBrush(Color.FromRgb(0x7C, 0x5C, 0xFF), Color.FromRgb(0x2F, 0x8C, 0xFF), 45),
                    BorderBrush = new SolidColorBrush(Color.FromArgb(0x90, 0xFF, 0xFF, 0xFF)),
                    BorderThickness = new Thickness(1.2),
                    Effect = new DropShadowEffect { BlurRadius = 14, ShadowDepth = 3, Opacity = 0.45 },
                    Cursor = Cursors.Hand,
                    Child = new TextBlock
                    {
                        Text = "✦",
                        FontSize = 22,
                        Foreground = Brushes.White,
                        HorizontalAlignment = HorizontalAlignment.Center,
                        VerticalAlignment = VerticalAlignment.Center,
                        Margin = new Thickness(0, -2, 0, 0)
                    }
                };
                face.MouseEnter += (s, e) => face.RenderTransform = new ScaleTransform(1.08, 1.08, 24, 24);
                face.MouseLeave += (s, e) => face.RenderTransform = null;
                Content = new Grid { Children = { face } };
                MouseLeftButtonDown += (s, e) =>
                {
                    downAt = new Point(Left, Top);
                    DragMove();
                    if (Math.Abs(Left - downAt.X) < 4 && Math.Abs(Top - downAt.Y) < 4)
                        Clicked?.Invoke();
                    else
                        Moved?.Invoke();
                };
            }

            protected override void OnSourceInitialized(EventArgs e)
            {
                base.OnSourceInitialized(e);
                var hwnd = new WindowInteropHelper(this).Handle;
                SetWindowLong(hwnd, -20, GetWindowLong(hwnd, -20) | 0x08000000 /* WS_EX_NOACTIVATE */ | 0x80 /* WS_EX_TOOLWINDOW */);
                HwndSource.FromHwnd(hwnd)?.AddHook(WndProc);
                // Ctrl+Shift+Space; if another app owns it the button still works.
                RegisterHotKey(hwnd, HotkeyId, 0x0002 | 0x0004 | 0x4000 /* CTRL | SHIFT | NOREPEAT */, 0x20);
            }

            protected override void OnClosed(EventArgs e)
            {
                UnregisterHotKey(new WindowInteropHelper(this).Handle, HotkeyId);
                base.OnClosed(e);
            }

            private IntPtr WndProc(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam, ref bool handled)
            {
                if (msg == 0x0312 /* WM_HOTKEY */ && wParam.ToInt32() == HotkeyId)
                {
                    TogglePanelFromHotkey();
                    handled = true;
                }
                return IntPtr.Zero;
            }
        }

        /// <summary>The chat panel: a dark header (service, reload, open in the browser, close) over the site.</summary>
        private sealed class AssistantPanel : Window
        {
            private readonly WebView2 web = new();
            private readonly TextBlock title = new() { Foreground = Brushes.White, FontSize = 13, FontWeight = FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(14, 0, 0, 0) };
            private string url;
            private bool ready;

            public AssistantPanel()
            {
                Width = 440;
                Height = Math.Min(700, SystemParameters.WorkArea.Height - 40);
                WindowStyle = WindowStyle.None;
                ResizeMode = ResizeMode.CanResizeWithGrip;
                ShowInTaskbar = false;
                Topmost = true;
                Title = "Asistente IA";
                Background = new SolidColorBrush(Color.FromRgb(0x17, 0x18, 0x1F));
                WindowChrome.SetWindowChrome(this, new WindowChrome { CaptionHeight = 40, ResizeBorderThickness = new Thickness(6), GlassFrameThickness = new Thickness(0), CornerRadius = new CornerRadius(0) });

                var header = new Grid { Height = 40, Background = new SolidColorBrush(Color.FromRgb(0x1F, 0x20, 0x2A)) };
                header.ColumnDefinitions.Add(new ColumnDefinition());
                header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                header.Children.Add(new StackPanel { Orientation = Orientation.Horizontal, Children = { new TextBlock { Text = "✦", Foreground = new SolidColorBrush(Color.FromRgb(0x9B, 0x8C, 0xFF)), FontSize = 15, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(14, 0, 0, 0) }, title } });
                var buttons = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 0, 6, 0) };
                buttons.Children.Add(HeaderButton("", "Recargar", () => { if (ready) web.CoreWebView2.Reload(); }));
                buttons.Children.Add(HeaderButton("", "Abrir en el navegador", () => { try { System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(web.Source?.ToString() ?? url) { UseShellExecute = true }); } catch { } }));
                buttons.Children.Add(HeaderButton("", "Cerrar", Hide));
                Grid.SetColumn(buttons, 1);
                header.Children.Add(buttons);

                var root = new Grid();
                root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
                root.RowDefinitions.Add(new RowDefinition());
                root.Children.Add(header);
                Grid.SetRow(web, 1);
                root.Children.Add(web);
                Content = root;
                Loaded += async (s, e) =>
                {
                    try
                    {
                        var userData = Path.Combine(Lively.Common.Constants.CommonPaths.AppDataDir, "WebView2", "Assistant");
                        var env = await CoreWebView2Environment.CreateAsync(null, userData, Helpers.OverlayWebView.Options());
                        await web.EnsureCoreWebView2Async(env);
                        // Links that open a new window (sign-in pop-ups stay here; anything else goes to the browser).
                        web.CoreWebView2.NewWindowRequested += (o, a) =>
                        {
                            if (a.Uri.Contains("accounts.google") || a.Uri.Contains("login") || a.Uri.Contains("auth"))
                                return;
                            a.Handled = true;
                            try { System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(a.Uri) { UseShellExecute = true }); } catch { }
                        };
                        ready = true;
                        web.CoreWebView2.Navigate(url);
                    }
                    catch (Exception ex)
                    {
                        Logger.Error(ex, "Assistant: WebView2 failed to start");
                    }
                };
            }

            protected override void OnSourceInitialized(EventArgs e)
            {
                base.OnSourceInitialized(e);
                int round = 2; // DWMWCP_ROUND
                DwmSetWindowAttribute(new WindowInteropHelper(this).Handle, 33, ref round, sizeof(int));
            }

            public void Load(string name, string address)
            {
                title.Text = name;
                url = address;
                if (ready)
                    web.CoreWebView2.Navigate(address);
            }

            private static Button HeaderButton(string glyph, string tip, Action click)
            {
                var b = new Button
                {
                    Content = new TextBlock { Text = glyph, FontFamily = new FontFamily("Segoe Fluent Icons, Segoe MDL2 Assets"), FontSize = 12, Foreground = Brushes.White },
                    Width = 34,
                    Height = 28,
                    Margin = new Thickness(2, 0, 0, 0),
                    ToolTip = tip,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Cursor = Cursors.Hand
                };
                WindowChrome.SetIsHitTestVisibleInChrome(b, true);
                b.Click += (s, e) => click();
                return b;
            }
        }

        [DllImport("user32.dll")] private static extern int GetWindowLong(IntPtr hwnd, int index);
        [DllImport("user32.dll")] private static extern int SetWindowLong(IntPtr hwnd, int index, int value);
        [DllImport("user32.dll")] private static extern bool RegisterHotKey(IntPtr hwnd, int id, uint mods, uint vk);
        [DllImport("user32.dll")] private static extern bool UnregisterHotKey(IntPtr hwnd, int id);
        [DllImport("dwmapi.dll")] private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);
    }
}
