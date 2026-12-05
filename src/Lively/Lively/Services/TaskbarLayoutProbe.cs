using Lively.Common.Helpers.Pinvoke;
using System;
using System.Windows.Automation;

namespace Lively.Services
{
    /// <summary>
    /// Reads where the taskbar's Start button, app buttons and system tray are, through UI Automation.
    /// All rectangles are in physical screen pixels. Call from a background thread: UIA must not run on the UI thread.
    /// </summary>
    public static class TaskbarLayoutProbe
    {
        public readonly struct PixelRect : IEquatable<PixelRect>
        {
            public PixelRect(int left, int top, int right, int bottom)
            {
                Left = left; Top = top; Right = right; Bottom = bottom;
            }

            public int Left { get; }
            public int Top { get; }
            public int Right { get; }
            public int Bottom { get; }
            public int Width => Right - Left;
            public int Height => Bottom - Top;
            public bool IsEmpty => Width <= 0 || Height <= 0;
            public bool Contains(int x, int y) => x >= Left && x < Right && y >= Top && y < Bottom;

            public PixelRect Union(PixelRect other) => IsEmpty ? other : other.IsEmpty ? this :
                new PixelRect(Math.Min(Left, other.Left), Math.Min(Top, other.Top), Math.Max(Right, other.Right), Math.Max(Bottom, other.Bottom));

            public bool Equals(PixelRect o) => Left == o.Left && Top == o.Top && Right == o.Right && Bottom == o.Bottom;
            public override bool Equals(object obj) => obj is PixelRect o && Equals(o);
            public override int GetHashCode() => HashCode.Combine(Left, Top, Right, Bottom);
        }

        public sealed class Layout
        {
            /// <summary>Start button only.</summary>
            public PixelRect StartButton { get; init; }
            /// <summary>From the Start button to the last app button (pinned or running).</summary>
            public PixelRect Icons { get; init; }
            /// <summary>Notification area (tray icons, clock).</summary>
            public PixelRect Tray { get; init; }
            /// <summary>Network / volume / battery button that opens the Windows quick settings.</summary>
            public PixelRect QuickSettings { get; init; }
        }

        private static readonly Condition ControlElements = new PropertyCondition(AutomationElement.IsControlElementProperty, true);

        public static Layout Probe()
        {
            try
            {
                var tray = NativeMethods.FindWindow("Shell_TrayWnd", null);
                if (tray == IntPtr.Zero)
                    return null;

                var root = AutomationElement.FromHandle(tray);
                var all = root.FindAll(TreeScope.Descendants, ControlElements);

                PixelRect start = default, icons = default, trayArea = default, quick = default;
                foreach (AutomationElement e in all)
                {
                    var c = e.Current;
                    var r = c.BoundingRectangle;
                    if (r.IsEmpty || r.Width <= 0)
                        continue;

                    var rect = new PixelRect((int)r.Left, (int)r.Top, (int)r.Right, (int)r.Bottom);
                    var cls = c.ClassName ?? string.Empty;
                    var id = c.AutomationId ?? string.Empty;

                    if (id == "StartButton")
                    {
                        start = rect;
                        icons = icons.Union(rect);
                    }
                    else if (cls.Contains("TaskListButton") || id is "SearchButton" or "TaskViewButton" or "WidgetsButton")
                    {
                        icons = icons.Union(rect);
                    }
                    else if (cls.StartsWith("SystemTray.", StringComparison.Ordinal))
                    {
                        trayArea = trayArea.Union(rect);
                        if (cls is "SystemTray.OmniButtonCenter" or "SystemTray.AccentButton")
                            quick = quick.Union(rect);
                    }
                }

                return new Layout { StartButton = start, Icons = icons, Tray = trayArea, QuickSettings = quick };
            }
            catch
            {
                return null;
            }
        }
    }
}
