using System.Collections.Generic;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Lively.Common;
using Lively.Common.Services;
using Lively.Grpc.Client;
using System.IO;
using Lively.Models;
using System;
using System.Collections.ObjectModel;
using System.Linq;

namespace Lively.UI.Shared.ViewModels
{
    public partial class WidgetsViewModel : ObservableObject
    {
        [ObservableProperty]
        private int selectedTab = 0; // 0: Mis Widgets, 1: Tienda de Widgets

        [ObservableProperty]
        private string selectedCategory = "Todos";

        [ObservableProperty]
        private string searchQuery = string.Empty;

        [ObservableProperty]
        private int activeCount;

        [ObservableProperty]
        private int installedCount;

        [ObservableProperty]
        private int storeCount;

        public ObservableCollection<string> Categories { get; } = new();
        public ObservableCollection<DesktopWidgetModel> InstalledWidgets { get; } = new();
        public ObservableCollection<DesktopWidgetModel> FilteredInstalledWidgets { get; } = new();
        public ObservableCollection<DesktopWidgetModel> StoreWidgets { get; } = new();
        public ObservableCollection<DesktopWidgetModel> FilteredStoreWidgets { get; } = new();

        private readonly IDesktopCoreClient desktopCore;
        private readonly IUserSettingsClient userSettings;

        public WidgetsViewModel(IDesktopCoreClient desktopCore, IUserSettingsClient userSettings)
        {
            this.desktopCore = desktopCore;
            this.userSettings = userSettings;
            LoadData();
            DesktopWidgetsService.WidgetsChanged += OnWidgetsChanged;
        }

        private void OnWidgetsChanged(object sender, EventArgs e)
        {
            try
            {
                var loaded = DesktopWidgetsService.LoadWidgets();
                if (loaded != null)
                {
                    foreach (var disk in loaded)
                    {
                        var mem = InstalledWidgets.FirstOrDefault(w => w.Id == disk.Id);
                        if (mem != null)
                        {
                            mem.PosX = disk.PosX;
                            mem.PosY = disk.PosY;
                            mem.Scale = disk.Scale;
                            mem.Opacity = disk.Opacity;
                            mem.IsActive = disk.IsActive;
                            mem.AccentColor = disk.AccentColor;
                            mem.VisualTheme = disk.VisualTheme;
                            mem.GlassBlur = disk.GlassBlur;
                            mem.Is24Hour = disk.Is24Hour;
                            mem.ShowSeconds = disk.ShowSeconds;
                            mem.TemperatureUnit = disk.TemperatureUnit;
                            mem.CityName = disk.CityName;
                        }
                    }
                    UpdateCounts();
                }
            }
            catch { }
        }

        public void LoadData()
        {
            var loaded = DesktopWidgetsService.LoadWidgets();
            InstalledWidgets.Clear();
            foreach (var w in loaded)
            {
                InstalledWidgets.Add(w);
            }

            var store = DesktopWidgetsService.GetStoreWidgets();
            StoreWidgets.Clear();
            foreach (var s in store)
            {
                StoreWidgets.Add(s);
            }

            UpdateCounts();
            PopulateCategories();
            ApplyFilter();
        }

        private void UpdateCounts()
        {
            ActiveCount = InstalledWidgets.Count(w => w.IsActive);
            InstalledCount = InstalledWidgets.Count;
            StoreCount = StoreWidgets.Count;
        }

        private void PopulateCategories()
        {
            Categories.Clear();
            Categories.Add("Todos");
            var distinct = InstalledWidgets.Select(w => w.Category)
                .Concat(StoreWidgets.Select(s => s.Category))
                .Distinct()
                .OrderBy(c => c);

            foreach (var cat in distinct)
            {
                Categories.Add(cat);
            }
        }

        [ObservableProperty]
        private bool isMyWidgetsTab = true;

        /// <summary>Style filter: 0 all, then the entries of <see cref="StyleNames"/>.</summary>
        [ObservableProperty]
        private int selectedStyleIndex;

        public static readonly string[] StyleNames = { "Modernos", "Elegantes", "Anime", "Videojuegos", "Terminal" };

        // Widget id (without the "wallpaperly.widget." prefix) -> style; anything not listed is modern.
        private static readonly Dictionary<string, string> styles = new(StringComparer.OrdinalIgnoreCase)
        {
            ["pixelclock"] = "Videojuegos", ["hearts"] = "Videojuegos", ["arcade"] = "Videojuegos",
            ["tategaki"] = "Anime", ["bilingual"] = "Anime", ["aesthmonth"] = "Anime", ["musicmini"] = "Anime",
            ["animesky"] = "Anime", ["sakura"] = "Anime", ["mangapanel"] = "Anime", ["nekoclock"] = "Anime",
            ["pastelday"] = "Elegantes", ["lovelyday"] = "Elegantes", ["pastelclock"] = "Elegantes",
            ["magazine"] = "Elegantes", ["handwrite"] = "Elegantes", ["quote"] = "Elegantes", ["papercard"] = "Elegantes",
            ["serifweek"] = "Elegantes", ["greeting"] = "Elegantes", ["textring"] = "Elegantes", ["timewords"] = "Elegantes",
            ["todayis"] = "Elegantes", ["clock"] = "Elegantes", ["analog"] = "Elegantes", ["calmweather"] = "Elegantes",
            ["spacedday"] = "Elegantes",
            ["riceprofile"] = "Terminal", ["neofetch"] = "Terminal", ["ricegauges"] = "Terminal", ["riceplayer"] = "Terminal",
            ["hyprlock"] = "Terminal", ["ricepower"] = "Terminal", ["monoline"] = "Terminal", ["dotmatrix"] = "Terminal",
            ["x-romanclock"] = "Elegantes", ["x-wordgrid"] = "Elegantes", ["x-tearoff"] = "Elegantes", ["x-intention"] = "Elegantes",
            ["x-wordday"] = "Elegantes", ["x-flipclock"] = "Elegantes",
            ["x-retromon"] = "Terminal", ["x-binaryclock"] = "Terminal", ["x-lcdclock"] = "Terminal", ["x-statusbar"] = "Terminal",
            ["x-nixie"] = "Videojuegos", ["x-neonclock"] = "Videojuegos", ["x-dice"] = "Videojuegos", ["x-cassette"] = "Videojuegos",
        };

        public static string StyleOf(string id)
        {
            var key = (id ?? "").Replace("wallpaperly.widget.", "");
            return styles.TryGetValue(key, out var style) ? style : "Modernos";
        }

        private bool MatchesStyle(string id) => SelectedStyleIndex <= 0 || StyleOf(id) == StyleNames[SelectedStyleIndex - 1];

        partial void OnSelectedStyleIndexChanged(int value) => ApplyFilter();
        partial void OnSearchQueryChanged(string value) => ApplyFilter();
        partial void OnSelectedCategoryChanged(string value) => ApplyFilter();
        partial void OnSelectedTabChanged(int value)
        {
            IsMyWidgetsTab = value == 0;
            ApplyFilter();
        }

        [RelayCommand]
        public void SelectTab(int tabIndex)
        {
            SelectedTab = tabIndex;
        }

        [RelayCommand]
        public void SelectCategory(string category)
        {
            SelectedCategory = category;
        }

        /// <summary>
        /// Desktop setups: one click turns on the widgets of a whole design, placed and themed, turns off the rest and
        /// puts the setup's own wallpaper (our illustrations or the CC photos of the library). Positions are fractions
        /// of the screen (centre x, top y) so they fit any size; widths are the widgets' measured widths.
        /// </summary>
        public static readonly (string Name, string Description, string Wallpaper, (string id, double cx, double y, double width, string theme)[] Items)[] Presets =
        {
            ("Monday", "Día futurista enorme, música con línea de progreso, clima en orbe y papelera, sobre la Vía Láctea.", "wallpaperly-photo-milky-way", new[]
            {
                ("wallpaperly.widget.geoday", 0.47, 0.19, 354.0, "Minimalista / Sencillo"),
                ("wallpaperly.widget.nowplaying", 0.33, 0.43, 300.0, "Minimalista / Sencillo"),
                ("wallpaperly.widget.weatherorb", 0.50, 0.50, 230.0, "Minimalista / Sencillo"),
                ("wallpaperly.widget.recyclebin", 0.92, 0.86, 170.0, "Minimalista / Sencillo"),
            }),
            ("Aesthetic", "El mes en letras de estilo japonés, el día y la hora en palabras y una tarjeta musical, sobre una ciudad pastel.", "wallpaperly-pastel-city", new[]
            {
                ("wallpaperly.widget.aesthmonth", 0.50, 0.12, 603.0, "Minimalista / Sencillo"),
                ("wallpaperly.widget.musiccard", 0.50, 0.38, 308.0, "Minimalista / Sencillo"),
            }),
            ("Mono", "Barras de audio colgando de arriba, saludo futurista, canción mínima y energía en tinta, sobre un dibujo de líneas.", "wallpaperly-line-art", new[]
            {
                ("wallpaperly.widget.topviz", 0.50, 0.0, 1195.0, "Tinta oscura (fondos claros)"),
                ("wallpaperly.widget.geogreet", 0.22, 0.26, 137.0, "Tinta oscura (fondos claros)"),
                ("wallpaperly.widget.musicmini", 0.13, 0.87, 322.0, "Tinta oscura (fondos claros)"),
                ("wallpaperly.widget.powermini", 0.97, 0.76, 15.0, "Tinta oscura (fondos claros)"),
            }),
            ("Tokio", "Escritura japonesa vertical con sello rojo y la canción en letras de estilo japonés, sobre el cerezo nocturno.", "wallpaperly-sakura-night", new[]
            {
                ("wallpaperly.widget.tategaki", 0.88, 0.10, 230.0, "Minimalista / Sencillo"),
                ("wallpaperly.widget.musicmini", 0.80, 0.88, 322.0, "Minimalista / Sencillo"),
            }),
            ("Editorial", "Serif de revista sobre el número del día y la hora escrita en palabras, sobre la duna de Namibia.", "wallpaperly-photo-dune45", new[]
            {
                ("wallpaperly.widget.magazine", 0.72, 0.30, 266.0, "Minimalista / Sencillo"),
                ("wallpaperly.widget.timewords", 0.72, 0.56, 139.0, "Minimalista / Sencillo"),
            }),
        };

        public void ApplyPreset(string name, double screenWidthDip, double screenHeightDip)
        {
            var preset = Presets.FirstOrDefault(p => p.Name == name);
            if (preset.Items == null)
                return;
            foreach (var w in InstalledWidgets)
            {
                var item = preset.Items.FirstOrDefault(i => i.id == w.Id);
                if (item.id == null)
                {
                    w.IsActive = false;
                    continue;
                }
                w.IsActive = true;
                w.Scale = 1.0;
                w.VisualTheme = item.theme;
                w.PosX = (int)Math.Round(Math.Clamp(item.cx * screenWidthDip - item.width / 2, 0, Math.Max(0, screenWidthDip - item.width)));
                w.PosY = (int)Math.Round(item.y * screenHeightDip);
            }
            DesktopWidgetsService.SaveWidgets(InstalledWidgets);
            UpdateCounts();

            var folder = Path.Combine(userSettings.Settings.WallpaperDir, Constants.CommonPartialPaths.WallpaperInstallDir, preset.Wallpaper);
            if (Directory.Exists(folder))
                _ = desktopCore.SetWallpaper(folder, userSettings.Settings.SelectedDisplay?.DeviceId);
        }

        [RelayCommand]
        public void ToggleWidget(DesktopWidgetModel widget)
        {
            if (widget == null) return;
            var onDisk = DesktopWidgetsService.LoadWidgets()?.FirstOrDefault(w => w.Id == widget.Id);
            if (onDisk != null)
            {
                widget.PosX = onDisk.PosX;
                widget.PosY = onDisk.PosY;
                widget.Scale = onDisk.Scale;
                widget.Opacity = onDisk.Opacity;
                widget.AccentColor = onDisk.AccentColor;
                widget.VisualTheme = onDisk.VisualTheme;
                widget.GlassBlur = onDisk.GlassBlur;
                widget.Is24Hour = onDisk.Is24Hour;
                widget.ShowSeconds = onDisk.ShowSeconds;
                widget.TemperatureUnit = onDisk.TemperatureUnit;
                widget.CityName = onDisk.CityName;
            }
            widget.IsActive = !widget.IsActive;
            DesktopWidgetsService.UpdateSingleWidget(widget);
            UpdateCounts();
        }

        [RelayCommand]
        public void InstallWidget(DesktopWidgetModel widget)
        {
            if (widget == null) return;

            widget.IsInstalled = true;
            widget.IsActive = true;

            if (!InstalledWidgets.Any(w => w.Id == widget.Id))
            {
                InstalledWidgets.Add(widget);
            }

            StoreWidgets.Remove(widget);

            DesktopWidgetsService.SaveWidgets(InstalledWidgets);
            UpdateCounts();
            ApplyFilter();
        }

        [RelayCommand]
        public void UninstallWidget(DesktopWidgetModel widget)
        {
            if (widget == null) return;

            widget.IsInstalled = false;
            widget.IsActive = false;

            InstalledWidgets.Remove(widget);
            if (!StoreWidgets.Any(w => w.Id == widget.Id))
            {
                StoreWidgets.Add(widget);
            }

            DesktopWidgetsService.SaveWidgets(InstalledWidgets);
            UpdateCounts();
            ApplyFilter();
        }

        [RelayCommand]
        public void Refresh()
        {
            LoadData();
        }

        public void ApplyFilter()
        {
            FilteredInstalledWidgets.Clear();
            var q = (SearchQuery ?? string.Empty).Trim().ToLowerInvariant();

            foreach (var w in InstalledWidgets)
            {
                bool matchesCategory = SelectedCategory == "Todos" ||
                    string.Equals(w.Category, SelectedCategory, StringComparison.OrdinalIgnoreCase);

                bool matchesSearch = string.IsNullOrEmpty(q) ||
                    w.Name.ToLowerInvariant().Contains(q) ||
                    w.Description.ToLowerInvariant().Contains(q) ||
                    w.Category.ToLowerInvariant().Contains(q);

                if (matchesCategory && matchesSearch && MatchesStyle(w.Id))
                {
                    FilteredInstalledWidgets.Add(w);
                }
            }

            FilteredStoreWidgets.Clear();
            foreach (var s in StoreWidgets)
            {
                bool matchesCategory = SelectedCategory == "Todos" ||
                    string.Equals(s.Category, SelectedCategory, StringComparison.OrdinalIgnoreCase);

                bool matchesSearch = string.IsNullOrEmpty(q) ||
                    s.Name.ToLowerInvariant().Contains(q) ||
                    s.Description.ToLowerInvariant().Contains(q) ||
                    s.Category.ToLowerInvariant().Contains(q);

                if (matchesCategory && matchesSearch && MatchesStyle(s.Id))
                {
                    FilteredStoreWidgets.Add(s);
                }
            }
        }
    }
}
