using Octokit;
using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading.Tasks;

namespace Lively.Common.Helpers
{
    public static class GithubUtil
    {
        /// <summary>
        /// Get latest release from github after given delay.
        /// </summary>
        public static async Task<Release> GetLatestRelease(string userName, string repositoryName, bool includePrerelease = true)
        {
            var client = new GitHubClient(new ProductHeaderValue(repositoryName));
            var releases = await client.Repository.Release.GetAll(userName, repositoryName);
            return releases.First(x => !x.Draft && (includePrerelease || !x.Prerelease));
        }

        public static (string fileName, string url) GetAssetUrl(Release release, string assetName)
        {
            var asset = release.Assets.FirstOrDefault(x => Contains(x.Name, assetName, StringComparison.OrdinalIgnoreCase));
            return (asset?.Name, asset?.BrowserDownloadUrl);
        }

        public static Version GetVersion(Release release)
        {
            return new Version(Regex.Replace(release.TagName, "[A-Za-z ]", ""));
        }

        /// <summary>
        /// The product version the installer was built with (-p:Version, e.g. 1.2.0), which is what the release tags use.
        /// The assembly version is still Lively's and says nothing about Velvet releases.
        /// </summary>
        public static Version AppVersion { get; } = ReadAppVersion();

        private static Version ReadAppVersion()
        {
            var assembly = Assembly.GetEntryAssembly();
            var info = assembly?.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion;
            return Version.TryParse(info?.Split('+')[0], out var version) ? version : assembly?.GetName().Version ?? new Version(0, 0);
        }

        /// <summary>Above 0 when <paramref name="version"/> is newer than this app. 1.2 and 1.2.0.0 count as equal.</summary>
        public static int CompareAssemblyVersion(Version version) => Full(version).CompareTo(Full(AppVersion));

        private static Version Full(Version v) => new(v.Major, v.Minor, Math.Max(v.Build, 0), Math.Max(v.Revision, 0));

        /// <summary>
        /// String Contains method with StringComparison property.
        /// </summary>
        private static bool Contains(String str, String substring,
                                    StringComparison comp)
        {
            if (substring == null)
                throw new ArgumentNullException("substring",
                                             "substring cannot be null.");
            else if (!Enum.IsDefined(typeof(StringComparison), comp))
                throw new ArgumentException("comp is not a member of StringComparison",
                                         "comp");

            return str.IndexOf(substring, comp) >= 0;
        }
    }
}
