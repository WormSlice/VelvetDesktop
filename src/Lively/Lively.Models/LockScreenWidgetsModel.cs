using Newtonsoft.Json;
using System;

namespace Lively.Models
{
    public enum RainmeterPreset
    {
        Custom = 0,
        Mond = 1,
        Illustro = 2,
        CyberDeck = 3,
        Elegance = 4,
        Glassmorphism = 5
    }

    public enum WallpaperBlendMode
    {
        Normal = 0,
        AcrylicBlur = 1,
        Dim = 2,
        Vignette = 3
    }

    public enum ClockWidgetStyle
    {
        Mond = 0,
        Illustro = 1,
        CyberDeck = 2,
        Elegance = 3,
        Minimal = 4
    }

    public enum WidgetPosition
    {
        TopLeft = 0,
        TopCenter = 1,
        TopRight = 2,
        Center = 3,
        BottomLeft = 4,
        BottomCenter = 5,
        BottomRight = 6
    }

    public class LockScreenWidgetsModel
    {
        public RainmeterPreset Preset { get; set; } = RainmeterPreset.Mond;
        public string AccentColorHex { get; set; } = "#38BDF8"; // Sky-400
        public double OverallScale { get; set; } = 1.0;
        public WallpaperBlendMode BlendMode { get; set; } = WallpaperBlendMode.Normal;

        // Clock & Date Widget (Rainmeter Mond / Minimal style)
        public bool ClockEnabled { get; set; } = true;
        public string ClockStyle { get; set; } = "Mond"; // "Mond", "Minimal", "Illustro", "Cyber", "Elegance"
        public WidgetPosition ClockPosition { get; set; } = WidgetPosition.Center;
        public bool ClockIs24Hour { get; set; } = true;
        public bool ClockShowSeconds { get; set; } = false;
        public bool ClockShowDate { get; set; } = true;

        // System Monitor Widget (Rainmeter Illustro style)
        public bool HardwareEnabled { get; set; } = false;
        public string HardwareStyle { get; set; } = "Bars"; // "Bars", "Compact", "Terminal"
        public WidgetPosition HardwarePosition { get; set; } = WidgetPosition.TopRight;
        public bool HardwareShowCpu { get; set; } = true;
        public bool HardwareShowRam { get; set; } = true;
        public bool HardwareShowDisk { get; set; } = true;
        [JsonIgnore]
        public bool HardwareShowSsd { get => HardwareShowDisk; set => HardwareShowDisk = value; }

        // Weather Widget
        public bool WeatherEnabled { get; set; } = true;
        public string WeatherCity { get; set; } = "Local";
        public string WeatherTemp { get; set; } = "22°C";
        [JsonIgnore]
        public string WeatherTemperature { get => WeatherTemp; set => WeatherTemp = value; }
        public string WeatherCondition { get; set; } = "Despejado";
        public WidgetPosition WeatherPosition { get; set; } = WidgetPosition.BottomLeft;

        // Custom Quote / Motivational Note Widget
        public bool QuoteEnabled { get; set; } = false;
        public string QuoteText { get; set; } = "La simplicidad es la clave de la verdadera elegancia.";
        public string QuoteAuthor { get; set; } = "Coco Chanel";
        public WidgetPosition QuotePosition { get; set; } = WidgetPosition.BottomCenter;

        public static LockScreenWidgetsModel CreateDefault(RainmeterPreset preset) => CreatePreset(preset);

        public static LockScreenWidgetsModel CreatePreset(RainmeterPreset preset)
        {
            var model = new LockScreenWidgetsModel { Preset = preset };
            switch (preset)
            {
                case RainmeterPreset.Mond:
                    model.AccentColorHex = "#38BDF8";
                    model.ClockEnabled = true;
                    model.ClockStyle = "Mond";
                    model.ClockPosition = WidgetPosition.Center;
                    model.ClockShowDate = true;
                    model.HardwareEnabled = false;
                    model.WeatherEnabled = true;
                    model.WeatherPosition = WidgetPosition.BottomLeft;
                    model.QuoteEnabled = false;
                    break;

                case RainmeterPreset.Illustro:
                    model.AccentColorHex = "#0EA5E9";
                    model.ClockEnabled = true;
                    model.ClockStyle = "Illustro";
                    model.ClockPosition = WidgetPosition.TopLeft;
                    model.ClockShowDate = true;
                    model.HardwareEnabled = true;
                    model.HardwareStyle = "Bars";
                    model.HardwarePosition = WidgetPosition.TopRight;
                    model.WeatherEnabled = true;
                    model.WeatherPosition = WidgetPosition.BottomLeft;
                    model.QuoteEnabled = false;
                    break;

                case RainmeterPreset.CyberDeck:
                    model.AccentColorHex = "#06B6D4"; // Cyan neon
                    model.ClockEnabled = true;
                    model.ClockStyle = "Cyber";
                    model.ClockPosition = WidgetPosition.TopCenter;
                    model.HardwareEnabled = true;
                    model.HardwareStyle = "Bars";
                    model.HardwarePosition = WidgetPosition.TopRight;
                    model.WeatherEnabled = true;
                    model.WeatherPosition = WidgetPosition.BottomRight;
                    model.QuoteEnabled = true;
                    model.QuoteText = "// SYSTEM HUD v2.4 // ALL SENSORS ACTIVE";
                    model.QuoteAuthor = "CYBERDECK";
                    model.QuotePosition = WidgetPosition.BottomLeft;
                    break;

                case RainmeterPreset.Elegance:
                    model.AccentColorHex = "#F8FAFC"; // Editorial crisp white
                    model.ClockEnabled = true;
                    model.ClockStyle = "Elegance";
                    model.ClockPosition = WidgetPosition.TopCenter;
                    model.ClockShowDate = true;
                    model.HardwareEnabled = false;
                    model.WeatherEnabled = false;
                    model.QuoteEnabled = true;
                    model.QuoteText = "La sencillez es la máxima sofisticación.";
                    model.QuoteAuthor = "Leonardo da Vinci";
                    model.QuotePosition = WidgetPosition.BottomCenter;
                    break;

                case RainmeterPreset.Glassmorphism:
                    model.AccentColorHex = "#818CF8"; // Indigo accent
                    model.ClockEnabled = true;
                    model.ClockStyle = "Mond";
                    model.ClockPosition = WidgetPosition.Center;
                    model.HardwareEnabled = true;
                    model.HardwareStyle = "Bars";
                    model.HardwarePosition = WidgetPosition.BottomRight;
                    model.WeatherEnabled = true;
                    model.WeatherPosition = WidgetPosition.BottomLeft;
                    model.QuoteEnabled = false;
                    break;
            }
            return model;
        }

        public static LockScreenWidgetsModel FromJson(string json)
        {
            if (string.IsNullOrWhiteSpace(json))
                return CreatePreset(RainmeterPreset.Mond);

            try
            {
                return JsonConvert.DeserializeObject<LockScreenWidgetsModel>(json) ?? CreatePreset(RainmeterPreset.Mond);
            }
            catch
            {
                return CreatePreset(RainmeterPreset.Mond);
            }
        }

        public string ToJson()
        {
            return JsonConvert.SerializeObject(this, Formatting.Indented);
        }
    }
}
