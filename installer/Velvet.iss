; Inno Setup installer for Velvet. Built by .github/workflows/release.yml.
; Installs for the current user; the folder can be chosen and defaults to %LOCALAPPDATA%\Programs\Velvet.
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
#define MyAppCompany "Vastellic Interactive Studios"
#define MyAppAuthor "_kennji"
#define MyAppURL "https://github.com/Kennji-pm/Velvet"

[Setup]
AppId={{6E3D7C2A-4B5F-49A1-9C6E-2A7D1B3E5F90}
AppName={#MyAppName}
AppVersion={#AppVersion}
AppVerName={#MyAppName} {#AppVersion}
AppPublisher={#MyAppCompany}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
AppCopyright=Copyright (C) 2026 {#MyAppAuthor} / {#MyAppCompany}
VersionInfoVersion={#AppVersion}.0
VersionInfoProductVersion={#AppVersion}.0
VersionInfoProductName={#MyAppName}
VersionInfoCompany={#MyAppCompany}
VersionInfoDescription=A shell for Windows 11 by {#MyAppAuthor}
DefaultDirName={localappdata}\Programs\Velvet
DisableDirPage=no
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
Name: "autostart"; Description: "{cm:AutoStartProgram,{#MyAppName}}"; GroupDescription: "{cm:AutoStartProgramGroupDescription}"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#AppSource}"; DestDir: "{app}"; DestName: "velvet.exe"; Flags: ignoreversion
Source: "..\crates\shell\res\velvet.ico"; DestDir: "{app}\resources"; Flags: ignoreversion
Source: "resources\NOTICE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\crates\compose\LICENSE-APACHE"; DestDir: "{app}\licenses"; DestName: "Apache-2.0.txt"; Flags: ignoreversion
Source: "..\crates\compose\LICENSE-MIT"; DestDir: "{app}\licenses"; DestName: "MIT.txt"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Velvet"; Filename: "{app}\velvet.exe"; WorkingDir: "{app}"; IconFilename: "{app}\resources\velvet.ico"
Name: "{userdesktop}\Velvet"; Filename: "{app}\velvet.exe"; WorkingDir: "{app}"; IconFilename: "{app}\resources\velvet.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\velvet.exe"; Description: "{cm:LaunchProgram,Velvet}"; Flags: nowait postinstall skipifsilent

[Registry]
; A copy installed by Velvet's old --install entry used this key. The setup registers its own uninstaller instead.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velvet"; Flags: deletekey
; Start with Windows uses the standard per-user Run entry; Velvet's own switch edits the same value.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Velvet"; ValueData: """{app}\velvet.exe"""; Flags: uninsdeletevalue; Check: WantsAutostart
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Velvet"; Flags: dontcreatekey deletevalue; Check: WantsNoAutostart
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Velvet"; Flags: dontcreatekey uninsdeletevalue
; Clear a stale Task Manager disable switch when enabling startup for the first time.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "Velvet"; Flags: dontcreatekey deletevalue; Check: WantsFreshAutostart
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "Velvet"; Flags: dontcreatekey deletevalue; Check: WantsNoAutostart
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "Velvet"; Flags: dontcreatekey uninsdeletevalue

[UninstallDelete]
Type: files; Name: "{app}\velvet.old.exe"
Type: files; Name: "{app}\velvet.new.exe"
Type: dirifempty; Name: "{app}\resources"
Type: dirifempty; Name: "{app}\licenses"
Type: dirifempty; Name: "{app}"

[Code]
var
  HadRunValue: Boolean;
  WasInstalled: Boolean;
  TaskDefaultsApplied: Boolean;

function InitializeSetup: Boolean;
begin
  WasInstalled :=
    RegKeyExists(HKCU64, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{6E3D7C2A-4B5F-49A1-9C6E-2A7D1B3E5F90}_is1') or
    RegKeyExists(HKCU64, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\Velvet');
  HadRunValue := RegValueExists(HKCU64, 'Software\Microsoft\Windows\CurrentVersion\Run', 'Velvet');
  TaskDefaultsApplied := False;
  Result := True;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if (CurPageID = wpSelectTasks) and not TaskDefaultsApplied then
  begin
    TaskDefaultsApplied := True;
    if WasInstalled then
    begin
      if HadRunValue then
        WizardSelectTasks('autostart')
      else
        WizardSelectTasks('!autostart');
    end;
  end;
end;

function WantsAutostart: Boolean;
begin
  if WizardSilent and WasInstalled then
    Result := HadRunValue
  else
    Result := WizardIsTaskSelected('autostart');
end;

function WantsNoAutostart: Boolean;
begin
  Result := not WantsAutostart;
end;

function WantsFreshAutostart: Boolean;
begin
  Result := WantsAutostart and not HadRunValue;
end;
