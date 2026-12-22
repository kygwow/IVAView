#ifdef Sandbox
#define Id "IVAViewLifecycleTest"
#define Home "{localappdata}\IVAViewLifecycleTest"
#define Prefix "Software\IVAViewLifecycleTest\"
#define Shortcut "IVA View Lifecycle Test"
#else
#define Id "IVAView"
#define Home "{localappdata}\Programs\IVA"
#define Prefix ""
#define Shortcut "IVA View"
#endif
[Setup]
AppId={#Id}
AppName=IVA View
AppVersion={#Version}
AppPublisher=IVA View
AppPublisherURL=https://github.com/kygwow/IVAView
DefaultDirName={#Home}\View
DisableDirPage=yes
UsePreviousAppDir=no
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesAssociations=yes
CloseApplications=no
RestartApplications=no
SetupIconFile=..\src\IVAView.ico
UninstallDisplayIcon={app}\IVAView.exe
OutputDir={#Output}
OutputBaseFilename=IVA-View-Setup-x64
Compression=lzma2/fast
SolidCompression=yes
WizardStyle=modern
[Files]
Source: "{#Stage}\*"; DestDir: "{app}"; Excludes: "IVAView.exe"; Flags: recursesubdirs ignoreversion
Source: "{#Stage}\IVAView.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Manifest}"; Flags: dontcopy
#ifndef Sandbox
Source: "..\src\IVAView.ico"; DestDir: "{localappdata}\IVA\IVA View Rust\data"; Flags: ignoreversion onlyifdestfileexists uninsneveruninstall; Check: OwnsFileIcon
#endif
#ifdef FailUpgrade
Source: "{tmp}\missing-test-file"; DestDir: "{app}"; Flags: external
#endif
[Icons]
Name: "{userprograms}\{#Shortcut}"; Filename: "{app}\IVAView.exe"; WorkingDir: "{app}"
[Run]
Filename: "{app}\IVAView.exe"; Description: "Launch IVA View"; Flags: postinstall nowait skipifsilent
[Code]
const
  Classes = '{#Prefix}Software\Classes\';
  Registered = '{#Prefix}Software\RegisteredApplications';
  Thumb = '{76042778-7292-4256-B837-3D4EB60420B9}';
  Slot = '\ShellEx\{e357fccd-a995-4576-b01f-234630154e96}';
var
  Completed, Updating, Purge: Boolean;
  Originals, Migrated: TStringList;

function BackupName(I: Integer): String;
begin
  Result := ExpandConstant('{tmp}\view-old-') + IntToStr(I);
end;

procedure SaveOld(Dest: String);
begin
  if FileExists(Dest) then begin
    if not FileCopy(Dest, BackupName(Originals.Count), True) then
      RaiseException('Cannot back up ' + Dest);
    Originals.Add(Dest);
  end;
end;

procedure Migrate(Key, Old, NewValue: String);
begin
  if not RegWriteStringValue(HKCU, Key, '', NewValue) then
    RaiseException('Could not migrate ' + Key);
  Migrated.Add(Key);
  Migrated.Add(Old);
end;

function EqualValue(Key, Name, Value: String): Boolean;
var S: String;
begin
  Result := RegQueryStringValue(HKCU, Key, Name, S) and (CompareText(S, Value) = 0);
end;

function OwnsFileIcon: Boolean;
begin
  Result := EqualValue(Classes + 'IVA.View.Rust.Image\shell\open\command', '', ExpandConstant('"{app}\IVAView.exe" "%1"'));
end;

procedure RemoveValue(Key, Name, Value: String);
begin
  if EqualValue(Key, Name, Value) then RegDeleteValue(HKCU, Key, Name);
end;

procedure Handler(Id, App, Cap: String; Removing: Boolean);
var Key, Cmd, Old, Current, Map, Ext: String;
    Names: TArrayOfString;
    I: Integer;
begin
  Key := Classes + Id;
  Cmd := Key + '\shell\open\command';
  Old := ExpandConstant('"{#Home}\IVAView.exe" "%1"');
  Current := ExpandConstant('"{app}\IVAView.exe" "%1"');
  if not Removing then begin
    if EqualValue(Cmd, '', Old) then
      Migrate(Cmd, Old, Current);
    exit;
  end;
  if not EqualValue(Cmd, '', Current) then exit;
  if App <> '' then begin
    Cap := '{#Prefix}' + Cap;
    Map := Cap + '\FileAssociations';
    if RegGetValueNames(HKCU, Map, Names) then
      for I := 0 to GetArrayLength(Names)-1 do begin
        Ext := Names[I];
        if (Copy(Ext,1,1) = '.') and (Pos('\',Ext) = 0) and EqualValue(Map,Ext,Id) then begin
          RemoveValue(Classes + Ext + '\OpenWithProgids', Id, '');
          RemoveValue(Map, Ext, Id);
        end;
      end;
    RemoveValue(Registered, App, Cap);
    RegDeleteKeyIfEmpty(HKCU, Map);
    if not RegKeyExists(HKCU, Map) then RegDeleteKeyIncludingSubkeys(HKCU, Cap);
  end;
  RegDeleteKeyIncludingSubkeys(HKCU, Key);
end;

procedure Integration(Removing: Boolean);
var Key: String;
begin
  Handler('IVA.View.Rust.Image','IVA View Rust','Software\IVA\IVA View Rust\Capabilities',Removing);
  Handler('Luma16.Image','IVA View','Software\Luma16\Capabilities',Removing);
  Handler('Applications\IVAView.exe','','',Removing);
  Key := Classes + 'CLSID\' + Thumb + '\InprocServer32';
  if Removing then begin
    if EqualValue(Key,'',ExpandConstant('{app}\IVAThumb.dll')) then begin
      RemoveValue(Classes+'.tif'+Slot,'',Thumb);
      RemoveValue(Classes+'.tiff'+Slot,'',Thumb);
      RegDeleteKeyIncludingSubkeys(HKCU,Key);
      RegDeleteKeyIfEmpty(HKCU,Classes+'CLSID\'+Thumb);
    end;
  end else if EqualValue(Key,'',ExpandConstant('{#Home}\IVAThumb.dll')) then
    Migrate(Key, ExpandConstant('{#Home}\IVAThumb.dll'), ExpandConstant('{app}\IVAThumb.dll'));
end;

function InitializeSetup: Boolean;
begin
  Originals := TStringList.Create;
  Migrated := TStringList.Create;
  Updating := ExpandConstant('{param:IVAUPDATE|0}') = '1';
  Result := True;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var Files: TArrayOfString; I: Integer;
begin
  if CompareText(ExpandConstant('{app}'),ExpandConstant('{#Home}\View')) <> 0 then begin
    Result := 'Unexpected application directory. Use the default IVA View location.';
    exit;
  end;
  try
    ExtractTemporaryFile('payload.txt');
    if not LoadStringsFromFile(ExpandConstant('{tmp}\payload.txt'), Files) then
      RaiseException('Missing package inventory');
    for I := 0 to GetArrayLength(Files)-1 do SaveOld(ExpandConstant('{app}\') + Files[I]);
    Integration(False);
#ifndef Sandbox
    if OwnsFileIcon then SaveOld(ExpandConstant('{localappdata}\IVA\IVA View Rust\data\IVAView.ico'));
#endif
  except
    Result := GetExceptionMessage;
  end;
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if Step = ssPostInstall then Completed := True;
end;

procedure DeinitializeSetup;
var Code, I: Integer; Exe: String;
begin
  if not Completed then begin
    for I := 0 to Originals.Count-1 do
      if not FileCopy(BackupName(I), Originals[I], False) then
        Log('Could not restore ' + Originals[I]);
    I := 0;
    while I < Migrated.Count do begin
      RegWriteStringValue(HKCU, Migrated[I], '', Migrated[I+1]);
      I := I + 2;
    end;
  end;
  Originals.Free;
  Migrated.Free;
  if Updating then begin
    Exe := ExpandConstant('{#Home}\View\IVAView.exe');
    if not Completed then
      MsgBox('The update did not finish. Check the installed version before retrying.',mbError,MB_OK);
    if FileExists(Exe) then Exec(Exe,'--iva-restarted',ExtractFileDir(Exe),SW_SHOWNORMAL,ewNoWait,Code);
  end;
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if Step = usUninstall then begin
    if not UninstallSilent then
      Purge := MsgBox('Also remove IVA View settings, favorites and local logs? Choose No to keep them.',mbConfirmation,MB_YESNO or MB_DEFBUTTON2) = IDYES;
    Integration(True);
#ifndef Sandbox
    if Purge then begin
      DeleteFile(ExpandConstant('{userappdata}\IVA\IVA View Rust\config\settings.json'));
      DeleteFile(ExpandConstant('{localappdata}\IVA\IVA View Rust\data\logs\disabled'));
      DelTree(ExpandConstant('{localappdata}\IVA\IVA View Rust\data\logs\session-*.log'),False,True,False);
    end;
#endif
  end;
end;
