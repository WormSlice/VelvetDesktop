using Lively.UI.Shared.ViewModels;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.UI.Xaml.Controls;
using System;

namespace Lively.UI.WinUI.Views.Pages.Settings
{
    public sealed partial class SettingsPerformanceView : Page
    {
        public SettingsPerformanceView()
        {
            this.InitializeComponent();
            this.DataContext = App.Services.GetRequiredService<SettingsPerformanceViewModel>();
            OptimizedSwitch.IsOn = Lively.Common.Helpers.PerformanceMode.Optimized;
        }

        private void OptimizedSwitch_Toggled(object sender, Microsoft.UI.Xaml.RoutedEventArgs e)
        {
            if (Lively.Common.Helpers.PerformanceMode.Optimized != OptimizedSwitch.IsOn)
                Lively.Common.Helpers.PerformanceMode.Optimized = OptimizedSwitch.IsOn;
        }
    }
}
