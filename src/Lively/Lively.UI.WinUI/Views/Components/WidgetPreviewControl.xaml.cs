using Lively.Models;
using Microsoft.UI;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using System;
using Windows.UI;

namespace Lively.UI.WinUI.Views.Components
{
    public sealed partial class WidgetPreviewControl : UserControl
    {
        public static readonly DependencyProperty WidgetProperty =
            DependencyProperty.Register(
                nameof(Widget),
                typeof(DesktopWidgetModel),
                typeof(WidgetPreviewControl),
                new PropertyMetadata(null, OnWidgetChanged));

        public DesktopWidgetModel Widget
        {
            get => (DesktopWidgetModel)GetValue(WidgetProperty);
            set => SetValue(WidgetProperty, value);
        }

        public WidgetPreviewControl()
        {
            this.InitializeComponent();
        }

        private static Brush CreateLiquidGlassBrush(byte alpha = 32) =>
            new SolidColorBrush(Color.FromArgb(alpha, 255, 255, 255));

        private static Brush CreateLiquidGlassBorderBrush(byte alpha = 70) =>
            new SolidColorBrush(Color.FromArgb(alpha, 255, 255, 255));

        private static void OnWidgetChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
        {
            if (d is WidgetPreviewControl control)
            {
                control.RenderPreview(e.NewValue as DesktopWidgetModel);
            }
        }

        private void RenderPreview(DesktopWidgetModel widget)
        {
            PreviewHost.Children.Clear();
            if (widget == null) return;

            var id = widget.Id?.ToLowerInvariant() ?? string.Empty;
            UIElement element = null;

            // Widgets with a picture rendered from the real widget page (tools: render_previews) look exactly like on
            // the desktop; the others are drawn here.
            var picture = System.IO.Path.Combine(AppContext.BaseDirectory, "Assets", "WidgetPreviews", id.Replace("wallpaperly.widget.", "") + ".png");
            if (System.IO.File.Exists(picture))
                element = new Image { Source = new Microsoft.UI.Xaml.Media.Imaging.BitmapImage(new Uri(picture)), Stretch = Stretch.Uniform };
            else if (id.Contains("worldclock"))
                element = BuildWorldClockPreview(widget);
            else if (id.Contains("yearprogress"))
                element = BuildYearProgressPreview(widget);
            else if (id.Contains("pomodoro"))
                element = BuildPomodoroPreview(widget);
            else if (id.Contains("forecast"))
                element = BuildForecastPreview();
            else if (id.Contains("moonphase"))
                element = BuildMoonPreview();
            else if (id.Contains("countdown"))
                element = BuildCountdownPreview(widget);
            else if (id.Contains("weekstrip"))
                element = BuildWeekPreview(widget);
            else if (id.Contains("analog"))
                element = BuildAnalogPreview();
            else if (id.Contains("monthcal"))
                element = BuildMonthCalPreview();
            else if (id.Contains("dotmatrix"))
                element = Txt(DateTime.Now.ToString("HH:mm"), 34, FontWeights.Bold, 120, "Cascadia Code");
            else if (id.Contains("rings"))
                element = BuildRingsPreview();
            else if (id.Contains("quote"))
                element = BuildQuotePreview();
            else if (id.Contains("pixelclock") || id.Contains("arcade") || id.Contains("hearts"))
                element = BuildGamePreview(id);
            else if (id.Contains("spacedday"))
                element = BuildSpacedDayPreview();
            else if (id.Contains("greeting"))
                element = BuildGreetingPreview();
            else if (id.Contains("nowplaying"))
                element = BuildNowPlayingPreview();
            else if (id.Contains("weatherorb"))
                element = BuildWeatherOrbPreview();
            else if (id.Contains("recyclebin"))
                element = BuildRecycleBinPreview();
            else if (id == "wallpaperly.widget.clock")
                element = BuildMinimalClockPreview();
            else if (id.Contains("dualbar") || id.Contains("clock5"))
                element = BuildDualBarClockPreview();
            else if (id.Contains("pills.weatherclock") || id.Contains("pill"))
                element = BuildPillsWeatherClockPreview();
            else if (id.Contains("editorial.todayis") || id.Contains("todayis"))
                element = BuildEditorialTodayIsPreview();
            else if (id.Contains("appfolder") || id.Contains("folder") || (widget?.IsFolderWidget == true))
                element = BuildAppFolderPreview();
            else if (id.Contains("summit.dock") || id.Contains("facade.dock") || id.Contains("frieren.dock") || id.Contains("savannah.dock"))
                element = BuildSummitDockPreview();
            else if (id.Contains("summit.battery") || id.Contains("facade.battery") || id.Contains("frieren.battery") || id.Contains("productivity.battery"))
                element = BuildSummitBatteryPreview();
            else if (id.Contains("summit.music") || id.Contains("facade.songinfo") || id.Contains("frieren.songinfo") || id.Contains("ashes.songinfo") || id.Contains("dunes.music"))
                element = BuildSummitMusicPreview();
            else if (id.Contains("facade.clock") || id.Contains("brew.clock"))
                element = BuildFacadeClockPreview();
            else if (id.Contains("canopy.clock"))
                element = BuildCanopyClockPreview();
            else if (id.Contains("canopy.dock"))
                element = BuildCanopyDockPreview();
            else if (id.Contains("canopy.visualizer"))
                element = BuildCanopyVisualizerPreview();
            else if (id.Contains("canopy.battery"))
                element = BuildCanopyBatteryPreview();
            else if (id.Contains("canopy.music"))
                element = BuildCanopyMusicPreview();
            else if (id.Contains("illustro.system"))
                element = BuildIllustroSystemPreview();
            else if (id.Contains("illustro.disk2"))
                element = BuildIllustroDualDiskPreview();
            else if (id.Contains("illustro.disk"))
                element = BuildIllustroDiskPreview();
            else if (id.Contains("illustro.clock"))
                element = BuildIllustroClockPreview();
            else if (id.Contains("illustro.network"))
                element = BuildIllustroNetworkPreview();
            else if (id.Contains("illustro.google"))
                element = BuildIllustroGooglePreview();
            else if (id.Contains("illustro.recyclebin"))
                element = BuildIllustroRecyclePreview();
            else if (id.Contains("illustro.welcome"))
                element = BuildIllustroWelcomePreview();
            else if (id.Contains("minecraft.clock"))
                element = BuildMinecraftClockPreview();
            else if (id.Contains("minecraft.dock"))
                element = BuildMinecraftDockPreview();
            else if (id.Contains("minecraft.battery"))
                element = BuildMinecraftBatteryPreview();
            else if (id.Contains("minecraft.music"))
                element = BuildMinecraftMusicPreview();
            else if (id.Contains("minecraft.visualizer"))
                element = BuildMinecraftVisualizerPreview();
            else if (id.Contains("mond.clock"))
                element = BuildMondClockPreview();
            else if (id.Contains("mond.player"))
                element = BuildMondPlayerPreview();
            else if (id.Contains("mond.weather"))
                element = BuildMondWeatherPreview();
            else if (id.Contains("mond.recyclebin"))
                element = BuildMondRecyclePreview();
            else if (id.Contains("mond.settings"))
                element = BuildMondSettingsPreview();
            else if (id.Contains("motivation"))
                element = BuildMotivationPreview();
            else if (id.Contains("notes"))
                element = BuildNotesPreview();
            else
                element = BuildGenericPreview(widget);

            if (element != null)
            {
                PreviewHost.Children.Add(element);
            }
        }

        private UIElement BuildAnalogPreview()
        {
            var g = new Grid { Width = 92, Height = 92 };
            g.Children.Add(new Ellipse { Stroke = new SolidColorBrush(Color.FromArgb(160, 255, 255, 255)), StrokeThickness = 1.5, Fill = new SolidColorBrush(Color.FromArgb(18, 255, 255, 255)) });
            Line Hand(double angle, double len, double thick, Color c) => new()
            {
                X1 = 46, Y1 = 46,
                X2 = 46 + len * Math.Sin(angle * Math.PI / 180), Y2 = 46 - len * Math.Cos(angle * Math.PI / 180),
                Stroke = new SolidColorBrush(c), StrokeThickness = thick, StrokeStartLineCap = PenLineCap.Round, StrokeEndLineCap = PenLineCap.Round
            };
            var now = DateTime.Now;
            g.Children.Add(Hand((now.Hour % 12 + now.Minute / 60.0) * 30, 24, 4, Colors.White));
            g.Children.Add(Hand(now.Minute * 6, 36, 2.5, Colors.White));
            g.Children.Add(Hand(now.Second * 6, 40, 1, Color.FromArgb(255, 47, 140, 255)));
            return g;
        }

        private UIElement BuildMonthCalPreview()
        {
            var s = new StackPanel { Spacing = 4, Width = 150 };
            var head = Txt(Today("MMMM"), 11, FontWeights.Bold); head.HorizontalAlignment = HorizontalAlignment.Left;
            s.Children.Add(head);
            var grid = new Grid();
            for (int c = 0; c < 7; c++) grid.ColumnDefinitions.Add(new ColumnDefinition());
            for (int r = 0; r < 5; r++) grid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(14) });
            var first = new DateTime(DateTime.Now.Year, DateTime.Now.Month, 1);
            int start = ((int)first.DayOfWeek + 6) % 7, days = DateTime.DaysInMonth(first.Year, first.Month);
            for (int d = 1; d <= days && start + d - 1 < 35; d++)
            {
                int i = start + d - 1;
                bool today = d == DateTime.Now.Day;
                var cell = new Border { Width = 14, Height = 14, CornerRadius = new CornerRadius(7), Background = today ? new SolidColorBrush(Color.FromArgb(255, 47, 140, 255)) : null };
                cell.Child = Txt(d.ToString(), 7, today ? FontWeights.Bold : FontWeights.Normal);
                Grid.SetColumn(cell, i % 7); Grid.SetRow(cell, i / 7);
                grid.Children.Add(cell);
            }
            s.Children.Add(grid);
            return s;
        }

        // ---- Previews of the newer widgets: same layout and sizes as web_widgets (the box shrinks them to fit). ----

        private static Color AccentOf(DesktopWidgetModel w)
        {
            var hex = (w?.AccentColor ?? "#38BDF8").TrimStart('#');
            try { return Color.FromArgb(255, Convert.ToByte(hex[..2], 16), Convert.ToByte(hex.Substring(2, 2), 16), Convert.ToByte(hex.Substring(4, 2), 16)); }
            catch { return Color.FromArgb(255, 56, 189, 248); }
        }

        private static TextBlock Left(TextBlock t) { t.HorizontalAlignment = HorizontalAlignment.Left; return t; }

        private UIElement BuildWorldClockPreview(DesktopWidgetModel w)
        {
            var rows = new StackPanel { Spacing = 10, Width = 240 };
            var now = DateTime.Now;
            foreach (var (zone, city) in new[] { ("", "Aquí"), ("Eastern Standard Time", "Nueva York"), ("Romance Standard Time", "Madrid"), ("Tokyo Standard Time", "Tokio") })
            {
                DateTime t = now;
                string off = "Hora local";
                try
                {
                    if (zone != "")
                    {
                        t = TimeZoneInfo.ConvertTime(now, TimeZoneInfo.FindSystemTimeZoneById(zone));
                        double h = Math.Round((t - now).TotalMinutes / 30) / 2;
                        off = $"{(t.Date > now.Date ? "Mañana" : t.Date < now.Date ? "Ayer" : "Hoy")}, {(h >= 0 ? "+" : "")}{h} h";
                    }
                }
                catch { }
                var g = new Grid();
                var left = new StackPanel();
                left.Children.Add(Left(Txt(city, 15, FontWeights.SemiBold)));
                left.Children.Add(Left(Txt(off, 11, FontWeights.Normal, 0, "Segoe UI Variable Display", 180)));
                g.Children.Add(left);
                var time = Txt(t.ToString("HH:mm"), 28, zone == "" ? FontWeights.SemiBold : FontWeights.Light);
                time.HorizontalAlignment = HorizontalAlignment.Right;
                time.VerticalAlignment = VerticalAlignment.Center;
                if (zone == "") time.Foreground = new SolidColorBrush(AccentOf(w));
                g.Children.Add(time);
                rows.Children.Add(g);
            }
            return rows;
        }

        private UIElement BuildYearProgressPreview(DesktopWidgetModel w)
        {
            var now = DateTime.Now;
            var monday = now.Date.AddDays(-(((int)now.DayOfWeek + 6) % 7));
            double day = now.TimeOfDay.TotalHours / 24, week = (now - monday).TotalDays / 7;
            double month = (now - new DateTime(now.Year, now.Month, 1)).TotalDays / DateTime.DaysInMonth(now.Year, now.Month);
            double year = (now - new DateTime(now.Year, 1, 1)).TotalDays / (DateTime.IsLeapYear(now.Year) ? 366 : 365);
            var rows = new StackPanel { Spacing = 11, Width = 240 };
            foreach (var (name, v) in new[] { ("Día", day), ("Semana", week), ("Mes", month), ("Año", year) })
            {
                var head = new Grid();
                head.Children.Add(Left(Txt(name, 13, FontWeights.SemiBold)));
                var pct = Txt($"{Math.Floor(v * 100)}%", 13, FontWeights.SemiBold, 0, "Segoe UI Variable Display", 220);
                pct.HorizontalAlignment = HorizontalAlignment.Right;
                head.Children.Add(pct);
                var bar = new Grid { Height = 6, Margin = new Thickness(0, 5, 0, 0) };
                bar.Children.Add(new Border { CornerRadius = new CornerRadius(3), Background = new SolidColorBrush(Color.FromArgb(56, 255, 255, 255)) });
                bar.Children.Add(new Border { CornerRadius = new CornerRadius(3), Background = new SolidColorBrush(AccentOf(w)), Width = 240 * v, HorizontalAlignment = HorizontalAlignment.Left });
                var row = new StackPanel();
                row.Children.Add(head);
                row.Children.Add(bar);
                rows.Children.Add(row);
            }
            return rows;
        }

        private UIElement BuildPomodoroPreview(DesktopWidgetModel w)
        {
            var root = new StackPanel { Spacing = 10, HorizontalAlignment = HorizontalAlignment.Center };
            var dial = new Grid { Width = 150, Height = 150 };
            dial.Children.Add(new Ellipse { Stroke = new SolidColorBrush(Color.FromArgb(51, 255, 255, 255)), StrokeThickness = 7, Margin = new Thickness(5) });
            dial.Children.Add(new Ellipse { Stroke = new SolidColorBrush(AccentOf(w)), StrokeThickness = 7, Margin = new Thickness(5), StrokeDashArray = new DoubleCollection { 14, 100 }, StrokeDashCap = PenLineCap.Round, RenderTransformOrigin = new Windows.Foundation.Point(0.5, 0.5), RenderTransform = new RotateTransform { Angle = -90 } });
            var center = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            center.Children.Add(Txt("25:00", 34, FontWeights.SemiBold));
            center.Children.Add(Txt("ENFOQUE", 11, FontWeights.Bold, 180, "Segoe UI Variable Display", 190));
            dial.Children.Add(center);
            root.Children.Add(dial);
            var buttons = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10, HorizontalAlignment = HorizontalAlignment.Center };
            foreach (var g in new[] { "▶", "↺" })
                buttons.Children.Add(new Border { Width = 40, Height = 40, CornerRadius = new CornerRadius(20), Background = new SolidColorBrush(Color.FromArgb(36, 255, 255, 255)), BorderBrush = new SolidColorBrush(Color.FromArgb(90, 255, 255, 255)), BorderThickness = new Thickness(1), Child = new TextBlock { Text = g, FontSize = 14, Foreground = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center } });
            root.Children.Add(buttons);
            return root;
        }

        private UIElement BuildForecastPreview()
        {
            var root = new StackPanel { Width = 300, Spacing = 10 };
            var head = new Grid();
            head.Children.Add(Left(Txt("Tu zona", 15, FontWeights.SemiBold)));
            var now = Txt("24°C", 26, FontWeights.Light);
            now.HorizontalAlignment = HorizontalAlignment.Right;
            head.Children.Add(now);
            root.Children.Add(head);
            var days = new Grid { ColumnSpacing = 6 };
            var data = new[] { ("Hoy", "☀", 26, 15), (Day(1), "⛅", 24, 14), (Day(2), "🌧", 21, 13), (Day(3), "⛅", 23, 13), (Day(4), "☀", 27, 16) };
            for (int i = 0; i < data.Length; i++)
            {
                days.ColumnDefinitions.Add(new ColumnDefinition());
                var (name, icon, max, min) = data[i];
                var cell = new StackPanel { Spacing = 4, Padding = new Thickness(4, 8, 4, 8) };
                cell.Children.Add(Txt(name, 11.5, FontWeights.SemiBold));
                cell.Children.Add(Txt(icon, 18, FontWeights.Normal, 0, "Segoe UI Emoji"));
                cell.Children.Add(Txt($"{max}°", 14, FontWeights.SemiBold));
                cell.Children.Add(Txt($"{min}°", 12, FontWeights.Normal, 0, "Segoe UI Variable Display", 165));
                var b = new Border { CornerRadius = new CornerRadius(12), Background = new SolidColorBrush(Color.FromArgb((byte)(i == 0 ? 51 : 26), 255, 255, 255)), Child = cell };
                Grid.SetColumn(b, i);
                days.Children.Add(b);
            }
            root.Children.Add(days);
            return root;

            static string Day(int add) => DateTime.Now.AddDays(add).ToString("ddd", new System.Globalization.CultureInfo("es-ES")).Replace(".", "");
        }

        private UIElement BuildMoonPreview()
        {
            // Same maths as the desktop widget (reference new moon 2000-01-06 18:14 UTC).
            double age = ((DateTime.UtcNow - new DateTime(2000, 1, 6, 18, 14, 0, DateTimeKind.Utc)).TotalDays % 29.530588853 + 29.530588853) % 29.530588853, p = age / 29.530588853;
            double k = Math.Cos(2 * Math.PI * p), rx = Math.Abs(k) * 40;
            bool waxing = p < 0.5, crescent = k > 0;
            var data = FormattableString.Invariant($"M50,10 A40,40 0 0,{(waxing ? 1 : 0)} 50,90 A{rx:0.##},40 0 0,{(waxing == crescent ? 0 : 1)} 50,10 Z");
            var moon = new Grid { Width = 96, Height = 96 };
            var canvas = new Viewbox { Child = new Grid { Width = 100, Height = 100, Children = {
                new Ellipse { Width = 80, Height = 80, Fill = new SolidColorBrush(Color.FromArgb(217, 43, 46, 54)) },
                new Microsoft.UI.Xaml.Shapes.Path { Data = (Geometry)Microsoft.UI.Xaml.Markup.XamlBindingHelper.ConvertValue(typeof(Geometry), data), Fill = new SolidColorBrush(Color.FromArgb(255, 238, 233, 220)) } } } };
            moon.Children.Add(canvas);
            string[] names = { "Luna nueva", "Luna creciente", "Cuarto creciente", "Gibosa creciente", "Luna llena", "Gibosa menguante", "Cuarto menguante", "Luna menguante" };
            int idx = p < 0.03 || p > 0.97 ? 0 : p < 0.22 ? 1 : p < 0.28 ? 2 : p < 0.47 ? 3 : p < 0.53 ? 4 : p < 0.72 ? 5 : p < 0.78 ? 6 : 7;
            var text = new StackPanel { VerticalAlignment = VerticalAlignment.Center, Spacing = 3 };
            text.Children.Add(Left(Txt(names[idx], 18, FontWeights.SemiBold)));
            text.Children.Add(Left(Txt($"Iluminada {Math.Round((1 - k) / 2 * 100)}%", 13, FontWeights.Normal, 0, "Segoe UI Variable Display", 215)));
            var root = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 16 };
            root.Children.Add(moon);
            root.Children.Add(text);
            return root;
        }

        private UIElement BuildCountdownPreview(DesktopWidgetModel w)
        {
            var now = DateTime.Now;
            var xmas = new DateTime(now.Year, 12, 25);
            var (target, name) = now.Date <= xmas ? (xmas, "Navidad") : (new DateTime(now.Year + 1, 1, 1), "Año Nuevo");
            var left = target - now;
            var root = new StackPanel();
            var num = Txt(Math.Max(0, left.Days).ToString(), 64, FontWeights.Bold, -60);
            num.Foreground = new SolidColorBrush(AccentOf(w));
            root.Children.Add(num);
            root.Children.Add(Txt($"días para {name}", 16, FontWeights.SemiBold));
            root.Children.Add(Txt($"y {Math.Max(0, left.Hours)} h {Math.Max(0, left.Minutes)} min", 12, FontWeights.Normal, 0, "Segoe UI Variable Display", 180));
            return root;
        }

        private UIElement BuildWeekPreview(DesktopWidgetModel w)
        {
            var now = DateTime.Now;
            var es = new System.Globalization.CultureInfo("es-ES");
            var month = now.ToString("MMMM yyyy", es);
            var root = new StackPanel { Spacing = 8 };
            root.Children.Add(Left(Txt(char.ToUpper(month[0]) + month[1..], 13, FontWeights.SemiBold, 0, "Segoe UI Variable Display", 220)));
            var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
            var monday = now.Date.AddDays(-(((int)now.DayOfWeek + 6) % 7));
            string[] names = { "L", "M", "X", "J", "V", "S", "D" };
            for (int i = 0; i < 7; i++)
            {
                var d = monday.AddDays(i);
                bool today = d == now.Date;
                var cell = new StackPanel { Spacing = 3, Padding = new Thickness(0, 7, 0, 7) };
                cell.Children.Add(Txt(names[i], 11, FontWeights.SemiBold, 0, "Segoe UI Variable Display", (byte)(today ? 230 : 180)));
                cell.Children.Add(Txt(d.Day.ToString(), 16, FontWeights.SemiBold));
                row.Children.Add(new Border { Width = 38, CornerRadius = new CornerRadius(12), Background = new SolidColorBrush(today ? AccentOf(w) : Color.FromArgb(20, 255, 255, 255)), Child = cell });
            }
            root.Children.Add(row);
            return root;
        }

        private UIElement BuildRingsPreview()
        {
            var g = new Grid { Width = 84, Height = 84 };
            foreach (var (size, color) in new[] { (84.0, Color.FromArgb(255, 47, 140, 255)), (60.0, Colors.WhiteSmoke), (36.0, Color.FromArgb(255, 52, 199, 89)) })
                g.Children.Add(new Ellipse { Width = size, Height = size, Stroke = new SolidColorBrush(color), StrokeThickness = 8, StrokeDashArray = new DoubleCollection { 6, 3 } });
            return g;
        }

        private UIElement BuildQuotePreview()
        {
            var s = new StackPanel { Spacing = 4, Width = 220 };
            var t = new TextBlock { Text = "“La simplicidad es la máxima sofisticación.”", FontSize = 13, FontStyle = Windows.UI.Text.FontStyle.Italic, FontFamily = new FontFamily("Georgia"), TextWrapping = TextWrapping.Wrap, Foreground = new SolidColorBrush(Colors.White) };
            var a = Txt("— LEONARDO DA VINCI", 7, FontWeights.SemiBold, 120, alpha: 220); a.HorizontalAlignment = HorizontalAlignment.Left;
            s.Children.Add(t); s.Children.Add(a);
            return s;
        }

        private UIElement BuildGamePreview(string id)
        {
            // Blocky stand-in for the pixel lettering (the real widget draws its own 5x7 font).
            var s = new StackPanel { Spacing = 6 };
            if (id.Contains("hearts"))
            {
                var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 3, HorizontalAlignment = HorizontalAlignment.Center };
                for (int i = 0; i < 10; i++)
                    row.Children.Add(new FontIcon { Glyph = "\uEB52", FontSize = 14, Foreground = new SolidColorBrush(i < 8 ? Color.FromArgb(255, 255, 45, 60) : Color.FromArgb(120, 30, 30, 34)) });
                s.Children.Add(row);
                s.Children.Add(new Border { Width = 170, Height = 8, Background = new SolidColorBrush(Color.FromArgb(200, 20, 20, 24)), Child = new Border { Width = 110, HorizontalAlignment = HorizontalAlignment.Left, Background = new SolidColorBrush(Color.FromArgb(255, 110, 230, 50)) } });
                return s;
            }
            bool arcade = id.Contains("arcade");
            var color = arcade ? Color.FromArgb(255, 46, 242, 255) : Colors.White;
            if (arcade)
                s.Children.Add(new TextBlock { Text = "1UP   HI-SCORE", FontSize = 8, FontFamily = new FontFamily("Cascadia Code"), Foreground = new SolidColorBrush(Color.FromArgb(255, 255, 46, 204)), HorizontalAlignment = HorizontalAlignment.Center });
            s.Children.Add(new TextBlock { Text = DateTime.Now.ToString(arcade ? "HH:mm:ss" : "HH:mm"), FontSize = 30, FontWeight = FontWeights.Black, FontFamily = new FontFamily("Cascadia Code"), Foreground = new SolidColorBrush(color), HorizontalAlignment = HorizontalAlignment.Center });
            s.Children.Add(new TextBlock { Text = arcade ? "INSERT COIN" : "DÍA " + DateTime.Now.DayOfYear, FontSize = 8, FontFamily = new FontFamily("Cascadia Code"), Foreground = new SolidColorBrush(Color.FromArgb(255, 255, 216, 74)), HorizontalAlignment = HorizontalAlignment.Center });
            return s;
        }

        // ---------- Typographic widgets (no box): previews draw the real layout in miniature ----------

        private static TextBlock Txt(string text, double size, Windows.UI.Text.FontWeight weight, double spacing = 0, string font = "Segoe UI Variable Display", byte alpha = 255) => new()
        {
            Text = text,
            FontSize = size,
            FontWeight = weight,
            CharacterSpacing = (int)spacing,
            FontFamily = new FontFamily(font),
            Foreground = new SolidColorBrush(Color.FromArgb(alpha, 255, 255, 255)),
            HorizontalAlignment = HorizontalAlignment.Center
        };

        private static string Today(string format) =>
            DateTime.Now.ToString(format, new System.Globalization.CultureInfo("es-ES")).Replace(".", "").ToUpperInvariant();

        private UIElement BuildSpacedDayPreview()
        {
            var s = new StackPanel { Spacing = 6 };
            s.Children.Add(Txt(Today("dddd"), 26, FontWeights.ExtraLight, 900));
            s.Children.Add(Txt(DateTime.Now.Day + " " + Today("MMMM") + ", " + DateTime.Now.Year + ".", 8, FontWeights.SemiBold, 120));
            s.Children.Add(Txt("- " + DateTime.Now.ToString("HH:mm") + " -", 8, FontWeights.Medium, 200));
            return s;
        }

        private UIElement BuildGreetingPreview()
        {
            var s = new StackPanel { Spacing = 4 };
            Rectangle Line() => new() { Width = 1, Height = 12, Fill = new SolidColorBrush(Color.FromArgb(190, 255, 255, 255)), HorizontalAlignment = HorizontalAlignment.Center };
            int h = DateTime.Now.Hour;
            var day = Today("ddd");
            s.Children.Add(Line());
            s.Children.Add(Txt(h < 12 ? "BUENOS" : "BUENAS", 6, FontWeights.Bold, 300));
            s.Children.Add(Txt(h < 12 ? "DÍAS" : h < 19 ? "TARDES" : "NOCHES", 6, FontWeights.Bold, 300));
            s.Children.Add(Txt(day.Substring(0, Math.Min(3, day.Length)), 26, FontWeights.Light, 80, "Bahnschrift"));
            s.Children.Add(Txt(DateTime.Now.ToString("dd") + " " + Today("MMMM"), 6, FontWeights.Bold, 200));
            s.Children.Add(Line());
            return s;
        }

        private UIElement BuildNowPlayingPreview()
        {
            var accent = new SolidColorBrush(Color.FromArgb(255, 255, 138, 30));
            var s = new StackPanel { Spacing = 5, Width = 210 };
            var bar = new Grid { ColumnSpacing = 6 };
            bar.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            bar.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            bar.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            var t1 = Txt("01:24", 7, FontWeights.SemiBold);
            var t2 = Txt("-02:10", 7, FontWeights.SemiBold);
            var track = new Grid { VerticalAlignment = VerticalAlignment.Center, Height = 6 };
            track.Children.Add(new Rectangle { Height = 1.5, Fill = new SolidColorBrush(Color.FromArgb(90, 255, 255, 255)) });
            track.Children.Add(new Rectangle { Height = 1.5, Width = 55, HorizontalAlignment = HorizontalAlignment.Left, Fill = new SolidColorBrush(Colors.White) });
            track.Children.Add(new Ellipse { Width = 6, Height = 6, Margin = new Thickness(52, 0, 0, 0), HorizontalAlignment = HorizontalAlignment.Left, Fill = new SolidColorBrush(Colors.White) });
            Grid.SetColumn(track, 1);
            Grid.SetColumn(t2, 2);
            bar.Children.Add(t1); bar.Children.Add(track); bar.Children.Add(t2);
            s.Children.Add(bar);
            s.Children.Add(Txt("ARTISTA", 7, FontWeights.SemiBold, 80));
            s.Children.Add(Txt("NOMBRE DE LA CANCIÓN", 7, FontWeights.Medium, 60));
            var ctl = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 16, HorizontalAlignment = HorizontalAlignment.Center };
            foreach (var g in new[] { "\uE892", "\uE769", "\uE893" })
                ctl.Children.Add(new FontIcon { Glyph = g, FontSize = 11, Foreground = accent });
            s.Children.Add(ctl);
            return s;
        }

        private UIElement BuildWeatherOrbPreview()
        {
            var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
            var orb = new Grid { Width = 44, Height = 44 };
            orb.Children.Add(new Ellipse
            {
                Fill = new RadialGradientBrush
                {
                    GradientOrigin = new Windows.Foundation.Point(0.35, 0.3),
                    Center = new Windows.Foundation.Point(0.35, 0.3),
                    GradientStops =
                    {
                        new GradientStop { Color = Color.FromArgb(255, 255, 230, 128), Offset = 0 },
                        new GradientStop { Color = Color.FromArgb(255, 255, 196, 0), Offset = 0.7 }
                    }
                }
            });
            orb.Children.Add(new FontIcon { Glyph = "\uE753", FontSize = 22, Foreground = new SolidColorBrush(Colors.White), Margin = new Thickness(-18, 18, 0, 0) });
            row.Children.Add(orb);
            var t = new StackPanel { VerticalAlignment = VerticalAlignment.Center, Spacing = 1 };
            var city = Txt("MADRID", 15, FontWeights.SemiBold); city.HorizontalAlignment = HorizontalAlignment.Left;
            var desc = Txt("DESPEJADO 21°C", 7, FontWeights.SemiBold, 80, alpha: 220); desc.HorizontalAlignment = HorizontalAlignment.Left;
            t.Children.Add(city); t.Children.Add(desc);
            row.Children.Add(t);
            return row;
        }

        private UIElement BuildRecycleBinPreview()
        {
            var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
            var t = new StackPanel { Spacing = 1 };
            foreach (var (text, size, weight) in new[] { ("PAPELERA", 13.0, FontWeights.Bold), ("ARCHIVOS 128", 7.0, FontWeights.SemiBold), ("TAMAÑO 2.4 GB", 7.0, FontWeights.SemiBold) })
            {
                var tb = Txt(text, size, weight, 60);
                tb.HorizontalAlignment = HorizontalAlignment.Right;
                t.Children.Add(tb);
            }
            row.Children.Add(t);
            row.Children.Add(new FontIcon { Glyph = "\uE74D", FontSize = 28, Foreground = new SolidColorBrush(Color.FromArgb(255, 255, 138, 30)), VerticalAlignment = VerticalAlignment.Center });
            return row;
        }

        private UIElement BuildMinimalClockPreview()
        {
            var s = new StackPanel { Spacing = 0 };
            s.Children.Add(Txt(Today("dddd"), 9, FontWeights.SemiBold, 200, alpha: 220));
            s.Children.Add(Txt(DateTime.Now.ToString("HH:mm"), 40, FontWeights.Thin));
            s.Children.Add(Txt(DateTime.Now.Day + " " + Today("MMMM"), 8, FontWeights.Medium, 120, alpha: 210));
            return s;
        }

        // 1. CANOPY CLOCK
        private UIElement BuildCanopyClockPreview()
        {
            var b = new Border
            {
                BorderBrush = new SolidColorBrush(Colors.White),
                BorderThickness = new Thickness(1.5),
                CornerRadius = new CornerRadius(2),
                Padding = new Thickness(16, 6, 16, 6),
                HorizontalAlignment = HorizontalAlignment.Center
            };
            var s = new StackPanel { Spacing = 1 };
            s.Children.Add(new TextBlock { Text = "LUNES", FontSize = 9, FontWeight = FontWeights.SemiBold, Foreground = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Center });
            s.Children.Add(new TextBlock { Text = "17:45", FontSize = 24, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Center });
            s.Children.Add(new TextBlock { Text = "12 OCTUBRE", FontSize = 8, Foreground = new SolidColorBrush(Color.FromArgb(200, 255, 255, 255)), HorizontalAlignment = HorizontalAlignment.Center });
            b.Child = s;
            return b;
        }

        // 2. CANOPY DOCK
        private UIElement BuildCanopyDockPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(16),
                Padding = new Thickness(12, 6, 12, 6)
            };
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            string[] icons = ["\uE774", "\uE8B7", "\uE756", "\uE943", "\uE915", "\uE8D6"];
            Color[] colors = [Color.FromArgb(255, 56, 189, 248), Color.FromArgb(255, 250, 204, 21), Color.FromArgb(255, 226, 232, 240), Color.FromArgb(255, 96, 165, 250), Color.FromArgb(255, 167, 139, 250), Color.FromArgb(255, 74, 222, 128)];
            for (int i = 0; i < icons.Length; i++)
            {
                var iconBorder = new Border { Width = 26, Height = 26, CornerRadius = new CornerRadius(6), Background = new SolidColorBrush(Color.FromArgb(40, 255, 255, 255)) };
                iconBorder.Child = new FontIcon { Glyph = icons[i], FontSize = 13, Foreground = new SolidColorBrush(colors[i]) };
                s.Children.Add(iconBorder);
            }
            b.Child = s;
            return b;
        }

        // 3. CANOPY VISUALIZER
        private UIElement BuildCanopyVisualizerPreview()
        {
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 3, VerticalAlignment = VerticalAlignment.Bottom, Height = 48 };
            int[] heights = [8, 14, 26, 38, 46, 34, 22, 12, 28, 42, 48, 36, 20, 10];
            foreach (var h in heights)
            {
                var bar = new Border
                {
                    Width = 4,
                    Height = h,
                    CornerRadius = new CornerRadius(2),
                    Background = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)),
                    VerticalAlignment = VerticalAlignment.Bottom
                };
                s.Children.Add(bar);
            }
            return s;
        }

        // 4. CANOPY BATTERY
        private UIElement BuildCanopyBatteryPreview()
        {
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8, VerticalAlignment = VerticalAlignment.Center };
            var batteryBorder = new Border
            {
                Width = 44,
                Height = 22,
                CornerRadius = new CornerRadius(3),
                BorderBrush = new SolidColorBrush(Colors.White),
                BorderThickness = new Thickness(1.5),
                Padding = new Thickness(2)
            };
            batteryBorder.Child = new Border { Background = new SolidColorBrush(Color.FromArgb(255, 34, 197, 94)), CornerRadius = new CornerRadius(1.5), Width = 34, HorizontalAlignment = HorizontalAlignment.Left };
            s.Children.Add(batteryBorder);
            s.Children.Add(new TextBlock { Text = "95% CARGANDO", FontSize = 11, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White), VerticalAlignment = VerticalAlignment.Center });
            return s;
        }

        // 5. CANOPY MUSIC
        private UIElement BuildCanopyMusicPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(12, 8, 12, 8),
                Width = 240
            };
            var g = new Grid();
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

            var disc = new Border { Width = 30, Height = 30, CornerRadius = new CornerRadius(15), Background = new SolidColorBrush(Color.FromArgb(255, 236, 72, 153)), Margin = new Thickness(0, 0, 10, 0) };
            disc.Child = new FontIcon { Glyph = "\uE8D6", FontSize = 14, Foreground = new SolidColorBrush(Colors.White) };
            Grid.SetColumn(disc, 0);
            g.Children.Add(disc);

            var sp = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            sp.Children.Add(new TextBlock { Text = "Starboy", FontSize = 12, FontWeight = FontWeights.SemiBold, Foreground = new SolidColorBrush(Colors.White) });
            sp.Children.Add(new TextBlock { Text = "The Weeknd", FontSize = 10, Foreground = new SolidColorBrush(Color.FromArgb(180, 255, 255, 255)) });
            Grid.SetColumn(sp, 1);
            g.Children.Add(sp);

            b.Child = g;
            return b;
        }

        // 6. ILLUSTRO SYSTEM
        private UIElement BuildIllustroSystemPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(10, 6, 10, 6),
                Width = 200
            };
            var s = new StackPanel { Spacing = 3 };
            s.Children.Add(new TextBlock { Text = "SYSTEM MONITOR", FontSize = 9, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)) });
            s.Children.Add(BuildIllustroBar("CPU", "18%", 18));
            s.Children.Add(BuildIllustroBar("RAM", "42%", 42));
            b.Child = s;
            return b;
        }

        private UIElement BuildIllustroBar(string label, string val, int pct)
        {
            var g = new Grid { Margin = new Thickness(0, 1, 0, 1) };
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(35) });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(30) });

            var lbl = new TextBlock { Text = label, FontSize = 9, Foreground = new SolidColorBrush(Color.FromArgb(200, 255, 255, 255)) };
            Grid.SetColumn(lbl, 0); g.Children.Add(lbl);

            var barBg = new Border { Height = 4, Background = new SolidColorBrush(Color.FromArgb(40, 255, 255, 255)), CornerRadius = new CornerRadius(1), Margin = new Thickness(4, 0, 4, 0), VerticalAlignment = VerticalAlignment.Center };
            var barFill = new Border { Height = 4, Background = new SolidColorBrush(Color.FromArgb(255, 2, 132, 199)), CornerRadius = new CornerRadius(1), HorizontalAlignment = HorizontalAlignment.Left, Width = pct * 0.9 };
            barBg.Child = barFill;
            Grid.SetColumn(barBg, 1); g.Children.Add(barBg);

            var valTb = new TextBlock { Text = val, FontSize = 8, Foreground = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Right };
            Grid.SetColumn(valTb, 2); g.Children.Add(valTb);

            return g;
        }

        // 7. ILLUSTRO DISK
        private UIElement BuildIllustroDiskPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(10, 6, 10, 6),
                Width = 200
            };
            var s = new StackPanel { Spacing = 3 };
            s.Children.Add(new TextBlock { Text = "HARD DISK (C:)", FontSize = 9, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)) });
            s.Children.Add(BuildIllustroBar("C:", "124 GB", 48));
            b.Child = s;
            return b;
        }

        // 8. ILLUSTRO DUAL DISK
        private UIElement BuildIllustroDualDiskPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(10, 6, 10, 6),
                Width = 200
            };
            var s = new StackPanel { Spacing = 3 };
            s.Children.Add(new TextBlock { Text = "DUAL DISKS", FontSize = 9, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)) });
            s.Children.Add(BuildIllustroBar("C:", "124 GB", 48));
            s.Children.Add(BuildIllustroBar("D:", "350 GB", 65));
            b.Child = s;
            return b;
        }

        // 9. ILLUSTRO CLOCK
        private UIElement BuildIllustroClockPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(12, 8, 12, 8)
            };
            var s = new StackPanel { Spacing = 2 };
            s.Children.Add(new TextBlock { Text = "17:45:00", FontSize = 20, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Center });
            s.Children.Add(new TextBlock { Text = "Lunes, 12 de Octubre", FontSize = 9, Foreground = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)), HorizontalAlignment = HorizontalAlignment.Center });
            b.Child = s;
            return b;
        }

        // 10. ILLUSTRO NETWORK
        private UIElement BuildIllustroNetworkPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(10, 6, 10, 6),
                Width = 190
            };
            var s = new StackPanel { Spacing = 3 };
            s.Children.Add(new TextBlock { Text = "NETWORK TRAFFIC", FontSize = 9, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)) });
            s.Children.Add(new TextBlock { Text = "↓ IN: 1.25 MB/s", FontSize = 10, Foreground = new SolidColorBrush(Colors.White) });
            s.Children.Add(new TextBlock { Text = "↑ OUT: 340 KB/s", FontSize = 10, Foreground = new SolidColorBrush(Color.FromArgb(180, 255, 255, 255)) });
            b.Child = s;
            return b;
        }

        // 11. ILLUSTRO GOOGLE
        private UIElement BuildIllustroGooglePreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(16),
                Padding = new Thickness(12, 6, 12, 6),
                Width = 220
            };
            var sp = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            sp.Children.Add(new FontIcon { Glyph = "\uE721", FontSize = 13, Foreground = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)) });
            sp.Children.Add(new TextBlock { Text = "Buscar en Google...", FontSize = 11, Foreground = new SolidColorBrush(Color.FromArgb(140, 255, 255, 255)), VerticalAlignment = VerticalAlignment.Center });
            b.Child = sp;
            return b;
        }

        // 12. ILLUSTRO RECYCLE
        private UIElement BuildIllustroRecyclePreview()
        {
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
            var icon = new Border { Width = 36, Height = 36, CornerRadius = new CornerRadius(18), Background = new SolidColorBrush(Color.FromArgb(40, 2, 132, 199)) };
            icon.Child = new FontIcon { Glyph = "\uE74D", FontSize = 16, Foreground = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)) };
            s.Children.Add(icon);
            var sp = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            sp.Children.Add(new TextBlock { Text = "14 Elementos", FontSize = 12, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White) });
            sp.Children.Add(new TextBlock { Text = "182 MB Ocupados", FontSize = 9, Foreground = new SolidColorBrush(Color.FromArgb(180, 255, 255, 255)) });
            s.Children.Add(sp);
            return s;
        }

        // 13. ILLUSTRO WELCOME
        private UIElement BuildIllustroWelcomePreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(10, 6, 10, 6),
                Width = 190
            };
            var s = new StackPanel { Spacing = 2 };
            s.Children.Add(new TextBlock { Text = "BIENVENIDO", FontSize = 10, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)) });
            s.Children.Add(new TextBlock { Text = "illustro Suite Ready", FontSize = 11, Foreground = new SolidColorBrush(Colors.White) });
            b.Child = s;
            return b;
        }

        // 14. MINECRAFT CLOCK
        private UIElement BuildMinecraftClockPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = new SolidColorBrush(Color.FromArgb(100, 74, 222, 128)),
                BorderThickness = new Thickness(1.5),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(14, 8, 14, 8)
            };
            var s = new StackPanel { Spacing = 2 };
            s.Children.Add(new TextBlock { Text = "17:45:00", FontSize = 18, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 74, 222, 128)), HorizontalAlignment = HorizontalAlignment.Center });
            s.Children.Add(new TextBlock { Text = "DAY 1,420 • MINECRAFT", FontSize = 8, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Center });
            b.Child = s;
            return b;
        }

        // 15. MINECRAFT DOCK
        private UIElement BuildMinecraftDockPreview()
        {
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 2, Background = new SolidColorBrush(Color.FromArgb(255, 60, 60, 60)), Padding = new Thickness(3), CornerRadius = new CornerRadius(2) };
            string[] items = ["\uE774", "\uE8B7", "\uE756", "\uE943", "\uE915", "\uE8D6", "\uE710"];
            foreach (var item in items)
            {
                var slot = new Border { Width = 22, Height = 22, Background = new SolidColorBrush(Color.FromArgb(255, 30, 30, 30)), BorderBrush = new SolidColorBrush(Color.FromArgb(255, 100, 100, 100)), BorderThickness = new Thickness(1) };
                slot.Child = new FontIcon { Glyph = item, FontSize = 10, Foreground = new SolidColorBrush(Colors.White) };
                s.Children.Add(slot);
            }
            return s;
        }

        // 16. MINECRAFT BATTERY
        private UIElement BuildMinecraftBatteryPreview()
        {
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
            var lvl = new TextBlock { Text = "95", FontSize = 14, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 74, 222, 128)), VerticalAlignment = VerticalAlignment.Center };
            s.Children.Add(lvl);
            var bar = new Border { Width = 110, Height = 6, Background = new SolidColorBrush(Color.FromArgb(255, 20, 20, 20)), BorderBrush = new SolidColorBrush(Color.FromArgb(255, 60, 60, 60)), BorderThickness = new Thickness(1) };
            bar.Child = new Border { Width = 95, Height = 4, Background = new SolidColorBrush(Color.FromArgb(255, 34, 197, 94)), HorizontalAlignment = HorizontalAlignment.Left };
            s.Children.Add(bar);
            return s;
        }

        // 17. MINECRAFT MUSIC
        private UIElement BuildMinecraftMusicPreview()
        {
            var b = new Border
            {
                Background = new SolidColorBrush(Color.FromArgb(240, 20, 24, 20)),
                BorderBrush = new SolidColorBrush(Color.FromArgb(255, 22, 163, 74)),
                BorderThickness = new Thickness(1.5),
                CornerRadius = new CornerRadius(2),
                Padding = new Thickness(10, 6, 10, 6)
            };
            var s = new StackPanel { Spacing = 1 };
            s.Children.Add(new TextBlock { Text = "NOW PLAYING MUSIC DISC", FontSize = 8, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 74, 222, 128)) });
            s.Children.Add(new TextBlock { Text = "C418 — Cat", FontSize = 12, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White) });
            b.Child = s;
            return b;
        }

        // 18. MINECRAFT VISUALIZER
        private UIElement BuildMinecraftVisualizerPreview()
        {
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 3, VerticalAlignment = VerticalAlignment.Bottom, Height = 42 };
            int[] blocks = [2, 4, 7, 9, 8, 5, 3, 6, 9, 4];
            foreach (var b in blocks)
            {
                var col = new StackPanel { Spacing = 1, VerticalAlignment = VerticalAlignment.Bottom };
                for (int i = 0; i < b; i++)
                {
                    col.Children.Add(new Border { Width = 7, Height = 4, Background = new SolidColorBrush(Color.FromArgb(255, 74, 222, 128)) });
                }
                s.Children.Add(col);
            }
            return s;
        }

        // 19. MOND CLOCK
        private UIElement BuildMondClockPreview()
        {
            var s = new StackPanel { Spacing = 0 };
            s.Children.Add(new TextBlock { Text = "lunes", FontSize = 11, FontStyle = Windows.UI.Text.FontStyle.Italic, Foreground = new SolidColorBrush(Color.FromArgb(255, 244, 63, 94)), HorizontalAlignment = HorizontalAlignment.Center });
            s.Children.Add(new TextBlock { Text = "17:45", FontSize = 28, FontWeight = FontWeights.Normal, Foreground = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Center });
            s.Children.Add(new TextBlock { Text = "12 octubre 2026", FontSize = 9, Foreground = new SolidColorBrush(Color.FromArgb(180, 255, 255, 255)), HorizontalAlignment = HorizontalAlignment.Center });
            return s;
        }

        // 20. MOND PLAYER
        private UIElement BuildMondPlayerPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(16),
                Padding = new Thickness(14, 6, 14, 6)
            };
            var s = new StackPanel { Spacing = 4 };
            s.Children.Add(new TextBlock { Text = "Blinding Lights — The Weeknd", FontSize = 10, Foreground = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Center });
            var ctrls = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 14, HorizontalAlignment = HorizontalAlignment.Center };
            ctrls.Children.Add(new FontIcon { Glyph = "\uE892", FontSize = 12, Foreground = new SolidColorBrush(Colors.White) });
            ctrls.Children.Add(new FontIcon { Glyph = "\uE768", FontSize = 14, Foreground = new SolidColorBrush(Color.FromArgb(255, 244, 63, 94)) });
            ctrls.Children.Add(new FontIcon { Glyph = "\uE893", FontSize = 12, Foreground = new SolidColorBrush(Colors.White) });
            s.Children.Add(ctrls);
            b.Child = s;
            return b;
        }

        // 21. MOND WEATHER
        private UIElement BuildMondWeatherPreview()
        {
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
            s.Children.Add(new FontIcon { Glyph = "\uE753", FontSize = 26, Foreground = new SolidColorBrush(Color.FromArgb(255, 6, 182, 212)) });
            var sp = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            sp.Children.Add(new TextBlock { Text = "22°C", FontSize = 16, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White) });
            sp.Children.Add(new TextBlock { Text = "Soleado", FontSize = 10, Foreground = new SolidColorBrush(Color.FromArgb(180, 255, 255, 255)) });
            s.Children.Add(sp);
            return s;
        }

        // 22. MOND RECYCLE
        private UIElement BuildMondRecyclePreview()
        {
            var g = new Grid { Width = 44, Height = 44 };
            var ring = new Border { Width = 44, Height = 44, CornerRadius = new CornerRadius(22), BorderBrush = new SolidColorBrush(Color.FromArgb(255, 244, 63, 94)), BorderThickness = new Thickness(2.5) };
            g.Children.Add(ring);
            g.Children.Add(new FontIcon { Glyph = "\uE74D", FontSize = 16, Foreground = new SolidColorBrush(Colors.White) });
            return g;
        }

        // 23. MOND SETTINGS
        private UIElement BuildMondSettingsPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(12, 8, 12, 8)
            };
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            s.Children.Add(new FontIcon { Glyph = "\uE713", FontSize = 14, Foreground = new SolidColorBrush(Color.FromArgb(255, 244, 63, 94)) });
            s.Children.Add(new TextBlock { Text = "Formato 24h • Mond", FontSize = 11, Foreground = new SolidColorBrush(Colors.White) });
            b.Child = s;
            return b;
        }

        // 24. MOTIVATION
        private UIElement BuildMotivationPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(30),
                BorderBrush = CreateLiquidGlassBorderBrush(65),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(12, 8, 12, 8),
                Width = 240
            };
            var s = new StackPanel { Spacing = 2 };
            s.Children.Add(new TextBlock { Text = "“Haz de cada día tu obra maestra”", FontSize = 10, FontStyle = Windows.UI.Text.FontStyle.Italic, Foreground = new SolidColorBrush(Colors.White) });
            s.Children.Add(new TextBlock { Text = "— John Wooden", FontSize = 8, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)), HorizontalAlignment = HorizontalAlignment.Right });
            b.Child = s;
            return b;
        }

        // 25. NOTES
        private UIElement BuildNotesPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(30),
                BorderBrush = CreateLiquidGlassBorderBrush(65),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(10, 6, 10, 6),
                Width = 200
            };
            var s = new StackPanel { Spacing = 2 };
            s.Children.Add(new TextBlock { Text = "NOTAS RÁPIDAS", FontSize = 9, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 245, 158, 11)) });
            s.Children.Add(new TextBlock { Text = "✓ Probar widgets nuevos", FontSize = 9, Foreground = new SolidColorBrush(Color.FromArgb(180, 255, 255, 255)) });
            s.Children.Add(new TextBlock { Text = "☐ Personalizar escritorio", FontSize = 9, Foreground = new SolidColorBrush(Colors.White) });
            b.Child = s;
            return b;
        }

        private UIElement BuildDualBarClockPreview()
        {
            var b = new Border
            {
                Background = new SolidColorBrush(Colors.Transparent),
                BorderThickness = new Thickness(0),
                Padding = new Thickness(12, 6, 12, 6)
            };
            var g = new Grid { ColumnSpacing = 16 };
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            var left = new StackPanel();
            left.Children.Add(new TextBlock { Text = DateTime.Now.ToString("HH"), FontSize = 36, FontWeight = FontWeights.ExtraBold, Foreground = new SolidColorBrush(Colors.White) });
            left.Children.Add(new Rectangle { Width = 52, Height = 4.5, RadiusX = 2.5, RadiusY = 2.5, Fill = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Left, Margin = new Thickness(0, 3, 0, 0) });
            Grid.SetColumn(left, 0);
            g.Children.Add(left);

            var right = new StackPanel();
            right.Children.Add(new Border { Width = 52, Height = 4.5, CornerRadius = new CornerRadius(2.5), BorderBrush = new SolidColorBrush(Colors.White), BorderThickness = new Thickness(1.2), Background = new SolidColorBrush(Color.FromArgb(50, 255, 255, 255)), HorizontalAlignment = HorizontalAlignment.Left, Margin = new Thickness(0, 0, 0, 3) });
            right.Children.Add(new TextBlock { Text = DateTime.Now.ToString("mm"), FontSize = 36, FontWeight = FontWeights.ExtraBold, Foreground = new SolidColorBrush(Colors.White) });
            Grid.SetColumn(right, 1);
            g.Children.Add(right);

            b.Child = g;
            return b;
        }

        private UIElement BuildPillsWeatherClockPreview()
        {
            var root = new StackPanel { Spacing = 6, HorizontalAlignment = HorizontalAlignment.Center };
            var r1 = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
            var p1 = new Border { Background = new SolidColorBrush(Colors.White), CornerRadius = new CornerRadius(12), Padding = new Thickness(12, 4, 12, 4) };
            p1.Child = new TextBlock { Text = "Clima en vivo", FontSize = 10, FontWeight = FontWeights.SemiBold, Foreground = new SolidColorBrush(Color.FromArgb(255, 30, 41, 59)) };
            var badge = new Border { Width = 22, Height = 22, CornerRadius = new CornerRadius(11), Background = new SolidColorBrush(Colors.White) };
            badge.Child = new FontIcon { Glyph = "\uE753", FontSize = 10, Foreground = new SolidColorBrush(Color.FromArgb(255, 30, 41, 59)) };
            r1.Children.Add(p1);
            r1.Children.Add(badge);
            root.Children.Add(r1);

            var p2 = new Border { Background = new SolidColorBrush(Colors.White), CornerRadius = new CornerRadius(12), Padding = new Thickness(14, 4, 14, 4) };
            p2.Child = new TextBlock { Text = DateTime.Now.ToString("HH:mm | dddd d, MMM", PreviewCulture), FontSize = 10, FontWeight = FontWeights.SemiBold, Foreground = new SolidColorBrush(Color.FromArgb(255, 30, 41, 59)) };
            root.Children.Add(p2);
            return root;
        }

        private static readonly System.Globalization.CultureInfo PreviewCulture = new("es-ES");

        private UIElement BuildEditorialTodayIsPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(75),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(16),
                Padding = new Thickness(14, 10, 14, 10)
            };
            var s = new StackPanel();
            var bRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 4, Margin = new Thickness(0, 0, 0, 4) };
            var b1 = new Border { Background = new SolidColorBrush(Colors.White), CornerRadius = new CornerRadius(3), Padding = new Thickness(4, 1, 4, 1) };
            b1.Child = new TextBlock { Text = DateTime.Now.ToString("HH"), FontSize = 8, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 15, 23, 42)) };
            var b2 = new Border { Background = new SolidColorBrush(Colors.White), CornerRadius = new CornerRadius(3), Padding = new Thickness(4, 1, 4, 1) };
            b2.Child = new TextBlock { Text = DateTime.Now.ToString("mm"), FontSize = 8, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 15, 23, 42)) };
            bRow.Children.Add(b1);
            bRow.Children.Add(b2);
            s.Children.Add(bRow);

            var day = DateTime.Now.ToString("dddd", PreviewCulture);
            s.Children.Add(new TextBlock { Text = "Hoy es", FontSize = 14, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White) });
            s.Children.Add(new TextBlock { Text = char.ToUpper(day[0]) + day.Substring(1), FontSize = 18, FontWeight = FontWeights.ExtraBold, Foreground = new SolidColorBrush(Colors.White) });
            s.Children.Add(new TextBlock { Text = "CLIMA EN VIVO", FontSize = 8, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(180, 255, 255, 255)) });
            b.Child = s;
            return b;
        }

        private UIElement BuildAppFolderPreview()
        {
            var b = new Border
            {
                Background = new SolidColorBrush(Color.FromArgb(70, 255, 255, 255)),
                BorderBrush = new SolidColorBrush(Color.FromArgb(140, 255, 255, 255)),
                BorderThickness = new Thickness(1.5),
                CornerRadius = new CornerRadius(16),
                Padding = new Thickness(10, 8, 10, 8),
                Width = 140
            };
            var s = new StackPanel { Spacing = 6 };
            s.Children.Add(new TextBlock { Text = "Apps 3x3", FontSize = 10, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Center });

            var g = new Grid { RowSpacing = 4, ColumnSpacing = 4, HorizontalAlignment = HorizontalAlignment.Center };
            g.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            g.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            g.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            Color[] colors = [
                Color.FromArgb(255, 2, 132, 199), Color.FromArgb(255, 245, 158, 11), Color.FromArgb(255, 30, 41, 59),
                Color.FromArgb(255, 59, 130, 246), Color.FromArgb(255, 99, 102, 241), Color.FromArgb(255, 16, 185, 129),
                Color.FromArgb(255, 100, 116, 139), Color.FromArgb(255, 6, 182, 212), Color.FromArgb(255, 71, 85, 105)
            ];

            for (int r = 0; r < 3; r++)
            {
                for (int c = 0; c < 3; c++)
                {
                    int i = r * 3 + c;
                    var t = new Border
                    {
                        Width = 24,
                        Height = 24,
                        CornerRadius = new CornerRadius(6),
                        Background = new SolidColorBrush(colors[i % colors.Length])
                    };
                    Grid.SetRow(t, r);
                    Grid.SetColumn(t, c);
                    g.Children.Add(t);
                }
            }
            s.Children.Add(g);
            b.Child = s;
            return b;
        }

        private UIElement BuildSummitDockPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(10, 6, 10, 6)
            };
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
            string[] g = ["\uE774", "\uEC50", "\uE756", "\uE7BE"];
            foreach (var glyph in g)
            {
                var ib = new Border { Width = 22, Height = 22, CornerRadius = new CornerRadius(5), Background = new SolidColorBrush(Color.FromArgb(40, 255, 255, 255)) };
                ib.Child = new FontIcon { Glyph = glyph, FontSize = 11, Foreground = new SolidColorBrush(Colors.White) };
                s.Children.Add(ib);
            }
            b.Child = s;
            return b;
        }

        private UIElement BuildSummitBatteryPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(30),
                BorderBrush = CreateLiquidGlassBorderBrush(65),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(10, 6, 10, 6),
                Width = 140
            };
            var s = new StackPanel { Spacing = 4 };
            var h = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Stretch };
            h.Children.Add(new TextBlock { Text = "BATTERY", FontSize = 8, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromArgb(255, 16, 185, 129)) });
            s.Children.Add(h);
            var tr = new Border { Height = 4, CornerRadius = new CornerRadius(2), Background = new SolidColorBrush(Color.FromArgb(50, 255, 255, 255)) };
            tr.Child = new Border { Height = 4, CornerRadius = new CornerRadius(2), Background = new SolidColorBrush(Color.FromArgb(255, 16, 185, 129)), Width = 80, HorizontalAlignment = HorizontalAlignment.Left };
            s.Children.Add(tr);
            b.Child = s;
            return b;
        }

        private UIElement BuildSummitMusicPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(10, 6, 10, 6),
                Width = 160
            };
            var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            var ib = new Border { Width = 26, Height = 26, CornerRadius = new CornerRadius(6), Background = new SolidColorBrush(Color.FromArgb(50, 168, 85, 247)) };
            ib.Child = new FontIcon { Glyph = "\uE8D6", FontSize = 12, Foreground = new SolidColorBrush(Color.FromArgb(255, 168, 85, 247)) };
            s.Children.Add(ib);
            var txts = new StackPanel();
            txts.Children.Add(new TextBlock { Text = "Music Player", FontSize = 10, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White) });
            txts.Children.Add(new TextBlock { Text = "Now Playing", FontSize = 8, Foreground = new SolidColorBrush(Color.FromArgb(160, 255, 255, 255)) });
            s.Children.Add(txts);
            b.Child = s;
            return b;
        }

        private UIElement BuildFacadeClockPreview()
        {
            var b = new Border
            {
                Background = CreateLiquidGlassBrush(35),
                BorderBrush = CreateLiquidGlassBorderBrush(70),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(14, 8, 14, 8)
            };
            var s = new StackPanel();
            s.Children.Add(new TextBlock { Text = "10:45", FontSize = 24, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Colors.White) });
            s.Children.Add(new TextBlock { Text = "OCTOBER 12", FontSize = 8, FontWeight = FontWeights.SemiBold, Foreground = new SolidColorBrush(Color.FromArgb(255, 244, 63, 94)) });
            b.Child = s;
            return b;
        }

        private UIElement BuildGenericPreview(DesktopWidgetModel widget)
        {
            var s = new StackPanel { Spacing = 6, HorizontalAlignment = HorizontalAlignment.Center };
            s.Children.Add(new FontIcon { Glyph = widget.IconGlyph, FontSize = 24, Foreground = new SolidColorBrush(Color.FromArgb(255, 56, 189, 248)) });
            s.Children.Add(new TextBlock { Text = widget.Name, FontSize = 11, Foreground = new SolidColorBrush(Colors.White) });
            return s;
        }
    }
}
