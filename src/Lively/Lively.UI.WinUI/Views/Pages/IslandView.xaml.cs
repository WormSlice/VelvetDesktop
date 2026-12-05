using CommunityToolkit.Mvvm.ComponentModel;
using Lively.Common;
using Lively.Models;
using Lively.UI.Shared.ViewModels;
using Lively.UI.WinUI.Extensions;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Imaging;
using Newtonsoft.Json;
using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using Windows.Storage;
using Windows.Storage.FileProperties;
using Windows.Storage.Pickers;

namespace Lively.UI.WinUI.Views.Pages
{
    /// <summary>An app in the drawer editor (chosen for the drawer, or from the installed apps).</summary>
    public sealed partial class IslandAppItem : ObservableObject
    {
        public IslandAppModel App { get; init; }
        public string Name => App.Name;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(NoIcon))]
        private ImageSource icon;

        public Visibility NoIcon => Icon == null ? Visibility.Visible : Visibility.Collapsed;
    }

    public sealed class NotConverter : Microsoft.UI.Xaml.Data.IValueConverter
    {
        public object Convert(object value, Type targetType, object parameter, string language) => !(value is bool b && b);
        public object ConvertBack(object value, Type targetType, object parameter, string language) => !(value is bool b && b);
    }

    /// <summary>The "Isla dinámica" section: turn the island on and set up the pods beside it.</summary>
    public sealed partial class IslandView : Page
    {
        private static readonly string CacheDir = Path.Combine(Constants.CommonPaths.AppDataDir, "StartMenuCache");
        private static readonly string[] SongTypes = { ".mp3", ".m4a", ".aac", ".flac", ".wav", ".ogg", ".opus", ".webm" };
        private static readonly string[] PhotoTypes = { ".jpg", ".jpeg", ".png", ".gif", ".webp", ".bmp" };
        private const int MaxSongs = 500; // what the island lists of a folder

        public IslandViewModel ViewModel { get; }

        // The dialog's choices while a pod is being edited.
        private readonly ObservableCollection<IslandAppItem> chosen = new();
        private List<IslandAppItem> installed;
        private string pickedFolder, pickedPhoto;
        private int folderVersion;

        public IslandView()
        {
            ViewModel = App.Services.GetRequiredService<IslandViewModel>();
            DataContext = ViewModel;
            InitializeComponent();
            ChosenApps.ItemsSource = chosen;
            ViewModel.Changed += (s, e) =>
            {
                RenderPreview();
                RenderThemes();
            };
            RenderPreview();
            RenderThemes();
            // On but never set up (it used to be a mod): ask once.
            Loaded += (s, e) =>
            {
                if (ViewModel.IsEnabled && !ViewModel.SetupDone)
                    _ = AskSetupAsync();
            };
        }

        #region setup

        private bool asking;

        private void EnableSwitch_Toggled(object sender, RoutedEventArgs e)
        {
            if (ViewModel.IsEnabled && !ViewModel.SetupDone)
                _ = AskSetupAsync();
        }

        /// <summary>The setup questions: where notifications show and whether it stays over full-screen apps.</summary>
        private async Task AskSetupAsync()
        {
            if (asking || XamlRoot == null)
                return;
            asking = true;
            try
            {
                var notif = new RadioButtons { Header = "¿Dónde quieres recibir las notificaciones?", SelectedIndex = ViewModel.NotificationsIndex };
                notif.Items.Add("En Windows y en la isla a la vez");
                notif.Items.Add("Solo en la isla dinámica");
                notif.Items.Add("Solo en Windows (la isla no las muestra)");
                var full = new RadioButtons { Header = "Cuando un juego o un vídeo esté en pantalla completa…", SelectedIndex = ViewModel.KeepOnFullscreen ? 1 : 0 };
                full.Items.Add("Ocultar la isla");
                full.Items.Add("Mantener la isla visible (notificaciones, música…)");
                var panel = new StackPanel { Spacing = 18, Width = 440 };
                panel.Children.Add(new TextBlock
                {
                    Text = "Dos preguntas para dejar la isla a tu gusto. Puedes cambiarlo cuando quieras en esta sección.",
                    TextWrapping = TextWrapping.Wrap,
                    Foreground = (Brush)Application.Current.Resources["TextFillColorSecondaryBrush"]
                });
                panel.Children.Add(notif);
                panel.Children.Add(full);
                var dialog = new ContentDialog
                {
                    Title = "Configurar la isla dinámica",
                    Content = panel,
                    PrimaryButtonText = "Listo",
                    DefaultButton = ContentDialogButton.Primary,
                    XamlRoot = XamlRoot
                };
                await dialog.ShowAsync();
                ViewModel.KeepOnFullscreen = full.SelectedIndex == 1;
                ViewModel.NotificationsIndex = Math.Max(0, notif.SelectedIndex);
                ViewModel.SetupDone = true;
                if (ViewModel.NotificationsIndex == 1)
                    await ExplainIslandOnlyAsync();
            }
            finally
            {
                asking = false;
            }
        }

        private async void NotificationsCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            // Chosen by hand (not while the questions are open, which explain it themselves).
            if (!asking && e.RemovedItems.Count > 0 && ViewModel.NotificationsIndex == 1)
                await ExplainIslandOnlyAsync();
        }

        /// <summary>
        /// Windows lets only the user silence its banners: "Do not disturb" hides them while notifications keep
        /// reaching the notification centre, which is where the island reads them.
        /// </summary>
        private async Task ExplainIslandOnlyAsync()
        {
            var dialog = new ContentDialog
            {
                Title = "Silenciar los avisos de Windows",
                Content = new TextBlock
                {
                    Text = "Windows no deja que otra app apague sus avisos, pero puedes hacerlo tú en un clic: activa «No molestar» en los ajustes de notificaciones. "
                        + "Tus notificaciones seguirán llegando y la isla te las mostrará; Windows solo dejará de enseñar su aviso en la esquina.",
                    TextWrapping = TextWrapping.Wrap,
                    Width = 440
                },
                PrimaryButtonText = "Abrir ajustes de notificaciones",
                CloseButtonText = "Más tarde",
                DefaultButton = ContentDialogButton.Primary,
                XamlRoot = XamlRoot
            };
            if (await dialog.ShowAsync() == ContentDialogResult.Primary)
                await Windows.System.Launcher.LaunchUriAsync(new Uri("ms-settings:notifications"));
        }

        #endregion

        public double OptionsOpacity(bool on) => on ? 1 : 0.45;

        #region themes

        // The page's themes (island.css): id, name, colour at the edge, colour lower down, dark text.
        private static readonly (string Id, string Name, string C1, string C2, bool Light)[] Themes =
        {
            ("negro", "Negro", "#000000", "#000000", false),
            ("grafito", "Grafito", "#34353B", "#1C1D21", false),
            ("cristal", "Liquid Glass", "#66D8E6F2", "#33A9BCCB", false),
            ("humo", "Cristal ahumado", "#A8101014", "#A8101014", false),
            ("medianoche", "Medianoche", "#1B2652", "#0B1028", false),
            ("aurora", "Aurora", "#4A2A8A", "#0F5A6E", false),
            ("oceano", "Océano", "#0F6C8C", "#0A2F45", false),
            ("bosque", "Bosque", "#2B5A3D", "#11281B", false),
            ("atardecer", "Atardecer", "#C4456C", "#E58A4E", false),
            ("blanco", "Blanco", "#FFFFFF", "#ECEEF3", true),
            ("rosa", "Rosa pastel", "#FBD3E2", "#F4B2CB", true),
            ("cancion", "Color de la canción", "#C2477A", "#3B2A7A", false),
        };

        private static Windows.UI.Color Hex(string hex)
        {
            hex = (hex ?? "").TrimStart('#');
            if (hex.Length == 6)
                hex = "FF" + hex;
            if (hex.Length != 8 || !uint.TryParse(hex, System.Globalization.NumberStyles.HexNumber, null, out var v))
                return Colors.Black;
            return ColorHelper.FromArgb((byte)(v >> 24), (byte)(v >> 16), (byte)(v >> 8), (byte)v);
        }

        /// <summary>The current theme's fill (top to bottom) and text colour.</summary>
        private (Brush Fill, Windows.UI.Color Fg) ThemeLook(string id)
        {
            if (id == "personalizado")
            {
                var c = Hex(ViewModel.Color);
                var dark = ColorHelper.FromArgb(255, (byte)(c.R * 0.72), (byte)(c.G * 0.72), (byte)(c.B * 0.72));
                bool light = c.R * 0.299 + c.G * 0.587 + c.B * 0.114 > 165;
                return (Gradient(c, dark), light ? ColorHelper.FromArgb(255, 21, 21, 26) : Colors.White);
            }
            var t = Themes.FirstOrDefault(x => x.Id == id);
            if (t.Id == null)
                t = Themes[0];
            return (Gradient(Hex(t.C1), Hex(t.C2)), t.Light ? ColorHelper.FromArgb(255, 21, 21, 26) : Colors.White);
        }

        private static LinearGradientBrush Gradient(Windows.UI.Color top, Windows.UI.Color bottom) => new()
        {
            StartPoint = new Windows.Foundation.Point(0, 0),
            EndPoint = new Windows.Foundation.Point(0, 1),
            GradientStops = { new GradientStop { Color = top, Offset = 0 }, new GradientStop { Color = bottom, Offset = 1 } }
        };

        /// <summary>One little island per theme; the custom one opens a colour picker.</summary>
        private void RenderThemes()
        {
            ThemeSwatches.Children.Clear();
            foreach (var t in Themes)
                ThemeSwatches.Children.Add(ThemeSwatch(t.Id, t.Name));
            var custom = ThemeSwatch("personalizado", "Personalizado");
            var picker = new ColorPicker
            {
                Color = Hex(ViewModel.Color),
                IsAlphaEnabled = false,
                IsMoreButtonVisible = false,
                IsColorSliderVisible = true,
                IsColorChannelTextInputVisible = false,
                IsHexInputVisible = true
            };
            var flyout = new Flyout { Content = picker };
            // Saved when the picker closes, not on every drag of the colour.
            flyout.Closed += (s, e) =>
            {
                var c = picker.Color;
                ViewModel.Color = $"#{c.R:X2}{c.G:X2}{c.B:X2}";
                ViewModel.Theme = "personalizado";
            };
            custom.Flyout = flyout;
            ThemeSwatches.Children.Add(custom);
            GlassOpacityPanel.Visibility = ViewModel.Theme == "cristal" ? Visibility.Visible : Visibility.Collapsed;
        }

        private Button ThemeSwatch(string id, string name)
        {
            var (fill, fg) = ThemeLook(id);
            bool selected = ViewModel.Theme == id;
            var island = new Border
            {
                Width = 96,
                Height = 30,
                CornerRadius = new CornerRadius(0, 0, 14, 14),
                Background = fill,
                BorderBrush = new SolidColorBrush(ColorHelper.FromArgb(40, 128, 128, 128)),
                BorderThickness = new Thickness(1, 0, 1, 1),
                Child = new TextBlock
                {
                    Text = id == "personalizado" ? "" : "12:30",
                    FontFamily = id == "personalizado" ? new FontFamily("Segoe Fluent Icons") : FontFamily,
                    FontSize = 11,
                    FontWeight = Microsoft.UI.Text.FontWeights.SemiBold,
                    Foreground = new SolidColorBrush(fg),
                    HorizontalAlignment = HorizontalAlignment.Center,
                    VerticalAlignment = VerticalAlignment.Center
                }
            };
            var content = new StackPanel { Spacing = 6 };
            content.Children.Add(island);
            content.Children.Add(new TextBlock
            {
                Text = name,
                FontSize = 12,
                HorizontalAlignment = HorizontalAlignment.Center,
                TextTrimming = TextTrimming.CharacterEllipsis,
                MaxWidth = 104
            });
            var b = new Button
            {
                Content = content,
                Padding = new Thickness(6, 0, 6, 6),
                Background = new SolidColorBrush(Colors.Transparent),
                BorderThickness = new Thickness(2),
                BorderBrush = selected ? (Brush)Application.Current.Resources["AccentFillColorDefaultBrush"] : new SolidColorBrush(Colors.Transparent),
                CornerRadius = new CornerRadius(10),
                Tag = id
            };
            ToolTipService.SetToolTip(b, name);
            if (id != "personalizado")
                b.Click += (s, e) => ViewModel.Theme = id;
            return b;
        }

        #endregion

        #region preview

        /// <summary>The island and its pods as they sit at the top of the screen.</summary>
        private void RenderPreview()
        {
            PreviewStrip.Children.Clear();
            var (fill, fg) = ThemeLook(ViewModel.Theme);
            bool joined = ViewModel.LayoutIndex == 1;
            PreviewStrip.Spacing = joined ? 0 : 10;
            var left = ViewModel.LeftPods.Reverse().ToList(); // outermost first
            var right = ViewModel.RightPods.ToList();
            for (int i = 0; i < left.Count; i++)
                PreviewStrip.Children.Add(PreviewPod(left[i], fill, fg, joined ? new CornerRadius(0, 0, 0, i == 0 ? 10 : 0) : new CornerRadius(0, 0, 8, 8)));
            var island = new Border
            {
                Width = 128,
                Height = 24,
                Background = fill,
                CornerRadius = joined ? new CornerRadius(0, 0, right.Count > 0 ? 0 : 12, left.Count > 0 ? 0 : 12) : new CornerRadius(0, 0, 12, 12),
                Margin = joined ? new Thickness(0) : new Thickness(left.Count > 0 ? 6 : 0, 0, right.Count > 0 ? 6 : 0, 0),
                Child = new TextBlock
                {
                    Text = DateTime.Now.ToString("HH:mm"),
                    FontSize = 11,
                    FontWeight = Microsoft.UI.Text.FontWeights.SemiBold,
                    Foreground = new SolidColorBrush(fg),
                    HorizontalAlignment = HorizontalAlignment.Center,
                    VerticalAlignment = VerticalAlignment.Center
                }
            };
            PreviewStrip.Children.Add(island);
            for (int i = 0; i < right.Count; i++)
                PreviewStrip.Children.Add(PreviewPod(right[i], fill, fg, joined ? new CornerRadius(0, 0, i == right.Count - 1 ? 10 : 0, 0) : new CornerRadius(0, 0, 8, 8)));
        }

        private static Border PreviewPod(IslandPodModel pod, Brush fill, Windows.UI.Color fg, CornerRadius corners) => new()
        {
            Width = 32,
            Height = 24,
            CornerRadius = corners,
            Background = fill,
            Child = new FontIcon
            {
                Glyph = pod.Glyph,
                FontSize = 11,
                Foreground = new SolidColorBrush(pod.Type == "music" ? ColorHelper.FromArgb(255, 255, 122, 168) : pod.Type == "whatsapp" ? ColorHelper.FromArgb(255, 37, 211, 102) : fg)
            }
        };

        #endregion

        #region pod list

        private async void AddPod_Click(object sender, RoutedEventArgs e)
        {
            if ((sender as FrameworkElement)?.Tag is not string tag)
                return;
            var parts = tag.Split('|');
            if (parts[1] == "whatsapp" && ViewModel.HasWhatsApp)
                return;
            var pod = new IslandPodModel { Side = parts[0], Type = parts[1] };
            if (pod.Type == "music")
            {
                // Most people keep their downloaded songs in Music.
                var music = Environment.GetFolderPath(Environment.SpecialFolder.MyMusic);
                if (Directory.Exists(music))
                    pod.Folder = music;
            }
            if (await EditPodAsync(pod, true))
                ViewModel.AddPod(pod);
        }

        private async void EditPod_Click(object sender, RoutedEventArgs e)
        {
            if (PodOf(sender) is IslandPodModel pod && await EditPodAsync(pod, false))
                ViewModel.Save();
        }

        private void MoveIn_Click(object sender, RoutedEventArgs e)
        {
            if (PodOf(sender) is IslandPodModel pod)
                ViewModel.MovePod(pod, -1);
        }

        private void MoveOut_Click(object sender, RoutedEventArgs e)
        {
            if (PodOf(sender) is IslandPodModel pod)
                ViewModel.MovePod(pod, 1);
        }

        private void SwitchSide_Click(object sender, RoutedEventArgs e)
        {
            if (PodOf(sender) is IslandPodModel pod)
                ViewModel.SwitchSide(pod);
        }

        private void RemovePod_Click(object sender, RoutedEventArgs e)
        {
            if (PodOf(sender) is IslandPodModel pod)
                ViewModel.RemovePod(pod);
        }

        private static IslandPodModel PodOf(object sender) => (sender as FrameworkElement)?.Tag as IslandPodModel;

        private static Visibility Vis(bool on) => on ? Visibility.Visible : Visibility.Collapsed;

        #endregion

        #region editor

        /// <returns>True when the user saved (the pod then holds the new choices).</returns>
        private async Task<bool> EditPodAsync(IslandPodModel pod, bool isNew)
        {
            PodDialog.XamlRoot = XamlRoot;
            PodDialog.Title = isNew ? $"Añadir {pod.TypeName.ToLowerInvariant()}" : pod.TypeName;
            PodDialog.PrimaryButtonText = isNew ? "Añadir" : "Guardar";
            PodTitleBox.Text = pod.Title ?? string.Empty;
            PodTitleBox.PlaceholderText = pod.Type switch { "whatsapp" => "WhatsApp", "music" => "Música", "photo" => "Mi foto", _ => "Apps" };
            AppsSection.Visibility = Vis(pod.Type == "apps");
            MusicSection.Visibility = Vis(pod.Type == "music");
            PhotoSection.Visibility = Vis(pod.Type == "photo");
            WhatsAppSection.Visibility = Vis(pod.Type == "whatsapp");
            switch (pod.Type)
            {
                case "music":
                    ShowFolder(pod.Folder);
                    break;
                case "photo":
                    ShowPhoto(pod.Photo);
                    break;
                case "whatsapp":
                    break;
                default:
                    chosen.Clear();
                    foreach (var a in pod.Apps ?? new())
                        chosen.Add(MakeItem(a));
                    UpdateAppsCount();
                    LoadInstalled();
                    AppSearchBox.Text = string.Empty;
                    FilterInstalled();
                    break;
            }

            if (await PodDialog.ShowAsync() != ContentDialogResult.Primary)
                return false;

            pod.Title = string.IsNullOrWhiteSpace(PodTitleBox.Text) ? null : PodTitleBox.Text.Trim();
            switch (pod.Type)
            {
                case "music": pod.Folder = pickedFolder; break;
                case "photo": pod.Photo = pickedPhoto; break;
                case "whatsapp": break;
                default: pod.Apps = chosen.Select(c => c.App).ToList(); break;
            }
            return true;
        }

        // ---- App drawer ----

        private static IslandAppItem MakeItem(IslandAppModel a)
        {
            var item = new IslandAppItem { App = a };
            var file = string.IsNullOrEmpty(a.Icon) ? null : Path.Combine(CacheDir, "icons", a.Icon);
            if (file != null && File.Exists(file))
                item.Icon = new BitmapImage { DecodePixelWidth = 48, UriSource = new Uri(file) };
            else if (!string.IsNullOrEmpty(a.Id) && Path.IsPathRooted(a.Id) && File.Exists(a.Id))
                _ = LoadFileIconAsync(item, a.Id);
            return item;
        }

        /// <summary>Programs added with "Examinar": the icon Windows shows for the file.</summary>
        private static async Task LoadFileIconAsync(IslandAppItem item, string path)
        {
            try
            {
                var file = await StorageFile.GetFileFromPathAsync(path);
                using var thumb = await file.GetThumbnailAsync(ThumbnailMode.SingleItem, 48);
                if (thumb == null)
                    return;
                var bmp = new BitmapImage();
                await bmp.SetSourceAsync(thumb);
                item.Icon = bmp;
            }
            catch
            {
                // The generic icon stays.
            }
        }

        /// <summary>The installed apps (desktop and Store), as the core lists them for the Start menu.</summary>
        private void LoadInstalled()
        {
            if (installed?.Count > 0)
                return;
            try
            {
                var path = Path.Combine(CacheDir, "apps.json");
                var apps = File.Exists(path) ? JsonConvert.DeserializeObject<List<IslandAppModel>>(File.ReadAllText(path)) : null;
                installed = apps?.Where(a => !string.IsNullOrWhiteSpace(a.Name) && !string.IsNullOrWhiteSpace(a.Id)).Select(MakeItem).ToList() ?? new();
            }
            catch (Exception)
            {
                installed = new();
            }
            InstalledHint.Text = installed.Count == 0
                ? "Tus apps instaladas aparecen aquí unos segundos después de activar la isla. Mientras, puedes añadir programas con Examinar."
                : "Toca una app para meterla en el cajón.";
        }

        private void FilterInstalled()
        {
            if (installed == null)
                return;
            var q = AppSearchBox.Text?.Trim() ?? string.Empty;
            InstalledList.ItemsSource = q.Length == 0 ? installed : installed.Where(i => i.Name.Contains(q, StringComparison.CurrentCultureIgnoreCase)).ToList();
        }

        private void AppSearchBox_TextChanged(object sender, TextChangedEventArgs e) => FilterInstalled();

        private void InstalledList_ItemClick(object sender, ItemClickEventArgs e)
        {
            if (e.ClickedItem is not IslandAppItem item || chosen.Count >= IslandPodModel.MaxApps || chosen.Any(c => c.App.Id == item.App.Id))
                return;
            chosen.Add(item);
            UpdateAppsCount();
        }

        private void RemoveChosenApp_Click(object sender, RoutedEventArgs e)
        {
            if ((sender as FrameworkElement)?.Tag is IslandAppItem item)
            {
                chosen.Remove(item);
                UpdateAppsCount();
            }
        }

        private async void BrowseApp_Click(object sender, RoutedEventArgs e)
        {
            if (chosen.Count >= IslandPodModel.MaxApps)
                return;
            try
            {
                var picker = new FileOpenPicker();
                picker.SetOwnerWindow(App.Services.GetRequiredService<MainWindow>());
                picker.FileTypeFilter.Add(".exe");
                picker.FileTypeFilter.Add(".lnk");
                var file = await picker.PickSingleFileAsync();
                if (file == null || chosen.Any(c => string.Equals(c.App.Id, file.Path, StringComparison.OrdinalIgnoreCase)))
                    return;
                chosen.Add(MakeItem(new IslandAppModel { Id = file.Path, Name = Path.GetFileNameWithoutExtension(file.Path) }));
                UpdateAppsCount();
            }
            catch (Exception ex)
            {
                System.Diagnostics.Debug.WriteLine($"Island: picker failed: {ex.Message}");
            }
        }

        private void UpdateAppsCount() => AppsCountText.Text = $"Apps del cajón ({chosen.Count}/{IslandPodModel.MaxApps})";

        // ---- Song list ----

        private async void PickMusicFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var picker = new FolderPicker { SuggestedStartLocation = PickerLocationId.MusicLibrary };
                picker.SetOwnerWindow(App.Services.GetRequiredService<MainWindow>());
                picker.FileTypeFilter.Add("*");
                var folder = await picker.PickSingleFolderAsync();
                if (folder != null)
                    ShowFolder(folder.Path);
            }
            catch (Exception ex)
            {
                System.Diagnostics.Debug.WriteLine($"Island: picker failed: {ex.Message}");
            }
        }

        private async void ShowFolder(string folder)
        {
            pickedFolder = folder;
            MusicFolderText.Text = string.IsNullOrEmpty(folder) ? "Ninguna carpeta elegida" : folder;
            MusicCountText.Text = string.Empty;
            if (string.IsNullOrEmpty(folder) || !Directory.Exists(folder))
                return;
            int version = ++folderVersion;
            int count = await Task.Run(() => CountSongs(folder));
            if (version != folderVersion)
                return;
            MusicCountText.Text = count switch
            {
                0 => "No hay canciones en esta carpeta.",
                1 => "1 canción",
                > MaxSongs => $"{count} canciones (la isla muestra las primeras {MaxSongs})",
                _ => $"{count} canciones"
            };
        }

        private static int CountSongs(string folder)
        {
            try
            {
                var options = new EnumerationOptions { RecurseSubdirectories = true, IgnoreInaccessible = true };
                return Directory.EnumerateFiles(folder, "*", options).Count(f => SongTypes.Contains(Path.GetExtension(f).ToLowerInvariant()));
            }
            catch
            {
                return 0;
            }
        }

        // ---- Photo ----

        private async void PickPhoto_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var picker = new FileOpenPicker { SuggestedStartLocation = PickerLocationId.PicturesLibrary, ViewMode = PickerViewMode.Thumbnail };
                picker.SetOwnerWindow(App.Services.GetRequiredService<MainWindow>());
                foreach (var t in PhotoTypes)
                    picker.FileTypeFilter.Add(t);
                var file = await picker.PickSingleFileAsync();
                if (file != null)
                    ShowPhoto(file.Path);
            }
            catch (Exception ex)
            {
                System.Diagnostics.Debug.WriteLine($"Island: picker failed: {ex.Message}");
            }
        }

        private void ShowPhoto(string photo)
        {
            pickedPhoto = photo;
            bool ok = !string.IsNullOrEmpty(photo) && File.Exists(photo);
            PhotoNameText.Text = ok ? Path.GetFileName(photo) : "Ninguna foto elegida";
            PhotoPreview.Source = ok ? new BitmapImage { DecodePixelHeight = 480, UriSource = new Uri(photo) } : null;
            PhotoFrame.Visibility = Vis(ok);
        }

        #endregion
    }
}
