using Lively.Common.Helpers;
using Lively.Models;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Threading;
using Windows.UI.Notifications;
using Windows.UI.Notifications.Management;

namespace Lively.Services.Mods
{
    /// <summary>
    /// "Isla dinámica" (its own section in the app, settings in island.json): a black island hanging from the top edge
    /// of the screen, always there. It shows what is playing (with controls on hover), Windows notifications, volume
    /// and charging changes and quick actions; up to four pods a side open on hover into an app drawer, a song list
    /// or a photo. The page (assets/island) animates it all; this side feeds it and cuts the window to its shapes.
    /// </summary>
    public static class IslandService
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private static IslandWindow window;
        private static DispatcherTimer mediaTimer, quickTimer;
        private static int lastVolume = -1;
        private static bool lastMuted;
        private static bool? lastCharging;
        private static readonly HashSet<uint> seenNotifications = new();
        private static bool notificationsReady, notificationsTried, appsRefreshed;
        private static IslandSettingsModel settings = new();
        private static FileSystemWatcher watcher;
        private static Timer reloadTimer;
        private static readonly string[] SongTypes = { ".mp3", ".m4a", ".aac", ".flac", ".wav", ".ogg", ".opus", ".webm" };

        /// <summary>Reads island.json, shows the island if it is on and follows the file from then on.</summary>
        public static void Start() => Ui.Run(() =>
        {
            if (watcher == null)
            {
                var dir = Path.GetDirectoryName(IslandSettingsStore.FilePath);
                Directory.CreateDirectory(dir);
                // The app saves by writing a temporary file and renaming it: watch both kinds of change.
                watcher = new FileSystemWatcher(dir, "*.json") { NotifyFilter = NotifyFilters.LastWrite | NotifyFilters.FileName | NotifyFilters.Size };
                watcher.Changed += OnSettingsFileChanged;
                watcher.Created += OnSettingsFileChanged;
                watcher.Renamed += OnSettingsFileChanged;
                watcher.EnableRaisingEvents = true;
            }
            Apply(IslandSettingsStore.Load());
        });

        public static void Stop() => Ui.Run(() =>
        {
            if (watcher != null)
            {
                watcher.EnableRaisingEvents = false;
                watcher.Dispose();
                watcher = null;
            }
            CloseWindow();
        });

        private static void OnSettingsFileChanged(object sender, FileSystemEventArgs e)
        {
            if (!string.Equals(e.Name, Path.GetFileName(IslandSettingsStore.FilePath), StringComparison.OrdinalIgnoreCase))
                return;
            reloadTimer?.Dispose();
            reloadTimer = new Timer(_ => Ui.Run(() => Apply(IslandSettingsStore.Load())), null, 250, Timeout.Infinite);
        }

        private static void Apply(IslandSettingsModel s)
        {
            settings = s;
            if (!s.Enabled)
            {
                CloseWindow();
                return;
            }
            if (window == null)
            {
                window = new IslandWindow(HostsFor(s));
                window.MessageReceived += OnMessage;
                window.Show();
                mediaTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(1) };
                mediaTimer.Tick += async (o, e) => await PushMediaAsync();
                mediaTimer.Start();
                // Volume and charging are watched often so the island answers the keys right away.
                quickTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(200) };
                quickTimer.Tick += (o, e) => { CheckVolumeAndPower(); window?.UpdateFullscreen(); }; // a capture overlay is noticed at once
                quickTimer.Start();
                _ = StartNotificationsAsync();
                Logger.Info("Dynamic Island enabled.");
            }
            // The app's section picks drawer apps from the installed-apps list (apps.json): refresh it once a session.
            if (!appsRefreshed)
            {
                appsRefreshed = true;
                ThreadPool.QueueUserWorkItem(_ => StartMenu.StartMenuAppsProvider.RefreshApps());
            }
            _ = PushPodsAsync();
        }

        private static void CloseWindow()
        {
            SetAudio(false);
            mediaTimer?.Stop();
            quickTimer?.Stop();
            mediaTimer = quickTimer = null;
            window?.Close();
            window = null;
            whatsApp?.Close();
            whatsApp = null;
        }

        #region pods

        /// <summary>Sends the pods to the page; music and photo pods get their folder served to it.</summary>
        private static async Task PushPodsAsync()
        {
            var w = window;
            var s = settings;
            if (w == null || !w.IsReady)
                return; // the page asks again with "ready"
            // Off the UI thread: song folders are listed and app icons extracted.
            var pods = await Task.Run(() => BuildPods(s));
            if (window != w)
                return;
            // The page only reaches folders mapped before it loaded: a new one means loading it again (it then
            // says "ready" and gets the pods).
            if (w.MapFolders(HostsFor(s)))
            {
                w.Reload();
                return;
            }
            w.Post("pods", new { joined = s.Joined, theme = s.Theme, color = s.Color, glassOpacity = s.GlassOpacity, pods });
        }

        /// <summary>The folders the page needs: each music pod's songs and each photo pod's picture.</summary>
        private static List<(string host, string folder)> HostsFor(IslandSettingsModel s)
        {
            var hosts = new List<(string, string)>();
            foreach (var p in s.Pods)
            {
                if (p.Type == "music" && Directory.Exists(p.Folder))
                    hosts.Add((HostFor(p), p.Folder));
                else if (p.Type == "photo" && File.Exists(p.Photo))
                    hosts.Add((HostFor(p), Path.GetDirectoryName(p.Photo)));
            }
            return hosts;
        }

        private static List<object> BuildPods(IslandSettingsModel s)
        {
            var pods = new List<object>();
            foreach (var side in new[] { "left", "right" })
            {
                foreach (var p in s.Pods.Where(p => p.Side == side).Take(4))
                {
                    var host = HostFor(p);
                    try
                    {
                        switch (p.Type)
                        {
                            case "music":
                                var songs = new List<object>();
                                if (Directory.Exists(p.Folder))
                                {
                                    var options = new EnumerationOptions { RecurseSubdirectories = true, IgnoreInaccessible = true };
                                    foreach (var f in Directory.EnumerateFiles(p.Folder, "*", options)
                                        .Where(f => SongTypes.Contains(Path.GetExtension(f).ToLowerInvariant())).Take(500)
                                        .OrderBy(f => Path.GetFileName(f), StringComparer.CurrentCultureIgnoreCase))
                                    {
                                        var rel = Path.GetRelativePath(p.Folder, f);
                                        songs.Add(new { name = Path.GetFileNameWithoutExtension(f), url = $"https://{host}/" + string.Join("/", rel.Split('\\').Select(Uri.EscapeDataString)) });
                                    }
                                }
                                pods.Add(new { id = p.Id, side, type = "music", title = p.Title, songs });
                                break;
                            case "photo":
                                string url = null;
                                if (File.Exists(p.Photo))
                                    url = $"https://{host}/{Uri.EscapeDataString(Path.GetFileName(p.Photo))}";
                                pods.Add(new { id = p.Id, side, type = "photo", title = p.Title, photo = url });
                                break;
                            case "whatsapp":
                                pods.Add(new { id = p.Id, side, type = "whatsapp", title = p.Title, icon = WhatsAppApp()?.Icon });
                                break;
                            default:
                                var apps = (p.Apps ?? new()).Take(IslandPodModel.MaxApps).Select(a => new
                                {
                                    id = a.Id,
                                    name = a.Name,
                                    icon = IconFor(a)
                                }).ToList();
                                pods.Add(new { id = p.Id, side, type = "apps", title = p.Title, apps });
                                break;
                        }
                    }
                    catch (Exception ex)
                    {
                        Logger.Warn($"Island: pod {p.Id} ({p.Type}) skipped: {ex.Message}");
                    }
                }
            }
            return pods;
        }

        /// <summary>A page host per pod (letters and digits only, as host names need).</summary>
        private static string HostFor(IslandPodModel p) =>
            "pod-" + new string((p.Id ?? "x").Where(char.IsLetterOrDigit).Take(16).ToArray()).ToLowerInvariant() + ".wallpaperly";

        private static string IconFor(IslandAppModel a)
        {
            if (!string.IsNullOrEmpty(a.Icon) && File.Exists(Path.Combine(StartMenu.StartMenuAppsProvider.CacheDir, "icons", a.Icon)))
                return a.Icon;
            if (string.IsNullOrEmpty(a.Id))
                return null;
            // Programs picked by path, and apps whose cached icon is gone: ask the shell for one.
            return StartMenu.StartMenuAppsProvider.GetIcon(IsPath(a.Id) ? a.Id : "shell:AppsFolder\\" + a.Id);
        }

        private static bool IsPath(string id) => Path.IsPathRooted(id) && File.Exists(id);

        /// <summary>Launches only what the user put in a drawer (the page cannot ask for anything else).</summary>
        private static void Launch(string podId, string appId)
        {
            var app = settings.Pods.FirstOrDefault(p => p.Id == podId && p.Type == "apps")?.Apps?.FirstOrDefault(a => a.Id == appId);
            if (app == null)
                return;
            try
            {
                if (IsPath(app.Id))
                    StartMenu.StartMenuAppsProvider.OpenPath(app.Id);
                else
                    StartMenu.StartMenuAppsProvider.LaunchApp(app.Id);
            }
            catch (Exception ex)
            {
                Logger.Warn($"Island: could not open {app.Name}: {ex.Message}");
            }
        }

        private static void OpenPhoto(string podId)
        {
            var photo = settings.Pods.FirstOrDefault(p => p.Id == podId && p.Type == "photo")?.Photo;
            if (File.Exists(photo))
                StartMenu.StartMenuAppsProvider.OpenPath(photo);
        }

        #endregion

        private static async Task PushMediaAsync()
        {
            if (window == null)
                return;
            var media = await Tahoe.TahoeSystem.ReadMediaInfoAsync();
            window?.Post("media", media);
            whatsApp?.KeepAbove(); // the island re-asserts its place on top; the chats stay over it
            if (notificationsReady)
                await PollNotificationsAsync();
        }

        private static Lively.Common.Services.NAudioVisualizerService audio;
        private static long audioSentAt;

        /// <summary>
        /// The sound spectrum (loopback capture of what the PC plays), ~30 times a second, only while the island shows
        /// its music bars: they follow the song instead of a canned animation.
        /// </summary>
        private static void SetAudio(bool on)
        {
            try
            {
                if (on && audio == null)
                {
                    audio = new Lively.Common.Services.NAudioVisualizerService();
                    audio.AudioDataAvailable += OnAudioData;
                    audio.Start();
                }
                else if (!on && audio != null)
                {
                    audio.AudioDataAvailable -= OnAudioData;
                    audio.Stop();
                    audio.Dispose();
                    audio = null;
                }
            }
            catch (Exception ex)
            {
                Logger.Warn($"Island: audio capture failed: {ex.Message}");
            }
        }

        private static void OnAudioData(object sender, double[] values)
        {
            long now = Environment.TickCount64;
            if (now - audioSentAt < 33)
                return;
            audioSentAt = now;
            var data = values.Take(96).Select(v => Math.Round(v, 4)).ToArray();
            Ui.Run(() => window?.Post("audio", data));
        }

        private static void CheckVolumeAndPower()
        {
            if (window == null)
                return;
            try
            {
                var (level, muted) = Tahoe.TahoeSystem.Audio.Get();
                int v = (int)Math.Round(level * 100);
                if (lastVolume >= 0 && (v != lastVolume || muted != lastMuted))
                    window.Post("osd", new { kind = "volume", value = v, muted });
                lastVolume = v;
                lastMuted = muted;
            }
            catch { /* no audio device */ }

            if (GetSystemPowerStatus(out var p) && p.BatteryFlag != 128 && p.BatteryFlag != 255)
            {
                bool charging = p.ACLineStatus == 1;
                if (lastCharging.HasValue && lastCharging != charging)
                    window.Post("osd", new { kind = "charge", value = (int)Math.Min(100, (int)p.BatteryLifePercent), on = charging });
                lastCharging = charging;
            }
        }

        private static void OnMessage(string action, JObject msg)
        {
            switch (action)
            {
                case "ready":
                    _ = PushMediaAsync();
                    _ = PushPodsAsync();
                    break;
                case "media":
                    var op = (string)msg["op"];
                    if (op is "prev" or "next" or "playpause" or "stop")
                        _ = Tahoe.TahoeSystem.MediaAsync(op);
                    break;
                case "audio":
                    SetAudio((bool?)msg["on"] == true);
                    break;
                case "quick":
                    Quick((string)msg["kind"]);
                    break;
                case "launch":
                    Launch((string)msg["pod"], (string)msg["app"]);
                    break;
                case "open_photo":
                    OpenPhoto((string)msg["pod"]);
                    break;
                case "whatsapp_show":
                    ShowWhatsApp(new Rect((double)msg["x"], (double)msg["y"], (double)msg["w"], (double)msg["h"]),
                        new Rect((double)msg["pod"]["x"], (double)msg["pod"]["y"], (double)msg["pod"]["w"], (double)msg["pod"]["h"]));
                    break;
                case "whatsapp_hide":
                    whatsApp?.Hide();
                    break;
                case "whatsapp_back":
                    whatsApp?.Back();
                    break;
                case "whatsapp_app":
                    whatsApp?.Hide();
                    if (WhatsAppApp()?.Id is string waId)
                        StartMenu.StartMenuAppsProvider.LaunchApp(waId);
                    else
                        StartMenu.StartMenuAppsProvider.OpenPath("https://web.whatsapp.com/");
                    break;
            }
        }

        #region whatsapp

        private static WhatsAppPanel whatsApp;

        /// <summary>The installed WhatsApp app (its id and icon), from the installed-apps list.</summary>
        private static StartMenu.StartMenuAppsProvider.AppEntry WhatsAppApp()
        {
            try
            {
                var path = StartMenu.StartMenuAppsProvider.AppsListPath;
                if (!File.Exists(path))
                    return null;
                return JsonConvert.DeserializeObject<List<StartMenu.StartMenuAppsProvider.AppEntry>>(File.ReadAllText(path))?
                    .FirstOrDefault(a => string.Equals(a.Name, "WhatsApp", StringComparison.OrdinalIgnoreCase));
            }
            catch
            {
                return null;
            }
        }

        /// <summary>Puts the chats over the open pod (rects in DIPs, relative to the island window).</summary>
        private static void ShowWhatsApp(Rect chats, Rect pod)
        {
            if (window == null)
                return;
            if (whatsApp == null)
            {
                whatsApp = new WhatsAppPanel();
                whatsApp.UnreadChanged += n => window?.Post("whatsapp_badge", new { count = n });
                whatsApp.Notified += (title, body, icon) =>
                {
                    // The WhatsApp app, when it runs, already notifies (and the island shows those): no doubles.
                    if (settings.NotificationsMode == "windows" || System.Diagnostics.Process.GetProcessesByName("WhatsApp.Root").Length > 0)
                        return;
                    window?.Post("notify", new { app = "WhatsApp", title, body, icon });
                };
                // The pointer left the pod and its chats: the pod closes, like the others.
                whatsApp.PointerLeft += () => window?.Post("whatsapp_collapse", null);
                whatsApp.ChatOpenChanged += chat => window?.Post("whatsapp_state", new { chat });
            }
            double left = window.Left, top = window.Top;
            chats.Offset(left, top);
            pod.Offset(left, top);
            whatsApp.ShowOver(chats, pod);
        }

        #endregion

        private static void Quick(string kind)
        {
            try
            {
                switch (kind)
                {
                    case "screenshot":
                        // Win+Shift+S: the system snipping bar.
                        foreach (var vk in new byte[] { 0x5B, 0x10, 0x53 }) keybd_event(vk, 0, 0, StartMenu.StartMenuHook.OwnInputMarker);
                        foreach (var vk in new byte[] { 0x53, 0x10, 0x5B }) keybd_event(vk, 0, 2, StartMenu.StartMenuHook.OwnInputMarker);
                        break;
                    case "assistant": AssistantService.TogglePanelFromHotkey(); break;
                    case "calc": System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo("calc.exe") { UseShellExecute = true }); break;
                    case "settings": System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo("ms-settings:") { UseShellExecute = true }); break;
                    case "lock": StartMenu.StartMenuService.Power("lock"); break;
                }
            }
            catch (Exception ex)
            {
                Logger.Warn($"Island: quick action {kind} failed: {ex.Message}");
            }
        }

        #region notifications

        /// <summary>
        /// Windows notifications through the public listener API. Windows asks the user once for permission; when it
        /// is refused (or unavailable for the app) the island simply shows no notifications.
        /// </summary>
        private static async Task StartNotificationsAsync()
        {
            if (notificationsTried)
                return;
            notificationsTried = true;
            try
            {
                var listener = UserNotificationListener.Current;
                var access = await listener.RequestAccessAsync();
                if (access != UserNotificationListenerAccessStatus.Allowed)
                {
                    Logger.Info($"Island: notification access {access}.");
                    return;
                }
                // What is already in the Action Center is old news.
                foreach (var n in await listener.GetNotificationsAsync(NotificationKinds.Toast))
                    seenNotifications.Add(n.Id);
                notificationsReady = true;
                Logger.Info("Island: notifications on.");
            }
            catch (Exception ex)
            {
                Logger.Info($"Island: notifications unavailable: {ex.Message}");
            }
        }

        private static async Task PollNotificationsAsync()
        {
            try
            {
                var list = await UserNotificationListener.Current.GetNotificationsAsync(NotificationKinds.Toast);
                foreach (var n in list.Where(n => !seenNotifications.Contains(n.Id)).OrderBy(n => n.CreationTime))
                {
                    seenNotifications.Add(n.Id);
                    var texts = n.Notification?.Visual?.GetBinding(KnownNotificationBindings.ToastGeneric)?.GetTextElements()?.Select(t => t.Text).Where(t => !string.IsNullOrWhiteSpace(t)).ToList() ?? new();
                    string icon = null;
                    try
                    {
                        var logo = n.AppInfo.DisplayInfo.GetLogo(new Windows.Foundation.Size(64, 64));
                        using var stream = await logo.OpenReadAsync();
                        using var net = stream.AsStreamForRead();
                        using var ms = new MemoryStream();
                        await net.CopyToAsync(ms);
                        if (ms.Length > 0 && ms.Length < 500_000)
                            icon = "data:image/png;base64," + Convert.ToBase64String(ms.ToArray());
                    }
                    catch { /* no logo */ }
                    // "Solo en Windows": the island lets them be.
                    if (settings.NotificationsMode == "windows")
                        continue;
                    window?.Post("notify", new
                    {
                        app = n.AppInfo?.DisplayInfo?.DisplayName,
                        title = texts.FirstOrDefault(),
                        body = string.Join(" · ", texts.Skip(1)),
                        icon
                    });
                }
            }
            catch (Exception ex)
            {
                Logger.Debug($"Island: notifications read failed: {ex.Message}");
            }
        }

        #endregion

        [StructLayout(LayoutKind.Sequential)]
        private struct SYSTEM_POWER_STATUS { public byte ACLineStatus, BatteryFlag, BatteryLifePercent, SystemStatusFlag; public int BatteryLifeTime, BatteryFullLifeTime; }
        [DllImport("kernel32.dll")] private static extern bool GetSystemPowerStatus(out SYSTEM_POWER_STATUS status);
        [DllImport("user32.dll")] private static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);

        /// <summary>
        /// Transparent, never-activated, topmost window across the top of the primary screen; its region is cut to the
        /// island and its pods so everything else lets clicks through. Hidden while a full-screen app is in front.
        /// </summary>
        private sealed class IslandWindow : Window
        {
            public event Action<string, JObject> MessageReceived;
            private readonly WebView2 web = new();
            private IntPtr hwnd;
            private bool ready, fullscreen;
            private readonly Dictionary<string, string> pending = new();
            private readonly Dictionary<string, string> mappedHosts = new();
            private List<(double x, double y, double w, double h)> shapes = new();
            // Room for the island, four pods a side and an open pod (an app drawer or a photo) below them.
            private const double HeightDip = 640;

            private readonly List<(string host, string folder)> initialHosts;

            public bool IsReady => ready;

            /// <param name="hosts">The pods' folders, served from the first load on.</param>
            public IslandWindow(List<(string host, string folder)> hosts)
            {
                initialHosts = hosts;
                WindowStyle = WindowStyle.None;
                ResizeMode = ResizeMode.NoResize;
                ShowInTaskbar = false;
                ShowActivated = false;
                Topmost = true;
                Title = "Velvet Desktop Dynamic Island";
                Background = null;
                Width = SystemParameters.PrimaryScreenWidth;
                Height = HeightDip;
                // Hanging from the top edge of the primary screen (UpdateFullscreen moves it under a top bar).
                Left = 0;
                Top = 0;
                Content = web;
                Loaded += async (s, e) => await InitAsync();
                // A new resolution: span the screen again (the page centres the island on the window).
                Microsoft.Win32.SystemEvents.DisplaySettingsChanged += OnDisplayChanged;
                Closed += (s, e) =>
                {
                    Microsoft.Win32.SystemEvents.DisplaySettingsChanged -= OnDisplayChanged;
                    Services.GlassWallpaper.Changed -= OnWallpaperChanged;
                    Helpers.WgcCapture.FrameArrived -= OnCaptureFrame;
                    liveOn = false;
                    liveWake.Set();
                };
            }

            private void OnDisplayChanged(object sender, EventArgs e) => Dispatcher.BeginInvoke(() =>
            {
                Left = 0;
                Width = SystemParameters.PrimaryScreenWidth;
            });

            protected override void OnSourceInitialized(EventArgs e)
            {
                base.OnSourceInitialized(e);
                hwnd = new WindowInteropHelper(this).Handle;
                if (HwndSource.FromHwnd(hwnd)?.CompositionTarget is HwndTarget target)
                    target.BackgroundColor = Colors.Transparent;
                // Per-pixel transparency through DWM (like the Dock): the page's transparent parts show the desktop.
                var margins = new MARGINS { left = -1, right = -1, top = -1, bottom = -1 };
                DwmExtendFrameIntoClientArea(hwnd, ref margins);
                int noRound = 1;
                DwmSetWindowAttribute(hwnd, 33, ref noRound, sizeof(int));
                // No system backdrop: a never-activated window would get its flat grey fallback around the island.
                int noBackdrop = 1;
                DwmSetWindowAttribute(hwnd, 38, ref noBackdrop, sizeof(int));
                // Blur-behind with an empty region blurs nothing but makes DWM honour per-pixel alpha, so the corners
                // around the island show the screen (as the Control Center does).
                var empty = CreateRectRgn(0, 0, -1, -1);
                var bb = new DWM_BLURBEHIND { dwFlags = 0x1 | 0x2, fEnable = true, hRgnBlur = empty };
                DwmEnableBlurBehindWindow(hwnd, ref bb);
                DeleteObject(empty);
                SetWindowLong(hwnd, -20, GetWindowLong(hwnd, -20) | 0x08000000 | 0x80); // NOACTIVATE | TOOLWINDOW
                // Clicks must reach the page without activating the window (else the browser swallows them).
                HwndSource.FromHwnd(hwnd)?.AddHook((IntPtr h, int msg, IntPtr w, IntPtr l, ref bool handled) =>
                {
                    if (msg != 0x0021) // WM_MOUSEACTIVATE
                        return IntPtr.Zero;
                    handled = true;
                    return (IntPtr)3; // MA_NOACTIVATE
                });
                ApplyRegion();
            }

            private async Task InitAsync()
            {
                try
                {
                    var env = await Helpers.OverlayWebView.Environment;
                    await web.EnsureCoreWebView2Async(env);
                    web.DefaultBackgroundColor = System.Drawing.Color.Transparent;
                    var core = web.CoreWebView2;
                    core.Settings.AreDefaultContextMenusEnabled = false;
                    core.Settings.IsStatusBarEnabled = false;
                    core.Settings.IsZoomControlEnabled = false;
                    core.SetVirtualHostNameToFolderMapping("island.wallpaperly", Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "assets", "island"), CoreWebView2HostResourceAccessKind.Allow);
                    // App icons for the drawers (the Start menu's icon cache).
                    Directory.CreateDirectory(StartMenu.StartMenuAppsProvider.CacheDir);
                    core.SetVirtualHostNameToFolderMapping("smcache.wallpaperly", StartMenu.StartMenuAppsProvider.CacheDir, CoreWebView2HostResourceAccessKind.Allow);
                    // The Liquid Glass theme: the same glass engine as GlassOS's Control Center.
                    core.SetVirtualHostNameToFolderMapping("macos.wallpaperly", Tahoe.TahoeIcons.AssetsDir, CoreWebView2HostResourceAccessKind.Allow);
                    Services.GlassWallpaper.Changed += OnWallpaperChanged;
                    MapFolders(initialHosts);
                    core.WebMessageReceived += OnWebMessage;
                    core.Navigate("https://island.wallpaperly/index.html");
                }
                catch (Exception ex)
                {
                    Logger.Error(ex, "Island: WebView2 failed to start");
                }
            }

            /// <summary>Serves each pod's folder (songs, photo) to the page under its own host.</summary>
            /// <returns>True when a folder was newly mapped: the page has to load again to reach it.</returns>
            public bool MapFolders(List<(string host, string folder)> hosts)
            {
                var core = web.CoreWebView2;
                if (core == null)
                    return false;
                bool added = false;
                foreach (var (host, folder) in hosts)
                {
                    if (mappedHosts.TryGetValue(host, out var current) && string.Equals(current, folder, StringComparison.OrdinalIgnoreCase))
                        continue;
                    try
                    {
                        if (current != null)
                            core.ClearVirtualHostNameToFolderMapping(host);
                        core.SetVirtualHostNameToFolderMapping(host, folder, CoreWebView2HostResourceAccessKind.Allow);
                        mappedHosts[host] = folder;
                        added = true;
                    }
                    catch (Exception ex)
                    {
                        Logger.Warn($"Island: cannot serve {folder}: {ex.Message}");
                    }
                }
                return added;
            }

            public void Reload()
            {
                if (web.CoreWebView2 == null)
                    return;
                ready = false; // messages wait for the page's "ready" again
                web.CoreWebView2.Reload();
            }

            // ---------- Liquid Glass theme: the wallpaper under the glass, moving with it ----------
            private List<Rect> glassRects = new();
            // A capture loop instead of a timer: while what is behind the island changes it reads as fast as Windows
            // allows (the page redraws the glass at the screen's rate from the latest frame); when nothing changes it
            // rests. A new glass area (the island grows) wakes it at once.
            private Thread liveThread;
            private volatile bool liveOn;
            private readonly AutoResetEvent liveWake = new(false);
            private int lastFrameSig;

            private void OnWallpaperChanged() => Dispatcher.BeginInvoke(new Action(() => { PostWallpaper(); UpdateLiveGlass(); }));

            private void PostWallpaper()
            {
                if (hwnd == IntPtr.Zero)
                    return;
                Post("wallpaper", Services.GlassWallpaper.For(Left, Top));
            }

            private void UpdateLiveGlass()
            {
                // The island sits over apps: what is behind it moves even over a still wallpaper.
                bool on = glassRects.Count > 0 && Lively.Common.Helpers.GlassSettings.LiveGlass;
                if (on && liveOn)
                {
                    liveWake.Set(); // new area: capture it now
                    return;
                }
                if (on == liveOn)
                    return;
                liveOn = on;
                if (on)
                {
                    Helpers.WgcCapture.FrameArrived += OnCaptureFrame;
                    liveThread = new Thread(LiveLoop) { IsBackground = true, Name = "Island live glass", Priority = ThreadPriority.BelowNormal };
                    liveThread.Start();
                }
                else
                {
                    Helpers.WgcCapture.FrameArrived -= OnCaptureFrame;
                    liveWake.Set();
                    Post("frames", Array.Empty<object>());
                }
            }

            // A window behind the island has a new frame (GPU capture, at the content's own rate): send it on.
            private void OnCaptureFrame() => liveWake.Set();

            private void LiveLoop()
            {
                while (liveOn)
                {
                    bool changed = SendGlassFrames();
                    // New frames wake the loop; windows read without the GPU capture are looked at again every
                    // 33 ms while they change, every 0.3 s when they do not.
                    liveWake.WaitOne(changed ? 33 : 300);
                }
            }

            private bool SendGlassFrames()
            {
                try
                {
                    double left = 0, top = 0, dpi = 1;
                    var rects = glassRects;
                    Dispatcher.Invoke(() => { dpi = VisualTreeHelper.GetDpi(this).DpiScaleX; left = Left * dpi; top = Top * dpi; });
                    var items = Helpers.LiveGlassFrames.Capture(rects, left, top, dpi);
                    var json = JsonConvert.SerializeObject(items);
                    int sig = json.GetHashCode();
                    if (sig == lastFrameSig)
                        return false;
                    lastFrameSig = sig;
                    var message = "{\"action\":\"frames\",\"state\":" + json + "}";
                    Dispatcher.BeginInvoke(new Action(() =>
                    {
                        if (liveOn && ready)
                            web.CoreWebView2?.PostWebMessageAsString(message);
                    }));
                    return true;
                }
                catch (Exception ex)
                {
                    Logger.Debug($"Island: live glass frame failed: {ex.Message}");
                    return false;
                }
            }

            public void Post(string action, object state)
            {
                var json = JsonConvert.SerializeObject(new { action, state });
                if (ready && web.CoreWebView2 != null)
                    web.CoreWebView2.PostWebMessageAsString(json);
                else
                    pending[action] = json;
            }

            private void OnWebMessage(object sender, CoreWebView2WebMessageReceivedEventArgs e)
            {
                try
                {
                    var msg = JObject.Parse(e.TryGetWebMessageAsString());
                    var action = (string)msg["action"];
                    if (action == "ready")
                    {
                        ready = true;
                        foreach (var json in pending.Values)
                            web.CoreWebView2.PostWebMessageAsString(json);
                        pending.Clear();
                        PostWallpaper();
                    }
                    else if (action == "glass_rects" && msg["rects"] is JArray glass)
                    {
                        glassRects = glass.Select(r => new Rect((double)r["x"], (double)r["y"], (double)r["w"], (double)r["h"])).ToList();
                        UpdateLiveGlass();
                        return;
                    }
                    else if (action == "shapes" && msg["shapes"] is JArray arr)
                    {
                        shapes = arr.Select(s => ((double)s["x"], (double)s["y"], (double)s["w"], (double)s["h"])).ToList();
                        ApplyRegion();
                        return;
                    }
                    else if (action == "js_error")
                    {
                        Logger.Error($"Island page error: {msg["error"]}");
                        return;
                    }
                    MessageReceived?.Invoke(action, msg);
                }
                catch (Exception ex)
                {
                    Logger.Error(ex, "Island: bad web message");
                }
            }

            private void ApplyRegion()
            {
                if (hwnd == IntPtr.Zero)
                    return;
                double dpi = VisualTreeHelper.GetDpi(this).DpiScaleX;
                var region = CreateRectRgn(0, 0, 0, 0);
                if (!fullscreen)
                {
                    foreach (var (x, y, w, h) in shapes)
                    {
                        var part = CreateRectRgn((int)Math.Floor(x * dpi), (int)Math.Floor(y * dpi), (int)Math.Ceiling((x + w) * dpi), (int)Math.Ceiling((y + h) * dpi));
                        CombineRgn(region, region, part, 2 /* RGN_OR */);
                        DeleteObject(part);
                    }
                }
                SetWindowRgn(hwnd, region, true); // the system owns the region now
            }

            /// <summary>Steps aside while a full-screen app (video, game) is in front, like the taskbar.</summary>
            public void UpdateFullscreen()
            {
                // It hangs from the screen's top edge like a notch, also over the macOS bar (whose middle is empty).
                if (Math.Abs(Top) > 0.5)
                    Top = 0;
                var fg = GetForegroundWindow();
                bool fs = false, overlay = false;
                if (fg != IntPtr.Zero && fg != GetShellWindow() && GetWindowRect(fg, out var r))
                {
                    GetWindowThreadProcessId(fg, out var pid);
                    var cls = new System.Text.StringBuilder(64);
                    GetClassName(fg, cls, 64);
                    fs = pid != Environment.ProcessId && cls.ToString() is not ("Progman" or "WorkerW")
                        && r.left <= 0 && r.top <= 0 && r.right >= GetSystemMetrics(0) && r.bottom >= GetSystemMetrics(1);
                    // A full-screen always-on-top window of another app is a screen overlay (the Snipping Tool's
                    // capture, Game Bar): the island steps aside and does not climb over it.
                    overlay = fs && (GetWindowLong(fg, -20 /* GWL_EXSTYLE */) & 0x8 /* WS_EX_TOPMOST */) != 0;
                }
                if (!overlay)
                    SetWindowPos(hwnd, new IntPtr(-1), 0, 0, 0, 0, 0x0013);
                // The user can keep it over games and videos too (notifications, music), never over a capture.
                if (settings.KeepOnFullscreen && !overlay)
                    fs = false;
                if (fs == fullscreen)
                    return;
                fullscreen = fs;
                ApplyRegion();
            }

            [StructLayout(LayoutKind.Sequential)] private struct MARGINS { public int left, right, top, bottom; }
            [StructLayout(LayoutKind.Sequential)] private struct DWM_BLURBEHIND { public uint dwFlags; public bool fEnable; public IntPtr hRgnBlur; public bool fTransitionOnMaximized; }
            [DllImport("dwmapi.dll")] private static extern int DwmEnableBlurBehindWindow(IntPtr hwnd, ref DWM_BLURBEHIND bb);
            [DllImport("gdi32.dll")] private static extern bool DeleteObject(IntPtr obj);
            [DllImport("gdi32.dll")] private static extern int CombineRgn(IntPtr dest, IntPtr a, IntPtr b, int mode);
            [StructLayout(LayoutKind.Sequential)] private struct RECT { public int left, top, right, bottom; }
            [DllImport("dwmapi.dll")] private static extern int DwmExtendFrameIntoClientArea(IntPtr hwnd, ref MARGINS m);
            [DllImport("dwmapi.dll")] private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);
            [DllImport("user32.dll")] private static extern int GetWindowLong(IntPtr hwnd, int index);
            [DllImport("user32.dll")] private static extern int SetWindowLong(IntPtr hwnd, int index, int value);
            [DllImport("gdi32.dll")] private static extern IntPtr CreateRectRgn(int l, int t, int r, int b);
            [DllImport("user32.dll")] private static extern int SetWindowRgn(IntPtr hwnd, IntPtr rgn, bool redraw);
            [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
            [DllImport("user32.dll")] private static extern IntPtr GetShellWindow();
            [DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr hwnd, out RECT r);
            [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr hwnd, out int pid);
            [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetClassName(IntPtr hwnd, System.Text.StringBuilder sb, int max);
            [DllImport("user32.dll")] private static extern int GetSystemMetrics(int index);
            [DllImport("user32.dll")] private static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
        }
    }
}
