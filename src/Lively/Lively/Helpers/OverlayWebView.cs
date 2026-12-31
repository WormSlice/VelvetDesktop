using System.IO;
using System.Threading.Tasks;
using Microsoft.Web.WebView2.Core;

namespace Lively.Helpers
{
    /// <summary>
    /// One WebView2 engine for every desktop overlay (widgets, Dock, island, Start menu): one browser process and one
    /// GPU process shared by all of them, instead of a pair each (~250 MB apiece). WhatsApp and the assistant keep
    /// their own folders, where their sign-ins live.
    /// </summary>
    public static class OverlayWebView
    {
        private static Task<CoreWebView2Environment> env;

        /// <summary>
        /// Rendering on the dedicated GPU on laptops with two: on the integrated one the overlays' blur and animations
        /// (and the screen effects) dropped to 15-20 FPS. No Edge extra service processes.
        /// Optimized mode (low-resource PCs): the power-saving GPU, reduced motion (liquidglass.css stops the endless
        /// animations) and at most two renderer processes. Read when the engine starts: it applies from the next start.
        /// </summary>
        public static CoreWebView2EnvironmentOptions Options() => new()
        {
            AdditionalBrowserArguments = (Lively.Common.Helpers.PerformanceMode.Optimized
                ? "--force_low_power_gpu --force-prefers-reduced-motion --renderer-process-limit=2"
                : "--force_high_performance_gpu") + " --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection"
                // Widget alarms, reminders and timers ring by themselves, without a click first.
                + " --autoplay-policy=no-user-gesture-required"
        };

        // The "Dock" folder is the island's, which keeps its settings (localStorage) there.
        public static Task<CoreWebView2Environment> Environment =>
            env ??= CoreWebView2Environment.CreateAsync(null, Path.Combine(Lively.Common.Constants.CommonPaths.AppDataDir, "WebView2", "Dock"), Options());
    }
}
