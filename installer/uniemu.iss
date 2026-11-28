[Setup]
AppId={{8E4C7A2B-3F1D-4A9E-B2C5-1D6F8A9E0C31}
AppName=UniEmu
AppVersion=0.1.0
AppPublisher=JOJIN JOHN
AppPublisherURL=https://github.com/jojin1709/uniemu
AppSupportURL=https://github.com/jojin1709/uniemu/issues
DefaultDirName={autopf}\UniEmu
DefaultGroupName=UniEmu
AllowNoIcons=yes
OutputDir=..\dist
OutputBaseFilename=UniEmu-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\launcher.exe"; DestDir: "{app}"; DestName: "UniEmu.exe"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\UniEmu"; Filename: "{app}\UniEmu.exe"
Name: "{autodesktop}\UniEmu"; Filename: "{app}\UniEmu.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\UniEmu.exe"; Description: "{cm:LaunchProgram,UniEmu}"; Flags: nowait postinstall skipifsilent
