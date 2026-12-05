using System;
using System.IO;
using System.Linq;
using Microsoft.Extensions.DependencyInjection;
using System.Threading;
using System.Windows;

namespace Lively.Services
{
    /// <summary>
    /// The picture behind windows that float over the desktop (menu bar, Dock, taskbar mod, desktop widgets), for
    /// their Liquid Glass to refract: the running Lively wallpaper itself when it is a picture, otherwise its
    /// thumbnail (a still of the video / web page). Not the Windows desktop picture: Lively does not keep that one
    /// in sync, it can be an old unrelated image. Video and GIF wallpapers also expose their file, so the glass can
    /// play it underneath and move with the wallpaper (served from <see cref="MediaHost"/>, see <see cref="MediaFolder"/>).
    /// </summary>
    public static class GlassWallpaper
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private static readonly object syncLock = new();
        private static Timer timer;
        private static string sourcePath;
        private static DateTime sourceWrite;
        private static string url;
        private static int imageWidth, imageHeight, copies;
        private static string mediaPath;
        private static double topLuminance = 0.5;
        private static bool needsCapture;

        /// <summary>
        /// The wallpaper moves but the glass has no file to play (web pages, apps): "Cristal en vivo" has to capture
        /// the screen behind the glass. Pictures never change and video / GIF wallpapers are played by the page.
        /// </summary>
        public static bool NeedsCapture { get { EnsureWatching(); lock (syncLock) return needsCapture; } }

        /// <summary>Virtual host the pages load the moving wallpaper from; map it to <see cref="MediaFolder"/>.</summary>
        public const string MediaHost = "wallmedia.wallpaperly";

        /// <summary>Folder of the running video / GIF wallpaper, or null when the wallpaper does not move.</summary>
        public static string MediaFolder { get { lock (syncLock) return mediaPath == null ? null : Path.GetDirectoryName(mediaPath); } }

        /// <summary>Raised (on a worker thread) when the desktop picture changes.</summary>
        public static event Action Changed;

        /// <summary>
        /// The picture and where it lies, in DIP relative to a window at (<paramref name="windowLeftDip"/>,
        /// <paramref name="windowTopDip"/>): { url, x, y, w, h }, or null when there is no picture.
        /// </summary>
        public static object For(double windowLeftDip, double windowTopDip)
        {
            EnsureWatching();
            lock (syncLock)
            {
                if (url == null || imageWidth <= 0 || imageHeight <= 0)
                    return null;
                // "Fill" (Windows' default and what Lively sets): cover the primary screen, centred.
                double sw = SystemParameters.PrimaryScreenWidth, sh = SystemParameters.PrimaryScreenHeight;
                double scale = Math.Max(sw / imageWidth, sh / imageHeight);
                double w = imageWidth * scale, h = imageHeight * scale;
                // The video is placed by the page itself (its frame size is only known there): screen size and window
                // position let it cover the screen the same way.
                var video = mediaPath == null ? null : $"https://{MediaHost}/{Uri.EscapeDataString(Path.GetFileName(mediaPath))}";
                return new { url, x = (sw - w) / 2 - windowLeftDip, y = (sh - h) / 2 - windowTopDip, w, h, video, sw, sh, winX = windowLeftDip, winY = windowTopDip, topLum = topLuminance };
            }
        }

        /// <summary>Points <see cref="MediaHost"/> of a page at the current moving wallpaper's folder.</summary>
        public static void MapMedia(Microsoft.Web.WebView2.Core.CoreWebView2 core, ref string mappedFolder)
        {
            var folder = MediaFolder;
            if (core == null || folder == mappedFolder)
                return;
            try
            {
                if (mappedFolder != null)
                    core.ClearVirtualHostNameToFolderMapping(MediaHost);
                if (folder != null)
                    core.SetVirtualHostNameToFolderMapping(MediaHost, folder, Microsoft.Web.WebView2.Core.CoreWebView2HostResourceAccessKind.Allow);
                mappedFolder = folder;
            }
            catch (Exception ex)
            {
                Logger.Warn($"Glass: cannot serve the moving wallpaper: {ex.Message}");
            }
        }

        private static void EnsureWatching()
        {
            lock (syncLock)
            {
                if (timer != null)
                    return;
                Check();
                timer = new Timer(_ => { if (Check()) Changed?.Invoke(); }, null, 3000, 3000);
            }
        }

        /// <summary>Returns true when the picture changed.</summary>
        private static bool Check()
        {
            try
            {
                var (path, media) = CurrentSource();
                var type = App.Services.GetRequiredService<Core.IDesktopCore>().Wallpapers.FirstOrDefault()?.Model?.LivelyInfo?.Type;
                lock (syncLock)
                    needsCapture = type != null && type != Models.Enums.WallpaperType.picture && media == null;
                if (string.IsNullOrEmpty(path) || !File.Exists(path))
                    return false;
                var write = File.GetLastWriteTimeUtc(path);
                lock (syncLock)
                {
                    if (path == sourcePath && write == sourceWrite && media == mediaPath)
                        return false;
                    mediaPath = media;

                    // Copy it where the pages can load it; alternate names so a page never reads a half-written file.
                    Directory.CreateDirectory(StartMenu.StartMenuAppsProvider.CacheDir);
                    var name = $"wallpaper_{copies++ % 2}.jpg";
                    var target = Path.Combine(StartMenu.StartMenuAppsProvider.CacheDir, name);
                    File.Copy(path, target, true);
                    using (var stream = File.OpenRead(target))
                    using (var image = System.Drawing.Image.FromStream(stream, false, false))
                    {
                        imageWidth = image.Width;
                        imageHeight = image.Height;
                        topLuminance = TopStripLuminance(image);
                    }
                    sourcePath = path;
                    sourceWrite = write;
                    url = $"https://smcache.wallpaperly/{name}?v={write.Ticks}";
                    return true;
                }
            }
            catch (Exception ex)
            {
                Logger.Warn($"Glass: cannot read the desktop picture: {ex.Message}");
                return false;
            }
        }

        /// <summary>
        /// Average brightness (0-1) of the part of the picture under a menu bar at the top of the screen, with the
        /// same "fill" crop Windows uses: the menu bar picks dark or light text from it.
        /// </summary>
        private static double TopStripLuminance(System.Drawing.Image image)
        {
            double sw = SystemParameters.PrimaryScreenWidth, sh = SystemParameters.PrimaryScreenHeight;
            double scale = Math.Max(sw / image.Width, sh / image.Height);
            var src = new System.Drawing.RectangleF((float)((image.Width * scale - sw) / 2 / scale), (float)((image.Height * scale - sh) / 2 / scale),
                (float)(sw / scale), (float)(32 / scale));
            using var small = new System.Drawing.Bitmap(48, 2);
            using (var g = System.Drawing.Graphics.FromImage(small))
                g.DrawImage(image, new System.Drawing.Rectangle(0, 0, 48, 2), src, System.Drawing.GraphicsUnit.Pixel);
            double sum = 0;
            for (int x = 0; x < 48; x++)
                for (int y = 0; y < 2; y++)
                {
                    var c = small.GetPixel(x, y);
                    sum += (0.2126 * c.R + 0.7152 * c.G + 0.0722 * c.B) / 255;
                }
            return sum / 96;
        }

        /// <summary>The still picture, and the moving file for video / GIF wallpapers (else null).</summary>
        private static (string still, string media) CurrentSource()
        {
            var model = App.Services.GetRequiredService<Core.IDesktopCore>().Wallpapers.FirstOrDefault()?.Model;
            if (model == null)
                return (null, null);
            var type = model.LivelyInfo?.Type;
            if (type == Models.Enums.WallpaperType.picture && File.Exists(model.FilePath))
                return (model.FilePath, null);
            // Moving wallpapers (video, GIF, web) reach the glass as live captures of the screen behind it: playing the
            // file again in every glass page decoded it once per page (a 4K AV1 video several times over, which could
            // freeze the PC), and a hidden copy was paused by the browser anyway, so the glass stood still.
            return (File.Exists(model.ThumbnailPath) ? model.ThumbnailPath : model.ImagePath, null);
        }
    }
}
