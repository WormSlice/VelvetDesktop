using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;

namespace Lively.UI.WinUI.Helpers
{
    /// <summary>
    /// Waits for the next video the user downloads (browsers write a temporary file and rename it when done), then
    /// reports it once it is complete. Only one wait at a time; a new one replaces the old.
    /// </summary>
    public static class DownloadWatcher
    {
        private static readonly string[] VideoExtensions = { ".mp4", ".webm", ".mov", ".mkv", ".gif" };
        private static FileSystemWatcher watcher;
        private static Timer expiry;
        private static readonly object gate = new();

        public static void WaitForVideo(TimeSpan timeout, Action<string> found)
        {
            lock (gate)
            {
                Stop();
                var folder = DownloadsFolder();
                if (!Directory.Exists(folder))
                    return;
                int done = 0;
                void OnFile(string path)
                {
                    if (Array.IndexOf(VideoExtensions, Path.GetExtension(path).ToLowerInvariant()) < 0)
                        return;
                    Task.Run(async () =>
                    {
                        if (!await WaitUntilCompleteAsync(path) || Interlocked.Exchange(ref done, 1) == 1)
                            return;
                        lock (gate) Stop();
                        found(path);
                    });
                }
                watcher = new FileSystemWatcher(folder) { IncludeSubdirectories = false, NotifyFilter = NotifyFilters.FileName | NotifyFilters.Size };
                watcher.Created += (_, e) => OnFile(e.FullPath);
                watcher.Renamed += (_, e) => OnFile(e.FullPath);
                watcher.EnableRaisingEvents = true;
                expiry = new Timer(_ => { lock (gate) Stop(); }, null, timeout, Timeout.InfiniteTimeSpan);
            }
        }

        private static void Stop()
        {
            watcher?.Dispose();
            watcher = null;
            expiry?.Dispose();
            expiry = null;
        }

        /// <summary>The file stops growing and can be opened exclusively: the browser is done with it.</summary>
        private static async Task<bool> WaitUntilCompleteAsync(string path)
        {
            long last = -1;
            for (int i = 0; i < 600; i++)
            {
                await Task.Delay(1000);
                try
                {
                    var info = new FileInfo(path);
                    if (!info.Exists)
                        return false;
                    if (info.Length > 0 && info.Length == last)
                    {
                        using var s = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.None);
                        return true;
                    }
                    last = info.Length;
                }
                catch (IOException)
                {
                    // Still being written.
                }
            }
            return false;
        }

        private static string DownloadsFolder()
        {
            // The real Downloads folder (it can be moved, e.g. to another drive or OneDrive).
            if (SHGetKnownFolderPath(new Guid("374DE290-123F-4565-9164-39C4925E467B"), 0, IntPtr.Zero, out var p) == 0)
            {
                try { return Marshal.PtrToStringUni(p); }
                finally { Marshal.FreeCoTaskMem(p); }
            }
            return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Downloads");
        }

        [DllImport("shell32.dll")]
        private static extern int SHGetKnownFolderPath([MarshalAs(UnmanagedType.LPStruct)] Guid id, uint flags, IntPtr token, out IntPtr path);
    }
}
