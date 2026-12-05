using CommunityToolkit.Mvvm.ComponentModel;
using Lively.Common.Helpers;
using Lively.Models;
using System;
using System.Collections.ObjectModel;
using System.Linq;

namespace Lively.UI.Shared.ViewModels
{
    /// <summary>
    /// The "Isla dinámica" section: turns the island on and lays out the pods beside it. Everything is saved to
    /// island.json as it changes; the core follows that file and rebuilds the island.
    /// </summary>
    public partial class IslandViewModel : ObservableObject
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        public const int MaxPodsPerSide = 4;
        private readonly IslandSettingsModel settings;

        /// <summary>In each list the first pod sits next to the island.</summary>
        public ObservableCollection<IslandPodModel> LeftPods { get; } = new();
        public ObservableCollection<IslandPodModel> RightPods { get; } = new();

        [ObservableProperty]
        private bool isEnabled;

        /// <summary>0: pods apart from the island; 1: joined to it as one bar.</summary>
        [ObservableProperty]
        private int layoutIndex;

        /// <summary>See <see cref="IslandSettingsModel.Theme"/>.</summary>
        [ObservableProperty]
        private string theme;

        /// <summary>The custom theme's colour (#RRGGBB).</summary>
        [ObservableProperty]
        private string color;

        /// <summary>0: Windows and the island; 1: only the island; 2: only Windows.</summary>
        [ObservableProperty]
        private int notificationsIndex;

        /// <summary>Stay on screen over full-screen games and videos.</summary>
        [ObservableProperty]
        private bool keepOnFullscreen;

        /// <summary>Liquid Glass theme: tint over the glass, 0-100.</summary>
        [ObservableProperty]
        private double glassOpacity;

        public bool SetupDone
        {
            get => settings.SetupDone;
            set { settings.SetupDone = value; Save(); }
        }

        private static readonly string[] NotificationModes = { "both", "island", "windows" };

        public bool HasWhatsApp => LeftPods.Concat(RightPods).Any(p => p.Type == "whatsapp");

        public bool CanAddLeft => LeftPods.Count < MaxPodsPerSide;
        public bool CanAddRight => RightPods.Count < MaxPodsPerSide;
        public string LeftCount => $"{LeftPods.Count}/{MaxPodsPerSide}";
        public string RightCount => $"{RightPods.Count}/{MaxPodsPerSide}";

        /// <summary>Raised after any change, so the page can redraw its preview.</summary>
        public event EventHandler Changed;

        public IslandViewModel()
        {
            settings = IslandSettingsStore.Load();
            isEnabled = settings.Enabled;
            layoutIndex = settings.Joined ? 1 : 0;
            theme = string.IsNullOrEmpty(settings.Theme) ? "negro" : settings.Theme;
            color = string.IsNullOrEmpty(settings.Color) ? "#7A5CFF" : settings.Color;
            notificationsIndex = Math.Max(0, Array.IndexOf(NotificationModes, settings.NotificationsMode));
            keepOnFullscreen = settings.KeepOnFullscreen;
            glassOpacity = Math.Clamp(settings.GlassOpacity, 0, 100);
            foreach (var p in settings.Pods)
            {
                var list = p.Side == "right" ? RightPods : LeftPods;
                if (list.Count < MaxPodsPerSide)
                    list.Add(p);
            }
            LeftPods.CollectionChanged += (s, e) => OnPodsChanged();
            RightPods.CollectionChanged += (s, e) => OnPodsChanged();
        }

        partial void OnIsEnabledChanged(bool value) => Save();

        partial void OnLayoutIndexChanged(int value) => Save();

        partial void OnThemeChanged(string value) => Save();

        partial void OnColorChanged(string value) => Save();

        partial void OnNotificationsIndexChanged(int value) => Save();

        partial void OnKeepOnFullscreenChanged(bool value) => Save();

        partial void OnGlassOpacityChanged(double value) => Save();

        public bool AddPod(IslandPodModel pod)
        {
            var list = pod.Side == "right" ? RightPods : LeftPods;
            if (list.Count >= MaxPodsPerSide)
                return false;
            list.Add(pod);
            return true;
        }

        public void RemovePod(IslandPodModel pod)
        {
            if (!LeftPods.Remove(pod))
                RightPods.Remove(pod);
        }

        /// <summary>One place toward the island (-1) or away from it (+1).</summary>
        public void MovePod(IslandPodModel pod, int delta)
        {
            var list = pod.Side == "right" ? RightPods : LeftPods;
            int i = list.IndexOf(pod), j = i + delta;
            if (i >= 0 && j >= 0 && j < list.Count)
                list.Move(i, j);
        }

        /// <summary>To the other side of the island (last there), if it has room.</summary>
        public bool SwitchSide(IslandPodModel pod)
        {
            var (from, to) = pod.Side == "right" ? (RightPods, LeftPods) : (LeftPods, RightPods);
            if (to.Count >= MaxPodsPerSide || !from.Contains(pod))
                return false;
            from.Remove(pod);
            pod.Side = pod.Side == "right" ? "left" : "right";
            to.Add(pod);
            return true;
        }

        private void OnPodsChanged()
        {
            OnPropertyChanged(nameof(CanAddLeft));
            OnPropertyChanged(nameof(CanAddRight));
            OnPropertyChanged(nameof(LeftCount));
            OnPropertyChanged(nameof(RightCount));
            OnPropertyChanged(nameof(HasWhatsApp));
            Save();
        }

        /// <summary>Writes island.json (also called after a pod is edited in place).</summary>
        public void Save()
        {
            settings.Enabled = IsEnabled;
            settings.Joined = LayoutIndex == 1;
            settings.Theme = Theme;
            settings.Color = Color;
            settings.NotificationsMode = NotificationModes[Math.Clamp(NotificationsIndex, 0, NotificationModes.Length - 1)];
            settings.KeepOnFullscreen = KeepOnFullscreen;
            settings.GlassOpacity = (int)Math.Round(Math.Clamp(GlassOpacity, 0, 100));
            settings.Pods = LeftPods.Concat(RightPods).ToList();
            try
            {
                IslandSettingsStore.Save(settings);
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Island: could not save the settings");
            }
            Changed?.Invoke(this, EventArgs.Empty);
        }
    }
}
