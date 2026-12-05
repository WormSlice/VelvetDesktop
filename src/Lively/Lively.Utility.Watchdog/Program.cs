using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading.Tasks;

namespace Lively.Utility.Watchdog
{
    /// <summary>
    /// Kills external application type wallpapers in the event lively main pgm is killed by taskmanager/other programs.
    /// <br>Commands:</br> 
    /// <br>ADD/RMV {pid} - Add/remove program from watchlist.</br>
    /// <br>CLR - Clear watchlist.</br>
    /// </summary>
    public class Program
    {
        private static readonly List<int> activePrograms = new List<int>();

        static void Main(string[] args)
        {
            int parentProcessId;
            Process parentProcess;

            if (args.Length == 1)
            {
                try
                {
                    parentProcessId = Convert.ToInt32(args[0], 10);
                }
                catch
                {
                    //ERROR: converting toint
                    return;
                }
            }
            else
            {
                //"Incorrent no of arguments."
                return;
            }

            try
            {
                parentProcess = Process.GetProcessById(parentProcessId);
            }
            catch
            {
                //getting processname failure!
                return;
            }

            StdInListener();
            parentProcess.WaitForExit();

            foreach (var item in activePrograms)
            {
                try
                {
                    Process.GetProcessById(item).Kill();
                }
                catch { }
            }

            foreach (var item in Process.GetProcessesByName("Lively.UI.WinUI"))
            {
                try
                {
                    item.Kill();
                }
                catch { }
            }

            //force refresh desktop.
            _ = SystemParametersInfo(SPI_SETDESKWALLPAPER, 0, null, SPIF_UPDATEINIFILE);

            RestoreTaskbarIfHidden();
        }

        /// <summary>
        /// The dock mod hides the Windows taskbar and writes dock_restore.json while it does. If lively main pgm
        /// dies without cleaning up, bring the taskbar back so the user is never left without one.
        /// </summary>
        private static void RestoreTaskbarIfHidden()
        {
            try
            {
                var restorePath = System.IO.Path.Combine(
                    Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Lively Wallpaper", "dock_restore.json");
                if (!System.IO.File.Exists(restorePath))
                    return;

                bool wasAutoHide = System.IO.File.ReadAllText(restorePath).Replace(" ", "").Contains("\"WasAutoHide\":true");
                var tray = FindWindow("Shell_TrayWnd", null);
                if (tray != IntPtr.Zero)
                {
                    var abd = new APPBARDATA { cbSize = Marshal.SizeOf(typeof(APPBARDATA)), hWnd = tray, lParam = new IntPtr(wasAutoHide ? 1 : 0) };
                    SHAppBarMessage(10 /* ABM_SETSTATE */, ref abd);
                    ShowWindow(tray, 8 /* SW_SHOWNA */);
                }
                var secondary = IntPtr.Zero;
                while ((secondary = FindWindowEx(IntPtr.Zero, secondary, "Shell_SecondaryTrayWnd", null)) != IntPtr.Zero)
                    ShowWindow(secondary, 8);

                // The dock may have set the work area itself: give the taskbar its strip back.
                if (tray != IntPtr.Zero && !wasAutoHide)
                {
                    var pos = new APPBARDATA { cbSize = Marshal.SizeOf(typeof(APPBARDATA)), hWnd = tray };
                    if (SHAppBarMessage(5 /* ABM_GETTASKBARPOS */, ref pos) != IntPtr.Zero)
                    {
                        var area = new RECT { left = 0, top = 0, right = GetSystemMetrics(0), bottom = GetSystemMetrics(1) };
                        switch (pos.uEdge)
                        {
                            case 0: area.left = pos.rc.right; break;
                            case 1: area.top = pos.rc.bottom; break;
                            case 2: area.right = pos.rc.left; break;
                            default: area.bottom = pos.rc.top; break;
                        }
                        SystemParametersInfoRect(0x002F /* SPI_SETWORKAREA */, 0, ref area, 2 /* SPIF_SENDCHANGE */);
                    }
                }

                System.IO.File.Delete(restorePath);
            }
            catch { }
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct RECT { public int left, top, right, bottom; }

        [StructLayout(LayoutKind.Sequential)]
        private struct APPBARDATA
        {
            public int cbSize;
            public IntPtr hWnd;
            public uint uCallbackMessage;
            public uint uEdge;
            public RECT rc;
            public IntPtr lParam;
        }

        [DllImport("shell32.dll")]
        private static extern IntPtr SHAppBarMessage(uint msg, ref APPBARDATA data);

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        private static extern IntPtr FindWindow(string cls, string name);

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        private static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string name);

        [DllImport("user32.dll")]
        private static extern bool ShowWindow(IntPtr hwnd, int cmd);

        [DllImport("user32.dll")]
        private static extern int GetSystemMetrics(int index);

        [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW")]
        private static extern bool SystemParametersInfoRect(uint action, uint param, ref RECT rect, uint flags);


        /// <summary>
        /// std I/O redirect.
        /// </summary>
        private static async void StdInListener()
        {
            try
            {
                await Task.Run(async () =>
                {
                    while (true)
                    {
                        var msg = await Console.In.ReadLineAsync();
                        var args = msg.Split(' ');
                        if (args[0].Equals("CLR", StringComparison.OrdinalIgnoreCase))
                        {
                            activePrograms.Clear();
                        }
                        else if (args[0].Equals("ADD", StringComparison.OrdinalIgnoreCase))
                        {
                            if (int.TryParse(args[1], out int value))
                            {
                                activePrograms.Add(value);
                            }
                        }
                        else if (args[0].Equals("RMV", StringComparison.OrdinalIgnoreCase))
                        {
                            if (int.TryParse(args[1], out int value))
                            {
                                _ = activePrograms.Remove(value);
                            }
                        }
                    }
                });
            }
            catch { }
        }

        [DllImport("user32.dll", CharSet = CharSet.Auto)]
        [return: MarshalAs(UnmanagedType.I4)]
        private static extern Int32 SystemParametersInfo(UInt32 uiAction, UInt32 uiParam, String pvParam, UInt32 fWinIni);
        private static UInt32 SPI_SETDESKWALLPAPER = 20;
        private static UInt32 SPIF_UPDATEINIFILE = 0x1;
    }
}
