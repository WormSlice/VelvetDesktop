using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Lively.Common.Services;
using Lively.Models;
using System;
using System.Collections.ObjectModel;
using System.Linq;

namespace Lively.UI.Shared.ViewModels
{
    public partial class ModsViewModel : ObservableObject
    {
        [ObservableProperty]
        private int selectedTab = 0; // 0: Mis Mods, 1: Tienda de Mods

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
        public ObservableCollection<DesktopModModel> InstalledMods { get; } = new();
        public ObservableCollection<DesktopModModel> FilteredInstalledMods { get; } = new();
        public ObservableCollection<DesktopModModel> StoreMods { get; } = new();
        public ObservableCollection<DesktopModModel> FilteredStoreMods { get; } = new();

        public ModsViewModel()
        {
            LoadData();
        }

        public void LoadData()
        {
            var loaded = DesktopWidgetsService.LoadMods();
            InstalledMods.Clear();
            foreach (var m in loaded)
            {
                InstalledMods.Add(m);
            }

            var store = DesktopWidgetsService.GetStoreMods();
            StoreMods.Clear();
            foreach (var s in store)
            {
                StoreMods.Add(s);
            }

            UpdateCounts();
            PopulateCategories();
            ApplyFilter();
        }

        /// <summary>The page lists the customization layers (GlassOS, Velvet Desktop) instead of the mods.</summary>
        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(IsModsSection))]
        private bool showLayers;

        public bool IsModsSection => !ShowLayers;

        partial void OnShowLayersChanged(bool value)
        {
            UpdateCounts();
            PopulateCategories();
            ApplyFilter();
        }

        private bool InSection(DesktopModModel m) => m.IsLayer == ShowLayers;

        private void UpdateCounts()
        {
            ActiveCount = InstalledMods.Count(m => InSection(m) && m.IsEnabled);
            InstalledCount = InstalledMods.Count(InSection);
            StoreCount = StoreMods.Count;
        }

        private void PopulateCategories()
        {
            // Clearing the list nulls the ComboBox selection (TwoWay), so restore it afterwards.
            var previous = SelectedCategory;
            Categories.Clear();
            Categories.Add("Todos");
            var distinct = InstalledMods.Where(InSection).Select(m => m.Category)
                .Concat(StoreMods.Select(s => s.Category))
                .Where(c => !string.IsNullOrWhiteSpace(c))
                .Distinct()
                .OrderBy(c => c);

            foreach (var cat in distinct)
            {
                Categories.Add(cat);
            }

            SelectedCategory = previous != null && Categories.Contains(previous) ? previous : "Todos";
        }

        [ObservableProperty]
        private bool isMyModsTab = true;

        partial void OnSearchQueryChanged(string value) => ApplyFilter();
        partial void OnSelectedCategoryChanged(string value) => ApplyFilter();
        partial void OnSelectedTabChanged(int value)
        {
            IsMyModsTab = value == 0;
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

        [RelayCommand]
        public void ToggleMod(DesktopModModel mod) => ToggleMod(mod, 1920, 1080);

        /// <summary>Turns a mod or layer on / off. Layers exclude each other; a color set applies its recipe.</summary>
        public void ToggleMod(DesktopModModel mod, double screenWidthDip, double screenHeightDip)
        {
            if (mod == null) return;
            if (mod.IsSet)
            {
                if (mod.IsEnabled)
                    LayerSets.Deactivate(mod, InstalledMods);
                else
                    LayerSets.Activate(mod, InstalledMods, screenWidthDip, screenHeightDip);
                UpdateCounts();
                return;
            }
            if (!mod.IsEnabled && mod.IsLayer)
            {
                // One layer at a time: a set puts back what it replaced before the new layer comes in.
                LayerSets.DeactivateAny(InstalledMods);
                foreach (var other in InstalledMods.Where(m => m.IsLayer && m != mod))
                    other.IsEnabled = false;
            }
            mod.IsEnabled = !mod.IsEnabled;
            DesktopWidgetsService.SaveMods(InstalledMods);
            UpdateCounts();
        }

        [RelayCommand]
        public void InstallMod(DesktopModModel mod)
        {
            if (mod == null) return;

            mod.IsInstalled = true;
            mod.IsEnabled = true;

            if (!InstalledMods.Any(m => m.Id == mod.Id))
            {
                InstalledMods.Add(mod);
            }

            StoreMods.Remove(mod);

            DesktopWidgetsService.SaveMods(InstalledMods);
            UpdateCounts();
            ApplyFilter();
        }

        [RelayCommand]
        public void UninstallMod(DesktopModModel mod)
        {
            if (mod == null) return;

            mod.IsInstalled = false;
            mod.IsEnabled = false;

            InstalledMods.Remove(mod);
            if (!StoreMods.Any(m => m.Id == mod.Id))
            {
                StoreMods.Add(mod);
            }

            DesktopWidgetsService.SaveMods(InstalledMods);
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
            var q = (SearchQuery ?? string.Empty).Trim();
            var category = string.IsNullOrEmpty(SelectedCategory) ? "Todos" : SelectedCategory;

            bool Matches(DesktopModModel m)
            {
                bool matchesCategory = category == "Todos" ||
                    string.Equals(m.Category, category, StringComparison.OrdinalIgnoreCase);

                bool matchesSearch = string.IsNullOrEmpty(q) ||
                    (m.Name?.Contains(q, StringComparison.OrdinalIgnoreCase) ?? false) ||
                    (m.Description?.Contains(q, StringComparison.OrdinalIgnoreCase) ?? false) ||
                    (m.Category?.Contains(q, StringComparison.OrdinalIgnoreCase) ?? false);

                return matchesCategory && matchesSearch;
            }

            FilteredInstalledMods.Clear();
            foreach (var m in InstalledMods.Where(m => InSection(m) && Matches(m)))
            {
                FilteredInstalledMods.Add(m);
            }

            FilteredStoreMods.Clear();
            foreach (var s in StoreMods.Where(Matches))
            {
                FilteredStoreMods.Add(s);
            }
        }
    }
}
