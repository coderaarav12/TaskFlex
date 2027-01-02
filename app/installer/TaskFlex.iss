; Internal installation engine. The only distributed installer is the WPF bootstrapper.
[Setup]
#ifdef TestBuild
AppId=TaskFlex.Sandbox
#else
AppId=TaskFlex.Taskbar
#endif
AppName=TaskFlex
AppVersion={#BuildVersion}
AppPublisher=TaskFlex contributors
AppPublisherURL=https://github.com/coderaarav12/TaskFlex
AppCopyright=Copyright (C) 2026 TaskFlex contributors
DefaultDirName={localappdata}\Programs\TaskFlex
UsePreviousAppDir=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\crates\shell\res\TaskFlex.ico
OutputDir={#Stage}
OutputBaseFilename=Engine
UninstallDisplayIcon={app}\TaskFlex.exe
UninstallDisplayName=TaskFlex
Compression=lzma2/fast
SolidCompression=yes
CloseApplications=no
RestartApplications=no
DisableProgramGroupPage=yes
DisableDirPage=yes
WizardStyle=modern
#ifdef TestBuild
AppMutex=TaskFlexUpdateTest
Uninstallable=no
#else
AppMutex=OrbitDockAaravFalse
#endif

[Files]
Source: "{#Stage}\payload\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

#ifndef TestBuild
[Icons]
Name: "{userprograms}\TaskFlex"; Filename: "{app}\TaskFlex.exe"; WorkingDir: "{app}"

[UninstallRun]
Filename: "{app}\TaskFlex.exe"; Parameters: "--quit"; Flags: runhidden waituntilterminated skipifdoesntexist; RunOnceId: "TaskFlexQuit"

[UninstallDelete]
Type: files; Name: "{userstartup}\TaskFlex.lnk"
Type: files; Name: "{app}\updates.state"
Type: files; Name: "{app}\previous-version.txt"
Type: files; Name: "{app}\updates\TaskFlexSetup.pending.exe"
Type: dirifempty; Name: "{app}\updates"

[Code]
procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Service, Folder, Job: Variant;
  TaskName, ExePath, Value: String;
begin
  if Step <> usUninstall then exit;
  ExePath := ExpandConstant('{app}\TaskFlex.exe');
  TaskName := 'TaskFlex Shell (' + GetUserNameString + ')';
  try
    Service := CreateOleObject('Schedule.Service');
    Service.Connect();
    Folder := Service.GetFolder('\');
    Job := Folder.GetTask(TaskName);
    if CompareText(Job.Definition.Actions.Item(1).Path, ExePath) = 0 then
      Folder.DeleteTask(TaskName, 0);
  except
    Log('No matching TaskFlex task to remove or Task Scheduler unavailable.');
  end;
  if RegQueryStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'TaskFlex Shell', Value) then
    if CompareText(RemoveQuotes(Value), ExePath) = 0 then
      RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'TaskFlex Shell');
end;
#endif
