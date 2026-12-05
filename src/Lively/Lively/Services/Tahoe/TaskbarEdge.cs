using Microsoft.Win32;
using System;
using System.Diagnostics;
using System.Linq;
using System.Threading;

namespace Lively.Services.Tahoe
{
    /// <summary>
    /// Windows animates minimize/restore toward the taskbar button. The dock hides the taskbar but it still sits on
    /// its edge, so windows fly toward it. Moving the (hidden) taskbar to the bottom makes them fly toward the dock.
    /// The edge lives in StuckRects3 and Explorer only reads it at startup, so changing it restarts Explorer.
    /// </summary>
    internal static class TaskbarEdge
    {
        private static readonly NLog.Logger Logger = NLog.LogManager.GetCurrentClassLogger();
        private const string StuckRectsKey = @"Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3";
        private const int EdgeIndex = 12;
        public const int Bottom = 3;

        /// <summary>0 left, 1 top, 2 right, 3 bottom; null when unknown.</summary>
        public static int? Get()
        {
            try
            {
                using var key = Registry.CurrentUser.OpenSubKey(StuckRectsKey);
                return key?.GetValue("Settings") is byte[] data && data.Length > EdgeIndex ? data[EdgeIndex] : null;
            }
            catch
            {
                return null;
            }
        }

        /// <summary>Moves the taskbar to <paramref name="edge"/>, restarting Explorer. Returns false if nothing changed.</summary>
        public static bool MoveTo(int edge)
        {
            if (Get() is not int current || current == edge)
                return false;
            try
            {
                // Explorer writes StuckRects3 back when it exits normally: end it first, then write, then start it.
                foreach (var p in Process.GetProcessesByName("explorer"))
                {
                    try { p.Kill(); p.WaitForExit(3000); } catch { }
                    p.Dispose();
                }

                using (var key = Registry.CurrentUser.OpenSubKey(StuckRectsKey, true))
                {
                    var data = (byte[])key.GetValue("Settings");
                    data[EdgeIndex] = (byte)edge;
                    key.SetValue("Settings", data, RegistryValueKind.Binary);
                }

                // Winlogon usually restarts the shell by itself; start it if it has not come back.
                for (int i = 0; i < 30 && !Process.GetProcessesByName("explorer").Any(); i++)
                    Thread.Sleep(100);
                if (!Process.GetProcessesByName("explorer").Any())
                    Process.Start(new ProcessStartInfo("explorer.exe") { UseShellExecute = true });

                Logger.Info($"Taskbar moved from edge {current} to {edge} (Explorer restarted).");
                return true;
            }
            catch (Exception ex)
            {
                Logger.Error(ex, "Failed to move the taskbar edge");
                if (!Process.GetProcessesByName("explorer").Any())
                    Process.Start(new ProcessStartInfo("explorer.exe") { UseShellExecute = true });
                return false;
            }
        }
    }
}
