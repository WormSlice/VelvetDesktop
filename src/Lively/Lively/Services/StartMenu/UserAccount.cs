using Microsoft.Win32;
using System;
using System.IO;
using System.Linq;
using System.Security.Principal;
using System.Threading.Tasks;

namespace Lively.Services.StartMenu
{
    /// <summary>
    /// The signed-in account as the Windows Start menu shows it: display name (the Microsoft account name, not the
    /// local user folder name) and account picture.
    /// </summary>
    public static class UserAccount
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();

        /// <summary>Display name, or the user name until it is read (or when Windows has none).</summary>
        public static string Name { get; private set; } = Environment.UserName;

        /// <summary>Account picture for the pages (smcache host), or null when the account has none.</summary>
        public static string Avatar { get; private set; }

        private static Task loading;

        /// <summary>Reads both once, in the background; callers just use the properties.</summary>
        public static Task LoadAsync() => loading ??= Task.Run(async () =>
        {
            try
            {
                var user = (await Windows.System.User.FindAllAsync()).FirstOrDefault();
                if (user != null && await user.GetPropertyAsync(Windows.System.KnownUserProperties.DisplayName) is string name && !string.IsNullOrWhiteSpace(name))
                    Name = name;
            }
            catch (Exception ex)
            {
                Logger.Warn($"Start menu: no account display name: {ex.Message}");
            }

            try
            {
                // Windows keeps the account picture in sizes up to 1080 px; 208 px is plenty for a 32 px circle.
                var sid = WindowsIdentity.GetCurrent().User?.Value;
                using var key = Registry.LocalMachine.OpenSubKey($@"SOFTWARE\Microsoft\Windows\CurrentVersion\AccountPicture\Users\{sid}");
                var source = new[] { "Image208", "Image240", "Image192", "Image96" }.Select(n => key?.GetValue(n) as string).FirstOrDefault(File.Exists);
                if (source != null)
                {
                    Directory.CreateDirectory(StartMenuAppsProvider.CacheDir);
                    File.Copy(source, Path.Combine(StartMenuAppsProvider.CacheDir, "avatar.jpg"), true);
                    Avatar = $"https://smcache.wallpaperly/avatar.jpg?v={File.GetLastWriteTimeUtc(source).Ticks}";
                }
            }
            catch (Exception ex)
            {
                Logger.Warn($"Start menu: no account picture: {ex.Message}");
            }
        });
    }
}
