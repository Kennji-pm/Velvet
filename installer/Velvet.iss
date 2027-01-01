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
; Settings, lists and pictures live in the program folder, as do update leftovers.
Type: filesandordirs; Name: "{app}"
; Older copies kept their data in LocalAppData before moving beside the program.
Type: filesandordirs; Name: "{localappdata}\Velvet"
Type: files; Name: "{userprograms}\Velvet.lnk"
Type: files; Name: "{userdesktop}\Velvet.lnk"

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  ApprovedKey = 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run';
  LegacyUninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\Velvet';

var
  HadRunValue: Boolean;
  WasInstalled: Boolean;
  TaskDefaultsApplied: Boolean;
  UninstallPrepared: Boolean;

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

function CloseHelperScript: String;
begin
  Result :=
    '$ErrorActionPreference = "SilentlyContinue"' + #13#10 +
    '$names = "^velvet(\.old|\.new|-setup-\d+)?\.exe$"' + #13#10 +
    '$helpers = "^(powershell|pwsh)\.exe$"' + #13#10 +
    '$pending = ''-File\s+"?[^"\r\n]*\\velvet-(update|remove)-\d+\.ps1''' + #13#10 +
    '$left = 1' + #13#10 +
    'for ($i = 0; $i -lt 60; $i++) {' + #13#10 +
    '  $procs = @()' + #13#10 +
    '  $queried = $false' + #13#10 +
    '  try {' + #13#10 +
    '    $all = @(Get-CimInstance Win32_Process -ErrorAction Stop)' + #13#10 +
    '    $queried = $true' + #13#10 +
    '  } catch {' + #13#10 +
    '    $all = @(Get-Process -ErrorAction SilentlyContinue | ForEach-Object {' + #13#10 +
    '      [pscustomobject]@{ Name = $_.ProcessName + ".exe"; ProcessId = $_.Id; CommandLine = "" }' + #13#10 +
    '    })' + #13#10 +
    '  }' + #13#10 +
    '  $procs = @($all | Where-Object {' + #13#10 +
    '    ($_.Name -match $names) -or (($_.Name -match $helpers) -and ($_.CommandLine -match $pending))' + #13#10 +
    '  })' + #13#10 +
    '  if ($procs.Count -eq 0) {' + #13#10 +
    '    if ($queried) { $left = 0 }' + #13#10 +
    '    break' + #13#10 +
    '  }' + #13#10 +
    '  foreach ($p in $procs) {' + #13#10 +
    '    if ($p.ProcessId -ne $PID) {' + #13#10 +
    '      Stop-Process -Id $p.ProcessId -Force -ErrorAction SilentlyContinue' + #13#10 +
    '    }' + #13#10 +
    '  }' + #13#10 +
    '  if (-not $queried) { break }' + #13#10 +
    '  Start-Sleep -Milliseconds 100' + #13#10 +
    '}' + #13#10 +
    '$tmp = $env:TEMP' + #13#10 +
    'if (-not $tmp) { $tmp = [IO.Path]::GetTempPath() }' + #13#10 +
    'Get-ChildItem -LiteralPath $tmp -Force -File -ErrorAction SilentlyContinue | Where-Object {' + #13#10 +
    '  ($_.Name -match "^velvet-setup-\d+\.exe$") -or ($_.Name -match $pending)' + #13#10 +
    '} | ForEach-Object { Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue }' + #13#10 +
    'exit $left';
end;

function OnlyDigits(const S: String): Boolean;
var
  I: Integer;
begin
  Result := Length(S) > 0;
  for I := 1 to Length(S) do
    if (S[I] < '0') or (S[I] > '9') then
      Result := False;
end;

function NumberedFile(const Name, Prefix, Suffix: String): Boolean;
var
  Lower, Middle: String;
begin
  Result := False;
  Lower := LowerCase(Name);
  if Length(Lower) <= Length(Prefix) + Length(Suffix) then
    exit;
  if (Copy(Lower, 1, Length(Prefix)) <> Prefix) or
     (Copy(Lower, Length(Lower) - Length(Suffix) + 1, Length(Suffix)) <> Suffix) then
    exit;
  Middle := Copy(Lower, Length(Prefix) + 1, Length(Lower) - Length(Prefix) - Length(Suffix));
  Result := OnlyDigits(Middle);
end;

procedure DeleteTempLike(const Dir, Pattern, Prefix, Suffix: String);
var
  FindRec: TFindRec;
begin
  if not FindFirst(Dir + Pattern, FindRec) then
    exit;
  try
    repeat
      if ((FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) = 0) and
         NumberedFile(FindRec.Name, Prefix, Suffix) then
        DeleteFile(Dir + FindRec.Name);
    until not FindNext(FindRec);
  finally
    FindClose(FindRec);
  end;
end;

procedure CleanTempFiles;
var
  Dir: String;
begin
  Dir := GetEnv('TEMP');
  if Dir = '' then
    Dir := GetEnv('TMP');
  if Dir = '' then
    exit;
  if Copy(Dir, Length(Dir), 1) <> '\' then
    Dir := Dir + '\';
  DeleteTempLike(Dir, 'velvet-setup-*.exe', 'velvet-setup-', '.exe');
  DeleteTempLike(Dir, 'velvet-update-*.ps1', 'velvet-update-', '.ps1');
  DeleteTempLike(Dir, 'velvet-remove-*.ps1', 'velvet-remove-', '.ps1');
end;

procedure KillImage(const Image: String);
var
  Code: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM "' + Image + '" /T', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

procedure KillSetupImages;
var
  Dir: String;
  FindRec: TFindRec;
begin
  Dir := GetEnv('TEMP');
  if Dir = '' then
    Dir := GetEnv('TMP');
  if Dir = '' then
    exit;
  if Copy(Dir, Length(Dir), 1) <> '\' then
    Dir := Dir + '\';
  if FindFirst(Dir + 'velvet-setup-*.exe', FindRec) then
  begin
    try
      repeat
        if ((FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) = 0) and
           NumberedFile(FindRec.Name, 'velvet-setup-', '.exe') then
          KillImage(FindRec.Name);
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
end;

procedure PrepareUninstall;
var
  ScriptPath: String;
  RestoreExe: String;
  Code: Integer;
  HelperRan: Boolean;
begin
  // Close every Velvet process first, including guards, update helpers and downloaded setups.
  ScriptPath := ExpandConstant('{tmp}\velvet-uninstall-close.ps1');
  HelperRan := False;
  if SaveStringToFile(ScriptPath, CloseHelperScript, False) then
  begin
    HelperRan := Exec(
      ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
      '-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -WindowStyle Hidden -File "' + ScriptPath + '"',
      '', SW_HIDE, ewWaitUntilTerminated, Code);
    if not HelperRan then
      Log('Could not run the Velvet process cleanup helper.');
    if HelperRan and (Code <> 0) then
      Log('Some Velvet processes could not be closed.');
    DeleteFile(ScriptPath);
  end
  else
    Log('Could not write the Velvet process cleanup helper.');
  // The named processes are cheap to check again and cover a helper that could not run at all.
  KillImage('velvet.exe');
  KillImage('velvet.old.exe');
  KillImage('velvet.new.exe');
  KillSetupImages;
  CleanTempFiles;
  // Give the Windows taskbar back while the program and its data are still there.
  RestoreExe := ExpandConstant('{app}\velvet.exe');
  if FileExists(RestoreExe) then
  begin
    if Exec(RestoreExe, '--restore', ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, Code) then
      Log('Velvet restored the Windows taskbar.')
    else
      Log('Could not restore the Windows taskbar.');
  end;
  // Remove entries left by old copies outside the uninstaller's own bookkeeping.
  RegDeleteValue(HKCU64, RunKey, 'Velvet');
  RegDeleteValue(HKCU64, ApprovedKey, 'Velvet');
  RegDeleteKeyIncludingSubkeys(HKCU64, LegacyUninstallKey);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if (CurUninstallStep = usUninstall) and not UninstallPrepared then
  begin
    UninstallPrepared := True;
    PrepareUninstall;
  end;
end;
