using System;
using Lively.Models;
using Lively.UI.Shared;
using Lively.UI.Shared.ViewModels;
using Microsoft.UI.Xaml.Automation;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace Lively.UI.WinUI.Views.Pages
{
    public sealed partial class ModsView : Page
    {
        public ModsViewModel ViewModel { get; }

        public ModsView()
        {
            this.ViewModel = App.Services.GetRequiredService<ModsViewModel>();
            this.DataContext = this.ViewModel;
            this.InitializeComponent();
            LiveGlassSwitch.IsOn = Lively.Common.Helpers.GlassSettings.LiveGlass;
        }

        protected override void OnNavigatedTo(Microsoft.UI.Xaml.Navigation.NavigationEventArgs e)
        {
            base.OnNavigatedTo(e);
            if (e.Parameter is not Lively.Models.Enums.ContentPageType.layers)
                return;
            ViewModel.ShowLayers = true;
            TitleText.Text = "Capas de personalización";
            SubtitleText.Text = "Cambian todo el escritorio a la vez. Entra en una para ver qué trae, apagar lo que no quieras y activarla. Solo una puede estar activa.";
            MyTabText.Text = "Mis capas";
            SearchBox.PlaceholderText = "Buscar capa...";
        }

        private void LiveGlassSwitch_Toggled(object sender, RoutedEventArgs e)
        {
            if (Lively.Common.Helpers.GlassSettings.LiveGlass != LiveGlassSwitch.IsOn)
                Lively.Common.Helpers.GlassSettings.LiveGlass = LiveGlassSwitch.IsOn;
        }

        private void ModToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (sender is ToggleSwitch ts && ts.DataContext is DesktopModModel mod)
            {
                if (ts.IsOn != mod.IsEnabled)
                {
                    double offset = ModsScrollViewer?.VerticalOffset ?? 0;
                    ViewModel.ToggleMod(mod);
                    if (ModsScrollViewer != null && offset > 0)
                    {
                        DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () =>
                        {
                            ModsScrollViewer.ChangeView(null, offset, null, true);
                        });
                    }
                }
            }
        }

        private void CategoryFilter_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (sender is ComboBox cb && cb.SelectedItem is string category)
            {
                ViewModel.SelectCategory(category);
            }
        }

        private void TabMyMods_Click(object sender, RoutedEventArgs e)
        {
            ViewModel.SelectTab(0);
        }

        private void InstallModButton_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button btn && btn.DataContext is DesktopModModel mod)
            {
                ViewModel.InstallMod(mod);
            }
        }

        private void UninstallModButton_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button btn && btn.DataContext is DesktopModModel mod)
            {
                ViewModel.UninstallMod(mod);
            }
        }

        private void ModTheme_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (sender is ComboBox cb && cb.DataContext is DesktopModModel mod && cb.SelectedItem is string newTheme)
            {
                // The TwoWay binding may already have updated SelectedTheme, so detect a user change through
                // RemovedItems (empty on the initial selection made by the binding) instead of comparing values.
                if (mod.SelectedTheme != newTheme || e.RemovedItems.Count > 0)
                {
                    double offset = ModsScrollViewer?.VerticalOffset ?? 0;
                    mod.SelectedTheme = newTheme;
                    Lively.Common.Services.DesktopWidgetsService.SaveMods(ViewModel.InstalledMods);
                    cb.Focus(FocusState.Programmatic);
                    if (ModsScrollViewer != null && offset > 0)
                    {
                        DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () =>
                        {
                            cb.Focus(FocusState.Programmatic);
                            ModsScrollViewer.ChangeView(null, offset, null, true);
                        });
                    }
                }
            }
        }

        private void OptionsFlyout_Opening(object sender, object e)
        {
            // The option handlers read the mod from DataContext, which a flyout does not always inherit from its button.
            if (sender is Flyout f && f.Target is FrameworkElement target && f.Content is FrameworkElement content)
                content.DataContext = target.DataContext;
        }

        private void AccentCombo_Loaded(object sender, RoutedEventArgs e)
        {
            if (sender is ComboBox combo && combo.DataContext is DesktopModModel mod)
                combo.SelectedItem = combo.Items.Contains(mod.DeskAccent) ? mod.DeskAccent : "Coral";
        }

        private void AccentCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            // Only a change by the user (Loaded sets the first selection with nothing removed).
            if (e.RemovedItems.Count == 0 || sender is not ComboBox combo || combo.DataContext is not DesktopModModel mod || combo.SelectedItem is not string accent)
                return;
            mod.DeskAccent = accent;
            ModOption_Changed(sender, null);
        }

        private void ModOption_Changed(object sender, RoutedEventArgs e)
        {
            if (sender is FrameworkElement fe && fe.DataContext is DesktopModModel)
            {
                double offset = ModsScrollViewer?.VerticalOffset ?? 0;
                Lively.Common.Services.DesktopWidgetsService.SaveMods(ViewModel.InstalledMods);
                fe.Focus(FocusState.Programmatic);
                if (ModsScrollViewer != null && offset > 0)
                {
                    DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () =>
                    {
                        fe.Focus(FocusState.Programmatic);
                        ModsScrollViewer.ChangeView(null, offset, null, true);
                    });
                }
            }
        }

        private void ModSlider_ValueChanged(object sender, Microsoft.UI.Xaml.Controls.Primitives.RangeBaseValueChangedEventArgs e)
        {
            if (sender is Slider slider && slider.DataContext is DesktopModModel mod)
            {
                if ((int)e.NewValue == (int)e.OldValue)
                    return;

                mod.GlassBlur = (int)e.NewValue;

                // Debounce: dragging fires this for every step, and each save makes the core re-apply the mod.
                if (blurSaveTimer == null)
                {
                    blurSaveTimer = DispatcherQueue.CreateTimer();
                    blurSaveTimer.Interval = System.TimeSpan.FromMilliseconds(300);
                    blurSaveTimer.IsRepeating = false;
                    blurSaveTimer.Tick += (_, _) => Lively.Common.Services.DesktopWidgetsService.SaveMods(ViewModel.InstalledMods);
                }
                blurSaveTimer.Stop();
                blurSaveTimer.Start();
            }
        }

        private Microsoft.UI.Dispatching.DispatcherQueueTimer blurSaveTimer;

        private static readonly string[] EdgeValues = { "auto", "bottom", "top", "left", "right" };
        private static readonly string[] AlignValues = { "center", "start", "end" };

        private void TaskbarEdge_Loaded(object sender, RoutedEventArgs e)
        {
            if (sender is ComboBox c && c.DataContext is DesktopModModel mod)
                c.SelectedIndex = System.Math.Max(0, System.Array.IndexOf(EdgeValues, mod.TaskbarEdge));
        }

        private void TaskbarEdge_Changed(object sender, SelectionChangedEventArgs e)
        {
            if (e.RemovedItems.Count == 0 || sender is not ComboBox c || c.DataContext is not DesktopModModel mod || c.SelectedIndex < 0)
                return;
            mod.TaskbarEdge = EdgeValues[c.SelectedIndex];
            ModOption_Changed(sender, null);
        }

        private void TaskbarAlign_Loaded(object sender, RoutedEventArgs e)
        {
            if (sender is ComboBox c && c.DataContext is DesktopModModel mod)
                c.SelectedIndex = System.Math.Max(0, System.Array.IndexOf(AlignValues, mod.TaskbarAlign));
        }

        private void TaskbarAlign_Changed(object sender, SelectionChangedEventArgs e)
        {
            if (e.RemovedItems.Count == 0 || sender is not ComboBox c || c.DataContext is not DesktopModModel mod || c.SelectedIndex < 0)
                return;
            mod.TaskbarAlign = AlignValues[c.SelectedIndex];
            ModOption_Changed(sender, null);
        }

        #region Customization layers

        public static Microsoft.UI.Xaml.Media.ImageSource PreviewFor(string id) =>
            LayerCatalog.For(id)?.Preview is string uri ? new Microsoft.UI.Xaml.Media.Imaging.BitmapImage(new System.Uri(uri)) : null;

        public static string TaglineFor(string id) => LayerCatalog.For(id)?.Tagline ?? string.Empty;

        private DesktopModModel detailLayer;

        private static Microsoft.UI.Xaml.Media.Brush ThemeBrush(string key) =>
            Application.Current.Resources.TryGetValue(key, out var v) ? v as Microsoft.UI.Xaml.Media.Brush : null;

        private void LayerCard_Click(object sender, RoutedEventArgs e)
        {
            if (sender is FrameworkElement fe && fe.DataContext is DesktopModModel mod)
                ShowLayer(mod);
        }

        private void LayerBack_Click(object sender, RoutedEventArgs e)
        {
            detailLayer = null;
            LayerDetail.Visibility = Visibility.Collapsed;
        }

        private void ShowLayer(DesktopModModel mod)
        {
            detailLayer = mod;
            var info = LayerCatalog.For(mod.Id);
            DetailImage.Source = PreviewFor(mod.Id);
            DetailCategory.Text = mod.Category;
            DetailName.Text = mod.Name;
            DetailTagline.Text = info?.Tagline ?? mod.Description;

            DetailTheme.SelectionChanged -= DetailTheme_SelectionChanged;
            DetailTheme.ItemsSource = mod.Themes;
            DetailTheme.SelectedItem = mod.SelectedTheme;
            DetailTheme.Visibility = mod.HasThemes ? Visibility.Visible : Visibility.Collapsed;
            DetailTheme.SelectionChanged += DetailTheme_SelectionChanged;

            DetailChanges.Children.Clear();
            foreach (var line in info?.Changes ?? new[] { mod.Description })
            {
                var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
                row.Children.Add(new Microsoft.UI.Xaml.Shapes.Ellipse { Width = 7, Height = 7, Margin = new Thickness(0, 7, 0, 0), VerticalAlignment = VerticalAlignment.Top, Fill = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.ColorHelper.FromArgb(255, 255, 106, 69)) });
                row.Children.Add(new TextBlock { Text = line, TextWrapping = TextWrapping.Wrap, MaxWidth = 460, FontSize = 13.5 });
                DetailChanges.Children.Add(row);
            }

            DetailParts.Children.Clear();
            foreach (var part in info?.Parts ?? System.Array.Empty<LayerPart>())
                DetailParts.Children.Add(PartRow(mod, part));

            bool set = mod.IsSet;
            DetailHut.Visibility = set ? Visibility.Visible : Visibility.Collapsed;
            DetailCredit.Visibility = set ? Visibility.Visible : Visibility.Collapsed;
            DetailStatus.Visibility = Visibility.Collapsed;
            UpdateDetailToggle();
            LayerDetail.Visibility = Visibility.Visible;
            LayerDetail.ChangeView(null, 0, null, true);
        }

        private void UpdateDetailToggle()
        {
            if (detailLayer != null)
                DetailToggle.Content = detailLayer.IsEnabled ? "Desactivar capa" : "Activar capa";
        }

        private FrameworkElement PartRow(DesktopModModel mod, LayerPart part)
        {
            var grid = new Grid { Padding = new Thickness(14, 10, 10, 10), ColumnSpacing = 12, CornerRadius = new CornerRadius(10) };
            grid.Background = ThemeBrush("CardBackgroundFillColorDefaultBrush");
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            grid.Children.Add(new FontIcon { Glyph = part.Glyph, FontSize = 18, VerticalAlignment = VerticalAlignment.Center });
            var text = new StackPanel { Spacing = 2 };
            text.Children.Add(new TextBlock { Text = part.Name, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, FontSize = 13.5 });
            text.Children.Add(new TextBlock { Text = part.Detail, FontSize = 12, TextWrapping = TextWrapping.Wrap, Foreground = ThemeBrush("TextFillColorSecondaryBrush") });
            Grid.SetColumn(text, 1);
            grid.Children.Add(text);
            FrameworkElement right;
            if (part.Option == null)
            {
                right = new TextBlock { Text = "Incluido", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = ThemeBrush("TextFillColorTertiaryBrush") };
            }
            else
            {
                var sw = new ToggleSwitch { IsOn = PartIsOn(mod, part.Option), OnContent = "", OffContent = "", MinWidth = 0, Margin = new Thickness(0, 0, -12, 0), VerticalAlignment = VerticalAlignment.Center };
                AutomationProperties.SetName(sw, part.Name);
                sw.Toggled += (_, _) => SetPart(mod, part.Option, sw.IsOn);
                right = sw;
            }
            Grid.SetColumn(right, 2);
            grid.Children.Add(right);
            return grid;
        }

        private static bool PartIsOn(DesktopModModel mod, string option)
        {
            if (option.StartsWith("part:"))
                return LayerSets.PartOn(mod, option);
            return typeof(DesktopModModel).GetProperty(option)?.GetValue(mod) is not bool b || b;
        }

        private void SetPart(DesktopModModel mod, string option, bool on)
        {
            if (option.StartsWith("part:"))
            {
                mod.DisabledParts ??= new();
                mod.DisabledParts.Remove(option);
                if (!on)
                    mod.DisabledParts.Add(option);
                // A set that is on gets the piece now; one turned off takes effect the next time the set is turned on.
                if (mod.IsEnabled && on)
                {
                    var (w, h) = ScreenDip();
                    LayerSets.Activate(mod, ViewModel.InstalledMods, w, h);
                }
            }
            else
            {
                typeof(DesktopModModel).GetProperty(option)?.SetValue(mod, (bool?)on);
            }
            Lively.Common.Services.DesktopWidgetsService.SaveMods(ViewModel.InstalledMods);
        }

        private (double w, double h) ScreenDip()
        {
            // Widgets lay out in DIP of the primary screen.
            var bounds = Microsoft.UI.Windowing.DisplayArea.Primary.OuterBounds;
            double scale = XamlRoot?.RasterizationScale ?? 1.0;
            return (bounds.Width / scale, bounds.Height / scale);
        }

        private void DetailTheme_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (detailLayer == null || DetailTheme.SelectedItem is not string theme || theme == detailLayer.SelectedTheme)
                return;
            detailLayer.SelectedTheme = theme;
            Lively.Common.Services.DesktopWidgetsService.SaveMods(ViewModel.InstalledMods);
        }

        private async void DetailToggle_Click(object sender, RoutedEventArgs e)
        {
            if (detailLayer == null)
                return;
            var (w, h) = ScreenDip();
            bool turningOn = !detailLayer.IsEnabled;
            ViewModel.ToggleMod(detailLayer, w, h);
            UpdateDetailToggle();
            if (turningOn && detailLayer.IsSet && LayerSets.PartOn(detailLayer, "part:wallpaper"))
                await AskForWallpaperAsync(detailLayer);
        }

        private async void DetailHut_Click(object sender, RoutedEventArgs e)
        {
            if (detailLayer != null)
                await AskForWallpaperAsync(detailLayer);
        }

        /// <summary>
        /// DesktopHut allows personal downloads only (no automated ones), so the user picks and downloads the wallpaper
        /// on its site; Velvet Desktop watches the Downloads folder and installs the file that arrives.
        /// </summary>
        private async System.Threading.Tasks.Task AskForWallpaperAsync(DesktopModModel set)
        {
            var recipe = LayerCatalog.For(set.Id)?.Recipe;
            if (recipe == null)
                return;
            var dialog = new ContentDialog
            {
                XamlRoot = XamlRoot,
                Title = "Elige tu fondo en DesktopHut",
                Content = new TextBlock
                {
                    TextWrapping = TextWrapping.Wrap,
                    Text = $"Se abrirá DesktopHut en tu navegador, en {recipe.DesktopHutName}. Descarga el fondo que te guste (sus fondos son gratis para uso personal) y Velvet Desktop lo detectará en tu carpeta de Descargas y lo pondrá de fondo junto con la capa.\n\nLa descarga la haces tú desde su web; Velvet Desktop no descarga nada por su cuenta."
                },
                PrimaryButtonText = "Abrir DesktopHut",
                CloseButtonText = "Ahora no",
                DefaultButton = ContentDialogButton.Primary
            };
            if (await dialog.ShowAsync() != ContentDialogResult.Primary)
                return;
            await Windows.System.Launcher.LaunchUriAsync(new System.Uri(recipe.DesktopHutUrl));
            ShowStatus("Esperando la descarga en tu carpeta de Descargas…");
            Helpers.DownloadWatcher.WaitForVideo(System.TimeSpan.FromMinutes(30), file => DispatcherQueue.TryEnqueue(async () =>
            {
                ShowStatus($"Instalando {System.IO.Path.GetFileName(file)}…");
                try
                {
                    var library = App.Services.GetRequiredService<LibraryViewModel>();
                    await library.AddWallpaperFile(file, true);
                    ShowStatus("Fondo instalado y aplicado.");
                }
                catch (System.Exception ex)
                {
                    ShowStatus($"No se pudo instalar el fondo: {ex.Message}");
                }
            }));
        }

        private void ShowStatus(string text)
        {
            DetailStatus.Text = text;
            DetailStatus.Visibility = Visibility.Visible;
        }

        #endregion
    }
}
