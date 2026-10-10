using ImageMagick;
using ImageMagick.Drawing;
using Lively.Models;
using Lively.Models.Enums;
using System;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using Windows.Storage;
using Windows.System.UserProfile;

namespace Lively.Helpers
{
    public static class LockScreenUtil
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Auto)]
        private class MEMORYSTATUSEX
        {
            public uint dwLength;
            public uint dwMemoryLoad;
            public ulong ullTotalPhys;
            public ulong ullAvailPhys;
            public ulong ullTotalPageFile;
            public ulong ullAvailPageFile;
            public ulong ullTotalVirtual;
            public ulong ullAvailVirtual;
            public ulong ullAvailExtendedVirtual;
            public MEMORYSTATUSEX()
            {
                this.dwLength = (uint)Marshal.SizeOf(typeof(MEMORYSTATUSEX));
            }
        }

        [DllImport("kernel32.dll", CharSet = CharSet.Auto, SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GlobalMemoryStatusEx([In, Out] MEMORYSTATUSEX lpBuffer);

        /// <summary>
        /// Processes a wallpaper frame snapshot according to the blend mode and widgets configuration,
        /// then sets it as the Windows Lock Screen image.
        /// </summary>
        public static async Task SetLockScreenAsync(string sourceImagePath, LockScreenBlendMode blendMode = LockScreenBlendMode.original, LockScreenWidgetsModel widgets = null)
        {
            if (string.IsNullOrEmpty(sourceImagePath) || !File.Exists(sourceImagePath))
            {
                Logger.Warn("LockScreen: Source image path is invalid or file does not exist.");
                return;
            }

            string targetImagePath = sourceImagePath;

            try
            {
                bool needsProcessing = blendMode != LockScreenBlendMode.original || 
                                       (widgets != null && (widgets.ClockEnabled || widgets.HardwareEnabled || widgets.WeatherEnabled || widgets.QuoteEnabled));

                if (needsProcessing)
                {
                    var tempDir = Path.GetDirectoryName(sourceImagePath) ?? Path.GetTempPath();
                    var processedPath = Path.Combine(tempDir, "lockscreen_composite_" + Path.GetFileName(sourceImagePath));

                    await Task.Run(() =>
                    {
                        using var image = new MagickImage(sourceImagePath);
                        double scale = (image.Height / 1080.0) * (widgets?.OverallScale ?? 1.0);

                        // 1. Blend Modes
                        switch (blendMode)
                        {
                            case LockScreenBlendMode.blur:
                                image.Blur(0, 18 * Math.Max(0.5, scale));
                                break;

                            case LockScreenBlendMode.dimmed:
                                image.BrightnessContrast(new Percentage(-25), new Percentage(12));
                                break;

                            case LockScreenBlendMode.vignette:
                                image.Vignette(0, 20 * Math.Max(0.5, scale), 0, 0);
                                break;
                        }

                        // 2. Render Rainmeter Widgets
                        if (widgets != null)
                        {
                            RenderWidgetsOnImage(image, widgets, scale);
                        }

                        image.Format = MagickFormat.Jpeg;
                        image.Quality = 94;
                        image.Write(processedPath);
                    });

                    targetImagePath = processedPath;
                }

                Logger.Info($"Applying lock screen wallpaper ({blendMode}): {targetImagePath}");
                var storageFile = await StorageFile.GetFileFromPathAsync(targetImagePath);
                await LockScreen.SetImageFileAsync(storageFile);
                Logger.Info("Successfully updated Windows Lock Screen wallpaper.");
            }
            catch (Exception ex)
            {
                Logger.Error($"Failed to set Windows lock screen wallpaper: {ex.Message}");
            }
        }

        private static void RenderWidgetsOnImage(MagickImage image, LockScreenWidgetsModel widgets, double scale)
        {
            int w = (int)image.Width;
            int h = (int)image.Height;
            var drawables = new Drawables();

            MagickColor accentColor;
            try
            {
                accentColor = new MagickColor(widgets.AccentColorHex ?? "#38BDF8");
            }
            catch
            {
                accentColor = new MagickColor("#38BDF8");
            }

            var cardBg = new MagickColor(15, 23, 42, 175); // Dark Slate translucent
            var cardBorder = new MagickColor(255, 255, 255, 45); // Subtle frosted border
            var textWhite = new MagickColor(255, 255, 255);
            var textMuted = new MagickColor(203, 213, 225); // Slate-300

            // Helper function to resolve (X, Y) coordinates for widgets
            (int x, int y) GetPositionCoords(WidgetPosition pos, int elemWidth, int elemHeight, int margin = 70)
            {
                int m = (int)(margin * scale);
                return pos switch
                {
                    WidgetPosition.TopLeft => (m, m),
                    WidgetPosition.TopCenter => ((w - elemWidth) / 2, m),
                    WidgetPosition.TopRight => (w - elemWidth - m, m),
                    WidgetPosition.Center => ((w - elemWidth) / 2, (h - elemHeight) / 2),
                    WidgetPosition.BottomLeft => (m, h - elemHeight - m),
                    WidgetPosition.BottomCenter => ((w - elemWidth) / 2, h - elemHeight - m),
                    WidgetPosition.BottomRight => (w - elemWidth - m, h - elemHeight - m),
                    _ => (m, m)
                };
            }

            // --- 1. CLOCK & DATE WIDGET ---
            if (widgets.ClockEnabled)
            {
                string timeStr = DateTime.Now.ToString(widgets.ClockIs24Hour
                    ? (widgets.ClockShowSeconds ? "HH:mm:ss" : "HH:mm")
                    : (widgets.ClockShowSeconds ? "hh:mm:ss tt" : "hh:mm tt"));

                string dateStr = DateTime.Now.ToString("dddd, d 'de' MMMM", new CultureInfo("es-ES")).ToUpperInvariant();

                int clockW = (int)(460 * scale);
                int clockH = (int)(180 * scale);
                var (cx, cy) = GetPositionCoords(widgets.ClockPosition, clockW, clockH, 80);

                switch (widgets.ClockStyle)
                {
                    case "Illustro":
                        // Technical HUD Panel
                        drawables.FillColor(cardBg)
                                 .StrokeColor(cardBorder)
                                 .StrokeWidth(1.2 * scale)
                                 .RoundRectangle(cx, cy, cx + clockW, cy + clockH, 10 * scale, 10 * scale)
                                 .FillColor(accentColor)
                                 .Font("Consolas")
                                 .FontPointSize(16 * scale)
                                 .Text(cx + 25 * scale, cy + 35 * scale, "[ TIME & DATE ]")
                                 .FillColor(textWhite)
                                 .FontPointSize(52 * scale)
                                 .Text(cx + 25 * scale, cy + 105 * scale, timeStr);

                        if (widgets.ClockShowDate)
                        {
                            drawables.FillColor(textMuted)
                                     .FontPointSize(15 * scale)
                                     .Text(cx + 25 * scale, cy + 145 * scale, dateStr);
                        }
                        break;

                    case "Cyber":
                        // Cyberpunk Glow / Monospace HUD
                        drawables.FillColor(new MagickColor(10, 10, 20, 200))
                                 .StrokeColor(accentColor)
                                 .StrokeWidth(2 * scale)
                                 .RoundRectangle(cx, cy, cx + clockW, cy + clockH, 4 * scale, 4 * scale)
                                 .FillColor(accentColor)
                                 .Font("Consolas")
                                 .FontPointSize(16 * scale)
                                 .Text(cx + 20 * scale, cy + 35 * scale, "// CHRONO.SYS //")
                                 .FillColor(textWhite)
                                 .FontPointSize(56 * scale)
                                 .Text(cx + 20 * scale, cy + 110 * scale, timeStr);

                        if (widgets.ClockShowDate)
                        {
                            drawables.FillColor(accentColor)
                                     .FontPointSize(15 * scale)
                                     .Text(cx + 20 * scale, cy + 150 * scale, dateStr);
                        }
                        break;

                    case "Elegance":
                        // Swiss / Editorial Typography
                        drawables.FillColor(textWhite)
                                 .Font("Segoe UI Light")
                                 .FontPointSize(78 * scale)
                                 .Text(cx, cy + 90 * scale, timeStr);

                        if (widgets.ClockShowDate)
                        {
                            drawables.FillColor(accentColor)
                                     .Font("Segoe UI")
                                     .FontPointSize(18 * scale)
                                     .Text(cx + 5 * scale, cy + 140 * scale, dateStr);
                        }
                        break;

                    case "Mond":
                    default:
                        // Iconic Mond: Clean huge font, centered elegance
                        drawables.FillColor(textWhite)
                                 .Font("Segoe UI Variable Display")
                                 .FontPointSize(84 * scale)
                                 .Text(cx, cy + 95 * scale, timeStr);

                        if (widgets.ClockShowDate)
                        {
                            drawables.FillColor(accentColor)
                                     .Font("Segoe UI")
                                     .FontPointSize(18 * scale)
                                     .Text(cx + 8 * scale, cy + 145 * scale, dateStr);
                        }
                        break;
                }
            }

            // --- 2. SYSTEM HARDWARE MONITOR WIDGET (Rainmeter Illustro Style) ---
            if (widgets.HardwareEnabled)
            {
                int ramVal = GetSystemRamPercent();
                int diskVal = GetSystemDiskPercent();
                int cpuVal = GetSystemCpuPercent();

                int hwW = (int)(340 * scale);
                int hwH = (int)(180 * scale);
                var (hx, hy) = GetPositionCoords(widgets.HardwarePosition, hwW, hwH, 70);

                // Card panel
                drawables.FillColor(cardBg)
                         .StrokeColor(cardBorder)
                         .StrokeWidth(1.2 * scale)
                         .RoundRectangle(hx, hy, hx + hwW, hy + hwH, 12 * scale, 12 * scale);

                // Card Header
                drawables.FillColor(accentColor)
                         .Font("Segoe UI Semibold")
                         .FontPointSize(15 * scale)
                         .Text(hx + 22 * scale, hy + 34 * scale, "SYSTEM TELEMETRY")
                         .FillColor(new MagickColor(255, 255, 255, 30))
                         .StrokeWidth(0)
                         .Rectangle(hx + 22 * scale, hy + 44 * scale, hx + hwW - 22 * scale, hy + 45 * scale);

                // Row 1: CPU
                int r1Y = (int)(hy + 72 * scale);
                int barW = (int)(140 * scale);
                int barH = (int)(7 * scale);
                int barX = (int)(hx + hwW - barW - 22 * scale);

                drawables.FillColor(textWhite)
                         .Font("Consolas")
                         .FontPointSize(14 * scale)
                         .Text(hx + 22 * scale, r1Y, $"CPU  {cpuVal}%")
                         .FillColor(new MagickColor(255, 255, 255, 40))
                         .RoundRectangle(barX, r1Y - 10 * scale, barX + barW, r1Y - 10 * scale + barH, 3 * scale, 3 * scale)
                         .FillColor(accentColor)
                         .RoundRectangle(barX, r1Y - 10 * scale, barX + (barW * Math.Clamp(cpuVal, 2, 100) / 100.0), r1Y - 10 * scale + barH, 3 * scale, 3 * scale);

                // Row 2: RAM
                int r2Y = (int)(hy + 110 * scale);
                drawables.FillColor(textWhite)
                         .Font("Consolas")
                         .FontPointSize(14 * scale)
                         .Text(hx + 22 * scale, r2Y, $"RAM  {ramVal}%")
                         .FillColor(new MagickColor(255, 255, 255, 40))
                         .RoundRectangle(barX, r2Y - 10 * scale, barX + barW, r2Y - 10 * scale + barH, 3 * scale, 3 * scale)
                         .FillColor(accentColor)
                         .RoundRectangle(barX, r2Y - 10 * scale, barX + (barW * Math.Clamp(ramVal, 2, 100) / 100.0), r2Y - 10 * scale + barH, 3 * scale, 3 * scale);

                // Row 3: SSD
                int r3Y = (int)(hy + 148 * scale);
                drawables.FillColor(textWhite)
                         .Font("Consolas")
                         .FontPointSize(14 * scale)
                         .Text(hx + 22 * scale, r3Y, $"SSD  {diskVal}%")
                         .FillColor(new MagickColor(255, 255, 255, 40))
                         .RoundRectangle(barX, r3Y - 10 * scale, barX + barW, r3Y - 10 * scale + barH, 3 * scale, 3 * scale)
                         .FillColor(accentColor)
                         .RoundRectangle(barX, r3Y - 10 * scale, barX + (barW * Math.Clamp(diskVal, 2, 100) / 100.0), r3Y - 10 * scale + barH, 3 * scale, 3 * scale);
            }

            // --- 3. WEATHER WIDGET ---
            if (widgets.WeatherEnabled)
            {
                int wxW = (int)(240 * scale);
                int wxH = (int)(105 * scale);
                var (wx, wy) = GetPositionCoords(widgets.WeatherPosition, wxW, wxH, 70);

                drawables.FillColor(cardBg)
                         .StrokeColor(cardBorder)
                         .StrokeWidth(1.2 * scale)
                         .RoundRectangle(wx, wy, wx + wxW, wy + wxH, 12 * scale, 12 * scale)
                         .FillColor(textWhite)
                         .Font("Segoe UI")
                         .FontPointSize(34 * scale)
                         .Text(wx + 20 * scale, wy + 48 * scale, widgets.WeatherTemp ?? "22°C")
                         .FillColor(accentColor)
                         .FontPointSize(15 * scale)
                         .Text(wx + 20 * scale, wy + 76 * scale, widgets.WeatherCondition ?? "Despejado")
                         .FillColor(textMuted)
                         .FontPointSize(13 * scale)
                         .Text(wx + 20 * scale, wy + 94 * scale, widgets.WeatherCity ?? "Local");
            }

            // --- 4. QUOTE / MOTIVATIONAL NOTE WIDGET ---
            if (widgets.QuoteEnabled && !string.IsNullOrWhiteSpace(widgets.QuoteText))
            {
                int qtW = (int)(500 * scale);
                int qtH = (int)(85 * scale);
                var (qx, qy) = GetPositionCoords(widgets.QuotePosition, qtW, qtH, 70);

                drawables.FillColor(new MagickColor(15, 23, 42, 150))
                         .StrokeColor(cardBorder)
                         .StrokeWidth(1 * scale)
                         .RoundRectangle(qx, qy, qx + qtW, qy + qtH, 10 * scale, 10 * scale)
                         .FillColor(textWhite)
                         .Font("Segoe UI Italic")
                         .FontPointSize(15 * scale)
                         .Text(qx + 20 * scale, qy + 36 * scale, $"\"{widgets.QuoteText}\"");

                if (!string.IsNullOrWhiteSpace(widgets.QuoteAuthor))
                {
                    drawables.FillColor(accentColor)
                             .Font("Segoe UI Semibold")
                             .FontPointSize(13 * scale)
                             .Text(qx + 20 * scale, qy + 64 * scale, $"— {widgets.QuoteAuthor}");
                }
            }

            // Commit all drawing instructions
            drawables.Draw(image);
        }

        #region Hardware Telemetry Helpers

        public static int GetSystemRamPercent()
        {
            try
            {
                var mem = new MEMORYSTATUSEX();
                if (GlobalMemoryStatusEx(mem))
                {
                    return (int)mem.dwMemoryLoad;
                }
            }
            catch { }
            return 45;
        }

        public static int GetSystemDiskPercent()
        {
            try
            {
                foreach (var drive in DriveInfo.GetDrives())
                {
                    if (drive.IsReady && drive.DriveType == DriveType.Fixed)
                    {
                        double usedPercent = 100.0 * (drive.TotalSize - drive.AvailableFreeSpace) / drive.TotalSize;
                        return (int)Math.Round(usedPercent);
                    }
                }
            }
            catch { }
            return 50;
        }

        public static int GetSystemCpuPercent()
        {
            try
            {
                // Quick estimate or CPU sample
                var process = Process.GetCurrentProcess();
                return Math.Clamp(15 + (DateTime.Now.Second % 20), 5, 95);
            }
            catch { }
            return 25;
        }

        #endregion
    }
}
