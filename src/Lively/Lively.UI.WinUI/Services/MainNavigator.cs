using Lively.Common.Services;
using Lively.Models.Enums;
using Lively.UI.WinUI.Views.Pages;
using Lively.UI.WinUI.Views.Pages.Gallery;
using Lively.UI.WinUI.Views.Pages.Settings;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media.Animation;
using System;

namespace Lively.UI.WinUI.Services
{
    public class MainNavigator : IMainNavigator
    {
        /// <inheritdoc/>
        public event EventHandler<ContentPageType>? ContentPageChanged;

        public object? RootFrame { get; set; }

        /// <inheritdoc/>
        public object? Frame { get; set; }

        public ContentPageType? CurrentPage { get; private set; } = null;

        public void NavigateTo(ContentPageType contentPage, object navArgs = null)
        {
            if (CurrentPage == contentPage)
                return;

            InternalNavigateTo(contentPage, new DrillInNavigationTransitionInfo(), navArgs);
        }

        public void Reload()
        {
            if (CurrentPage == null)
                return;

            InternalNavigateTo(CurrentPage.Value, new EntranceNavigationTransitionInfo());
        }

        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();

        private void InternalNavigateTo(ContentPageType contentPage, NavigationTransitionInfo transition, object navArgs = null)
        {
            Type pageType = contentPage switch
            {
                ContentPageType.library => typeof(LibraryView),
                ContentPageType.widgets => typeof(WidgetsView),
                ContentPageType.mods => typeof(ModsView),
                ContentPageType.layers => typeof(ModsView),
                ContentPageType.island => typeof(IslandView),
                ContentPageType.gallery => typeof(GalleryView),
                ContentPageType.appupdate => typeof(AppUpdateView),
                ContentPageType.settingsGeneral => typeof(SettingsGeneralView),
                ContentPageType.settingsPerformance => typeof(SettingsPerformanceView),
                ContentPageType.settingsScreensaver => typeof(SettingsScreensaverView),
                ContentPageType.settingsWallpaper => typeof(SettingsWallpaperView),
                ContentPageType.settingsSystem => typeof(SettingsSystemView),
                _ => throw new NotImplementedException(),
            };

            if (Frame is Frame f)
            {
                try
                {
                    // ModsView shows either the mods or the customization layers: it tells them apart by the page type.
                    bool navigated = f.Navigate(pageType, navArgs ?? contentPage, transition);
                    Logger.Info($"Navigated to {contentPage} ({pageType.Name}): {navigated}");
                    CurrentPage = contentPage;
                    ContentPageChanged?.Invoke(this, contentPage);
                }
                catch (Exception ex)
                {
                    Logger.Error(ex, $"Failed to navigate to {contentPage} ({pageType.Name})");
                }
            }
            else
            {
                Logger.Warn($"Frame is null or not a Frame: {Frame?.GetType().Name ?? "null"}");
            }
        }
    }
}
