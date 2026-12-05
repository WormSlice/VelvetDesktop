using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Lively.Common.Helpers;
using Lively.Common.Services;
using Lively.Grpc.Client;
using Lively.Models;
using Lively.Models.Enums;
using System.Diagnostics;
using System.Threading.Tasks;

namespace Lively.UI.Shared.ViewModels
{
    public partial class SettingsScreensaverViewModel : ObservableObject
    {
        private readonly IUserSettingsClient userSettings;
        private readonly IDispatcherService dispatcher;
        private readonly IDialogService dialogService;
        private readonly ICommandsClient commandsClient;

        public SettingsScreensaverViewModel(IUserSettingsClient userSettings,
            IDispatcherService dispatcher,
            IDialogService dialogService,
            ICommandsClient commandsClient)
        {
            this.userSettings = userSettings;
            this.dispatcher = dispatcher;
            this.dialogService = dialogService;
            this.commandsClient = commandsClient;

            IsFadeIn = userSettings.Settings.ScreensaverFadeIn;
            IsLockOnResume = userSettings.Settings.ScreensaverLockOnResume;
            IsScreensaverRainmeterEnabled = userSettings.Settings.ScreensaverRainmeterEnabled;
            Volume = userSettings.Settings.ScreensaverGlobalVolume;
            SelectedScreensaverWaitIndex = (int)userSettings.Settings.ScreensaverIdleDelay;
            // Comply with 10.1.5 Software Distribution
            // Ref: https://learn.microsoft.com/en-us/windows/apps/publish/store-policies
            // Latest version has built-in screensaver idle check, do not prompt user.
            IsScreensaverPluginNotify = false;
        }

        [ObservableProperty]
        private bool isScreensaverPluginNotify;

        private bool _isScreensaverRainmeterEnabled;
        public bool IsScreensaverRainmeterEnabled
        {
            get => _isScreensaverRainmeterEnabled;
            set
            {
                if (userSettings.Settings.ScreensaverRainmeterEnabled != value)
                {
                    userSettings.Settings.ScreensaverRainmeterEnabled = value;
                    UpdateSettingsConfigFile();
                }
                SetProperty(ref _isScreensaverRainmeterEnabled, value);
            }
        }

        private bool _isLockOnResume;
        public bool IsLockOnResume
        {
            get => _isLockOnResume;
            set
            {
                if (userSettings.Settings.ScreensaverLockOnResume != value)
                {
                    userSettings.Settings.ScreensaverLockOnResume = value;
                    UpdateSettingsConfigFile();
                }
                SetProperty(ref _isLockOnResume, value);
            }
        }

        private bool _isFadeIn;
        public bool IsFadeIn
        {
            get => _isFadeIn;
            set
            {
                if (userSettings.Settings.ScreensaverFadeIn != value)
                {
                    userSettings.Settings.ScreensaverFadeIn = value;
                    UpdateSettingsConfigFile();
                }
                SetProperty(ref _isFadeIn, value);
            }
        }

        private int _volume;
        public int Volume
        {
            get => _volume;
            set
            {
                if (userSettings.Settings.ScreensaverGlobalVolume != value)
                {
                    userSettings.Settings.ScreensaverGlobalVolume = value;
                    UpdateSettingsConfigFile();
                }
                SetProperty(ref _volume, value);
            }
        }

        private int _selectedScreensaverWaitIndex;
        public int SelectedScreensaverWaitIndex
        {
            get => _selectedScreensaverWaitIndex;
            set
            {
                if (userSettings.Settings.ScreensaverIdleDelay != (ScreensaverIdleTime)value)
                {
                    userSettings.Settings.ScreensaverIdleDelay = (ScreensaverIdleTime)value;
                    UpdateSettingsConfigFile();
                }
                SetProperty(ref _selectedScreensaverWaitIndex, value);
            }
        }

        [RelayCommand]
        private async Task OpenScreensaverEditor()
        {
            await dialogService.ShowScreensaverEditorDialogAsync();
        }

        [RelayCommand]
        private async Task TestScreensaver()
        {
            await commandsClient.ShowScreensaver(false);
        }

        [RelayCommand]
        private void OpenWindowsSettings()
        {
            try
            {
                // Ref: https://help.ivanti.com/res/help/en_us/iwc/2021/help/Content/20030.htm
                Process.Start(new ProcessStartInfo()
                {
                    FileName = "rundll32.exe",
                    Arguments = "shell32.dll,Control_RunDLL desk.cpl,,1",
                    UseShellExecute = true
                });
            }
            catch { /* Nothing to do */ }
        }

        private void UpdateSettingsConfigFile()
        {
            dispatcher.TryEnqueue(userSettings.Save<SettingsModel>);
        }
    }
}
