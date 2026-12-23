; TintForge installer (Inno Setup 6). Installs for the current user; no administrator rights needed.
; No file associations, services or startup entries are registered.

#ifndef AppVersion
  #define AppVersion "1.0.2"
#endif
; Where cargo put the build (scripts\package.ps1 passes CARGO_TARGET_DIR when it is set).
#ifndef TargetDir
  #define TargetDir "..\target"
#endif

[Setup]
AppId={{AAFEBA52-1999-4C98-AD8B-1F2CBBE66734}
AppName=TintForge
AppVersion={#AppVersion}
AppVerName=TintForge {#AppVersion}
AppPublisher=Zheer Khalid
AppPublisherURL=https://zheer.dev
AppSupportURL=https://github.com/zheerkhalid/tintforge
AppUpdatesURL=https://github.com/zheerkhalid/tintforge/releases
DefaultDirName={autopf}\TintForge
DefaultGroupName=TintForge
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=TintForge-Setup
SetupIconFile={#TargetDir}\tintforge.ico
UninstallDisplayIcon={app}\TintForge.exe
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
LicenseFile=..\LICENSE
VersionInfoVersion={#AppVersion}
VersionInfoCompany=Zheer Khalid (zheer.dev)
VersionInfoDescription=TintForge Setup

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#TargetDir}\release\TintForge.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{group}\TintForge"; Filename: "{app}\TintForge.exe"
Name: "{group}\Uninstall TintForge"; Filename: "{uninstallexe}"
Name: "{autodesktop}\TintForge"; Filename: "{app}\TintForge.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\TintForge.exe"; Description: "{cm:LaunchProgram,TintForge}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; The light and dark schedule is a task that starts TintForge.exe: without the program it would only fail.
Filename: "{sys}\schtasks.exe"; Parameters: "/delete /tn ""\TintForge\Light and dark schedule"" /f"; Flags: runhidden; RunOnceId: "RemoveSchedule"

[UninstallDelete]
; %APPDATA%\TintForge (the history with every replaced value, copies of replaced pictures and
; settings) is deliberately left in place, so "Restore everything I changed" still works after
; a reinstall. Uninstalling does not undo appearance changes: use History first if you want that.
