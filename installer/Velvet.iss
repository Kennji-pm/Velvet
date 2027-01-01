; Inno Setup installer for Velvet. Built by .github/workflows/release.yml.
; Installs for the current user under %LOCALAPPDATA%\Programs\Velvet, never Program Files.
#ifndef AppVersion
  #define AppVersion "0.7.1"
#endif
#ifndef AppSource
  #define AppSource "..\target\release\velvet.exe"
#endif
#ifndef OutputDir
  #define OutputDir "..\dist"
#endif

#define MyAppName "Velvet"
#define MyAppPublisher "_kennji"
#define MyAppURL "https://github.com/Kennji-pm/Velvet"

[Setup]
AppId={{6E3D7C2A-4B5F-49A1-9C6E-2A7D1B3E5F90}
AppName={#MyAppName}
AppVersion={#AppVersion}
AppVerName={#MyAppName} {#AppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
VersionInfoVersion={#AppVersion}.0
VersionInfoProductVersion={#AppVersion}.0
VersionInfoProductName={#MyAppName}
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription=A shell for Windows 11
DefaultDirName={localappdata}\Programs\Velvet
DisableDirPage=yes
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=Velvet-Setup-{#AppVersion}
SetupIconFile=..\crates\shell\res\velvet.ico
UninstallDisplayName={#MyAppName}
UninstallDisplayIcon={app}\velvet.exe
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
LicenseFile=..\LICENSE

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#AppSource}"; DestDir: "{app}"; DestName: "velvet.exe"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Velvet"; Filename: "{app}\velvet.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\Velvet"; Filename: "{app}\velvet.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\velvet.exe"; Description: "{cm:LaunchProgram,Velvet}"; Flags: nowait postinstall skipifsilent

[Registry]
; A copy installed by Velvet's old --install entry used this key. The setup registers its own uninstaller instead.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velvet"; Flags: deletekey
; Start with Windows is a setting of Velvet, so its autostart entry goes with the uninstaller.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Velvet"; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "Velvet"; Flags: dontcreatekey uninsdeletevalue

[UninstallDelete]
Type: files; Name: "{app}\velvet.old.exe"
Type: files; Name: "{app}\velvet.new.exe"
Type: dirifempty; Name: "{app}"
