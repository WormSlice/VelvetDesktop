using Lively.Common.Helpers;
using Lively.Models.Services;
using System;
using System.Diagnostics;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using Timer = System.Timers.Timer;

namespace Lively.Common.Services
{
    public sealed class GithubUpdaterService : IAppUpdaterService
    {
        //in milliseconds
        private readonly int fetchDelayError = 30 * 60 * 1000; //30min
        private readonly int fetchDelayRepeat = 12 * 60 * 60 * 1000; //12hr
        private readonly Timer retryTimer = new Timer();
        private static Architecture ProcessArch => RuntimeInformation.ProcessArchitecture;

        //public
        public AppUpdateStatus Status { get; private set; } = AppUpdateStatus.notchecked;
        public DateTime LastCheckTime { get; private set; } = DateTime.MinValue;
        public Version LastCheckVersion { get; private set; } = new Version(0, 0, 0, 0);
        public string LastCheckChangelog { get; private set; }
        public Uri LastCheckUri { get; private set; }
        public string LastCheckFileName { get; private set; }

        public event EventHandler<AppUpdaterEventArgs> UpdateChecked;

        public GithubUpdaterService()
        {
            retryTimer.Elapsed += RetryTimer_Elapsed;
            //giving the retry delay is not reliable since it will reset if system sleeps/suspends.
            retryTimer.Interval = 5 * 60 * 1000;

            Debug.WriteLine("App Update checking is disabled in DEBUG mode.");
        }

        /// <summary>
        /// Check for updates periodically.
        /// </summary>
        public void Start()
        {
            retryTimer.Start();
        }

        /// <summary>
        /// Stops periodic updates check.
        /// </summary>
        public void Stop()
        {
            if (retryTimer.Enabled)
            {
                retryTimer.Stop();
            }
        }

        private void RetryTimer_Elapsed(object sender, System.Timers.ElapsedEventArgs e)
        {
            if ((DateTime.Now - LastCheckTime).TotalMilliseconds > (Status != AppUpdateStatus.error ? fetchDelayRepeat : fetchDelayError))
            {
                _ = CheckUpdate(0);
            }
        }

        public async Task<AppUpdateStatus> CheckUpdate(int fetchDelay)
        {
            // msix already has built-in updater Or skip on debugging.
            if (PackageUtil.IsRunningAsPackaged || BuildInfoUtil.IsDebugBuild())
                return AppUpdateStatus.notchecked;

            try
            {
                await Task.Delay(fetchDelay);
                var (SetupUri, SetupFileName, SetupVersion) = await GetLatestRelease(Constants.ApplicationType.IsTestBuild);
                int verCompare = GithubUtil.CompareAssemblyVersion(SetupVersion);
                if (verCompare > 0)
                {
                    //update available.
                    Status = AppUpdateStatus.available;
                }
                else
                {
                    // Same version, or a build newer than the last release.
                    Status = AppUpdateStatus.uptodate;
                }
                LastCheckUri = SetupUri;
                LastCheckVersion = SetupVersion;
                LastCheckFileName = SetupFileName;
            }
            catch (Exception e)
            {
                Debug.WriteLine("Update fetch error:" + e.ToString());
                Status = AppUpdateStatus.error;
            }
            LastCheckTime = DateTime.Now;

            UpdateChecked?.Invoke(this,
                new AppUpdaterEventArgs(Status,
                    LastCheckVersion,
                    LastCheckTime,
                    LastCheckUri,
                    LastCheckFileName));
            return Status;
        }

        public async Task<(Uri Url, string FileName, Version AppVersion)> GetLatestRelease(bool isBeta)
        {
            // Velvet Desktop releases: tag vX.Y.Z with VelvetDesktop_Setup_X.Y.Z_x64.exe attached (tools\build-installer.ps1).
            // The beta channel also takes pre-releases.
            var gitRelease = await GithubUtil.GetLatestRelease("WormSlice", "VelvetDesktop", includePrerelease: isBeta);
            Version version = GithubUtil.GetVersion(gitRelease);
            var arch = GetArchSetupString(ProcessArch);
            var asset = gitRelease.Assets.FirstOrDefault(x =>
                x.Name.StartsWith("VelvetDesktop_Setup_", StringComparison.OrdinalIgnoreCase) &&
                x.Name.EndsWith($"_{arch}.exe", StringComparison.OrdinalIgnoreCase));

            return (asset is null ? null : new Uri(asset.BrowserDownloadUrl), asset?.Name, version);
        }

        private static string GetArchSetupString(Architecture arch)
        {
            return arch switch
            {
                Architecture.X86 => "x86",
                Architecture.X64 => "x64",
                Architecture.Arm64 => "arm64",
                _ => throw new NotImplementedException(),
            };
        }
    }
}
