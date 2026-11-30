[Setup]
AppId={{8E4C7A2B-3F1D-4A9E-B2C5-1D6F8A9E0C31}
AppName=UniEmu
AppVersion=0.2.0
AppPublisher=JOJIN JOHN
AppPublisherURL=https://github.com/jojin1709/uniemu
AppSupportURL=https://github.com/jojin1709/uniemu/issues
DefaultDirName={localappdata}\Programs\UniEmu
DefaultGroupName=UniEmu
AllowNoIcons=yes
OutputDir=..\dist
OutputBaseFilename=UniEmu-Setup
LicenseFile=..\LICENSE
SetupIconFile=..\crates\launcher\assets\uniemu.ico
WizardImageFile=wizard-large.bmp
WizardSmallImageFile=wizard-small.bmp
UninstallDisplayIcon={app}\UniEmu.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\launcher.exe"; DestDir: "{app}"; DestName: "UniEmu.exe"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\UniEmu"; Filename: "{app}\UniEmu.exe"
Name: "{group}\Uninstall UniEmu"; Filename: "{uninstallexe}"
Name: "{autodesktop}\UniEmu"; Filename: "{app}\UniEmu.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\UniEmu.exe"; Description: "Launch UniEmu"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: string;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    DataDir := ExpandConstant('{localappdata}\UniEmu');
    if DirExists(DataDir) then
    begin
      if MsgBox(
        'Do you also want to delete all UniEmu app data, downloaded emulators, cached cover art, and settings (' + DataDir + ')?' + #13#10#13#10 + 'Your personal game/ROM folders will NOT be deleted.',
        mbConfirmation,
        MB_YESNO or MB_DEFBUTTON2
      ) = IDYES then
      begin
        DelTree(DataDir, True, True, True);
      end;
    end;
  end;
end;
