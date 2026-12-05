using Microsoft.UI.Xaml.Media;
using WinUIEx;

namespace Lively.UI.WinUI.Views.LockScreen
{
    public sealed partial class LockScreenEditorWindow : WindowEx
    {
        public LockScreenEditorWindow()
        {
            this.InitializeComponent();
            this.Title = "Editor de Vista Previa — Salvapantallas & Widgets (Rainmeter)";
            this.Width = 1260;
            this.Height = 840;
            this.MinWidth = 1040;
            this.MinHeight = 660;
            this.SystemBackdrop = new MicaBackdrop();
            this.Title = "Velvet Desktop - Editor y Vista Previa";
            this.CenterOnScreen();

            contentFrame.Navigate(typeof(LockScreenEditorView), this);
        }
    }
}
