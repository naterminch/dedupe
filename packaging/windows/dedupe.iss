; Inno Setup 6 script for the per-user dedupe installer.
; Built by packaging/windows/package.ps1, which passes AppVersion,
; VersionInfoVersion and OutputName on the ISCC command line.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef VersionInfoVersion
  #define VersionInfoVersion "0.0.0.0"
#endif
#ifndef OutputName
  #define OutputName "dedupe-setup"
#endif

[Setup]
AppId=com.naterminch.dedupe
AppName=dedupe
AppVersion={#AppVersion}
VersionInfoVersion={#VersionInfoVersion}
AppPublisher=naterminch
AppPublisherURL=https://github.com/naterminch/dedupe
AppSupportURL=https://github.com/naterminch/dedupe/issues
AppUpdatesURL=https://github.com/naterminch/dedupe/releases
DefaultDirName={localappdata}\Programs\dedupe
DefaultGroupName=dedupe
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\..\dist
OutputBaseFilename={#OutputName}
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\dedupe.exe
LicenseFile=..\..\LICENSE
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
SetupLogging=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\staging\dedupe\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\dedupe"; Filename: "{app}\dedupe.exe"; AppUserModelID: "com.naterminch.dedupe"
Name: "{autodesktop}\dedupe"; Filename: "{app}\dedupe.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\dedupe.exe"; Description: "{cm:LaunchProgram,dedupe}"; Flags: nowait postinstall skipifsilent
