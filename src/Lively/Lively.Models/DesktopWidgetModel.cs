using CommunityToolkit.Mvvm.ComponentModel;
using Newtonsoft.Json;

namespace Lively.Models
{
    public partial class DesktopWidgetModel : ObservableObject
    {
        [ObservableProperty]
        private string id = string.Empty;

        [ObservableProperty]
        private string name = string.Empty;

        [ObservableProperty]
        private string category = "General";

        [ObservableProperty]
        private string description = string.Empty;

        [ObservableProperty]
        private string author = "Velvet Desktop";

        [ObservableProperty]
        private string version = "1.0.0";

        [ObservableProperty]
        private string iconGlyph = "\uE819";

        [ObservableProperty]
        private bool isInstalled = true;

        [ObservableProperty]
        private bool isActive = false;

        [JsonIgnore]
        public string ActionButtonText => IsActive ? "En el Escritorio" : "Agregar";

        [JsonIgnore]
        public string ActionButtonIcon => IsActive ? "\uE73E" : "\uE710";

        partial void OnIsActiveChanged(bool value)
        {
            OnPropertyChanged(nameof(ActionButtonText));
            OnPropertyChanged(nameof(ActionButtonIcon));
        }

        [ObservableProperty]
        private double rating = 4.9;

        [ObservableProperty]
        private string downloads = "12.4k";

        [ObservableProperty]
        private string accentColor = "#38BDF8";

        [ObservableProperty]
        private double scale = 1.0;

        [ObservableProperty]
        private double opacity = 1.0;

        /// <summary>Degrees (-180..180), around the widget's centre.</summary>
        [ObservableProperty]
        private double rotation = 0;

        /// <summary>Audio bars: length in pixels (0 = the default 1200).</summary>
        [ObservableProperty]
        private int vizLength = 0;

        [ObservableProperty]
        private int posX = 50;

        [ObservableProperty]
        private int posY = 50;

        [ObservableProperty]
        private bool isLocked = false;

        [ObservableProperty]
        private string language = "es"; // "es" or "en"

        [ObservableProperty]
        private bool is24Hour = true; // true: 24h, false: 12h AM/PM

        [ObservableProperty]
        private bool showSeconds = false;

        [ObservableProperty]
        private string temperatureUnit = "C"; // "C" or "F"

        [ObservableProperty]
        private string cityName = "Local";

        [ObservableProperty]
        private string folderTitle = "Aplicaciones";

        [ObservableProperty]
        private string folderStyle = "Minimalista / Sencillo";

        [ObservableProperty]
        private string visualTheme = "Minimalista / Sencillo";

        [ObservableProperty]
        private int glassBlur = 50;

        [ObservableProperty]
        private System.Collections.Generic.List<DesktopFolderAppItem> folderApps = new();

        [JsonIgnore]
        public bool IsFolderWidget => Id != null && (Id.Contains("appfolder") || Id.Contains("folder"));
    }

    public class DesktopFolderAppItem
    {
        public string Name { get; set; } = string.Empty;
        public string ExePath { get; set; } = string.Empty;
        public string IconPath { get; set; } = string.Empty;
        public string IconBase64 { get; set; } = string.Empty;
        public string AccentColor { get; set; } = "#38BDF8";
        public string Glyph { get; set; } = "\uE71D";
    }
}
