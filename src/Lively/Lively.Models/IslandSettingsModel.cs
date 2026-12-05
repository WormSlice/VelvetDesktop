using CommunityToolkit.Mvvm.ComponentModel;
using Newtonsoft.Json;
using System;
using System.Collections.Generic;
using System.IO;

namespace Lively.Models
{
    /// <summary>Dynamic Island settings (island.json), shared by the app (its own section) and the core.</summary>
    public class IslandSettingsModel
    {
        public bool Enabled { get; set; }

        /// <summary>The pods touch the island and each other (one bar) instead of floating apart.</summary>
        public bool Joined { get; set; }

        /// <summary>The island's colours: negro, grafito, humo, medianoche, aurora, oceano, bosque, atardecer, blanco,
        /// rosa, cancion (tinted by the cover playing) or personalizado (<see cref="Color"/>).</summary>
        public string Theme { get; set; } = "negro";

        /// <summary>The custom theme's colour, #RRGGBB.</summary>
        public string Color { get; set; } = "#7A5CFF";

        /// <summary>Stay on screen over full-screen games and videos (otherwise it steps aside).</summary>
        public bool KeepOnFullscreen { get; set; }

        /// <summary>Liquid Glass theme: how much tint covers the glass, 0 (clear) to 100 (solid).</summary>
        public int GlassOpacity { get; set; } = 40;

        /// <summary>"both" (Windows and the island), "island" (Windows banners silenced by Do Not Disturb, which the
        /// user turns on) or "windows" (the island shows none).</summary>
        public string NotificationsMode { get; set; } = "both";

        /// <summary>The setup questions were answered.</summary>
        public bool SetupDone { get; set; }

        /// <summary>Up to four pods a side; in each side's list the first one sits next to the island.</summary>
        public List<IslandPodModel> Pods { get; set; } = new();
    }

    /// <summary>A small pod beside the island that opens on hover: an app drawer, a song list or a photo.</summary>
    public partial class IslandPodModel : ObservableObject
    {
        public const int MaxApps = 9;

        [ObservableProperty]
        private string id = Guid.NewGuid().ToString("N").Substring(0, 8);

        /// <summary>"left" or "right".</summary>
        [ObservableProperty]
        private string side = "left";

        /// <summary>"apps", "music" or "photo".</summary>
        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(Glyph), nameof(TypeName), nameof(Summary), nameof(DisplayName), nameof(Detail))]
        private string type = "apps";

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(DisplayName))]
        private string title;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(Summary), nameof(Detail))]
        private List<IslandAppModel> apps = new();

        /// <summary>Music pods: the folder with the songs.</summary>
        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(Summary), nameof(Detail))]
        private string folder;

        /// <summary>Photo pods: the picture.</summary>
        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(Summary), nameof(Detail))]
        private string photo;

        [JsonIgnore]
        public string Glyph => Type switch { "whatsapp" => "\uE8BD", "music" => "", "photo" => "", _ => "" };

        [JsonIgnore]
        public string TypeName => Type switch { "whatsapp" => "WhatsApp", "music" => "Lista de canciones", "photo" => "Foto", _ => "Cajón de aplicaciones" };

        [JsonIgnore]
        public string DisplayName => string.IsNullOrWhiteSpace(Title) ? TypeName : Title;

        [JsonIgnore]
        public string Detail => $"{TypeName} · {Summary}";

        [JsonIgnore]
        public string Summary => Type switch
        {
            "whatsapp" => "Tus chats",
            "music" => string.IsNullOrEmpty(Folder) ? "Sin carpeta" : Path.GetFileName(Folder.TrimEnd('\\')),
            "photo" => string.IsNullOrEmpty(Photo) ? "Sin foto" : Path.GetFileName(Photo),
            _ => Apps == null || Apps.Count == 0 ? "Sin apps" : Apps.Count == 1 ? "1 app" : $"{Apps.Count} apps"
        };
    }

    public class IslandAppModel
    {
        /// <summary>A program path, or a shell:AppsFolder id (desktop and Store apps, as the Start menu lists them).</summary>
        public string Id { get; set; }
        public string Name { get; set; }
        /// <summary>Icon file name in the Start menu icon cache, when known.</summary>
        public string Icon { get; set; }
    }
}
