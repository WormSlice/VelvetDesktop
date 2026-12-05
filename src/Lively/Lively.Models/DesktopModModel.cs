using CommunityToolkit.Mvvm.ComponentModel;

namespace Lively.Models
{
    public partial class DesktopModModel : ObservableObject
    {
        [ObservableProperty]
        private string id = string.Empty;

        [ObservableProperty]
        private string name = string.Empty;

        [ObservableProperty]
        private string category = "Sistema";

        [ObservableProperty]
        private string description = string.Empty;

        [ObservableProperty]
        private string author = "Quark Cloud Studios";

        [ObservableProperty]
        private string version = "1.0.0";

        [ObservableProperty]
        private string iconGlyph = "\uEA86";

        [ObservableProperty]
        private bool isInstalled = true;

        [ObservableProperty]
        private bool isEnabled = false;

        [ObservableProperty]
        private double rating = 4.8;

        [ObservableProperty]
        private string downloads = "8.5k";

        [ObservableProperty]
        private string compatibility = "Windows 11 / 10";

        [ObservableProperty]
        private string selectedTheme = "Default";

        [ObservableProperty]
        private System.Collections.Generic.List<string> themes = new();

        [ObservableProperty]
        private double opacity = 1.0;

        [ObservableProperty]
        private int cornerRadius = 8;

        [ObservableProperty]
        private bool? isCompactMode = false;

        [ObservableProperty]
        private bool? hideRecommended = true;

        [ObservableProperty]
        private bool? clickThrough = false;

        [ObservableProperty]
        private bool? specialWindows = false;

        [ObservableProperty]
        private int glassBlur = 50;

        [ObservableProperty]
        private string edge = "bottom";

        [ObservableProperty]
        private bool? applyThemeWallpaper = true;

        [ObservableProperty]
        private bool? syncWindowsTheme = true;

        /// <summary>Moves the hidden Windows taskbar to the bottom so windows minimize toward the dock (restarts Explorer).</summary>
        [ObservableProperty]
        private bool? minimizeToDock = false;

        // Velvet Desktop options.
        [ObservableProperty]
        private bool? showTopBar = true;

        /// <summary>Dock icon size in DIP (36-64).</summary>
        [ObservableProperty]
        private double dockIconSize = 48;

        [ObservableProperty]
        private bool? dockMagnify = true;

        /// <summary>Velvet Desktop accent: "Del tema" (the palette's own) or a colour name of the palette.</summary>
        [ObservableProperty]
        private string deskAccent = "Del tema";

        /// <summary>Taskbar mod: "auto" (the Windows taskbar's edge), "bottom", "top", "left" or "right".</summary>
        [ObservableProperty]
        private string taskbarEdge = "auto";

        /// <summary>Taskbar mod: where the apps sit along the bar: "center", "start" or "end".</summary>
        [ObservableProperty]
        private string taskbarAlign = "center";

        /// <summary>Taskbar mod: the clock and system icons at the start of the bar instead of its end.</summary>
        [ObservableProperty]
        private bool? trayAtStart = false;

        /// <summary>Pieces of a customization layer the user turned off (see LayerCatalog, "part:x").</summary>
        [ObservableProperty]
        private System.Collections.Generic.List<string> disabledParts = new();

        [Newtonsoft.Json.JsonIgnore]
        public bool HasThemes => Themes != null && Themes.Count > 0;

        [Newtonsoft.Json.JsonIgnore]
        public bool IsTaskbarMod => Id == "wallpaperly.mod.taskbar.styler";

        [Newtonsoft.Json.JsonIgnore]
        public bool IsStartMenuMod => Id == "wallpaperly.mod.startmenu.styler";

        [Newtonsoft.Json.JsonIgnore]
        public bool IsBordersMod => Id == "wallpaperly.mod.invisible.borders";

        [Newtonsoft.Json.JsonIgnore]
        public bool IsAutohideMod => Id == "wallpaperly.mod.desktop.autohide";

        [Newtonsoft.Json.JsonIgnore]
        public bool IsTahoeMod => Id == "wallpaperly.mod.macos.tahoe";

        /// <summary>Mods with a transparency/blur slider.</summary>
        [Newtonsoft.Json.JsonIgnore]
        public bool HasBlurSlider => IsTaskbarMod || IsTahoeMod;

        [Newtonsoft.Json.JsonIgnore]
        public bool IsDeskMod => Id == "wallpaperly.mod.desktop";

        /// <summary>Settings beyond the theme, shown behind the card's options button.</summary>
        [Newtonsoft.Json.JsonIgnore]
        public bool HasOptions => HasBlurSlider || IsDeskMod || IsStartMenuMod || IsBordersMod || IsAutohideMod;

        /// <summary>A whole interface (customization layer) rather than a mod: listed in its own section.</summary>
        [Newtonsoft.Json.JsonIgnore]
        public bool IsLayer => IsTahoeMod || IsDeskMod || IsSet;

        /// <summary>A color set: a taskbar design, island theme, widgets and a DesktopHut wallpaper, applied together.</summary>
        [Newtonsoft.Json.JsonIgnore]
        public bool IsSet => Id != null && Id.StartsWith("wallpaperly.set.");

        [Newtonsoft.Json.JsonIgnore]
        public string ThemeStatusText => HasThemes ? $"Plantilla: {SelectedTheme}" : "Módulo activo";

        partial void OnSelectedThemeChanged(string value)
        {
            OnPropertyChanged(nameof(ThemeStatusText));
        }
    }
}
