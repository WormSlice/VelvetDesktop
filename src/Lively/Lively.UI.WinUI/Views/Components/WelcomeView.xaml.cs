using Lively.Common.Helpers;
using Lively.Grpc.Client;
using Lively.Models;
using Lively.Models.Enums;
using Lively.UI.Shared;
using Lively.UI.Shared.ViewModels;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.UI;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Animation;
using Microsoft.UI.Xaml.Media.Imaging;
using Microsoft.UI.Xaml.Shapes;
using System;
using System.Collections.Generic;
using System.Linq;
using Windows.Foundation;
using VirtualKey = Windows.System.VirtualKey;

namespace Lively.UI.WinUI.Views.Components
{
    public sealed record WelcomeTemplate(string Id, string Name, string Tagline, BitmapImage Preview);

    /// <summary>
    /// The welcome, shown once over the main window. Black velvet with VELVET written on it parts down the
    /// middle; behind it the product runs on a floating screen next to the words. Then the app theme, the mode
    /// (default or optimized for low-resource PCs) and a template, or skip it to build your own.
    /// </summary>
    public sealed partial class WelcomeView : UserControl
    {
        private static readonly (string File, string Title, string Text)[] Shots =
        {
            ("hero", "Widgets e isla", "Reloj, clima, calendario y tu música sobre el fondo."),
            ("koi", "Fondos animados", "Peces koi que nadan de verdad y se pausan cuando juegas."),
            ("widgets", "Más de 160 widgets", "Hora en palabras, citas, semana y música, donde quieras."),
            ("island", "Isla dinámica", "Tus avisos y tu música arriba, sin estorbar."),
            ("tinta", "Estilos completos", "Plantillas como esta, de tinta japonesa, con un clic."),
        };
        private static readonly (string Label, string Kicker, string Title, string Text)[] StepCopy =
        {
            default,
            ("Apariencia", "APARIENCIA", "¿Claro u oscuro?", "Elige cómo se ve Velvet. Lo puedes cambiar cuando quieras en Ajustes."),
            ("Rendimiento", "RENDIMIENTO", "¿Qué tan potente es tu equipo?", "Si tu PC es modesto, el modo optimizado mantiene todo fluido. También se cambia después, en Ajustes."),
            ("Plantilla", "PUNTO DE PARTIDA", "Empieza con un estilo.", "Cada plantilla viste todo el escritorio de una vez. Elige una, o sáltalo y arma el tuyo desde cero."),
        };
        private const int Steps = 4;
        private const int ShotMs = 6500;
        // Inside the 960x540 screen, less its 7 px bezel.
        private const double GlassW = 946, GlassH = 526;
        private const string Word = "VELVET";

        private readonly IUserSettingsClient userSettings = App.Services.GetRequiredService<IUserSettingsClient>();
        private readonly ModsViewModel mods = App.Services.GetRequiredService<ModsViewModel>();
        // Windows "Animation effects" off: everything still works, just without motion.
        private readonly bool motion = new Windows.UI.ViewManagement.UISettings().AnimationsEnabled;
        private readonly DispatcherTimer shotTimer = new() { Interval = TimeSpan.FromMilliseconds(ShotMs) };
        private readonly List<DispatcherQueueTimer> timers = new();
        private readonly Dictionary<UIElement, Storyboard> leaving = new();
        private readonly BitmapImage[] photos, glows;
        private readonly Grid[] frames;
        private readonly Image[] images, ambients;
        private readonly TextBlock[] letters;
        private readonly Button[] indexItems;
        private readonly Rectangle[] indexFills, progressFills;
        private readonly TextBlock[] progressLabels = new TextBlock[Steps - 1];
        private Storyboard copyOut;
        private int top = 1, current = -1, step, shotCount;
        private bool opened, parted, finishing;

        public event EventHandler Finished;

        public WelcomeView()
        {
            InitializeComponent();
            frames = new[] { FrameA, FrameB };
            images = new[] { ImageA, ImageB };
            ambients = new[] { AmbientA, AmbientB };
            photos = Shots.Select(s => new BitmapImage { DecodePixelWidth = 1600, UriSource = Asset(s.File) }).ToArray();
            // A few pixels wide and stretched: the photo turns into soft light behind everything.
            glows = Shots.Select(s => new BitmapImage { DecodePixelWidth = 24, UriSource = Asset(s.File) }).ToArray();
            foreach (var frame in frames)
                frame.Clip = new RectangleGeometry { Rect = new Rect(0, 0, GlassW, GlassH), Transform = new TranslateTransform() };

            letters = Word.Select(c => new TextBlock
            {
                Text = c.ToString(),
                FontFamily = (FontFamily)Resources["Display"],
                FontSize = 84,
                FontWeight = Microsoft.UI.Text.FontWeights.Light,
            }).ToArray();
            foreach (var letter in letters)
                Letters.Children.Add(letter);

            (indexItems, indexFills) = BuildIndex();
            progressFills = BuildProgress();

            foreach (var mask in new FrameworkElement[] { KickerMask, Line1Mask, Line2Mask, StepKickerMask, StepTitleMask })
                Mask(mask);
            Mask(LettersMask, () => !parted);

            Step3.ItemsSource = LayerCatalog.All
                .Select(l => new WelcomeTemplate(l.Id, mods.InstalledMods.FirstOrDefault(m => m.Id == l.Id)?.Name ?? l.Id, l.Tagline, new BitmapImage(new Uri(l.Preview))))
                .ToList();
            SelectTheme((int)userSettings.Settings.ApplicationTheme);
            SelectMode(PerformanceMode.Optimized);
            Show(0);

            shotTimer.Tick += (_, _) => GoToShot((current + 1) % Shots.Length);
            Loaded += (_, _) => Opening();
            Unloaded += (_, _) =>
            {
                shotTimer.Stop();
                timers.ForEach(t => t.Stop());
                foreach (var key in new[] { "ModeMotion", "ScreenFloat" })
                    Res(key).Stop();
            };
        }

        private static Uri Asset(string file) => new($"ms-appx:///Assets/Welcome/{file}.jpg");

        private (Button[], Rectangle[]) BuildIndex()
        {
            var items = new Button[Shots.Length];
            var fills = new Rectangle[Shots.Length];
            for (int i = 0; i < Shots.Length; i++)
            {
                int shot = i;
                Index.ColumnDefinitions.Add(new ColumnDefinition());
                var head = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
                head.Children.Add(new TextBlock { Text = $"{i + 1:00}", FontSize = 12, Opacity = 0.5, VerticalAlignment = VerticalAlignment.Center });
                head.Children.Add(new TextBlock { Text = Shots[i].Title, FontSize = 14, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold });
                var body = new StackPanel { Spacing = 10, Padding = new Thickness(0, 0, 0, 6) };
                body.Children.Add(Bar(out fills[i]));
                body.Children.Add(head);
                body.Children.Add(new TextBlock { Text = Shots[i].Text, FontSize = 12.5, Opacity = 0.6, TextWrapping = TextWrapping.Wrap, MaxLines = 2, TextTrimming = TextTrimming.CharacterEllipsis });
                items[i] = new Button
                {
                    Style = (Style)Resources["Bare"],
                    HorizontalAlignment = HorizontalAlignment.Stretch,
                    VerticalAlignment = VerticalAlignment.Top,
                    Content = body,
                    Opacity = 0.45,
                };
                items[i].Click += (_, _) =>
                {
                    if (shot != current)
                        GoToShot(shot);
                };
                Grid.SetColumn(items[i], i);
                Index.Children.Add(items[i]);
            }
            return (items, fills);
        }

        private Rectangle[] BuildProgress()
        {
            var fills = new Rectangle[Steps - 1];
            for (int i = 0; i < Steps - 1; i++)
            {
                Progress.ColumnDefinitions.Add(new ColumnDefinition());
                var col = new StackPanel { Spacing = 10 };
                col.Children.Add(progressLabels[i] = new TextBlock { Text = $"{i + 1:00}   {StepCopy[i + 1].Label}", FontSize = 12, Opacity = 0.45 });
                col.Children.Add(Bar(out fills[i]));
                Grid.SetColumn(col, i);
                Progress.Children.Add(col);
            }
            return fills;
        }

        /// <summary>A thin track with a white fill that grows from the left.</summary>
        private static Grid Bar(out Rectangle fill)
        {
            var track = new Grid { Height = 2, Background = new SolidColorBrush(ColorHelper.FromArgb(0x33, 0xFF, 0xFF, 0xFF)) };
            track.Children.Add(fill = new Rectangle
            {
                Fill = new SolidColorBrush(Colors.White),
                RenderTransform = new CompositeTransform { ScaleX = 0 },
                RenderTransformOrigin = new Point(0, 0.5),
            });
            return track;
        }

        /// <summary>Clips to the element's box (with room for accents and descenders), so text can rise out of nowhere.</summary>
        private static void Mask(FrameworkElement el, Func<bool> on = null) =>
            el.SizeChanged += (_, e) => el.Clip = on?.Invoke() == false ? null
                : new RectangleGeometry { Rect = new Rect(-40, -8, e.NewSize.Width + 80, e.NewSize.Height + 22) };

        #region Opening and slideshow

        private void Opening()
        {
            Focus(FocusState.Programmatic);
            var amb = Xf(AmbientPhotos);
            amb.ScaleX = amb.ScaleY = 1.12;
            GoToShot(0);
            if (!motion)
            {
                Curtain.Visibility = Visibility.Collapsed;
                opened = parted = true;
                IntroIn(0);
                shotTimer.Start();
                return;
            }
            Res("ModeMotion").Begin();

            // The name rises letter by letter out of the velvet, a seam of light opens down the middle...
            Play(Tw(WordLogo, "o", 0, 1, 700, 150), Tw(WordLogo, "s", 0.6, 1, 1100, 150, Pop(0.5)));
            for (int i = 0; i < letters.Length; i++)
                Play(Tw(letters[i], "y", 130, 0, 1150, 380 + i * 70), Tw(letters[i], "o", 0, 1, 400, 380 + i * 70));
            Play(Tw(WordSub, "o", 0, 0.8, 900, 1100), Tw(WordSub, "y", 14, 0, 1000, 1100), Tw(WordStudio, "o", 0, 0.45, 900, 1300));
            Play(Tw(CurtainSeam, "sy", 0, 1, 800, 1850), Tw(CurtainSeam, "o", 0, 1, 300, 1850));
            // ...and the curtain parts, tearing the name in two.
            At(2550, Part);
        }

        private void Part()
        {
            if (finishing)
                return;
            parted = true;
            LettersMask.Clip = null;
            double w = Stage.ActualWidth / 2 + 80;
            var open = Play(
                Tw(CurtainL, "x", 0, -w, 1500, 0, InOut()), Tw(CurtainR, "x", 0, w, 1500, 0, InOut()),
                Tw(CurtainSeam, "sx", 1, 90, 800, 0), Tw(CurtainSeam, "o", 1, 0, 700, 50),
                Tw(WordLogo, "o", 1, 0, 350, 0, In()), Tw(WordLogo, "s", 1, 0.85, 450, 0, In()),
                Tw(WordSub, "o", 0.8, 0, 300), Tw(WordStudio, "o", 0.45, 0, 300));
            for (int i = 0; i < letters.Length; i++)
                Play(Tw(letters[i], "x", 0, i < letters.Length / 2 ? -w : w, 1500, 0, InOut()));
            open.Completed += (_, _) =>
            {
                Curtain.Visibility = Visibility.Collapsed;
                opened = true;
                if (!finishing)
                    shotTimer.Start();
            };
            IntroIn(250);
        }

        private void IntroIn(double d)
        {
            Play(
                Tw(Ambient, "o", 0, 1, 1800, d),
                Tw(Kicker, "y", 44, 0, 1000, d + 300),
                Tw(Line1, "y", 140, 0, 1300, d + 380),
                Tw(Line2, "y", 140, 0, 1300, d + 500),
                Tw(Lead, "y", 24, 0, 1100, d + 750), Tw(Lead, "o", 0, 0.72, 900, d + 750),
                Tw(Cta, "y", 24, 0, 1100, d + 900), Tw(Cta, "o", 0, 1, 800, d + 900),
                Tw(Header, "y", -12, 0, 1000, d + 800), Tw(Header, "o", 0, 1, 900, d + 800),
                Tw(ScreenHost, "x", 240, 0, 1800, d + 150), Tw(ScreenHost, "o", 0, 1, 900, d + 150),
                Anim(ScreenTilt, "RotationY", v => ScreenTilt.RotationY = v, -50, -16, 2000, d + 150),
                Anim(ScreenTilt, "RotationX", v => ScreenTilt.RotationX = v, 14, 4, 2000, d + 150))
                .Completed += (_, _) => Float(true);
            for (int i = 0; i < indexItems.Length; i++)
                Play(Tw(indexItems[i], "y", 20, 0, 900, d + 1050 + i * 70), Tw(indexItems[i], "o", 0, i == current ? 1 : 0.45, 700, d + 1050 + i * 70));
        }

        /// <summary>The screen drifts a few degrees back and forth while the intro is up.</summary>
        private void Float(bool on)
        {
            if (on && motion && step == 0 && !finishing)
                Res("ScreenFloat").Begin();
            else if (!on)
                Res("ScreenFloat").Stop();
        }

        /// <summary>Wipes the screen to another photo with a line of light on the edge, and follows it in the index and the glow.</summary>
        private void GoToShot(int s)
        {
            bool first = current < 0;
            int next = 1 - top;
            current = s;
            images[next].Source = photos[s];
            ambients[next].Source = glows[s];
            Canvas.SetZIndex(frames[next], 1);
            Canvas.SetZIndex(frames[top], 0);

            double dir = shotCount++ % 2 == 0 ? 1 : -1, life = ShotMs + 2500;
            Play(Tw(images[next], "s", 1.14, 1.0, life, 0, Linear()), Tw(images[next], "x", 22 * dir, -10 * dir, life, 0, Linear()));
            var clip = (TranslateTransform)((RectangleGeometry)frames[next].Clip).Transform;
            // Once the new photo covers the screen, the one after it decodes in the frame underneath.
            int back = 1 - next, after = (s + 1) % Shots.Length;
            if (first || !motion)
            {
                clip.X = 0;
                images[back].Source = photos[after];
            }
            else
            {
                Play(Anim(clip, "X", v => clip.X = v, -GlassW, 0, 1200, 0, Smooth()),
                     Tw(Seam, "x", 0, GlassW, 1200, 0, Smooth()), Tw(Seam, "o", 1, 0, 350, 1050, hold: 1))
                    .Completed += (_, _) =>
                    {
                        if (current == s && top == next)
                            images[back].Source = photos[after];
                    };
            }
            Play(Tw(ambients[next], "o", 0, 1, first ? 1 : 1500), Tw(ambients[top], "o", ambients[top].Opacity, 0, 1500));
            top = next;

            for (int i = 0; i < indexItems.Length; i++)
            {
                if (!first)
                    Play(Tw(indexItems[i], "o", indexItems[i].Opacity, i == s ? 1 : 0.45, 500));
                if (i == s)
                    Play(Tw(indexFills[i], "sx", 0, 1, ShotMs, first ? 3800 : 0, Linear()));
                else
                    Xf(indexFills[i]).ScaleX = i < s ? 1 : 0;
            }
            // A click restarts the count, so the chosen photo gets its full time.
            if (shotTimer.IsEnabled)
            {
                shotTimer.Stop();
                shotTimer.Start();
            }
        }

        private void Stage_PointerMoved(object sender, PointerRoutedEventArgs e)
        {
            if (!motion || Stage.ActualWidth < 1)
                return;
            // Parallax: the screen leans away from the mouse, the light behind it the other way.
            var p = e.GetCurrentPoint(Stage).Position;
            double nx = p.X / Stage.ActualWidth - 0.5, ny = p.Y / Stage.ActualHeight - 0.5;
            var screen = Xf(ScreenBox);
            screen.TranslateX = -nx * 26;
            screen.TranslateY = -ny * 18;
            var amb = Xf(AmbientPhotos);
            amb.TranslateX = nx * 50;
            amb.TranslateY = ny * 34;
        }

        #endregion

        #region Steps

        private UIElement Choice(int index) => index switch { 1 => Step1, 2 => Step2, 3 => Step3, _ => null };

        private void Show(int index)
        {
            int prev = step;
            step = index;
            SkipText.Text = index == 0 ? "Saltar introducción" : index == Steps - 1 ? "Omitir, crearé el mío" : "Saltar configuración";
            NextButton.Content = index < Steps - 1 ? "Siguiente" : Step3.SelectedItem != null ? "Usar plantilla" : "Terminar";
            for (int i = 0; i < progressFills.Length; i++)
            {
                double target = i < index ? 1 : 0, now = Xf(progressFills[i]).ScaleX;
                if (now != target)
                    Play(Tw(progressFills[i], "sx", now, target, 800, 0));
                progressLabels[i].Opacity = i + 1 == index ? 1 : 0.45;
            }
            if (index == prev)
                return;

            if (prev == 0)
            {
                IntroOut();
                SetupIn(index, 380);
            }
            else if (index == 0)
            {
                SetupOut();
                IntroBack(200);
            }
            else
            {
                StepSwap(prev, index);
            }
        }

        private void IntroOut()
        {
            Intro.IsHitTestVisible = false;
            shotTimer.Stop();
            Float(false);
            var sb = Play(
                Tw(Kicker, "y", 0, -44, 500, 0, In()), Tw(Line1, "y", 0, -140, 600, 40, In()), Tw(Line2, "y", 0, -140, 600, 90, In()),
                Tw(Lead, "o", 0.72, 0, 300), Tw(Cta, "o", 1, 0, 300), Tw(Index, "o", 1, 0, 300),
                Tw(ScreenHost, "x", 0, 260, 800, 0, In()), Tw(ScreenHost, "o", 1, 0, 500, 250),
                Anim(ScreenTilt, "RotationY", v => ScreenTilt.RotationY = v, -16, -42, 800, 0, In()),
                Tw(Ambient, "o", 1, 0.5, 900));
            Leaving(Intro, sb, () => step != 0);
        }

        private void IntroBack(double d)
        {
            Arrive(Intro);
            Play(
                Tw(Kicker, "y", 44, 0, 900, d), Tw(Line1, "y", 140, 0, 1100, d + 60), Tw(Line2, "y", 140, 0, 1100, d + 140),
                Tw(Lead, "o", 0, 0.72, 700, d + 250), Tw(Cta, "o", 0, 1, 700, d + 320), Tw(Index, "o", 0, 1, 700, d + 400),
                Tw(ScreenHost, "x", 260, 0, 1300, d + 100), Tw(ScreenHost, "o", 0, 1, 700, d + 100),
                Anim(ScreenTilt, "RotationY", v => ScreenTilt.RotationY = v, -42, -16, 1300, d + 100),
                Tw(Ambient, "o", 0.5, 1, 900))
                .Completed += (_, _) => Float(true);
            shotTimer.Start();
        }

        private void SetupIn(int index, double d)
        {
            Arrive(Setup);
            Setup.Opacity = 1;
            Xf(Setup).TranslateX = 0;
            SetStepCopy(index);
            Play(
                Tw(StepNumber, "x", -50, 0, 1100, d), Tw(StepNumber, "o", 0, 0.07, 900, d),
                Tw(StepKicker, "y", 44, 0, 1000, d + 60), Tw(StepTitle, "y", 140, 0, 1200, d + 120),
                Tw(StepText, "y", 20, 0, 1000, d + 300), Tw(StepText, "o", 0, 0.68, 800, d + 300),
                Tw(SetupFooter, "y", 24, 0, 1000, d + 450), Tw(SetupFooter, "o", 0, 1, 700, d + 450));
            PanelIn(Choice(index), 1, d + 150);
        }

        private void SetupOut()
        {
            Setup.IsHitTestVisible = false;
            Leaving(Setup, Play(Tw(Setup, "o", 1, 0, 350, 0, In()), Tw(Setup, "x", 0, 80, 450, 0, In())), () => step == 0);
        }

        /// <summary>The words leave the way they go (up when moving on, down when going back) and the next ones follow.</summary>
        private void StepSwap(int prev, int index)
        {
            int dir = index > prev ? 1 : -1;
            PanelOut(Choice(prev), dir);
            PanelIn(Choice(index), dir, 260);
            var sb = copyOut = Play(
                Tw(StepKicker, "y", 0, -44 * dir, 400, 0, In()), Tw(StepTitle, "y", 0, -140 * dir, 450, 30, In()),
                Tw(StepText, "o", 0.68, 0, 250), Tw(StepNumber, "o", 0.07, 0, 300), Tw(StepNumber, "x", 0, -40 * dir, 400, 0, In()));
            sb.Completed += (_, _) =>
            {
                if (copyOut != sb)
                    return;
                SetStepCopy(index);
                Play(
                    Tw(StepKicker, "y", 44 * dir, 0, 900), Tw(StepTitle, "y", 140 * dir, 0, 1100, 40),
                    Tw(StepText, "o", 0, 0.68, 700, 150), Tw(StepNumber, "x", 40 * dir, 0, 1000), Tw(StepNumber, "o", 0, 0.07, 800));
            };
        }

        private void SetStepCopy(int index)
        {
            StepNumber.Text = $"{index:00}";
            StepKicker.Text = StepCopy[index].Kicker;
            StepTitle.Text = StepCopy[index].Title;
            StepText.Text = StepCopy[index].Text;
        }

        private void PanelIn(UIElement panel, int dir, double d)
        {
            Arrive(panel);
            panel.Opacity = 1;
            Xf(panel).TranslateX = 0;
            var cards = panel is Panel p ? p.Children.ToArray() : new[] { panel };
            for (int i = 0; i < cards.Length; i++)
            {
                double at = d + i * 80;
                Play(Tw(cards[i], "x", 80 * dir, 0, 1000, at), Tw(cards[i], "o", 0, 1, 500, at));
            }
        }

        private void PanelOut(UIElement panel, int dir)
        {
            panel.IsHitTestVisible = false;
            Leaving(panel, Play(Tw(panel, "x", 0, -70 * dir, 400, 0, In()), Tw(panel, "o", 1, 0, 300)), () => Choice(step) != panel);
        }

        /// <summary>Collapses the element when its exit ends, unless it was called back meanwhile.</summary>
        private void Leaving(UIElement el, Storyboard sb, Func<bool> stillGone)
        {
            leaving[el] = sb;
            sb.Completed += (_, _) =>
            {
                if (leaving.TryGetValue(el, out var s) && s == sb)
                {
                    leaving.Remove(el);
                    if (stillGone())
                        el.Visibility = Visibility.Collapsed;
                }
            };
        }

        private void Arrive(UIElement el)
        {
            if (leaving.Remove(el, out var sb))
                sb.Stop();
            el.Visibility = Visibility.Visible;
            el.IsHitTestVisible = true;
        }

        private void SelectTheme(int index)
        {
            ThemeAuto.IsChecked = index == 0;
            ThemeLight.IsChecked = index == 1;
            ThemeDark.IsChecked = index == 2;
        }

        private void SelectMode(bool optimized)
        {
            ModeDefault.IsChecked = !optimized;
            ModeOptimized.IsChecked = optimized;
        }

        private void Theme_Click(object sender, RoutedEventArgs e)
        {
            int index = int.Parse((string)((ToggleButton)sender).Tag);
            SelectTheme(index);
            if (userSettings.Settings.ApplicationTheme != (AppTheme)index)
            {
                userSettings.Settings.ApplicationTheme = (AppTheme)index;
                userSettings.Save<SettingsModel>();
            }
            // Live on the app behind (the welcome itself stays dark), without restarting it: saving the theme no longer
            // restarts the window, so the welcome is not cut short. Dialogs follow from the next start.
            if (XamlRoot?.Content is FrameworkElement root)
                root.RequestedTheme = index switch { 1 => ElementTheme.Light, 2 => ElementTheme.Dark, _ => ElementTheme.Default };
        }

        private void Mode_Click(object sender, RoutedEventArgs e)
        {
            bool optimized = (string)((ToggleButton)sender).Tag == "1";
            SelectMode(optimized);
            PerformanceMode.Optimized = optimized;
        }

        private void Templates_SelectionChanged(object sender, SelectionChangedEventArgs e) => Show(step);

        private void Back_Click(object sender, RoutedEventArgs e) => Show(Math.Max(0, step - 1));

        private void Next_Click(object sender, RoutedEventArgs e)
        {
            if (step < Steps - 1)
            {
                Show(step + 1);
                return;
            }
            if (Step3.SelectedItem is WelcomeTemplate t && mods.InstalledMods.FirstOrDefault(m => m.Id == t.Id) is DesktopModModel layer && !layer.IsEnabled)
            {
                // Widgets lay out in DIP of the primary screen.
                var bounds = Microsoft.UI.Windowing.DisplayArea.Primary.OuterBounds;
                double scale = XamlRoot?.RasterizationScale ?? 1.0;
                mods.ToggleMod(layer, bounds.Width / scale, bounds.Height / scale);
            }
            Finish();
        }

        private void Skip_Click(object sender, RoutedEventArgs e) => Finish();

        private void Welcome_KeyDown(object sender, KeyRoutedEventArgs e)
        {
            if (e.Key == VirtualKey.Escape)
                Finish();
            else if (e.Key == VirtualKey.Enter && opened && !finishing)
                Next_Click(this, null);
            else
                return;
            e.Handled = true;
        }

        /// <summary>The velvet closes over the setup with the logo on it, then lifts off the app.</summary>
        private void Finish()
        {
            if (finishing)
                return;
            finishing = true;
            PerformanceMode.Welcomed = true;
            shotTimer.Stop();
            IsHitTestVisible = false;
            void Done() => Finished?.Invoke(this, EventArgs.Empty);
            if (!motion)
            {
                Done();
                return;
            }
            if (!opened)
            {
                // Skipped during the opening: the velvet is still closed.
                Play(Tw(Stage, "o", 1, 0, 450, 0, In())).Completed += (_, _) => Done();
                return;
            }
            double w = Stage.ActualWidth / 2 + 80;
            foreach (var letter in letters)
                letter.Opacity = 0;
            WordSub.Opacity = WordStudio.Opacity = CurtainSeam.Opacity = 0;
            Curtain.Visibility = Visibility.Visible;
            Curtain.IsHitTestVisible = false;
            Play(
                Tw(CurtainL, "x", -w, 0, 750, 0, InOut()), Tw(CurtainR, "x", w, 0, 750, 0, InOut()),
                Tw(WordLogo, "o", 0, 1, 400, 500), Tw(WordLogo, "s", 0.8, 1, 700, 500, Pop(0.4)))
                .Completed += (_, _) => Play(Tw(Stage, "o", 1, 0, 500, 200, In())).Completed += (_, _) => Done();
        }

        #endregion

        #region Tweens

        private Storyboard Res(string key) => (Storyboard)Resources[key];

        private void At(double ms, Action action)
        {
            var t = DispatcherQueue.CreateTimer();
            t.Interval = TimeSpan.FromMilliseconds(ms);
            t.IsRepeating = false;
            t.Tick += (_, _) =>
            {
                timers.Remove(t);
                action();
            };
            timers.Add(t);
            t.Start();
        }

        private static CompositeTransform Xf(UIElement el)
        {
            if (el.RenderTransform is CompositeTransform t)
                return t;
            t = new CompositeTransform();
            el.RenderTransform = t;
            el.RenderTransformOrigin = new Point(0.5, 0.5);
            return t;
        }

        /// <summary>One tween of opacity (o), move (x, y) or scale (s, sx, sy) of an element.</summary>
        private IEnumerable<Timeline> Tw(UIElement el, string what, double from, double to, double ms, double delay = 0, EasingFunctionBase ease = null, double? hold = null)
        {
            var t = Xf(el);
            return what switch
            {
                "o" => Anim(el, "Opacity", v => el.Opacity = v, from, to, ms, delay, ease, hold),
                "x" => Anim(t, "TranslateX", v => t.TranslateX = v, from, to, ms, delay, ease, hold),
                "y" => Anim(t, "TranslateY", v => t.TranslateY = v, from, to, ms, delay, ease, hold),
                "sx" => Anim(t, "ScaleX", v => t.ScaleX = v, from, to, ms, delay, ease, hold),
                "sy" => Anim(t, "ScaleY", v => t.ScaleY = v, from, to, ms, delay, ease, hold),
                _ => Anim(t, "ScaleX", v => t.ScaleX = v, from, to, ms, delay, ease, hold)
                    .Concat(Anim(t, "ScaleY", v => t.ScaleY = v, from, to, ms, delay, ease, hold)),
            };
        }

        /// <summary>
        /// One tween of any double property. The end value is also set as the base value and the animation does not
        /// hold, so nothing snaps back when a storyboard ends or is replaced; the start value (or <paramref name="hold"/>)
        /// is held through the delay, so staggered items stay hidden until their turn.
        /// </summary>
        private IEnumerable<Timeline> Anim(DependencyObject target, string property, Action<double> set, double from, double to, double ms, double delay = 0, EasingFunctionBase ease = null, double? hold = null)
        {
            if (!motion)
            {
                ms = 1;
                delay = 0;
            }
            set(to);
            var a = new DoubleAnimationUsingKeyFrames { FillBehavior = FillBehavior.Stop, EnableDependentAnimation = true };
            a.KeyFrames.Add(new DiscreteDoubleKeyFrame { KeyTime = TimeSpan.Zero, Value = hold ?? from });
            if (delay > 0)
                a.KeyFrames.Add(new DiscreteDoubleKeyFrame { KeyTime = TimeSpan.FromMilliseconds(delay), Value = from });
            a.KeyFrames.Add(new EasingDoubleKeyFrame
            {
                KeyTime = TimeSpan.FromMilliseconds(delay + ms),
                Value = to,
                EasingFunction = ease ?? new ExponentialEase { EasingMode = EasingMode.EaseOut, Exponent = 5 },
            });
            Storyboard.SetTarget(a, target);
            Storyboard.SetTargetProperty(a, property);
            yield return a;
        }

        private static Storyboard Play(params IEnumerable<Timeline>[] parts)
        {
            var sb = new Storyboard();
            foreach (var part in parts)
                foreach (var t in part)
                    sb.Children.Add(t);
            sb.Begin();
            return sb;
        }

        private static EasingFunctionBase Linear() => new PowerEase { Power = 1 };

        private static EasingFunctionBase In() => new CubicEase { EasingMode = EasingMode.EaseIn };

        private static EasingFunctionBase InOut() => new ExponentialEase { EasingMode = EasingMode.EaseInOut, Exponent = 6 };

        private static EasingFunctionBase Smooth() => new QuinticEase { EasingMode = EasingMode.EaseInOut };

        private static EasingFunctionBase Pop(double amplitude) => new BackEase { EasingMode = EasingMode.EaseOut, Amplitude = amplitude };

        #endregion
    }
}
