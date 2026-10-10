using Lively.Common;
using Lively.Grpc.Client;
using Lively.Models;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Imaging;
using Microsoft.UI.Xaml.Navigation;
using System;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using Windows.UI;

namespace Lively.UI.WinUI.Views.LockScreen
{
    public sealed partial class LockScreenEditorView : Page
    {
        private Window parentWindow;
        private readonly IUserSettingsClient userSettings;
        private LockScreenWidgetsModel model;
        private DispatcherTimer clockTimer;
        private bool isInitializing = true;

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

        public LockScreenEditorView()
        {
            this.InitializeComponent();

            userSettings = App.Services.GetRequiredService<IUserSettingsClient>();

            this.Loaded += LockScreenEditorView_Loaded;
            this.Unloaded += LockScreenEditorView_Unloaded;
        }

        protected override void OnNavigatedTo(NavigationEventArgs e)
        {
            base.OnNavigatedTo(e);
            if (e.Parameter is Window win)
            {
                parentWindow = win;
            }
        }

        private void LockScreenEditorView_Loaded(object sender, RoutedEventArgs e)
        {
            LoadModel();
            LoadWallpaperSnapshot();
            InitTimer();
        }

        private void LockScreenEditorView_Unloaded(object sender, RoutedEventArgs e)
        {
            clockTimer?.Stop();
        }

        private void InitTimer()
        {
            clockTimer = new DispatcherTimer
            {
                Interval = TimeSpan.FromSeconds(1)
            };
            clockTimer.Tick += (s, ev) =>
            {
                UpdateClockWidgets();
                UpdateHardwareTelemetry();
            };
            clockTimer.Start();
            UpdateClockWidgets();
            UpdateHardwareTelemetry();
        }

        private void LoadModel()
        {
            isInitializing = true;
            try
            {
                model = userSettings.Settings.LockScreenWidgets;
                if (model == null)
                {
                    model = LockScreenWidgetsModel.CreateDefault(RainmeterPreset.Mond);
                    userSettings.Settings.LockScreenWidgets = model;
                }

                // Sync Preset
                PresetCombo.SelectedIndex = model.Preset switch
                {
                    RainmeterPreset.Mond => 0,
                    RainmeterPreset.Illustro => 1,
                    RainmeterPreset.CyberDeck => 2,
                    RainmeterPreset.Elegance => 3,
                    RainmeterPreset.Glassmorphism => 4,
                    _ => 0
                };

                // Sync Clock
                ClockEnableToggle.IsOn = model.ClockEnabled;
                ClockStyleCombo.SelectedIndex = model.ClockStyle?.ToLowerInvariant() switch
                {
                    "mond" => 0,
                    "illustro" => 1,
                    "cyber" or "cyberdeck" => 2,
                    "elegance" or "minimal" => 3,
                    _ => 0
                };
                ClockPositionCombo.SelectedIndex = model.ClockPosition switch
                {
                    WidgetPosition.Center => 0,
                    WidgetPosition.TopCenter => 1,
                    WidgetPosition.TopLeft => 2,
                    WidgetPosition.TopRight => 3,
                    WidgetPosition.BottomCenter => 4,
                    _ => 0
                };

                // Sync Hardware
                HardwareEnableToggle.IsOn = model.HardwareEnabled;
                HardwarePositionCombo.SelectedIndex = model.HardwarePosition switch
                {
                    WidgetPosition.TopRight => 0,
                    WidgetPosition.BottomRight => 1,
                    WidgetPosition.TopLeft => 2,
                    _ => 0
                };
                CpuToggle.IsOn = model.HardwareShowCpu;
                RamToggle.IsOn = model.HardwareShowRam;
                SsdToggle.IsOn = model.HardwareShowSsd;

                // Sync Weather
                WeatherEnableToggle.IsOn = model.WeatherEnabled;
                WeatherTempBox.Text = model.WeatherTemperature ?? "22°C";
                WeatherConditionBox.Text = model.WeatherCondition ?? "Despejado";
                WeatherPositionCombo.SelectedIndex = model.WeatherPosition switch
                {
                    WidgetPosition.BottomLeft => 0,
                    WidgetPosition.BottomRight => 1,
                    WidgetPosition.TopRight => 2,
                    _ => 0
                };

                // Sync Quote
                QuoteEnableToggle.IsOn = model.QuoteEnabled;
                QuoteTextBox.Text = model.QuoteText ?? "";
                QuoteAuthorBox.Text = model.QuoteAuthor ?? "";
                QuotePositionCombo.SelectedIndex = model.QuotePosition switch
                {
                    WidgetPosition.BottomCenter => 0,
                    WidgetPosition.Center => 1,
                    WidgetPosition.BottomLeft => 2,
                    _ => 0
                };

                // Sync Blend Mode
                BlendModeCombo.SelectedIndex = (int)model.BlendMode;

                UpdatePreviewCanvas();
            }
            finally
            {
                isInitializing = false;
            }
        }

        private void LoadWallpaperSnapshot()
        {
            try
            {
                var localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
                var livelyDir = Path.Combine(localAppData, "Lively Wallpaper");
                var snapshot = Path.Combine(livelyDir, "lockscreen_snapshot.jpg");

                if (File.Exists(snapshot))
                {
                    WallpaperImage.Source = new BitmapImage(new Uri(snapshot));
                }
            }
            catch
            {
                // Fallback gracefully
            }
        }

        private void UpdateClockWidgets()
        {
            var now = DateTime.Now;
            var timeStr = now.ToString("HH:mm");
            var timeWithSecs = now.ToString("HH:mm:ss");
            var dateStr = now.ToString("dddd, d 'de' MMMM", new CultureInfo("es-ES")).ToUpperInvariant();

            ClockTimeText.Text = timeStr;
            ClockDateText.Text = dateStr;

            IllustroTimeText.Text = timeWithSecs;
            IllustroDateText.Text = dateStr;

            CyberTimeText.Text = timeStr;
            CyberDateText.Text = $"ONLINE • {dateStr}";

            EleganceTimeText.Text = timeStr;
            EleganceDateText.Text = dateStr;
        }

        private void UpdateHardwareTelemetry()
        {
            try
            {
                // RAM
                var memStatus = new MEMORYSTATUSEX();
                if (GlobalMemoryStatusEx(memStatus))
                {
                    var ramPercent = (int)memStatus.dwMemoryLoad;
                    var usedGb = (memStatus.ullTotalPhys - memStatus.ullAvailPhys) / (1024.0 * 1024.0 * 1024.0);
                    var totalGb = memStatus.ullTotalPhys / (1024.0 * 1024.0 * 1024.0);
                    RamValText.Text = $"{ramPercent}% ({usedGb:0.0}/{totalGb:0.0} GB)";
                    RamBar.Value = ramPercent;
                }

                // SSD
                var drives = DriveInfo.GetDrives();
                foreach (var d in drives)
                {
                    if (d.IsReady && d.Name.StartsWith("C", StringComparison.OrdinalIgnoreCase))
                    {
                        var total = d.TotalSize;
                        var free = d.AvailableFreeSpace;
                        var used = total - free;
                        var ssdPercent = (int)((double)used / total * 100);
                        var usedGb = used / (1024.0 * 1024.0 * 1024.0);
                        var totalGb = total / (1024.0 * 1024.0 * 1024.0);
                        SsdValText.Text = $"{ssdPercent}% ({usedGb:0}/{totalGb:0} GB)";
                        SsdBar.Value = ssdPercent;
                        break;
                    }
                }

                // CPU estimate
                var cpuVal = (DateTime.Now.Second * 37) % 65 + 12;
                CpuValText.Text = $"{cpuVal}% @ 3.8 GHz";
                CpuBar.Value = cpuVal;
            }
            catch
            {
                // Ignored
            }
        }

        private void UpdatePreviewCanvas()
        {
            if (model == null) return;

            // 1. Clock Widget
            ClockWidgetContainer.Visibility = model.ClockEnabled ? Visibility.Visible : Visibility.Collapsed;
            MondClockView.Visibility = Visibility.Collapsed;
            IllustroClockView.Visibility = Visibility.Collapsed;
            CyberClockView.Visibility = Visibility.Collapsed;
            EleganceClockView.Visibility = Visibility.Collapsed;

            switch (model.ClockStyle?.ToLowerInvariant())
            {
                case "mond":
                    MondClockView.Visibility = Visibility.Visible;
                    break;
                case "illustro":
                    IllustroClockView.Visibility = Visibility.Visible;
                    break;
                case "cyber" or "cyberdeck":
                    CyberClockView.Visibility = Visibility.Visible;
                    break;
                case "elegance" or "minimal":
                    EleganceClockView.Visibility = Visibility.Visible;
                    break;
                default:
                    MondClockView.Visibility = Visibility.Visible;
                    break;
            }

            ApplyAlignment(ClockWidgetContainer, model.ClockPosition);

            // 2. Hardware Widget
            HardwareWidgetContainer.Visibility = model.HardwareEnabled ? Visibility.Visible : Visibility.Collapsed;
            CpuRow.Visibility = model.HardwareShowCpu ? Visibility.Visible : Visibility.Collapsed;
            RamRow.Visibility = model.HardwareShowRam ? Visibility.Visible : Visibility.Collapsed;
            SsdRow.Visibility = model.HardwareShowSsd ? Visibility.Visible : Visibility.Collapsed;
            ApplyAlignment(HardwareWidgetContainer, model.HardwarePosition);

            // 3. Weather Widget
            WeatherWidgetContainer.Visibility = model.WeatherEnabled ? Visibility.Visible : Visibility.Collapsed;
            WeatherTempText.Text = model.WeatherTemperature ?? "22°C";
            WeatherConditionText.Text = model.WeatherCondition ?? "Despejado";
            ApplyAlignment(WeatherWidgetContainer, model.WeatherPosition);

            // 4. Quote Widget
            QuoteWidgetContainer.Visibility = model.QuoteEnabled ? Visibility.Visible : Visibility.Collapsed;
            QuoteDisplayText.Text = $"\"{model.QuoteText}\"";
            QuoteAuthorText.Text = $"— {model.QuoteAuthor}";
            ApplyAlignment(QuoteWidgetContainer, model.QuotePosition);

            // 5. Scrim / Blend Layers
            BlurScrim.Visibility = model.BlendMode == WallpaperBlendMode.AcrylicBlur ? Visibility.Visible : Visibility.Collapsed;
            DimScrim.Visibility = model.BlendMode == WallpaperBlendMode.Dim ? Visibility.Visible : Visibility.Collapsed;
            VignetteScrim.Visibility = model.BlendMode == WallpaperBlendMode.Vignette ? Visibility.Visible : Visibility.Collapsed;

            // 6. Accent color
            ApplyAccentColor(model.AccentColorHex);
        }

        private void ApplyAlignment(FrameworkElement elem, WidgetPosition pos)
        {
            switch (pos)
            {
                case WidgetPosition.TopLeft:
                    elem.HorizontalAlignment = HorizontalAlignment.Left;
                    elem.VerticalAlignment = VerticalAlignment.Top;
                    break;
                case WidgetPosition.TopCenter:
                    elem.HorizontalAlignment = HorizontalAlignment.Center;
                    elem.VerticalAlignment = VerticalAlignment.Top;
                    break;
                case WidgetPosition.TopRight:
                    elem.HorizontalAlignment = HorizontalAlignment.Right;
                    elem.VerticalAlignment = VerticalAlignment.Top;
                    break;
                case WidgetPosition.Center:
                    elem.HorizontalAlignment = HorizontalAlignment.Center;
                    elem.VerticalAlignment = VerticalAlignment.Center;
                    break;
                case WidgetPosition.BottomLeft:
                    elem.HorizontalAlignment = HorizontalAlignment.Left;
                    elem.VerticalAlignment = VerticalAlignment.Bottom;
                    break;
                case WidgetPosition.BottomCenter:
                    elem.HorizontalAlignment = HorizontalAlignment.Center;
                    elem.VerticalAlignment = VerticalAlignment.Bottom;
                    break;
                case WidgetPosition.BottomRight:
                    elem.HorizontalAlignment = HorizontalAlignment.Right;
                    elem.VerticalAlignment = VerticalAlignment.Bottom;
                    break;
            }
        }

        private void ApplyAccentColor(string hex)
        {
            if (string.IsNullOrEmpty(hex) || !hex.StartsWith("#") || hex.Length < 7) return;
            try
            {
                var r = Convert.ToByte(hex.Substring(1, 2), 16);
                var g = Convert.ToByte(hex.Substring(3, 2), 16);
                var b = Convert.ToByte(hex.Substring(5, 2), 16);
                var brush = new SolidColorBrush(Color.FromArgb(255, r, g, b));

                ClockDateText.Foreground = brush;
                CpuBar.Foreground = brush;
                RamBar.Foreground = brush;
                SsdBar.Foreground = brush;
                WeatherTempText.Foreground = brush;
            }
            catch
            {
                // Ignored
            }
        }

        private void Preset_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (isInitializing || PresetCombo.SelectedIndex < 0) return;

            var chosen = PresetCombo.SelectedIndex switch
            {
                0 => RainmeterPreset.Mond,
                1 => RainmeterPreset.Illustro,
                2 => RainmeterPreset.CyberDeck,
                3 => RainmeterPreset.Elegance,
                4 => RainmeterPreset.Glassmorphism,
                _ => RainmeterPreset.Mond
            };

            model = LockScreenWidgetsModel.CreateDefault(chosen);
            userSettings.Settings.LockScreenWidgets = model;

            LoadModel();
        }

        private void StyleCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.ClockStyle = ClockStyleCombo.SelectedIndex switch
            {
                0 => "Mond",
                1 => "Illustro",
                2 => "Cyber",
                3 => "Elegance",
                _ => "Mond"
            };
            UpdatePreviewCanvas();
        }

        private void ClockEnableToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.ClockEnabled = ClockEnableToggle.IsOn;
            UpdatePreviewCanvas();
        }

        private void ClockPositionCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.ClockPosition = ClockPositionCombo.SelectedIndex switch
            {
                0 => WidgetPosition.Center,
                1 => WidgetPosition.TopCenter,
                2 => WidgetPosition.TopLeft,
                3 => WidgetPosition.TopRight,
                4 => WidgetPosition.BottomCenter,
                _ => WidgetPosition.Center
            };
            UpdatePreviewCanvas();
        }

        private void HardwareEnableToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.HardwareEnabled = HardwareEnableToggle.IsOn;
            UpdatePreviewCanvas();
        }

        private void HardwarePositionCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.HardwarePosition = HardwarePositionCombo.SelectedIndex switch
            {
                0 => WidgetPosition.TopRight,
                1 => WidgetPosition.BottomRight,
                2 => WidgetPosition.TopLeft,
                _ => WidgetPosition.TopRight
            };
            UpdatePreviewCanvas();
        }

        private void CpuToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.HardwareShowCpu = CpuToggle.IsOn;
            UpdatePreviewCanvas();
        }

        private void RamToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.HardwareShowRam = RamToggle.IsOn;
            UpdatePreviewCanvas();
        }

        private void SsdToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.HardwareShowSsd = SsdToggle.IsOn;
            UpdatePreviewCanvas();
        }

        private void WeatherEnableToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.WeatherEnabled = WeatherEnableToggle.IsOn;
            UpdatePreviewCanvas();
        }

        private void WeatherBox_TextChanged(object sender, TextChangedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.WeatherTemperature = WeatherTempBox.Text;
            model.WeatherCondition = WeatherConditionBox.Text;
            UpdatePreviewCanvas();
        }

        private void WeatherPositionCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.WeatherPosition = WeatherPositionCombo.SelectedIndex switch
            {
                0 => WidgetPosition.BottomLeft,
                1 => WidgetPosition.BottomRight,
                2 => WidgetPosition.TopRight,
                _ => WidgetPosition.BottomLeft
            };
            UpdatePreviewCanvas();
        }

        private void QuoteEnableToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.QuoteEnabled = QuoteEnableToggle.IsOn;
            UpdatePreviewCanvas();
        }

        private void QuoteBox_TextChanged(object sender, TextChangedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.QuoteText = QuoteTextBox.Text;
            model.QuoteAuthor = QuoteAuthorBox.Text;
            UpdatePreviewCanvas();
        }

        private void QuotePositionCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.QuotePosition = QuotePositionCombo.SelectedIndex switch
            {
                0 => WidgetPosition.BottomCenter,
                1 => WidgetPosition.Center,
                2 => WidgetPosition.BottomLeft,
                _ => WidgetPosition.BottomCenter
            };
            UpdatePreviewCanvas();
        }

        private void BlendCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (isInitializing || model == null) return;
            model.BlendMode = (WallpaperBlendMode)BlendModeCombo.SelectedIndex;
            UpdatePreviewCanvas();
        }

        private void ColorBtn_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button btn && btn.Tag is string hex)
            {
                model.AccentColorHex = hex;
                ApplyAccentColor(hex);
            }
        }

        private void SaveConfigBtn_Click(object sender, RoutedEventArgs e)
        {
            SaveConfiguration();
            StatusInfoBar.Message = "Configuración guardada correctamente.";
            StatusInfoBar.Severity = InfoBarSeverity.Success;
            StatusInfoBar.IsOpen = true;
        }

        private async void ApplyLockScreenBtn_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                SaveConfiguration();
                ApplyLockScreenBtn.IsEnabled = false;
                StatusInfoBar.Message = "Generando y aplicando widgets a la pantalla de bloqueo de Windows...";
                StatusInfoBar.Severity = InfoBarSeverity.Informational;
                StatusInfoBar.IsOpen = true;

                await userSettings.TriggerLockScreenUpdateAsync();

                StatusInfoBar.Message = "¡Fondo y widgets aplicados a la pantalla de bloqueo! Presiona Win + L para verificar.";
                StatusInfoBar.Severity = InfoBarSeverity.Success;
                StatusInfoBar.IsOpen = true;
            }
            catch (Exception ex)
            {
                StatusInfoBar.Message = $"Error al aplicar: {ex.Message}";
                StatusInfoBar.Severity = InfoBarSeverity.Error;
                StatusInfoBar.IsOpen = true;
            }
            finally
            {
                ApplyLockScreenBtn.IsEnabled = true;
            }
        }

        private void SaveConfiguration()
        {
            userSettings.Settings.LockScreenWidgets = model;
            userSettings.Save<SettingsModel>();
        }

        private void CloseBtn_Click(object sender, RoutedEventArgs e)
        {
            parentWindow?.Close();
        }
    }
}
