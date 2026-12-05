using CommandLine;
using Lively.Common.Factories;
using Lively.Common.Helpers;
using Lively.Common.Helpers.Pinvoke;
using Lively.Common.Services;
using Lively.Gallery.Client;
using Lively.Grpc.Client;
using Lively.ML.DepthEstimate;
using Lively.Models.Enums;
using Lively.UI.Shared.Factories;
using Lively.UI.Shared.ViewModels;
using Lively.UI.WinUI.Services;
using Lively.UI.WinUI.Views.LivelyProperty;
using Lively.UI.WinUI.Extensions;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.UI.Xaml;
using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Threading.Tasks;
using WinUIEx;
using static Lively.Common.Constants;

// To learn more about WinUI, the WinUI project structure,
// and more about our project templates, see: http://aka.ms/winui-project-info.

namespace Lively.UI.WinUI
{
    /// <summary>
    /// Provides application-specific behavior to supplement the default Application class.
    /// </summary>
    public partial class App : Application
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();

        private readonly IServiceProvider _serviceProvider;
        /// <summary>
        /// Gets the <see cref="IServiceProvider"/> instance for the current application instance.
        /// </summary>
        public static IServiceProvider Services
        {
            get
            {
                IServiceProvider serviceProvider = ((App)Current)._serviceProvider;
                return serviceProvider ?? throw new InvalidOperationException("The service provider is not initialized");
            }
        }

        public static StartArgs StartFlags { get; private set; } = new();

        private static bool EnsureCoreRunning()
        {
            if (AppLifeCycleUtil.IsAppMutexRunning(SingleInstance.UniqueAppName))
            {
                return true;
            }

            try
            {
                string baseDir = AppDomain.CurrentDomain.BaseDirectory;
                string[] candidatePaths = new[]
                {
                    Path.Combine(baseDir, "Lively.exe"),
                    Path.Combine(baseDir, "..", "Lively.exe"),
                    Path.Combine(baseDir, "..", "..", "Lively.exe"),
                    Path.Combine(baseDir, "Build", "Lively.exe"),
                    Path.Combine(baseDir, @"..\..\..\..\..\Lively\bin\x64\Debug\net9.0-windows10.0.18362.0\Lively.exe"),
                    Path.Combine(baseDir, @"..\..\..\..\..\Lively\bin\x64\Release\net9.0-windows10.0.18362.0\Lively.exe")
                };

                string coreExe = null;
                foreach (var candidate in candidatePaths)
                {
                    try
                    {
                        var full = Path.GetFullPath(candidate);
                        if (File.Exists(full))
                        {
                            coreExe = full;
                            break;
                        }
                    }
                    catch { }
                }

                if (!string.IsNullOrEmpty(coreExe))
                {
                    var psi = new ProcessStartInfo
                    {
                        FileName = coreExe,
                        WorkingDirectory = Path.GetDirectoryName(coreExe),
                        UseShellExecute = true
                    };
                    Process.Start(psi);

                    for (int i = 0; i < 40; i++)
                    {
                        System.Threading.Thread.Sleep(200);
                        if (AppLifeCycleUtil.IsAppMutexRunning(SingleInstance.UniqueAppName))
                        {
                            return true;
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                Logger.Error($"Failed to automatically start Lively core: {ex}");
            }

            return AppLifeCycleUtil.IsAppMutexRunning(SingleInstance.UniqueAppName);
        }

        /// <summary>
        /// Initializes the singleton application object.  This is the first line of authored code
        /// executed, and as such is the logical equivalent of main() or WinMain().
        /// </summary>
        public App()
        {
            if (!EnsureCoreRunning())
            {
                _ = NativeMethods.MessageBox(IntPtr.Zero, "No se pudo iniciar el servicio en segundo plano de Velvet Desktop. Ejecuta Lively.exe.", "Velvet Desktop", 16);
                //Sad dev noises.. this.Exit() does not work without Window: https://github.com/microsoft/microsoft-ui-xaml/issues/5931
                Process.GetCurrentProcess().Kill();
            }

            this.InitializeComponent();
            _serviceProvider = ConfigureServices();
            var userSettings = Services.GetRequiredService<IUserSettingsClient>();
            SetAppTheme(userSettings.Settings.ApplicationTheme);
            //Services.GetRequiredService<SettingsViewModel>().AppThemeChanged += (s, e) => SetAppTheme(e);

            SetupUnhandledExceptionLogging();
        }

        /// <summary>
        /// Invoked when the application is launched normally by the end user.  Other entry points
        /// will be used such as when the application is launched to open a specific file.
        /// </summary>
        /// <param name="args">Details about the launch request and process.</param>
        protected override void OnLaunched(Microsoft.UI.Xaml.LaunchActivatedEventArgs args)
        {
            //Workaround, LaunchActivatedEventArgs does not work: https://github.com/microsoft/microsoft-ui-xaml/issues/3368   
            var cmdArgs = Environment.GetCommandLineArgs().Skip(1).ToArray();
            if (cmdArgs.Any())
            {
                Parser.Default.ParseArguments<StartArgs>(cmdArgs)
                    .WithParsed((x) => StartFlags = x)
                    .WithNotParsed((x) => Logger.Error(x));
                if (StartFlags.TrayWidget)
                {
                    var desktopCore = Services.GetRequiredService<IDesktopCoreClient>();
                    var items = desktopCore.Wallpapers.Where(x => x.LivelyPropertyCopyPath != null);
                    if (items.Any())
                    {
                        var selection = items.FirstOrDefault(x => x.Display.IsPrimary) ?? items.First();
                        if (selection is not null)
                        {
                            var libraryVm = Services.GetRequiredService<LibraryViewModel>();
                            var model = libraryVm.LibraryItems.FirstOrDefault(x => selection.LivelyInfoFolderPath == x.LivelyInfoFolderPath);
                            var viewModel = App.Services.GetRequiredService<CustomiseWallpaperViewModel>();
                            if (model is not null)
                            {
                                var window = new LivelyPropertiesTray(viewModel);
                                window.Title = model.Title;
                                window.Closed += (s, e) =>
                                {
                                    viewModel.OnClose();
                                    App.ShutDown();
                                };
                                viewModel.Load(model);
                                window.Show();
                            }
                        }
                    }
                }
                else if (StartFlags.AppUpdate)
                {
                    var m_window = Services.GetRequiredService<MainWindow>();
                    m_window.Activate();
                    Services.GetRequiredService<IMainNavigator>().NavigateTo(ContentPageType.appupdate);
                }
                else
                {
                    //TODO
                }
            }
            else
            {
                var m_window = Services.GetRequiredService<MainWindow>();
                m_window.Activate();
                try
                {
                    var hwnd = m_window.GetWindowHandleEx();
                    NativeMethods.ShowWindow(hwnd, (uint)NativeMethods.SHOWWINDOW.SW_SHOWNORMAL);
                    NativeMethods.SetForegroundWindow(hwnd);
                }
                catch { }
            }
        }

        private IServiceProvider ConfigureServices()
        {
            var provider = new ServiceCollection()
                // Singleton
                .AddSingleton<IDesktopCoreClient, WinDesktopCoreClient>()
                .AddSingleton<IUserSettingsClient, UserSettingsClient>()
                .AddSingleton<IDisplayManagerClient, DisplayManagerClient>()
                .AddSingleton<ICommandsClient, CommandsClient>()
                .AddSingleton<IAppUpdaterClient, AppUpdaterClient>()
                .AddSingleton<IDialogService, DialogService>()
                .AddSingleton<IDispatcherService, DispatcherService>()
                .AddSingleton<IResourceService, ResourceService>()
                .AddSingleton<IMainNavigator, MainNavigator>()
                .AddSingleton<MainWindow>()
                .AddSingleton<MainViewModel>()
                .AddSingleton<GalleryClient>((e) => new GalleryClient(e.GetRequiredService<IHttpClientFactory>(), "http://api.livelywallpaper.net/api/",
                    "https://accounts.google.com/o/oauth2/auth/oauthchooseaccount?client_id=923081992071-qg27j4uhasb3r4lasb9cb19nbhvgbb34.apps.googleusercontent.com&redirect_uri=http://127.0.0.1:43821/signin-oidc&scope=email%20openid%20profile&response_type=code&state=asdafwswdwefwsdg&flowName=GeneralOAuthFlow",
                    "https://github.com/login/oauth/authorize?client_id=bbfd46fbb54895ecee74&redirect_uri=http://127.0.0.1:43821/signin-oidc-github&scope=user:email",
                    new JsonTokenStore()))
                .AddSingleton<LibraryViewModel>() //Storing and tracking library items.
                .AddSingleton<GalleryViewModel>()
                .AddSingleton<GallerySubscriptionViewModel>()
                .AddSingleton<AppUpdateViewModel>()
                .AddSingleton<ICacheService, DiskCacheService>((e) => new DiskCacheService(e.GetRequiredService<IHttpClientFactory>(), Path.Combine(Path.GetTempPath(), "Lively Wallpaper", "gallery")))
                .AddSingleton<IDepthEstimate, MiDaS>()
                // Scoped
                .AddScoped<IDialogNavigator, DialogNavigator>()
                // Transient
                .AddTransient<AboutViewModel>()
                .AddTransient<CustomiseWallpaperViewModel>()
                .AddTransient<AddWallpaperViewModel>()
                .AddTransient<ControlPanelViewModel>()
                .AddTransient<ScreensaverLayoutViewModel>()
                .AddTransient<WallpaperLayoutViewModel>()
                .AddTransient<ChooseDisplayViewModel>()
                .AddTransient<FindMoreAppsViewModel>()
                .AddTransient<AppThemeViewModel>()
                .AddTransient<GalleryLoginViewModel>()
                .AddTransient<ManageAccountViewModel>()
                .AddTransient<RestoreWallpaperViewModel>()
                .AddTransient<AddWallpaperCreateViewModel>()
                .AddTransient<DepthEstimateWallpaperViewModel>()
                .AddTransient<SettingsGeneralViewModel>()
                .AddTransient<SettingsPerformanceViewModel>()
                .AddTransient<SettingsWallpaperViewModel>()
                .AddTransient<SettingsScreensaverViewModel>()
                .AddTransient<SettingsSystemViewModel>()
                .AddTransient<ShareWallpaperViewModel>()
                .AddTransient<AddWallpaperDataViewModel>()
                .AddTransient<WidgetsViewModel>()
                .AddTransient<ModsViewModel>()
                .AddTransient<IslandViewModel>()
                .AddTransient<IFileService, FileService>()
                .AddTransient<IApplicationsFactory, ApplicationsFactory>()
                .AddTransient<IApplicationsRulesFactory, ApplicationsRulesFactory>()
                .AddTransient<IWallpaperLibraryFactory, WallpaperLibraryFactory>()
                .AddTransient<IAppThemeFactory, AppThemeFactory>()
                .AddTransient<IDownloadService, HttpDownloadService>()
                .AddTransient<IMediaFormatConverter, MediaFormatConverter>()
                .AddTransient<IAudioDeviceFactory, AudioDeviceFactory>()
                //https://docs.microsoft.com/en-us/dotnet/architecture/microservices/implement-resilient-applications/use-httpclientfactory-to-implement-resilient-http-requests
                .AddHttpClient()
                .BuildServiceProvider();

            return provider;
        }

        //Cannot change runtime.
        //Issue: https://github.com/microsoft/microsoft-ui-xaml/issues/4474
        private void SetAppTheme(Models.Enums.AppTheme theme)
        {
            switch (theme)
            {
                case Models.Enums.AppTheme.Auto:
                    //Nothing
                    break;
                case Models.Enums.AppTheme.Light:
                    this.RequestedTheme = ApplicationTheme.Light;
                    break;
                case Models.Enums.AppTheme.Dark:
                    this.RequestedTheme = ApplicationTheme.Dark;
                    break;
            }
        }

        //Not working ugh..
        //Issue: https://github.com/microsoft/microsoft-ui-xaml/issues/5221
        private void SetupUnhandledExceptionLogging()
        {
            AppDomain.CurrentDomain.UnhandledException += (s, e) =>
                LogUnhandledException((Exception)e.ExceptionObject);

            TaskScheduler.UnobservedTaskException += (s, e) =>
                LogUnhandledException(e.Exception);

            this.UnhandledException += (s, e) =>
                LogUnhandledException(e.Exception);

            Windows.ApplicationModel.Core.CoreApplication.UnhandledErrorDetected += (s, e) =>
                LogUnhandledException(e.UnhandledError);
        }

        private void LogUnhandledException<T>(T exception) => Logger.Error(exception);

        public static void ShutDown()
        {
            try
            {
                ((ServiceProvider)App.Services)?.Dispose();
            }
            catch (InvalidOperationException) { /* not initialised */ }

            //Stackoverflow exception :L
            //Note: Exit() does not work without Window: https://github.com/microsoft/microsoft-ui-xaml/issues/5931
            //((App)Current).Exit();
        }
    }
}
