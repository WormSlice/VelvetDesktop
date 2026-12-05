using Lively.Common;
using Lively.Common.Helpers;
using Lively.Common.Services;
using Lively.Models;
using Newtonsoft.Json;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace Lively.UI.Shared
{
    /// <summary>
    /// Turns color sets on and off. Turning one on keeps what it replaces (the taskbar mod's settings, the island
    /// theme and the widgets) in layer_snapshot.json; turning it off puts that back.
    /// </summary>
    public static class LayerSets
    {
        public const string TaskbarModId = "wallpaperly.mod.taskbar.styler";
        private static readonly string SnapshotPath = Path.Combine(Constants.CommonPaths.AppDataDir, "layer_snapshot.json");

        private sealed class Snapshot
        {
            public string IslandTheme { get; set; }
            public bool TaskbarOn { get; set; }
            public string TaskbarTheme { get; set; }
            public string TaskbarEdge { get; set; }
            public string TaskbarAlign { get; set; }
            public bool? TrayAtStart { get; set; }
            public List<DesktopWidgetModel> Widgets { get; set; }
        }

        public static bool PartOn(DesktopModModel layer, string part) => layer.DisabledParts?.Contains(part) != true;

        /// <summary>Turns <paramref name="set"/> on (any other layer off). Widgets are placed in DIP of the primary screen.</summary>
        public static void Activate(DesktopModModel set, IList<DesktopModModel> mods, double screenWidthDip, double screenHeightDip)
        {
            var recipe = LayerCatalog.For(set.Id)?.Recipe;
            if (recipe == null)
                return;
            var taskbar = mods.FirstOrDefault(m => m.Id == TaskbarModId);
            // Only the state from before any set: switching set to set must not snapshot the previous set.
            if (!File.Exists(SnapshotPath))
            {
                var snap = new Snapshot
                {
                    IslandTheme = IslandSettingsStore.Load().Theme,
                    TaskbarOn = taskbar?.IsEnabled == true,
                    TaskbarTheme = taskbar?.SelectedTheme,
                    TaskbarEdge = taskbar?.TaskbarEdge,
                    TaskbarAlign = taskbar?.TaskbarAlign,
                    TrayAtStart = taskbar?.TrayAtStart,
                    Widgets = DesktopWidgetsService.LoadWidgets(),
                };
                File.WriteAllText(SnapshotPath, JsonConvert.SerializeObject(snap));
            }

            foreach (var m in mods.Where(m => m.IsLayer))
                m.IsEnabled = m == set;
            if (taskbar != null && PartOn(set, "part:taskbar"))
            {
                taskbar.IsEnabled = true;
                taskbar.SelectedTheme = recipe.TaskbarTheme;
                taskbar.TaskbarEdge = recipe.Edge;
                taskbar.TaskbarAlign = recipe.Align;
                taskbar.TrayAtStart = recipe.TrayAtStart;
            }
            DesktopWidgetsService.SaveMods(mods);

            if (PartOn(set, "part:island"))
            {
                var island = IslandSettingsStore.Load();
                island.Theme = recipe.IslandTheme;
                IslandSettingsStore.Save(island);
            }

            if (PartOn(set, "part:widgets"))
            {
                var widgets = DesktopWidgetsService.LoadWidgets();
                foreach (var w in widgets)
                {
                    var item = recipe.Widgets.FirstOrDefault(i => i.id == w.Id);
                    if (item.id == null)
                    {
                        w.IsActive = false;
                        continue;
                    }
                    w.IsActive = true;
                    w.Scale = 1.0;
                    w.Rotation = 0;
                    w.VisualTheme = item.theme;
                    w.PosX = (int)Math.Round(Math.Clamp(item.cx * screenWidthDip - item.width / 2, 0, Math.Max(0, screenWidthDip - item.width)));
                    w.PosY = (int)Math.Round(item.y * screenHeightDip);
                }
                DesktopWidgetsService.SaveWidgets(widgets);
            }
        }

        /// <summary>Turns <paramref name="set"/> off and puts back what it replaced.</summary>
        public static void Deactivate(DesktopModModel set, IList<DesktopModModel> mods)
        {
            set.IsEnabled = false;
            Snapshot snap = null;
            try
            {
                if (File.Exists(SnapshotPath))
                    snap = JsonConvert.DeserializeObject<Snapshot>(File.ReadAllText(SnapshotPath));
            }
            catch { /* a broken snapshot: leave the current state */ }

            var taskbar = mods.FirstOrDefault(m => m.Id == TaskbarModId);
            if (snap != null && taskbar != null)
            {
                taskbar.IsEnabled = snap.TaskbarOn;
                taskbar.SelectedTheme = snap.TaskbarTheme ?? taskbar.SelectedTheme;
                taskbar.TaskbarEdge = snap.TaskbarEdge ?? "auto";
                taskbar.TaskbarAlign = snap.TaskbarAlign ?? "center";
                taskbar.TrayAtStart = snap.TrayAtStart;
            }
            DesktopWidgetsService.SaveMods(mods);

            if (snap != null)
            {
                if (snap.IslandTheme != null)
                {
                    var island = IslandSettingsStore.Load();
                    island.Theme = snap.IslandTheme;
                    IslandSettingsStore.Save(island);
                }
                if (snap.Widgets != null)
                    DesktopWidgetsService.SaveWidgets(snap.Widgets);
            }
            try { File.Delete(SnapshotPath); } catch { }
        }

        /// <summary>A set is on and another layer is being turned on: undo the set first.</summary>
        public static void DeactivateAny(IList<DesktopModModel> mods)
        {
            foreach (var set in mods.Where(m => m.IsSet && m.IsEnabled).ToList())
                Deactivate(set, mods);
        }
    }
}
