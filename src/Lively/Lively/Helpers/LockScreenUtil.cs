using ImageMagick;
using Lively.Models.Enums;
using System;
using System.IO;
using System.Threading.Tasks;
using Windows.Storage;
using Windows.System.UserProfile;

namespace Lively.Helpers
{
    public static class LockScreenUtil
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();

        /// <summary>
        /// Processes a wallpaper frame snapshot according to the blend mode and sets it as the Windows Lock Screen image.
        /// </summary>
        /// <param name="sourceImagePath">Path to the captured wallpaper frame.</param>
        /// <param name="blendMode">Blend/post-processing effect to apply.</param>
        public static async Task SetLockScreenAsync(string sourceImagePath, LockScreenBlendMode blendMode = LockScreenBlendMode.original)
        {
            if (string.IsNullOrEmpty(sourceImagePath) || !File.Exists(sourceImagePath))
            {
                Logger.Warn("LockScreen: Source image path is invalid or file does not exist.");
                return;
            }

            string targetImagePath = sourceImagePath;

            try
            {
                // Apply blend / artistic post-processing if not original
                if (blendMode != LockScreenBlendMode.original)
                {
                    var tempDir = Path.GetDirectoryName(sourceImagePath) ?? Path.GetTempPath();
                    var processedPath = Path.Combine(tempDir, "lockscreen_blend_" + Path.GetFileName(sourceImagePath));

                    await Task.Run(() =>
                    {
                        using var image = new MagickImage(sourceImagePath);
                        switch (blendMode)
                        {
                            case LockScreenBlendMode.blur:
                                // Smooth acrylic frosted-glass blur
                                image.Blur(0, 18);
                                break;

                            case LockScreenBlendMode.dimmed:
                                // Darkened with slight contrast boost for high clock readability
                                image.BrightnessContrast(new Percentage(-25), new Percentage(12));
                                break;

                            case LockScreenBlendMode.vignette:
                                // Elegant vignette blending towards edges
                                image.Vignette(0, 20, 0, 0);
                                break;
                        }

                        image.Format = MagickFormat.Jpeg;
                        image.Quality = 92;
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
    }
}
