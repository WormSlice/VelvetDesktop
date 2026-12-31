using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;
using Newtonsoft.Json.Linq;
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using System.Windows;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Threading;

namespace Lively.Services.Mods
{
    /// <summary>
    /// The chats of the island's WhatsApp pod: WhatsApp Web, laid out as one column (chat list, then the chat), in a
    /// borderless window that sits exactly over the open pod's body. Hovering opens it without taking the focus;
    /// clicking in it lets you type. It closes with the pod when the pointer leaves both.
    /// WhatsApp lets other programs use an account only as a linked device, so it signs in once with the QR code
    /// (WhatsApp › Linked devices); the session stays in its own WebView2 profile.
    /// </summary>
    internal sealed class WhatsAppPanel : Window
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private const string Home = "https://web.whatsapp.com/";
        // A phone-like width for WhatsApp Web inside a ~384 DIP pod.
        private const double Zoom = 0.8, LoginZoom = 0.5;
        private const int LeaveMs = 450;

        public event Action<int> UnreadChanged;
        /// <summary>A message notification from WhatsApp Web: title, body, icon url.</summary>
        public event Action<string, string, string> Notified;
        /// <summary>The pointer is no longer over the pod or its chats.</summary>
        public event Action PointerLeft;
        /// <summary>True while a chat is open (the pod shows a back button), false on the chat list.</summary>
        public event Action<bool> ChatOpenChanged;

        private readonly WebView2 web = new();
        private readonly DispatcherTimer pointerTimer = new() { Interval = TimeSpan.FromMilliseconds(120) };
        private Rect chatsRect, podRect;
        private DateTime outsideSince = DateTime.MaxValue;
        private IntPtr hwnd;
        private int unread = -1;

        public WhatsAppPanel()
        {
            WindowStyle = WindowStyle.None;
            ResizeMode = ResizeMode.NoResize;
            ShowInTaskbar = false;
            ShowActivated = false; // hovering must not take the focus from a game; a click does
            Topmost = true;
            Title = "WhatsApp";
            Background = new SolidColorBrush(Color.FromRgb(0x11, 0x1b, 0x21));
            Content = web;
            KeyDown += (s, e) => { if (e.Key == Key.Escape) Close(true); };
            pointerTimer.Tick += (s, e) => WatchPointer();
            Loaded += async (s, e) => await InitAsync();
        }

        protected override void OnSourceInitialized(EventArgs e)
        {
            base.OnSourceInitialized(e);
            hwnd = new WindowInteropHelper(this).Handle;
            int round = 3, dark = 1; // small rounded corners, dark frame
            DwmSetWindowAttribute(hwnd, 33, ref round, sizeof(int));
            DwmSetWindowAttribute(hwnd, 20, ref dark, sizeof(int));
            SetWindowLong(hwnd, -20, GetWindowLong(hwnd, -20) | 0x80); // TOOLWINDOW: not in Alt+Tab
        }

        private async System.Threading.Tasks.Task InitAsync()
        {
            try
            {
                var userData = Path.Combine(Lively.Common.Constants.CommonPaths.AppDataDir, "WebView2", "WhatsApp");
                var env = await CoreWebView2Environment.CreateAsync(null, userData, Helpers.OverlayWebView.Options());
                await web.EnsureCoreWebView2Async(env);
                web.ZoomFactor = Zoom;
                var core = web.CoreWebView2;
                core.Settings.IsStatusBarEnabled = false;
                core.PermissionRequested += (s, e) =>
                {
                    if (e.PermissionKind == CoreWebView2PermissionKind.Notifications && e.Uri.StartsWith(Home, StringComparison.OrdinalIgnoreCase))
                        e.State = CoreWebView2PermissionState.Allow;
                };
                // Its notifications go to the island instead of a Windows banner.
                core.NotificationReceived += (s, e) =>
                {
                    e.Handled = true;
                    var n = e.Notification;
                    Notified?.Invoke(n.Title, n.Body, n.IconUri);
                };
                core.DocumentTitleChanged += (s, e) =>
                {
                    var m = Regex.Match(core.DocumentTitle ?? "", @"^\((\d+)\)");
                    int count = m.Success ? int.Parse(m.Groups[1].Value) : 0;
                    if (count != unread)
                        UnreadChanged?.Invoke(unread = count);
                };
                // Links from chats open in the default browser.
                core.NewWindowRequested += (s, e) =>
                {
                    e.Handled = true;
                    if (Uri.TryCreate(e.Uri, UriKind.Absolute, out var u) && (u.Scheme == "https" || u.Scheme == "http"))
                        StartMenu.StartMenuAppsProvider.OpenPath(u.AbsoluteUri);
                };
                core.WebMessageReceived += (s, e) =>
                {
                    try
                    {
                        var msg = JObject.Parse(e.TryGetWebMessageAsString());
                        // whatsapp.js can leave a line in the log (to see how WhatsApp Web is laid out today).
                        if ((string)msg["wp"] == "log")
                            Logger.Info("WhatsApp chats: " + (string)msg["text"]);
                        else if ((string)msg["wp"] == "state")
                            ChatOpenChanged?.Invoke((bool)msg["chat"]);
                        // The sign-in page (QR code) is laid out wider than the chats: zoom out until signed in.
                        else if ((string)msg["wp"] == "login")
                            web.ZoomFactor = (bool)msg["on"] ? LoginZoom : Zoom;
                    }
                    catch { /* not ours */ }
                };
                if (LayoutScript() is string script)
                    await core.AddScriptToExecuteOnDocumentCreatedAsync(script);
                core.Navigate(Home);
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "WhatsApp chats: WebView2 failed to start");
            }
        }

        /// <summary>Over the open pod: chats where its body is; the pod's rect keeps it open (screen DIPs).</summary>
        public void ShowOver(Rect chats, Rect pod)
        {
            chatsRect = chats;
            podRect = pod;
            Left = chats.Left;
            Top = chats.Top;
            Width = Math.Max(200, chats.Width);
            Height = Math.Max(200, chats.Height);
            outsideSince = DateTime.MaxValue;
            if (!IsVisible)
            {
                if (LayoutScript() is string script)
                    _ = web.CoreWebView2?.ExecuteScriptAsync(script);
                Back(); // each time it opens: the chat list
                Show();
            }
            KeepAbove();
            pointerTimer.Start();
        }

        public new void Hide()
        {
            pointerTimer.Stop();
            base.Hide();
        }

        private void Close(bool notify)
        {
            Hide();
            if (notify)
                PointerLeft?.Invoke();
        }

        /// <summary>From the chat back to the list (the pod's back button).</summary>
        public void Back() => _ = web.CoreWebView2?.ExecuteScriptAsync("window.__wpBack && window.__wpBack()");

        /// <summary>Above the island, which keeps putting itself on top.</summary>
        public void KeepAbove()
        {
            if (hwnd != IntPtr.Zero && IsVisible)
                SetWindowPos(hwnd, new IntPtr(-1), 0, 0, 0, 0, 0x0013); // TOPMOST, NOSIZE | NOMOVE | NOACTIVATE
        }

        private void WatchPointer()
        {
            if (!GetCursorPos(out var p))
                return;
            var dpi = VisualTreeHelper.GetDpi(this);
            var pt = new Point(p.x / dpi.DpiScaleX, p.y / dpi.DpiScaleY);
            if (chatsRect.Contains(pt) || podRect.Contains(pt))
            {
                outsideSince = DateTime.MaxValue;
                return;
            }
            if (outsideSince == DateTime.MaxValue)
                outsideSince = DateTime.Now;
            else if ((DateTime.Now - outsideSince).TotalMilliseconds >= LeaveMs)
                Close(true);
        }

        /// <summary>
        /// The one-column layout (assets/island/whatsapp.js). Read from disk each time, so a fix to it applies the
        /// next time the pod opens, without restarting (which would also risk the WhatsApp session).
        /// </summary>
        private static string LayoutScript()
        {
            try { return File.ReadAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "assets", "island", "whatsapp.js")); }
            catch (Exception ex) { Logger.Warn($"WhatsApp chats: layout script missing: {ex.Message}"); return null; }
        }

        [StructLayout(LayoutKind.Sequential)] private struct POINT { public int x, y; }
        [DllImport("user32.dll")] private static extern bool GetCursorPos(out POINT p);
        [DllImport("user32.dll")] private static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
        [DllImport("user32.dll")] private static extern int GetWindowLong(IntPtr hwnd, int index);
        [DllImport("user32.dll")] private static extern int SetWindowLong(IntPtr hwnd, int index, int value);
        [DllImport("dwmapi.dll")] private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);
    }
}
