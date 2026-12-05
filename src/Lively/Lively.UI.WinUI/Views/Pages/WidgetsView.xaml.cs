using Lively.Common.Services;
using Lively.Models;
using Lively.UI.Shared.ViewModels;
using Lively.UI.WinUI.Extensions;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using Windows.Storage.Pickers;

namespace Lively.UI.WinUI.Views.Pages
{
    public sealed partial class WidgetsView : Page
    {
        public WidgetsViewModel ViewModel { get; }

        public WidgetsView()
        {
            this.ViewModel = App.Services.GetRequiredService<WidgetsViewModel>();
            this.DataContext = this.ViewModel;
            this.InitializeComponent();
        }

        private void PresetButton_Click(object sender, RoutedEventArgs e)
        {
            if (sender is not FrameworkElement fe || fe.Tag is not string name)
                return;
            // The widgets page lays out in DIP of the primary screen.
            var bounds = Microsoft.UI.Windowing.DisplayArea.Primary.OuterBounds;
            double scale = XamlRoot?.RasterizationScale ?? 1.0;
            ViewModel.ApplyPreset(name, bounds.Width / scale, bounds.Height / scale);
        }

        private void WidgetToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (sender is ToggleSwitch ts && ts.DataContext is DesktopWidgetModel widget)
            {
                if (ts.IsOn != widget.IsActive)
                {
                    ViewModel.ToggleWidget(widget);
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

        private void TabMyWidgets_Click(object sender, RoutedEventArgs e)
        {
            ViewModel.SelectTab(0);
        }

        private void InstallButton_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button btn && btn.DataContext is DesktopWidgetModel widget)
            {
                ViewModel.InstallWidget(widget);
            }
        }

        private void UninstallButton_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button btn && btn.DataContext is DesktopWidgetModel widget)
            {
                ViewModel.UninstallWidget(widget);
            }
        }

        private void AddWidgetButton_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button btn && btn.DataContext is DesktopWidgetModel widget)
            {
                ViewModel.ToggleWidget(widget);
            }
        }

        private async void ConfigFolderButton_Click(object sender, RoutedEventArgs e)
        {
            if (sender is not Button btn || btn.DataContext is not DesktopWidgetModel widget)
                return;

            var currentApps = widget.FolderApps != null
                ? new List<DesktopFolderAppItem>(widget.FolderApps)
                : new List<DesktopFolderAppItem>();

            var dialog = new ContentDialog
            {
                Title = "Personalizar Carpeta de Aplicaciones (3x3)",
                PrimaryButtonText = "Guardar",
                CloseButtonText = "Cancelar",
                DefaultButton = ContentDialogButton.Primary,
                XamlRoot = this.XamlRoot
            };

            var contentStack = new StackPanel { Spacing = 14, MinWidth = 440 };

            // Título de la Carpeta
            var titleBox = new TextBox
            {
                Header = "Título de la Carpeta",
                Text = string.IsNullOrWhiteSpace(widget.FolderTitle) ? "Aplicaciones" : widget.FolderTitle,
                PlaceholderText = "Ej. Aplicaciones, Trabajo, Juegos..."
            };
            contentStack.Children.Add(titleBox);

            // Selector de Estilo
            var styleCombo = new ComboBox
            {
                Header = "Estilo Visual",
                HorizontalAlignment = HorizontalAlignment.Stretch
            };
            styleCombo.Items.Add("Liquid Glass");
            styleCombo.Items.Add("Translucent Dark");
            styleCombo.Items.Add("Frosted Acrylic");
            styleCombo.Items.Add("Minimalist Clean");
            styleCombo.SelectedItem = string.IsNullOrWhiteSpace(widget.FolderStyle) ? "Liquid Glass" : widget.FolderStyle;
            contentStack.Children.Add(styleCombo);

            // Encabezado de Apps
            var appsHeader = new TextBlock
            {
                Text = $"Aplicaciones ({currentApps.Count}/9 - Cuadrícula 3x3)",
                FontWeight = Microsoft.UI.Text.FontWeights.SemiBold,
                Margin = new Thickness(0, 6, 0, 0)
            };
            contentStack.Children.Add(appsHeader);

            var appsStack = new StackPanel { Spacing = 6 };
            var scrollApps = new ScrollViewer
            {
                MaxHeight = 220,
                Content = appsStack,
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto
            };
            contentStack.Children.Add(scrollApps);

            var addBtn = new Button
            {
                HorizontalAlignment = HorizontalAlignment.Stretch,
                Content = new StackPanel
                {
                    Orientation = Orientation.Horizontal,
                    Spacing = 8,
                    Children =
                    {
                        new FontIcon { Glyph = "\uE710", FontSize = 12 },
                        new TextBlock { Text = "Agregar Archivo (.exe o acceso directo)..." }
                    }
                }
            };

            void RefreshList()
            {
                appsStack.Children.Clear();
                appsHeader.Text = $"Aplicaciones ({currentApps.Count}/9 - Cuadrícula 3x3)";
                addBtn.IsEnabled = currentApps.Count < 9;

                for (int i = 0; i < currentApps.Count; i++)
                {
                    int index = i;
                    var app = currentApps[index];
                    var itemGrid = new Grid
                    {
                        Padding = new Thickness(8, 6, 8, 6),
                        Background = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["SubtleFillColorSecondaryBrush"],
                        CornerRadius = new CornerRadius(6)
                    };
                    itemGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(28) });
                    itemGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                    itemGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

                    var icon = new FontIcon
                    {
                        Glyph = string.IsNullOrEmpty(app.Glyph) ? "\uE71D" : app.Glyph,
                        FontSize = 14,
                        VerticalAlignment = VerticalAlignment.Center
                    };
                    Grid.SetColumn(icon, 0);
                    itemGrid.Children.Add(icon);

                    var textStack = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
                    var nameTxt = new TextBlock
                    {
                        Text = app.Name,
                        FontWeight = Microsoft.UI.Text.FontWeights.SemiBold,
                        FontSize = 12
                    };
                    var pathTxt = new TextBlock
                    {
                        Text = app.ExePath,
                        FontSize = 10,
                        Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorSecondaryBrush"],
                        TextTrimming = TextTrimming.CharacterEllipsis
                    };
                    textStack.Children.Add(nameTxt);
                    textStack.Children.Add(pathTxt);
                    Grid.SetColumn(textStack, 1);
                    itemGrid.Children.Add(textStack);

                    var delBtn = new Button
                    {
                        Content = new FontIcon { Glyph = "\uE74D", FontSize = 12 },
                        Padding = new Thickness(6),
                        VerticalAlignment = VerticalAlignment.Center
                    };
                    delBtn.Click += (_, _) =>
                    {
                        currentApps.RemoveAt(index);
                        RefreshList();
                    };
                    Grid.SetColumn(delBtn, 2);
                    itemGrid.Children.Add(delBtn);

                    appsStack.Children.Add(itemGrid);
                }
            }

            addBtn.Click += async (_, _) =>
            {
                if (currentApps.Count >= 9) return;

                try
                {
                    var picker = new FileOpenPicker();
                    var mainWin = App.Services.GetRequiredService<MainWindow>();
                    picker.SetOwnerWindow(mainWin);
                    picker.FileTypeFilter.Add(".exe");
                    picker.FileTypeFilter.Add(".lnk");
                    picker.FileTypeFilter.Add("*");

                    var file = await picker.PickSingleFileAsync();
                    if (file != null)
                    {
                        string name = System.IO.Path.GetFileNameWithoutExtension(file.Path);
                        currentApps.Add(new DesktopFolderAppItem
                        {
                            Name = name,
                            ExePath = file.Path,
                            AccentColor = "#38BDF8",
                            Glyph = "\uE71D"
                        });
                        RefreshList();
                    }
                }
                catch (Exception ex)
                {
                    System.Diagnostics.Debug.WriteLine($"FileOpenPicker error: {ex.Message}");
                }
            };

            contentStack.Children.Add(addBtn);

            var resetBtn = new HyperlinkButton
            {
                Content = "Restablecer a 9 apps sugeridas",
                HorizontalAlignment = HorizontalAlignment.Center,
                FontSize = 11
            };
            resetBtn.Click += (_, _) =>
            {
                currentApps.Clear();
                currentApps.Add(new DesktopFolderAppItem { Name = "Edge", ExePath = @"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe", AccentColor = "#0284C7", Glyph = "\uE774" });
                currentApps.Add(new DesktopFolderAppItem { Name = "VS Code", ExePath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Programs\Microsoft VS Code\Code.exe"), AccentColor = "#2563EB", Glyph = "\uE943" });
                currentApps.Add(new DesktopFolderAppItem { Name = "Terminal", ExePath = @"wt.exe", AccentColor = "#4F46E5", Glyph = "\uE756" });
                currentApps.Add(new DesktopFolderAppItem { Name = "Spotify", ExePath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), @"Spotify\Spotify.exe"), AccentColor = "#10B981", Glyph = "\uE8D6" });
                currentApps.Add(new DesktopFolderAppItem { Name = "Discord", ExePath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Discord\Update.exe --processStart Discord.exe"), AccentColor = "#6366F1", Glyph = "\uE90A" });
                currentApps.Add(new DesktopFolderAppItem { Name = "Explorer", ExePath = @"explorer.exe", AccentColor = "#F59E0B", Glyph = "\uE8B7" });
                currentApps.Add(new DesktopFolderAppItem { Name = "Calculadora", ExePath = @"calc.exe", AccentColor = "#06B6D4", Glyph = "\uE8EF" });
                currentApps.Add(new DesktopFolderAppItem { Name = "Configuración", ExePath = @"ms-settings:", AccentColor = "#8B5CF6", Glyph = "\uE713" });
                currentApps.Add(new DesktopFolderAppItem { Name = "Bloc de notas", ExePath = @"notepad.exe", AccentColor = "#EC4899", Glyph = "\uE70F" });
                RefreshList();
            };
            contentStack.Children.Add(resetBtn);

            RefreshList();
            dialog.Content = contentStack;

            double prevScrollOffset = WidgetsScrollViewer?.VerticalOffset ?? 0;
            var result = await dialog.ShowAsyncQueue();
            if (result == ContentDialogResult.Primary)
            {
                widget.FolderTitle = titleBox.Text;
                widget.FolderStyle = styleCombo.SelectedItem?.ToString() ?? "Liquid Glass";
                widget.FolderApps = currentApps;

                DesktopWidgetsService.UpdateSingleWidget(widget);
            }

            btn?.Focus(FocusState.Programmatic);
            DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () =>
            {
                btn?.Focus(FocusState.Programmatic);
                if (WidgetsScrollViewer != null && prevScrollOffset > 0)
                {
                    WidgetsScrollViewer.ChangeView(null, prevScrollOffset, null, true);
                }
            });
        }

        private void ConfigWidgetButton_Click(object sender, RoutedEventArgs e)
        {
            if (sender is not Button btn || btn.DataContext is not DesktopWidgetModel widget)
                return;

            if (widget.IsFolderWidget)
            {
                ConfigFolderButton_Click(sender, e);
            }
            else
            {
                ConfigGenericWidgetDialog(widget, btn);
            }
        }

        private async void ConfigGenericWidgetDialog(DesktopWidgetModel widget, Button triggeringButton = null)
        {
            var diskWidget = DesktopWidgetsService.LoadWidgets()?.FirstOrDefault(w => w.Id == widget.Id);
            if (diskWidget != null)
            {
                widget.Scale = diskWidget.Scale;
                widget.Rotation = diskWidget.Rotation;
                widget.Opacity = diskWidget.Opacity;
                widget.VisualTheme = diskWidget.VisualTheme;
                widget.AccentColor = diskWidget.AccentColor;
                widget.PosX = diskWidget.PosX;
                widget.PosY = diskWidget.PosY;
            }

            var dialog = new ContentDialog
            {
                Title = $"Personalizar {widget.Name}",
                PrimaryButtonText = "Guardar",
                CloseButtonText = "Cancelar",
                DefaultButton = ContentDialogButton.Primary,
                XamlRoot = this.XamlRoot
            };

            var contentStack = new StackPanel { Spacing = 16, MinWidth = 440 };

            // 1. Estilo Visual
            var styleCombo = new ComboBox
            {
                Header = "Estilo Visual",
                HorizontalAlignment = HorizontalAlignment.Stretch
            };
            styleCombo.Items.Add("Minimalista / Sencillo");
            styleCombo.Items.Add("Liquid Glass (iOS 27)");
            styleCombo.Items.Add("Letras Liquid Glass");
            styleCombo.Items.Add("Letras Invertidas");
            styleCombo.Items.Add("Plano Moderno");

            var currentTheme = widget.VisualTheme ?? string.Empty;
            if (currentTheme.Contains("Letras", StringComparison.OrdinalIgnoreCase) && currentTheme.Contains("Invert", StringComparison.OrdinalIgnoreCase))
                styleCombo.SelectedItem = "Letras Invertidas";
            else if (currentTheme.Contains("Letras", StringComparison.OrdinalIgnoreCase))
                styleCombo.SelectedItem = "Letras Liquid Glass";
            else if (currentTheme.Contains("Glass", StringComparison.OrdinalIgnoreCase))
                styleCombo.SelectedItem = "Liquid Glass (iOS 27)";
            else if (currentTheme.Contains("Plano", StringComparison.OrdinalIgnoreCase) || currentTheme.Contains("Flat", StringComparison.OrdinalIgnoreCase))
                styleCombo.SelectedItem = "Plano Moderno";
            else
                styleCombo.SelectedItem = "Minimalista / Sencillo";

            contentStack.Children.Add(styleCombo);

            // Contextual: Opciones específicas para Relojes
            bool isClock = widget.Category is "Relojes" or "Tipografía" or "Juegos" or "Calendario" || widget.Id.Contains("clock");
            ToggleSwitch is24hSwitch = null;
            ToggleSwitch showSecSwitch = null;
            ComboBox langCombo = null;

            if (isClock)
            {
                var clockCard = new Border
                {
                    Background = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["SubtleFillColorSecondaryBrush"],
                    BorderBrush = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"],
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(8),
                    Padding = new Thickness(12, 10, 12, 10)
                };
                var clockStack = new StackPanel { Spacing = 8 };

                clockStack.Children.Add(new TextBlock
                {
                    Text = "Configuración del Reloj",
                    FontWeight = Microsoft.UI.Text.FontWeights.SemiBold,
                    FontSize = 12
                });

                is24hSwitch = new ToggleSwitch
                {
                    Header = "Formato de Hora",
                    OnContent = "24 Horas (ej. 14:30)",
                    OffContent = "12 Horas (ej. 02:30 PM)",
                    IsOn = widget.Is24Hour
                };
                clockStack.Children.Add(is24hSwitch);

                showSecSwitch = new ToggleSwitch
                {
                    Header = "Mostrar Segundos",
                    OnContent = "Sí (:ss visible)",
                    OffContent = "No (solo HH:mm)",
                    IsOn = widget.ShowSeconds
                };
                clockStack.Children.Add(showSecSwitch);

                langCombo = new ComboBox
                {
                    Header = "Idioma de Fecha y Día",
                    HorizontalAlignment = HorizontalAlignment.Stretch
                };
                langCombo.Items.Add("Español");
                langCombo.Items.Add("English");
                langCombo.SelectedItem = widget.Language == "en" ? "English" : "Español";
                clockStack.Children.Add(langCombo);

                clockCard.Child = clockStack;
                contentStack.Children.Add(clockCard);
            }

            // Contextual: Opciones específicas para Clima
            bool isWeather = widget.Category == "Clima" || widget.Id.Contains("weather");
            ComboBox tempUnitCombo = null;
            TextBox cityTextBox = null;

            if (isWeather)
            {
                var weatherCard = new Border
                {
                    Background = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["SubtleFillColorSecondaryBrush"],
                    BorderBrush = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"],
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(8),
                    Padding = new Thickness(12, 10, 12, 10)
                };
                var weatherStack = new StackPanel { Spacing = 8 };

                weatherStack.Children.Add(new TextBlock
                {
                    Text = "Configuración Meteorológica",
                    FontWeight = Microsoft.UI.Text.FontWeights.SemiBold,
                    FontSize = 12
                });

                tempUnitCombo = new ComboBox
                {
                    Header = "Unidad de Temperatura",
                    HorizontalAlignment = HorizontalAlignment.Stretch
                };
                tempUnitCombo.Items.Add("Celsius (°C)");
                tempUnitCombo.Items.Add("Fahrenheit (°F)");
                tempUnitCombo.SelectedItem = widget.TemperatureUnit == "F" ? "Fahrenheit (°F)" : "Celsius (°C)";
                weatherStack.Children.Add(tempUnitCombo);

                cityTextBox = new TextBox
                {
                    Header = "Ciudad / Ubicación",
                    Text = string.IsNullOrEmpty(widget.CityName) ? "Local" : widget.CityName,
                    PlaceholderText = "ej. Madrid, Bogotá, México DF"
                };
                weatherStack.Children.Add(cityTextBox);

                weatherCard.Child = weatherStack;
                contentStack.Children.Add(weatherCard);
            }

            // 2. Escala / Zoom (0.5x - 2.0x)
            var scaleStack = new StackPanel { Spacing = 4 };
            var scaleLabel = new TextBlock
            {
                Text = $"Tamaño del Widget: {(int)(widget.Scale * 100)}%",
                Style = (Style)Application.Current.Resources["CaptionTextBlockStyle"]
            };
            var scaleSlider = new Slider
            {
                Minimum = 0.5,
                Maximum = 2.0,
                StepFrequency = 0.05,
                Value = widget.Scale <= 0 ? 1.0 : widget.Scale
            };
            scaleSlider.ValueChanged += (_, args) =>
            {
                scaleLabel.Text = $"Tamaño del Widget: {(int)(args.NewValue * 100)}%";
            };
            scaleStack.Children.Add(scaleLabel);
            scaleStack.Children.Add(scaleSlider);
            contentStack.Children.Add(scaleStack);

            // 3. Opacidad (10% - 100%)
            var opacityStack = new StackPanel { Spacing = 4 };
            var opacityLabel = new TextBlock
            {
                Text = $"Opacidad del Cristal: {(int)(widget.Opacity * 100)}%",
                Style = (Style)Application.Current.Resources["CaptionTextBlockStyle"]
            };
            var opacitySlider = new Slider
            {
                Minimum = 0.1,
                Maximum = 1.0,
                StepFrequency = 0.05,
                Value = widget.Opacity <= 0 ? 1.0 : widget.Opacity
            };
            opacitySlider.ValueChanged += (_, args) =>
            {
                opacityLabel.Text = $"Opacidad del Cristal: {(int)(args.NewValue * 100)}%";
            };
            opacityStack.Children.Add(opacityLabel);
            opacityStack.Children.Add(opacitySlider);
            contentStack.Children.Add(opacityStack);

            // Giro (-180° a 180°, alrededor del centro del widget)
            var rotationLabel = new TextBlock
            {
                Text = $"Giro: {(int)Math.Round(widget.Rotation)}°",
                Style = (Style)Application.Current.Resources["CaptionTextBlockStyle"]
            };
            var rotationSlider = new Slider { Minimum = -180, Maximum = 180, StepFrequency = 1, Value = widget.Rotation };
            rotationSlider.ValueChanged += (_, args) => rotationLabel.Text = $"Giro: {(int)Math.Round(args.NewValue)}°";
            var rotationStack = new StackPanel { Spacing = 4 };
            rotationStack.Children.Add(rotationLabel);
            rotationStack.Children.Add(rotationSlider);
            contentStack.Children.Add(rotationStack);

            // 4. Color de Acento / Glow
            var colorCombo = new ComboBox
            {
                Header = "Color de Acento / Resplandor",
                HorizontalAlignment = HorizontalAlignment.Stretch
            };
            var colorOptions = new Dictionary<string, string>
            {
                { "Blanco Glaciar (iOS)", "#FFFFFF" },
                { "Azul Pizarra", "#7FA3C7" },
                { "Lavanda Gris", "#A79CC4" },
                { "Salvia", "#9DB59A" },
                { "Terracota", "#D0866A" },
                { "Arena", "#D9C3A0" }
            };
            foreach (var opt in colorOptions.Keys)
            {
                colorCombo.Items.Add(opt);
            }
            var matching = colorOptions.FirstOrDefault(kv => kv.Value.Equals(widget.AccentColor, StringComparison.OrdinalIgnoreCase));
            colorCombo.SelectedItem = !string.IsNullOrEmpty(matching.Key) ? matching.Key : "Blanco Glaciar (iOS)";
            contentStack.Children.Add(colorCombo);

            // 5. Botón Recentrar en Pantalla
            var recenterBtn = new Button
            {
                HorizontalAlignment = HorizontalAlignment.Stretch,
                Content = new StackPanel
                {
                    Orientation = Orientation.Horizontal,
                    Spacing = 8,
                    HorizontalAlignment = HorizontalAlignment.Center,
                    Children =
                    {
                        new FontIcon { Glyph = "\uE72C", FontSize = 12 },
                        new TextBlock { Text = "Recentrar Widget en la Pantalla", FontSize = 12 }
                    }
                }
            };
            recenterBtn.Click += (_, _) =>
            {
                widget.PosX = 500;
                widget.PosY = 250;
                DesktopWidgetsService.UpdateSingleWidget(widget);
            };
            contentStack.Children.Add(recenterBtn);

            dialog.Content = contentStack;

            double prevScrollOffset = WidgetsScrollViewer?.VerticalOffset ?? 0;
            var result = await dialog.ShowAsyncQueue();
            if (result == ContentDialogResult.Primary)
            {
                widget.VisualTheme = styleCombo.SelectedItem?.ToString() ?? "Minimalista / Sencillo";
                widget.Scale = scaleSlider.Value;
                widget.Rotation = Math.Round(rotationSlider.Value);
                widget.Opacity = opacitySlider.Value;
                if (colorCombo.SelectedItem is string selColorName && colorOptions.TryGetValue(selColorName, out var hex))
                {
                    widget.AccentColor = hex;
                }

                if (isClock && is24hSwitch != null && showSecSwitch != null && langCombo != null)
                {
                    widget.Is24Hour = is24hSwitch.IsOn;
                    widget.ShowSeconds = showSecSwitch.IsOn;
                    widget.Language = langCombo.SelectedItem?.ToString() == "English" ? "en" : "es";
                }

                if (isWeather && tempUnitCombo != null && cityTextBox != null)
                {
                    widget.TemperatureUnit = tempUnitCombo.SelectedItem?.ToString()?.Contains("Fahrenheit") == true ? "F" : "C";
                    widget.CityName = string.IsNullOrWhiteSpace(cityTextBox.Text) ? "Local" : cityTextBox.Text.Trim();
                }

                DesktopWidgetsService.UpdateSingleWidget(widget);
            }

            triggeringButton?.Focus(FocusState.Programmatic);
            DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () =>
            {
                triggeringButton?.Focus(FocusState.Programmatic);
                if (WidgetsScrollViewer != null && prevScrollOffset > 0)
                {
                    WidgetsScrollViewer.ChangeView(null, prevScrollOffset, null, true);
                }
            });
        }
    }
}
