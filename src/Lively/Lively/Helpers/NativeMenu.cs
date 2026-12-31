using System;
using System.Runtime.InteropServices;

namespace Lively.Helpers
{
    /// <summary>A Windows pop-up menu at the pointer, in the system's light or dark theme, like the shell's own menus.</summary>
    public static class NativeMenu
    {
        private static bool themed;

        /// <param name="items">Entries; null is a separator.</param>
        /// <returns>Index of the chosen entry, or -1.</returns>
        public static int Show(IntPtr owner, params string[] items)
        {
            if (!themed)
            {
                themed = true;
                // Win32 menus follow the dark theme only when the app opts in (what Explorer itself does).
                try { SetPreferredAppMode(1 /* AllowDark */); FlushMenuThemes(); } catch { }
            }
            var menu = CreatePopupMenu();
            try
            {
                for (int i = 0; i < items.Length; i++)
                    AppendMenu(menu, items[i] == null ? MF_SEPARATOR : MF_STRING, (UIntPtr)(i + 1), items[i]);
                GetCursorPos(out var pt);
                SetForegroundWindow(owner); // without it the menu does not close when clicking elsewhere
                int cmd = TrackPopupMenuEx(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.X, pt.Y, owner, IntPtr.Zero);
                return cmd - 1;
            }
            finally
            {
                DestroyMenu(menu);
            }
        }

        private const uint MF_STRING = 0, MF_SEPARATOR = 0x800, TPM_RETURNCMD = 0x100, TPM_RIGHTBUTTON = 2, TPM_BOTTOMALIGN = 0x20;
        [StructLayout(LayoutKind.Sequential)] private struct POINT { public int X, Y; }
        [DllImport("user32.dll")] private static extern IntPtr CreatePopupMenu();
        [DllImport("user32.dll")] private static extern bool DestroyMenu(IntPtr menu);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern bool AppendMenu(IntPtr menu, uint flags, UIntPtr id, string text);
        [DllImport("user32.dll")] private static extern int TrackPopupMenuEx(IntPtr menu, uint flags, int x, int y, IntPtr hwnd, IntPtr tpm);
        [DllImport("user32.dll")] private static extern bool GetCursorPos(out POINT pt);
        [DllImport("user32.dll")] private static extern bool SetForegroundWindow(IntPtr hwnd);
        [DllImport("uxtheme.dll", EntryPoint = "#135")] private static extern int SetPreferredAppMode(int mode);
        [DllImport("uxtheme.dll", EntryPoint = "#136")] private static extern void FlushMenuThemes();
    }
}
