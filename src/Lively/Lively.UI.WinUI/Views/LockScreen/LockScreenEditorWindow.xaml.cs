using Microsoft.UI.Xaml.Media;
using WinUIEx;

namespace Lively.UI.WinUI.Views.LockScreen
{
    public sealed partial class LockScreenEditorWindow : WindowEx
    {
        public LockScreenEditorWindow()
        {
            this.InitializeComponent();
            this.Title = "Editor y Vista Previa de Pantalla de Bloqueo";
            this.Width = 1260;
            this.Height = 840;
            this.MinWidth = 1040;
            this.MinHeight = 660;
            this.SystemBackdrop = new MicaBackdrop();
            this.CenterOnScreen();

            contentFrame.Navigate(typeof(LockScreenEditorView), this);
        }
    }
}
