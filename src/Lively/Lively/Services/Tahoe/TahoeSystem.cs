using System;
using System.IO;
using System.Linq;
using System.Management;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using Windows.Devices.Radios;
using Windows.Media.Control;
using Windows.Networking.Connectivity;

namespace Lively.Services.Tahoe
{
    /// <summary>
    /// Control Center back-ends, all through public Windows APIs: Core Audio (volume), WMI (brightness),
    /// Windows.Devices.Radios (Wi-Fi / Bluetooth) and the system media transport controls (now playing).
    /// </summary>
    internal static class TahoeSystem
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();

        public sealed class State
        {
            public bool WifiOn { get; set; }
            public string WifiName { get; set; }
            public bool? BtOn { get; set; }
            public int? Brightness { get; set; }
            public int? Volume { get; set; }
            public bool Muted { get; set; }
            public string Title { get; set; }
            public string Artist { get; set; }
            public string Art { get; set; }
            public bool Playing { get; set; }
        }

        public static async Task<State> ReadAsync()
        {
            var s = new State();
            try
            {
                var radios = await Radio.GetRadiosAsync();
                var wifi = radios.FirstOrDefault(r => r.Kind == RadioKind.WiFi);
                var bt = radios.FirstOrDefault(r => r.Kind == RadioKind.Bluetooth);
                s.WifiOn = wifi?.State == RadioState.On;
                s.BtOn = bt == null ? null : bt.State == RadioState.On;
            }
            catch (Exception ex)
            {
                Logger.Warn($"Tahoe: radios unavailable: {ex.Message}");
            }
            try
            {
                s.WifiName = NetworkInformation.GetInternetConnectionProfile()?.ProfileName;
            }
            catch { }

            s.Brightness = GetBrightness();
            try
            {
                var (vol, muted) = Audio.Get();
                s.Volume = (int)Math.Round(vol * 100);
                s.Muted = muted;
            }
            catch (Exception ex)
            {
                Logger.Warn($"Tahoe: volume unavailable: {ex.Message}");
            }

            var media = await ReadMediaInfoAsync();
            s.Title = media?.Title;
            s.Artist = media?.Artist;
            s.Art = media?.Art;
            s.Playing = media?.Playing == true;
            return s;
        }

        private static Task<GlobalSystemMediaTransportControlsSessionManager> managerTask;
        private static long managerFailedAt;

        /// <summary>
        /// The media session manager, asked for once (asking again every second piled up calls whenever a player's
        /// session hung); after a failure it is asked again 15 s later.
        /// </summary>
        private static Task<GlobalSystemMediaTransportControlsSessionManager> Manager()
        {
            var t = managerTask;
            if (t == null || (t.IsFaulted || t.IsCanceled) && Environment.TickCount64 - managerFailedAt > 15000)
            {
                managerTask = t = GlobalSystemMediaTransportControlsSessionManager.RequestAsync().AsTask();
                t.ContinueWith(_ => managerFailedAt = Environment.TickCount64, TaskContinuationOptions.NotOnRanToCompletion);
            }
            return t;
        }

        private static string artKey, artUrl;

        public sealed class MediaInfo
        {
            public string Title { get; set; }
            public string Art { get; set; }
            public string Artist { get; set; }
            public bool Playing { get; set; }
            public double Position { get; set; }
            public double Duration { get; set; }
        }

        private static Task<MediaInfo> smtcRead;
        private static MediaInfo lastSmtc;

        /// <summary>
        /// What is playing (island, music widget, Control Center): title, artist and progress, or null when nothing is.
        /// A player whose media session hangs (a browser's, at times) makes every query wait ~10 s and then fail: the
        /// query is never repeated while one is pending, is waited on for 2 s at most, and meanwhile the app making
        /// the sound is reported from its window title instead.
        /// </summary>
        public static async Task<MediaInfo> ReadMediaInfoAsync()
        {
            if (smtcRead == null || smtcRead.IsCompleted)
                smtcRead = Task.Run(ReadSmtcAsync); // its calls block while a session hangs: never on the UI thread
            var read = smtcRead;
            if (await Task.WhenAny(read, Task.Delay(2000)) == read)
                lastSmtc = read.Result;
            else if (lastSmtc != null)
                return lastSmtc; // a slow answer while the last one is still good
            var smtc = read.IsCompleted ? read.Result : null;
            return smtc?.Title is { Length: > 0 } ? smtc : await Task.Run(AudioFallback) ?? smtc;
        }

        /// <summary>Media players and browsers whose sound counts as "something playing" (games and calls do not).</summary>
        private static readonly string[] Players =
        {
            "brave", "chrome", "msedge", "firefox", "opera", "vivaldi", "spotify", "vlc", "foobar2000", "aimp",
            "musicbee", "wmplayer", "Microsoft.Media.Player", "itunes", "AppleMusic", "deezer", "tidal", "Music.UI"
        };

        /// <summary>
        /// The player or browser making sound right now, with its window title as the song (Spotify: "Artist - Song",
        /// browsers: the tab's title). Used only when the media session cannot be read.
        /// </summary>
        private static MediaInfo AudioFallback()
        {
            try
            {
                using var en = new NAudio.CoreAudioApi.MMDeviceEnumerator();
                using var dev = en.GetDefaultAudioEndpoint(NAudio.CoreAudioApi.DataFlow.Render, NAudio.CoreAudioApi.Role.Multimedia);
                var sessions = dev.AudioSessionManager.Sessions;
                for (int i = 0; i < sessions.Count; i++)
                {
                    using var s = sessions[i];
                    if (s.State != NAudio.CoreAudioApi.Interfaces.AudioSessionState.AudioSessionStateActive || s.AudioMeterInformation.MasterPeakValue < 0.003f)
                        continue;
                    string name;
                    try { name = System.Diagnostics.Process.GetProcessById((int)s.GetProcessID).ProcessName; } catch { continue; }
                    var player = Players.FirstOrDefault(p => p.Equals(name, StringComparison.OrdinalIgnoreCase));
                    if (player == null)
                        continue;
                    // Browsers play sound from a helper process: the title is on the window of the main one.
                    var title = System.Diagnostics.Process.GetProcessesByName(name).Select(p => p.MainWindowTitle).FirstOrDefault(t => !string.IsNullOrWhiteSpace(t));
                    if (title == null)
                        continue;
                    return new MediaInfo { Title = CleanTitle(title), Artist = AppName(name), Playing = true };
                }
            }
            catch (Exception ex)
            {
                Logger.Debug($"Tahoe: audio sessions unavailable: {ex.Message}");
            }
            return null;
        }

        /// <summary>"Song - YouTube - Brave" → "Song".</summary>
        internal static string CleanTitle(string title)
        {
            foreach (var suffix in new[] { " - Brave", " - Google Chrome", " — Mozilla Firefox", " - Mozilla Firefox", " - Opera", " - Vivaldi", " - YouTube" })
            {
                int i = title.LastIndexOf(suffix, StringComparison.Ordinal);
                if (i > 0 && i + suffix.Length == title.Length)
                    title = title[..i];
            }
            // Edge: "Song - Personal: Microsoft Edge", "Song y 2 páginas más - Microsoft Edge".
            if (title.EndsWith("Microsoft Edge", StringComparison.Ordinal) && title.LastIndexOf(" - ", StringComparison.Ordinal) is > 0 and var edge)
                title = title[..edge];
            return title.Trim();
        }

        private static string AppName(string process) => process.ToLowerInvariant() switch
        {
            "brave" => "Brave", "chrome" => "Chrome", "msedge" => "Edge", "firefox" => "Firefox", "spotify" => "Spotify",
            "vlc" => "VLC", "microsoft.media.player" => "Reproductor multimedia", _ => process
        };

        private static async Task<MediaInfo> ReadSmtcAsync()
        {
            try
            {
                var session = (await Manager()).GetCurrentSession();
                if (session == null)
                    return null;
                var props = await session.TryGetMediaPropertiesAsync();
                var playing = session.GetPlaybackInfo()?.PlaybackStatus == GlobalSystemMediaTransportControlsSessionPlaybackStatus.Playing;
                var tl = session.GetTimelineProperties();
                double duration = (tl.EndTime - tl.StartTime).TotalSeconds;
                // Apps report the position only now and then: move it on by the time since their last update.
                double position = (tl.Position - tl.StartTime).TotalSeconds;
                if (playing)
                    position += (DateTimeOffset.Now - tl.LastUpdatedTime).TotalSeconds;
                var key = $"{props?.Title}|{props?.Artist}";
                if (key != artKey)
                {
                    artKey = key;
                    artUrl = null;
                    if (props?.Thumbnail != null)
                    {
                        using var stream = await props.Thumbnail.OpenReadAsync();
                        using var net = stream.AsStreamForRead();
                        using var ms = new MemoryStream();
                        await net.CopyToAsync(ms);
                        if (ms.Length > 0 && ms.Length < 2_000_000)
                            artUrl = "data:image/png;base64," + Convert.ToBase64String(ms.ToArray());
                    }
                }
                return new MediaInfo
                {
                    Title = props?.Title,
                    Artist = props?.Artist,
                    Art = artUrl,
                    Playing = playing,
                    Duration = Math.Max(0, duration),
                    Position = Math.Clamp(position, 0, Math.Max(0, duration))
                };
            }
            catch (Exception ex)
            {
                Logger.Debug($"Tahoe: media info unavailable: {ex.Message}");
                return null;
            }
        }

        /// <summary>CPU and RAM use (%), battery level (null without a battery) and charging, for system widgets.</summary>
        public static object ReadSystem()
        {
            int cpu = 0;
            if (GetSystemTimes(out var idle, out var kernel, out var user))
            {
                long i = idle - prevIdle, total = (kernel - prevKernel) + (user - prevUser);
                if (prevKernel != 0 && total > 0)
                    cpu = (int)Math.Round(Math.Clamp(100.0 * (total - i) / total, 0, 100));
                prevIdle = idle; prevKernel = kernel; prevUser = user;
            }
            var mem = new MEMORYSTATUSEX { dwLength = (uint)Marshal.SizeOf<MEMORYSTATUSEX>() };
            int ram = GlobalMemoryStatusEx(ref mem) ? (int)mem.dwMemoryLoad : 0;
            int? battery = null;
            bool charging = false;
            if (GetSystemPowerStatus(out var power) && power.BatteryFlag != 128 && power.BatteryFlag != 255 && power.BatteryLifePercent <= 100)
            {
                battery = power.BatteryLifePercent;
                charging = power.ACLineStatus == 1;
            }
            int disk = 0;
            try
            {
                var d = new DriveInfo(Path.GetPathRoot(Environment.SystemDirectory));
                disk = (int)Math.Round(100.0 * (d.TotalSize - d.TotalFreeSpace) / d.TotalSize);
            }
            catch { }
            double diskFree = 0, diskTotal = 0;
            try
            {
                var d = new DriveInfo(Path.GetPathRoot(Environment.SystemDirectory));
                diskFree = Math.Round(d.TotalFreeSpace / 1073741824.0, 1);
                diskTotal = Math.Round(d.TotalSize / 1073741824.0, 1);
            }
            catch { }
            var (down, up) = NetworkRate();
            return new
            {
                Cpu = cpu, Ram = ram, Battery = battery, Charging = charging, Disk = disk,
                DiskFreeGb = diskFree, DiskTotalGb = diskTotal,
                // Bytes per second over all the connected adapters, since the last call.
                NetDown = down, NetUp = up,
                // Seconds of battery left as Windows estimates it, -1 when unknown or charging.
                BatterySecs = battery != null && !charging ? power.BatteryLifeTime : -1,
                RamUsedGb = Math.Round((mem.ullTotalPhys - mem.ullAvailPhys) / 1073741824.0, 1),
                RamTotalGb = Math.Round(mem.ullTotalPhys / 1073741824.0, 1),
                Uptime = Environment.TickCount64 / 1000
            };
        }

        private static long prevIdle, prevKernel, prevUser;
        private static long netIn, netOut, netAt;

        private static (long down, long up) NetworkRate()
        {
            long rx = 0, tx = 0;
            try
            {
                foreach (var n in System.Net.NetworkInformation.NetworkInterface.GetAllNetworkInterfaces())
                {
                    if (n.OperationalStatus != System.Net.NetworkInformation.OperationalStatus.Up
                        || n.NetworkInterfaceType is System.Net.NetworkInformation.NetworkInterfaceType.Loopback or System.Net.NetworkInformation.NetworkInterfaceType.Tunnel)
                        continue;
                    var s = n.GetIPStatistics();
                    rx += s.BytesReceived;
                    tx += s.BytesSent;
                }
            }
            catch { return (0, 0); }
            long now = Environment.TickCount64, ms = now - netAt;
            (long down, long up) rate = netAt == 0 || ms <= 0 ? (0, 0) : (Math.Max(0, (rx - netIn) * 1000 / ms), Math.Max(0, (tx - netOut) * 1000 / ms));
            netIn = rx; netOut = tx; netAt = now;
            return rate;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct MEMORYSTATUSEX
        {
            public uint dwLength, dwMemoryLoad;
            public ulong ullTotalPhys, ullAvailPhys, ullTotalPageFile, ullAvailPageFile, ullTotalVirtual, ullAvailVirtual, ullAvailExtendedVirtual;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct SYSTEM_POWER_STATUS
        {
            public byte ACLineStatus, BatteryFlag, BatteryLifePercent, SystemStatusFlag;
            public int BatteryLifeTime, BatteryFullLifeTime;
        }

        [DllImport("kernel32.dll")] private static extern bool GetSystemTimes(out long idle, out long kernel, out long user);
        [DllImport("kernel32.dll")] private static extern bool GlobalMemoryStatusEx(ref MEMORYSTATUSEX status);
        [DllImport("kernel32.dll")] private static extern bool GetSystemPowerStatus(out SYSTEM_POWER_STATUS status);

        /// <summary>Recycle Bin item count and total size (all drives).</summary>
        public static (long count, long size) ReadRecycleBin()
        {
            var info = new SHQUERYRBINFO { cbSize = Marshal.SizeOf<SHQUERYRBINFO>() };
            return SHQueryRecycleBin(null, ref info) == 0 ? (info.i64NumItems, info.i64Size) : (0, 0);
        }

        [StructLayout(LayoutKind.Sequential, Pack = 4)]
        private struct SHQUERYRBINFO
        {
            public int cbSize;
            public long i64Size;
            public long i64NumItems;
        }

        [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
        private static extern int SHQueryRecycleBin(string rootPath, ref SHQUERYRBINFO info);

        public static async Task ToggleRadioAsync(RadioKind kind)
        {
            try
            {
                if (await Radio.RequestAccessAsync() != RadioAccessStatus.Allowed)
                    throw new UnauthorizedAccessException("radio access denied");
                var radio = (await Radio.GetRadiosAsync()).FirstOrDefault(r => r.Kind == kind);
                if (radio == null)
                    return;
                await radio.SetStateAsync(radio.State == RadioState.On ? RadioState.Off : RadioState.On);
            }
            catch (Exception ex)
            {
                // Some drivers refuse third-party toggling: open the matching Settings page instead.
                Logger.Warn($"Tahoe: cannot toggle {kind}: {ex.Message}");
                Services.StartMenu.StartMenuAppsProvider.OpenPath(kind == RadioKind.WiFi ? "ms-settings:network-wifi" : "ms-settings:bluetooth");
            }
        }

        public static async Task MediaAsync(string op)
        {
            try
            {
                var session = (await Manager()).GetCurrentSession();
                if (session == null)
                    return;
                switch (op)
                {
                    case "playpause": await session.TryTogglePlayPauseAsync(); break;
                    case "next": await session.TrySkipNextAsync(); break;
                    case "prev": await session.TrySkipPreviousAsync(); break;
                    // Players without a stop command at least pause.
                    case "stop":
                        if (!await session.TryStopAsync())
                            await session.TryPauseAsync();
                        break;
                }
            }
            catch (Exception ex)
            {
                Logger.Warn($"Tahoe: media command failed: {ex.Message}");
            }
        }

        #region brightness (WMI, laptop panels)

        private static int? GetBrightness()
        {
            try
            {
                using var searcher = new ManagementObjectSearcher("root/wmi", "SELECT CurrentBrightness FROM WmiMonitorBrightness WHERE Active=True");
                foreach (ManagementObject item in searcher.Get())
                    using (item)
                        return Convert.ToInt32(item["CurrentBrightness"]);
            }
            catch (Exception ex)
            {
                Logger.Debug($"Tahoe: brightness unavailable (no internal panel?): {ex.Message}");
            }
            return null;
        }

        public static void SetBrightness(int percent)
        {
            try
            {
                using var searcher = new ManagementObjectSearcher("root/wmi", "SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=True");
                foreach (ManagementObject item in searcher.Get())
                    using (item)
                        item.InvokeMethod("WmiSetBrightness", new object[] { (uint)0, (byte)Math.Clamp(percent, 0, 100) });
            }
            catch (Exception ex)
            {
                Logger.Warn($"Tahoe: cannot set brightness: {ex.Message}");
            }
        }

        #endregion

        #region volume (Core Audio)

        public static class Audio
        {
            public static (float level, bool muted) Get()
            {
                var ep = Endpoint();
                try
                {
                    Marshal.ThrowExceptionForHR(ep.GetMasterVolumeLevelScalar(out var level));
                    Marshal.ThrowExceptionForHR(ep.GetMute(out var muted));
                    return (level, muted);
                }
                finally
                {
                    Marshal.ReleaseComObject(ep);
                }
            }

            public static void Set(int percent)
            {
                var ep = Endpoint();
                try
                {
                    var ctx = Guid.Empty;
                    ep.SetMasterVolumeLevelScalar(Math.Clamp(percent, 0, 100) / 100f, ref ctx);
                    if (percent > 0)
                        ep.SetMute(false, ref ctx);
                }
                finally
                {
                    Marshal.ReleaseComObject(ep);
                }
            }

            private static IAudioEndpointVolume Endpoint()
            {
                var enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorComObject();
                try
                {
                    Marshal.ThrowExceptionForHR(enumerator.GetDefaultAudioEndpoint(0 /* eRender */, 1 /* eMultimedia */, out var device));
                    try
                    {
                        var iid = typeof(IAudioEndpointVolume).GUID;
                        Marshal.ThrowExceptionForHR(device.Activate(ref iid, 23 /* CLSCTX_ALL */, IntPtr.Zero, out var obj));
                        return (IAudioEndpointVolume)obj;
                    }
                    finally
                    {
                        Marshal.ReleaseComObject(device);
                    }
                }
                finally
                {
                    Marshal.ReleaseComObject(enumerator);
                }
            }

            [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")]
            private class MMDeviceEnumeratorComObject { }

            [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
            private interface IMMDeviceEnumerator
            {
                int NotImpl1();
                [PreserveSig] int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice device);
            }

            [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
            private interface IMMDevice
            {
                [PreserveSig] int Activate(ref Guid iid, int clsCtx, IntPtr activationParams, [MarshalAs(UnmanagedType.IUnknown)] out object obj);
            }

            [ComImport, Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
            private interface IAudioEndpointVolume
            {
                int RegisterControlChangeNotify(IntPtr notify);
                int UnregisterControlChangeNotify(IntPtr notify);
                int GetChannelCount(out int count);
                int SetMasterVolumeLevel(float levelDb, ref Guid ctx);
                [PreserveSig] int SetMasterVolumeLevelScalar(float level, ref Guid ctx);
                int GetMasterVolumeLevel(out float levelDb);
                [PreserveSig] int GetMasterVolumeLevelScalar(out float level);
                int SetChannelVolumeLevel(uint channel, float levelDb, ref Guid ctx);
                int SetChannelVolumeLevelScalar(uint channel, float level, ref Guid ctx);
                int GetChannelVolumeLevel(uint channel, out float levelDb);
                int GetChannelVolumeLevelScalar(uint channel, out float level);
                [PreserveSig] int SetMute([MarshalAs(UnmanagedType.Bool)] bool mute, ref Guid ctx);
                [PreserveSig] int GetMute([MarshalAs(UnmanagedType.Bool)] out bool mute);
            }
        }

        #endregion
    }
}
