using Lively.Models.Enums;
using Lively.Models.UserControls;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace Lively.UI.WinUI.Helpers
{
    public class NavigationMenuItemTemplateSelector : DataTemplateSelector
    {
        public DataTemplate MainTemplate { get; set; }
        public DataTemplate SettingsTemplate { get; set; }

        protected override DataTemplate SelectTemplateCore(object item)
        {
            if (item is MainNavigationItem navItem)
            {
                return navItem.PageType switch
                {
                    ContentPageType.settingsGeneral => SettingsTemplate,
                    ContentPageType.settingsPerformance => SettingsTemplate,
                    ContentPageType.settingsWallpaper => SettingsTemplate,
                    ContentPageType.settingsScreensaver => SettingsTemplate,
                    ContentPageType.settingsSystem => SettingsTemplate,
                    _ => MainTemplate,
                };
            }
            return MainTemplate;
        }
    }
}
