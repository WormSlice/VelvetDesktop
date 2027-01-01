; Velvet Desktop installer (Inno Setup 6), by QCS. Built by velvet\installer\crear.ps1.
; The program is two executables with nothing else to install: no runtimes, no browser engine.

#define MyAppName "Velvet Desktop"
#ifndef MyAppVersion
  #define MyAppVersion "2.0.0"
#endif
#ifndef Bin
  #define Bin "..\target\release"
#endif
#define MyAppPublisher "Quark Cloud Studios"
#define App "velvet-app.exe"
#define Core "velvet.exe"

[Setup]
AppId={{6B1E2A4C-9D3F-4E7A-B8C5-2F0D1A7E9C31}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL=https://github.com/WormSlice/VelvetDesktop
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
OutputDir=..\target\instalador
OutputBaseFilename=VelvetDesktop_Setup_{#MyAppVersion}_x64
SetupIconFile=..\app\velvet.ico
UninstallDisplayIcon={app}\{#App}
UninstallDisplayName={#MyAppName}
LicenseFile=License\Terminos_QCS.rtf
WizardImageFile=Theme\wizard_large_100.bmp,Theme\wizard_large_200.bmp
WizardSmallImageFile=Theme\wizard_small_100.bmp,Theme\wizard_small_200.bmp
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Velvet is closed by PrepareToInstall, in its own way: it gives Windows its taskbar back.
CloseApplications=no
MinVersion=10.0.18362
DisableWelcomePage=no

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
spanish.StartWithWindows=Abrir Velvet Desktop con Windows
english.StartWithWindows=Start Velvet Desktop with Windows
spanish.DeleteData=¿Quieres borrar también tus fondos, widgets y ajustes de Velvet Desktop?
english.DeleteData=Do you also want to delete your Velvet Desktop wallpapers, widgets and settings?
spanish.StillOpen=Velvet Desktop sigue abierto. Ciérralo desde su icono, junto al reloj, y vuelve a intentarlo.
english.StillOpen=Velvet Desktop is still open. Close it from its icon, next to the clock, and try again.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "startup"; Description: "{cm:StartWithWindows}"

[InstallDelete]
; What 1.x left in this same folder (only when it is there: see HadOld).
Type: files; Name: "{app}\*.dll"; Check: HadOld
Type: files; Name: "{app}\*.json"; Check: HadOld
Type: files; Name: "{app}\*.xml"; Check: HadOld
Type: files; Name: "{app}\Nlog.config"; Check: HadOld
Type: files; Name: "{app}\createdump.exe"; Check: HadOld
Type: files; Name: "{app}\Lively.exe"; Check: HadOld
Type: filesandordirs; Name: "{app}\Assets"; Check: HadOld
Type: filesandordirs; Name: "{app}\Bundle"; Check: HadOld
Type: filesandordirs; Name: "{app}\Plugins"; Check: HadOld
Type: filesandordirs; Name: "{app}\runtimes"; Check: HadOld
; Folders of languages: es, es-ES, fil-PH, sr-Latn, zh-Hans...
Type: filesandordirs; Name: "{app}\??"; Check: HadOld
Type: filesandordirs; Name: "{app}\??-??"; Check: HadOld
Type: filesandordirs; Name: "{app}\???-??"; Check: HadOld
Type: filesandordirs; Name: "{app}\??-????"; Check: HadOld
; From when it was called Wallpaperly.
Type: files; Name: "{app}\Terminos_QuarkL_Cloud.txt"
Type: files; Name: "{autoprograms}\Wallpaperly.lnk"
Type: files; Name: "{autodesktop}\Wallpaperly.lnk"

[Files]
Source: "{#Bin}\{#Core}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Bin}\{#App}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "License\Terminos_QCS.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\licenses\TERCEROS.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#App}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#App}"; Tasks: desktopicon

[Registry]
; Names used by 1.x.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Lively"; Flags: deletevalue
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Wallpaperly"; Flags: deletevalue
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Velvet Desktop"; ValueData: """{app}\{#Core}"""; Flags: uninsdeletevalue; Tasks: startup

[Run]
; Installed by hand: the welcome always shows, even when the settings of a previous time are still there.
Filename: "{app}\{#App}"; Parameters: "welcome"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall skipifsilent
; An update started from the app: it comes back by itself.
Filename: "{app}\{#App}"; Flags: nowait; Check: WizardSilent

[UninstallRun]
Filename: "{app}\{#App}"; Parameters: "--quit"; Flags: runhidden; RunOnceId: "QuitApp"
Filename: "{app}\{#Core}"; Parameters: "--quit"; Flags: runhidden; RunOnceId: "QuitCore"

[Code]
const
  OldMutex = 'LIVELY:DESKTOPWALLPAPERSYSTEM';

var
  Old: Boolean;
  LicenseShown: Boolean;

function HadOld: Boolean;
begin
  Result := Old;
end;

procedure Quit(Name, Arguments: string);
var
  code: Integer;
begin
  if FileExists(ExpandConstant('{app}\') + Name) then
    Exec(ExpandConstant('{app}\') + Name, Arguments, '', SW_HIDE, ewWaitUntilTerminated, code);
end;

{ Everything of ours is asked to close and waited for; nothing is killed. }
function PrepareToInstall(var NeedsRestart: Boolean): string;
var
  i: Integer;
begin
  Result := '';
  Old := FileExists(ExpandConstant('{app}\Lively.exe'));
  Quit('{#App}', '--quit');
  Quit('{#Core}', '--quit');
  if CheckForMutexes(OldMutex) then
  begin
    { Without a running copy this order would open one. }
    Quit('Lively.exe', '--shutdown true');
    for i := 1 to 60 do
    begin
      if not CheckForMutexes(OldMutex) then
        Break;
      Sleep(250);
    end;
    if CheckForMutexes(OldMutex) then
      Result := CustomMessage('StillOpen')
    else
      { Its windows and its watchdog go a moment later. }
      Sleep(2500);
  end;
end;

{ The terms are accepted by the user's own choice: the page always starts on "I do not accept". }
procedure CurPageChanged(CurPageID: Integer);
begin
  if (CurPageID = wpLicense) and (not LicenseShown) then
  begin
    LicenseShown := True;
    WizardForm.LicenseNotAcceptedRadio.Checked := True;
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
