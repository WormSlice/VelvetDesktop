; Velvet Desktop installer (Inno Setup 6), by QCS. Built by tools\build-installer.ps1, which stages the
; self-contained app in Stage\ first: .NET and the Windows App SDK ship inside the program. On top, this setup
; installs what a fresh Windows may lack: the Visual C++ runtime (bundled) and Microsoft Edge WebView2 Runtime
; (fetched from Microsoft only when missing; Windows 11 already has it).

#define MyAppName "Velvet Desktop"
#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif
#define MyAppPublisher "Quark Cloud Studios"
#define MyAppExeName "Lively.exe"
#define WebView2Url "https://go.microsoft.com/fwlink/p/?LinkId=2124703"
#define WebView2Key "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

[Setup]
AppId={{6B1E2A4C-9D3F-4E7A-B8C5-2F0D1A7E9C31}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppCopyright=© 2026 {#MyAppPublisher}
VersionInfoCompany={#MyAppPublisher}
VersionInfoCopyright=© 2026 {#MyAppPublisher}
VersionInfoProductName={#MyAppName}
VersionInfoDescription=Instalador de {#MyAppName}
VersionInfoVersion={#MyAppVersion}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Per-user install by default (no admin prompt); the user may pick all users.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=Output
OutputBaseFilename=VelvetDesktop_Setup_{#MyAppVersion}_x64
SetupIconFile=..\Lively\Lively\appicon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
LicenseFile=License\Terminos_QCS.rtf
WizardImageFile=Theme\wizard_large_100.bmp,Theme\wizard_large_200.bmp
WizardSmallImageFile=Theme\wizard_small_100.bmp,Theme\wizard_small_200.bmp
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Setup and uninstall wait while the app is running.
AppMutex=LIVELY:DESKTOPWALLPAPERSYSTEM
CloseApplications=yes
MinVersion=10.0.18362
DisableWelcomePage=no

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
spanish.StartWithWindows=Iniciar Velvet Desktop con Windows
english.StartWithWindows=Start Velvet Desktop with Windows
spanish.DeleteData=¿Quieres borrar también tus fondos, widgets y ajustes de Velvet Desktop?
english.DeleteData=Do you also want to delete your Velvet Desktop wallpapers, widgets and settings?
spanish.WebView2Title=Descargando Microsoft Edge WebView2
english.WebView2Title=Downloading Microsoft Edge WebView2
spanish.WebView2Desc=Velvet Desktop lo necesita para sus widgets, la isla dinámica y los fondos web. Se descarga de Microsoft.
english.WebView2Desc=Velvet Desktop needs it for its widgets, the Dynamic Island and web wallpapers. It comes from Microsoft.
spanish.WebView2Failed=No se pudo descargar Microsoft Edge WebView2 (¿sin conexión?). Velvet Desktop se instalará igualmente; podrás instalarlo más tarde desde la propia aplicación.
english.WebView2Failed=Microsoft Edge WebView2 could not be downloaded (offline?). Velvet Desktop will be installed anyway; you can install it later from the app.
spanish.InstallingVC=Instalando Microsoft Visual C++ Redistributable...
english.InstallingVC=Installing Microsoft Visual C++ Redistributable...
spanish.InstallingWebView2=Instalando Microsoft Edge WebView2 Runtime...
english.InstallingWebView2=Installing Microsoft Edge WebView2 Runtime...
spanish.VCFailed=No se instaló Microsoft Visual C++ Redistributable (hace falta permiso de administrador). Algunas funciones podrían no funcionar hasta instalarlo.
english.VCFailed=Microsoft Visual C++ Redistributable was not installed (administrator permission is needed). Some features may not work until it is installed.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "startup"; Description: "{cm:StartWithWindows}"

[InstallDelete]
; Left in older installs by a build that copied it: Velvet Desktop does not ship third-party tools.
Type: filesandordirs; Name: "{app}\plugins\TranslucentTB"
; Left by installs from when the app was called Wallpaperly (same AppId, so this setup upgrades them in place).
Type: files; Name: "{app}\Terminos_QuarkL_Cloud.txt"
; Widget Studio was removed from the app.
Type: filesandordirs; Name: "{app}\plugins\UI\widget_studio"
Type: files; Name: "{autoprograms}\Wallpaperly.lnk"
Type: files; Name: "{autodesktop}\Wallpaperly.lnk"

[Files]
Source: "Stage\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "License\Terminos_QCS.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "VC\VC_redist.x64.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall; Check: VCRedistNeedsInstall

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Wallpaperly"; Flags: deletevalue
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Velvet Desktop"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: startup

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall skipifsilent
; An update from inside the app installs silently after the app quit: open it again when done.
Filename: "{app}\{#MyAppExeName}"; Flags: nowait; Check: WizardSilent

[Code]
var
  DownloadPage: TDownloadWizardPage;
  WebView2Downloaded: Boolean;

{ Microsoft Edge WebView2 Runtime, per machine or per user. }
function WebView2Installed: Boolean;
var
  v: string;
begin
  Result :=
    (RegQueryStringValue(HKLM, 'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{#WebView2Key}', 'pv', v) and (v <> '') and (v <> '0.0.0.0')) or
    (RegQueryStringValue(HKCU, 'Software\Microsoft\EdgeUpdate\Clients\{#WebView2Key}', 'pv', v) and (v <> '') and (v <> '0.0.0.0'));
end;

{ Visual C++ 2015-2022 x64 runtime, at least the bundled build (14.36.32532). }
function VCRedistNeedsInstall: Boolean;
var
  installed, major, minor, bld: Cardinal;
begin
  Result := True;
  if RegQueryDWordValue(HKLM64, 'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64', 'Installed', installed) and (installed = 1) and
     RegQueryDWordValue(HKLM64, 'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64', 'Major', major) and
     RegQueryDWordValue(HKLM64, 'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64', 'Minor', minor) and
     RegQueryDWordValue(HKLM64, 'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64', 'Bld', bld) then
    Result := (major < 14) or ((major = 14) and ((minor < 36) or ((minor = 36) and (bld < 32532))));
end;

procedure InitializeWizard;
begin
  DownloadPage := CreateDownloadPage(CustomMessage('WebView2Title'), CustomMessage('WebView2Desc'), nil);
end;

{ The terms are accepted by the user's own choice: the page always starts on "I do not accept". }
var
  LicenseShown: Boolean;

procedure CurPageChanged(CurPageID: Integer);
begin
  if (CurPageID = wpLicense) and (not LicenseShown) then
  begin
    LicenseShown := True;
    WizardForm.LicenseNotAcceptedRadio.Checked := True;
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = wpReady) and (not WebView2Installed) then
  begin
    DownloadPage.Clear;
    DownloadPage.Add('{#WebView2Url}', 'MicrosoftEdgeWebview2Setup.exe', '');
    DownloadPage.Show;
    try
      try
        DownloadPage.Download;
        WebView2Downloaded := True;
      except
        if not WizardSilent then
          MsgBox(CustomMessage('WebView2Failed'), mbInformation, MB_OK);
      end;
    finally
      DownloadPage.Hide;
    end;
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  code: Integer;
begin
  if CurStep <> ssPostInstall then
    Exit;
  if VCRedistNeedsInstall and FileExists(ExpandConstant('{tmp}\VC_redist.x64.exe')) then
  begin
    WizardForm.StatusLabel.Caption := CustomMessage('InstallingVC');
    { The runtime installs for the whole machine: Windows asks for administrator permission. }
    if not ShellExec('runas', ExpandConstant('{tmp}\VC_redist.x64.exe'), '/install /quiet /norestart', '', SW_HIDE, ewWaitUntilTerminated, code)
       or ((code <> 0) and (code <> 1638) and (code <> 3010)) then
      if not WizardSilent then
        MsgBox(CustomMessage('VCFailed'), mbInformation, MB_OK);
  end;
  if WebView2Downloaded and (not WebView2Installed) then
  begin
    WizardForm.StatusLabel.Caption := CustomMessage('InstallingWebView2');
    Exec(ExpandConstant('{tmp}\MicrosoftEdgeWebview2Setup.exe'), '/silent /install', '', SW_HIDE, ewWaitUntilTerminated, code);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  dataDir: string;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    dataDir := ExpandConstant('{localappdata}\Lively Wallpaper');
    if DirExists(dataDir) and (not UninstallSilent) and
       (MsgBox(CustomMessage('DeleteData'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES) then
      DelTree(dataDir, True, True, True);
  end;
end;
