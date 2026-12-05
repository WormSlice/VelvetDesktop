namespace Lively.Models.Enums
{
    public enum ContentPageType
    {
        library,
        widgets,
        mods,
        gallery,
        appupdate,
        settingsGeneral,
        settingsPerformance,
        settingsWallpaper,
        settingsScreensaver,
        settingsSystem,
        /// <summary>Customization layers: whole interfaces (GlassOS, Velvet Desktop), shown apart from the mods.</summary>
        layers,
        /// <summary>The Dynamic Island and its pods (its own feature, not a mod).</summary>
        island
    }
}
