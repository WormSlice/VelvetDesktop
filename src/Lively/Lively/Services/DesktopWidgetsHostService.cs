using Lively.Common;
using Lively.Common.Services;
using Lively.Views;
using System;
using System.IO;
using System.Linq;
using System.Threading;
using System.Windows;

namespace Lively.Services
{
    public class DesktopWidgetsHostService : IDesktopWidgetsHostService, IDisposable
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private DesktopWidgetsOverlayWindow overlayWindow;
        private FileSystemWatcher watcher;
        private Timer debounceTimer;
        private bool isStarted = false;

        private FileSystemWatcher modsWatcher;
        private Timer debounceTimerMods;
        private readonly ITransparentTbService transparentTbService;

        private System.Threading.Timer pollingTimer;
        private DateTime lastWidgetsFileTime = DateTime.MinValue;
        private DateTime lastModsFileTime = DateTime.MinValue;

        public DesktopWidgetsHostService(ITransparentTbService transparentTbService = null)
        {
            this.transparentTbService = transparentTbService;
        }

        public void Start()
        {
            if (isStarted) return;
            isStarted = true;
            Logger.Info("Starting DesktopWidgetsHostService...");

            try
            {
                Application.Current.Dispatcher.Invoke(() =>
                {
                    if (overlayWindow == null)
                    {
                        Logger.Info("Instantiating DesktopWidgetsOverlayWindow...");
                        overlayWindow = new DesktopWidgetsOverlayWindow();
                        overlayWindow.Show();
                        Logger.Info("DesktopWidgetsOverlayWindow shown successfully.");
                    }
                    else
                    {
                        overlayWindow.RefreshWidgets();
                    }
                });
            }
            catch (Exception ex)
            {
                Logger.Error(ex, $"Failed to start HTML5 widgets: {ex.Message}");
            }

            // A crash while the dock was on would leave the Windows taskbar hidden: bring it back first.
            Dock.DockService.RestoreAfterCrash();
            // Same for the Tahoe light/dark mode and wallpaper, unless the mod is still on (it re-applies them).
            Tahoe.TahoeService.RestoreAfterCrash(DesktopWidgetsService.LoadMods()?.Any(m =>
                (m.Id == Tahoe.TahoeService.ModId || m.Id == Tahoe.TahoeService.DeskModId) && m.IsEnabled) == true);

            // Apply mods on startup
            ApplyMods();
            // The Dynamic Island is its own feature (island.json), not a mod.
            Mods.IslandService.Start();

            // Subscribe to in-memory events
            DesktopWidgetsService.WidgetsChanged += OnWidgetsChanged;
            DesktopWidgetsService.ModsChanged += OnModsChangedMemory;

            // Setup file watchers on desktop_widgets.json and desktop_mods.json
            try
            {
                var dir = Constants.CommonPaths.AppDataDir;
                if (!Directory.Exists(dir))
                {
                    Directory.CreateDirectory(dir);
                }

                var widgetsPath = Path.Combine(dir, "desktop_widgets.json");
                var modsPath = Path.Combine(dir, "desktop_mods.json");
                if (File.Exists(widgetsPath)) lastWidgetsFileTime = File.GetLastWriteTimeUtc(widgetsPath);
                if (File.Exists(modsPath)) lastModsFileTime = File.GetLastWriteTimeUtc(modsPath);

                watcher = new FileSystemWatcher(dir, "desktop_widgets.json")
                {
                    NotifyFilter = NotifyFilters.LastWrite | NotifyFilters.FileName | NotifyFilters.Size,
                    EnableRaisingEvents = true
                };

                watcher.Changed += OnFileChanged;
                watcher.Created += OnFileChanged;
                watcher.Renamed += (s, e) => OnFileChanged(s, e);

                modsWatcher = new FileSystemWatcher(dir, "desktop_mods.json")
                {
                    NotifyFilter = NotifyFilters.LastWrite | NotifyFilters.FileName | NotifyFilters.Size,
                    EnableRaisingEvents = true
                };

                modsWatcher.Changed += OnModsFileChanged;
                modsWatcher.Created += OnModsFileChanged;
                modsWatcher.Renamed += (s, e) => OnModsFileChanged(s, e);

                // Polling fallback every 800ms to guarantee live reloading regardless of OS file notification drops
                pollingTimer = new System.Threading.Timer(_ =>
                {
                    try
                    {
                        if (File.Exists(widgetsPath))
                        {
                            var wt = File.GetLastWriteTimeUtc(widgetsPath);
                            if (wt != lastWidgetsFileTime)
                            {
                                lastWidgetsFileTime = wt;
                                Reload();
                            }
                        }
                        if (File.Exists(modsPath))
                        {
                            var mt = File.GetLastWriteTimeUtc(modsPath);
                            if (mt != lastModsFileTime)
                            {
                                lastModsFileTime = mt;
                                ApplyMods();
                            }
                        }
                    }
                    catch { }
                }, null, 800, 800);
            }
            catch (Exception ex)
            {
                System.Diagnostics.Debug.WriteLine($"Failed to start file watcher: {ex.Message}");
            }
        }

        private void OnWidgetsChanged(object sender, EventArgs e)
        {
            Reload();
        }

        private void OnFileChanged(object sender, FileSystemEventArgs e)
        {
            // Debounce file writes
            debounceTimer?.Dispose();
            debounceTimer = new Timer(_ =>
            {
                Reload();
            }, null, 150, Timeout.Infinite);
        }

        private void OnModsChangedMemory(object sender, EventArgs e)
        {
            ApplyMods();
        }

        private void OnModsFileChanged(object sender, FileSystemEventArgs e)
        {
            debounceTimerMods?.Dispose();
            debounceTimerMods = new Timer(_ =>
            {
                ApplyMods();
            }, null, 150, Timeout.Infinite);
        }

        private readonly object applyModsLock = new();
        private string lastAppliedModsState;

        public void ApplyMods()
        {
            try
            {
                var mods = DesktopWidgetsService.LoadMods();
                if (mods != null)
                {
                    // Event, file watcher and polling can all fire for the same save; skip when nothing relevant changed.
                    // Only the comparison is locked: applying calls Dispatcher.Invoke and must not run under a lock.
                    var state = string.Join("|", mods.Select(m => $"{m.Id}:{m.IsEnabled}:{m.SelectedTheme}:{m.GlassBlur}:{m.HideRecommended}:{m.IsCompactMode}:{m.ApplyThemeWallpaper}:{m.SyncWindowsTheme}:{m.MinimizeToDock}:{m.ShowTopBar}:{m.DockIconSize}:{m.DockMagnify}:{m.DeskAccent}"))
                        + $"|overlay:{overlayWindow != null}";
                    lock (applyModsLock)
                    {
                        if (state == lastAppliedModsState)
                            return;
                        lastAppliedModsState = state;
                    }

                    // macOS Tahoe is a whole interface: while it is on it drives the dock and the Start menu itself,
                    // and the taskbar / Start menu mods wait. Turning it off hands them back.
                    // GlassOS and Velvet Desktop are both whole interfaces run by the same engine; ours wins
                    // when both are on.
                    var glassOs = mods.FirstOrDefault(m => m.Id == Tahoe.TahoeService.ModId);
                    var desk = mods.FirstOrDefault(m => m.Id == Tahoe.TahoeService.DeskModId);
                    var shell = desk?.IsEnabled == true ? desk : glassOs?.IsEnabled == true ? glassOs : (glassOs ?? desk);
                    bool tahoeOn = shell?.IsEnabled == true;
                    transparentTbService?.Stop();
                    overlayWindow?.SetTaskbarIslandMode(null);
                    if (shell != null && (tahoeOn || Tahoe.TahoeService.IsEnabled))
                        Tahoe.TahoeService.Apply(shell);

                    foreach (var mod in mods)
                    {
                        if (mod.Id == "wallpaperly.mod.taskbar.styler")
                        {
                            // The Windows 11 taskbar background cannot be restyled from outside Explorer, so the
                            // mod is Velvet Desktop's own dock; the old accent/island approach stays off.
                            if (!tahoeOn)
                                Dock.DockService.Apply(mod);
                        }
                        else if (mod.Id == ControlCenter.ControlCenterService.ModId)
                        {
                            ControlCenter.ControlCenterService.Apply(mod);
                        }
                        else if (mod.Id == "wallpaperly.mod.startmenu.styler")
                        {
                            if (!tahoeOn)
                                StartMenu.StartMenuService.Apply(mod);
                        }
                        else if (mod.Id == Mods.AssistantService.ModId) Mods.AssistantService.Apply(mod);
                        else if (mod.Id == Mods.ExplorerBackdropService.ModId) Mods.ExplorerBackdropService.Apply(mod);
                        else if (mod.Id == Mods.ShortcutGuideService.ModId) Mods.ShortcutGuideService.Apply(mod);
                        else if (mod.Id == Mods.AlwaysOnTopService.ModId) Mods.AlwaysOnTopService.Apply(mod);
                        else if (mod.Id == Mods.KeepAwakeService.ModId) Mods.KeepAwakeService.Apply(mod);
                        else if (mod.Id == Mods.ScreenFxService.ModId) Mods.ScreenFxService.Apply(mod);
                        else if (mod.Id == "wallpaperly.mod.desktop.autohide")
                        {
                            try
                            {
                                Lively.Common.Helpers.Shell.DesktopUtil.SetDesktopIconVisibility(!mod.IsEnabled);
                            }
                            catch (Exception ex)
                            {
                                System.Diagnostics.Debug.WriteLine($"Failed to toggle desktop icons: {ex.Message}");
                            }
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                System.Diagnostics.Debug.WriteLine($"Failed to apply mods: {ex.Message}");
            }
        }

        public void Reload()
        {
            if (overlayWindow != null)
            {
                Application.Current.Dispatcher.Invoke(() =>
                {
                    overlayWindow.RefreshWidgets();
                });
            }
        }

        public void Stop()
        {
            if (!isStarted) return;
            isStarted = false;

            DesktopWidgetsService.WidgetsChanged -= OnWidgetsChanged;
            DesktopWidgetsService.ModsChanged -= OnModsChangedMemory;

            if (watcher != null)
            {
                watcher.EnableRaisingEvents = false;
                watcher.Dispose();
                watcher = null;
            }

            if (modsWatcher != null)
            {
                modsWatcher.EnableRaisingEvents = false;
                modsWatcher.Dispose();
                modsWatcher = null;
            }

            debounceTimer?.Dispose();
            debounceTimer = null;

            debounceTimerMods?.Dispose();
            debounceTimerMods = null;

            pollingTimer?.Dispose();
            pollingTimer = null;

            lock (applyModsLock)
            {
                lastAppliedModsState = null;
            }

            Tahoe.TahoeService.Stop();
            Mods.IslandService.Stop();
            Mods.AssistantService.Stop();
            Mods.ExplorerBackdropService.Stop();
            Mods.ShortcutGuideService.Stop();
            Mods.AlwaysOnTopService.Stop();
            Mods.KeepAwakeService.Stop();
            Mods.ScreenFxService.Stop();
            StartMenu.StartMenuService.Stop();
            Dock.DockService.Stop();

            if (overlayWindow != null)
            {
                Application.Current.Dispatcher.Invoke(() =>
                {
                    overlayWindow.Close();
                    overlayWindow = null;
                });
            }
        }

        public void Dispose()
        {
            Stop();
        }
    }
}
