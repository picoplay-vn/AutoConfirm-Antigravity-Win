[Setup]
AppId={{8F4C2A1E-9B7D-4C3A-A1E5-6D2B8F0C4E91}
AppName=Antigravity Auto Confirm
AppVersion=0.3.2
AppPublisher=picoplay-vn
DefaultDirName={autopf}\Antigravity Auto Confirm
DefaultGroupName=Antigravity Auto Confirm
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=AntigravityAutoConfirm-Setup-0.3.2
Compression=lzma
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=yes
SetupIconFile=assets\icon.ico
UninstallDisplayIcon={app}\icon.ico

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Additional shortcuts:"
Name: "startupicon"; Description: "Run automatically in system tray when Windows starts"; GroupDescription: "Startup:"

[Files]
Source: "target\release\antigravity-auto-confirm.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "assets\icon.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Antigravity Auto Confirm"; Filename: "{app}\antigravity-auto-confirm.exe"; IconFilename: "{app}\icon.ico"
Name: "{group}\Uninstall Antigravity Auto Confirm"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Antigravity Auto Confirm"; Filename: "{app}\antigravity-auto-confirm.exe"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon
Name: "{userstartup}\Antigravity Auto Confirm"; Filename: "{app}\antigravity-auto-confirm.exe"; Parameters: "--minimized"; IconFilename: "{app}\icon.ico"; Tasks: startupicon

[Run]
Filename: "{app}\antigravity-auto-confirm.exe"; Description: "Launch Antigravity Auto Confirm now"; Flags: nowait postinstall skipifsilent
