#define Version GetEnv("SETUP_VERSION")
#define Numbers GetEnv("SETUP_NUMBERS")
#define Msis GetEnv("SETUP_MSIS")
#define Art GetEnv("SETUP_ART")
#define Out GetEnv("SETUP_OUT")
#define License GetEnv("SETUP_LICENSE")
#define Icon GetEnv("SETUP_ICON")
#define Chinese GetEnv("SETUP_CHINESE")

[Setup]
AppName=OpenStentor
AppVersion={#Version}
AppPublisher=OpenStentor contributors
AppPublisherURL=https://github.com/BaptGosse/OpenStentor
AppSupportURL=https://github.com/BaptGosse/OpenStentor/blob/main/SUPPORT.md
AppCopyright=OpenStentor contributors, MPL-2.0
VersionInfoVersion={#Numbers}.0
VersionInfoProductName=OpenStentor
VersionInfoDescription=OpenStentor Setup
DefaultDirName={autopf}\OpenStentor
DisableProgramGroupPage=yes
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
PrivilegesRequired=admin
Uninstallable=no
CreateUninstallRegKey=no
OutputDir={#Out}
OutputBaseFilename=openstentor-{#Version}-windows-setup
Compression=lzma2/fast
SolidCompression=no
LicenseFile={#License}
SetupIconFile={#Icon}
WizardStyle=modern
WizardSizePercent=112,112
DisableWelcomePage=no
WizardImageFile={#Art}\setup-large-0.bmp,{#Art}\setup-large-1.bmp,{#Art}\setup-large-2.bmp,{#Art}\setup-large-3.bmp,{#Art}\setup-large-4.bmp,{#Art}\setup-large-5.bmp,{#Art}\setup-large-6.bmp
WizardSmallImageFile={#Art}\setup-small-0.bmp,{#Art}\setup-small-1.bmp,{#Art}\setup-small-2.bmp,{#Art}\setup-small-3.bmp,{#Art}\setup-small-4.bmp,{#Art}\setup-small-5.bmp,{#Art}\setup-small-6.bmp
ShowLanguageDialog=no
LanguageDetectionMethod=uilanguage

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "nl"; MessagesFile: "compiler:Languages\Dutch.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "zh"; MessagesFile: "{#Chinese}"
Name: "da"; MessagesFile: "compiler:Languages\Danish.isl"

[CustomMessages]
en.StartMenuShortcut=A shortcut in the Start menu
en.DesktopShortcut=A shortcut on the desktop
en.AddToPath=The openstentor command in new terminals
en.Additions=Shortcuts and command:
en.Installing=Installing OpenStentor...
en.InstallFailed=The installation failed (code %1). The log is in %2.
fr.StartMenuShortcut=Un raccourci dans le menu Démarrer
fr.DesktopShortcut=Un raccourci sur le Bureau
fr.AddToPath=La commande openstentor dans les nouveaux terminaux
fr.Additions=Raccourcis et commande :
fr.Installing=Installation d’OpenStentor...
fr.InstallFailed=L’installation a échoué (code %1). Le journal est dans %2.
de.StartMenuShortcut=Eine Verknüpfung im Startmenü
de.DesktopShortcut=Eine Verknüpfung auf dem Desktop
de.AddToPath=Der Befehl openstentor in neuen Terminals
de.Additions=Verknüpfungen und Befehl:
de.Installing=OpenStentor wird installiert...
de.InstallFailed=Die Installation ist fehlgeschlagen (Code %1). Das Protokoll liegt in %2.
es.StartMenuShortcut=Un acceso directo en el menú Inicio
es.DesktopShortcut=Un acceso directo en el escritorio
es.AddToPath=El comando openstentor en las terminales nuevas
es.Additions=Accesos directos y comando:
es.Installing=Instalando OpenStentor...
es.InstallFailed=La instalación ha fallado (código %1). El registro está en %2.
it.StartMenuShortcut=Un collegamento nel menu Start
it.DesktopShortcut=Un collegamento sul desktop
it.AddToPath=Il comando openstentor nei nuovi terminali
it.Additions=Collegamenti e comando:
it.Installing=Installazione di OpenStentor...
it.InstallFailed=Installazione non riuscita (codice %1). Il registro è in %2.
nl.StartMenuShortcut=Een snelkoppeling in het Startmenu
nl.DesktopShortcut=Een snelkoppeling op het bureaublad
nl.AddToPath=De opdracht openstentor in nieuwe terminals
nl.Additions=Snelkoppelingen en opdracht:
nl.Installing=OpenStentor wordt geïnstalleerd...
nl.InstallFailed=De installatie is mislukt (code %1). Het logboek staat in %2.
ru.StartMenuShortcut=Ярлык в меню «Пуск»
ru.DesktopShortcut=Ярлык на рабочем столе
ru.AddToPath=Команда openstentor в новых терминалах
ru.Additions=Ярлыки и команда:
ru.Installing=Установка OpenStentor...
ru.InstallFailed=Установка не удалась (код %1). Журнал находится в %2.
zh.StartMenuShortcut=“开始”菜单中的快捷方式
zh.DesktopShortcut=桌面快捷方式
zh.AddToPath=新终端中的 openstentor 命令
zh.Additions=快捷方式和命令：
zh.Installing=正在安装 OpenStentor...
zh.InstallFailed=安装失败（代码 %1）。日志位于 %2。
da.StartMenuShortcut=En genvej i Start-menuen
da.DesktopShortcut=En genvej på skrivebordet
da.AddToPath=Kommandoen openstentor i nye terminaler
da.Additions=Genveje og kommando:
da.Installing=Installerer OpenStentor...
da.InstallFailed=Installationen mislykkedes (kode %1). Loggen findes i %2.

[Tasks]
Name: "startmenu"; Description: "{cm:StartMenuShortcut}"; GroupDescription: "{cm:Additions}"
Name: "desktop"; Description: "{cm:DesktopShortcut}"; GroupDescription: "{cm:Additions}"; Flags: unchecked
Name: "path"; Description: "{cm:AddToPath}"; GroupDescription: "{cm:Additions}"

[Files]
Source: "{#Msis}\openstentor-{#Version}-windows-x86_64.msi"; DestDir: "{tmp}"; Flags: dontcopy nocompression
Source: "{#Msis}\openstentor-{#Version}-windows-aarch64.msi"; DestDir: "{tmp}"; Flags: dontcopy nocompression
Source: "{#Msis}\openstentor-{#Version}-windows-i686.msi"; DestDir: "{tmp}"; Flags: dontcopy nocompression

[Run]
Filename: "{app}\OpenStentor.exe"; Description: "{cm:LaunchProgram,OpenStentor}"; Flags: nowait postinstall skipifsilent

[Code]
function Processor: String;
begin
  if IsArm64 then
    Result := 'aarch64'
  else if IsX64Compatible then
    Result := 'x86_64'
  else
    Result := 'i686';
end;

function Flag(const Task: String): String;
begin
  if WizardIsTaskSelected(Task) then
    Result := '1'
  else
    Result := '0';
end;

procedure InstallPackage;
var
  Name, Log, Arguments: String;
  Code: Integer;
begin
  Name := 'openstentor-{#Version}-windows-' + Processor + '.msi';
  Log := ExpandConstant('{tmp}\openstentor-setup.log');
  ExtractTemporaryFile(Name);
  Arguments := '/i "' + ExpandConstant('{tmp}\') + Name + '" /qn /norestart /l*v "' + Log + '"' +
    ' INSTALLFOLDER="' + WizardDirValue + '"' +
    ' STARTMENUSHORTCUT=' + Flag('startmenu') +
    ' ADDTOPATH=' + Flag('path');
  if WizardIsTaskSelected('desktop') then
    Arguments := Arguments + ' DESKTOPSHORTCUT=1';
  WizardForm.StatusLabel.Caption := CustomMessage('Installing');
  WizardForm.ProgressGauge.Style := npbstMarquee;
  if not Exec(ExpandConstant('{sys}\msiexec.exe'), Arguments, '', SW_HIDE, ewWaitUntilTerminated, Code) then
    Code := -1;
  WizardForm.ProgressGauge.Style := npbstNormal;
  if (Code <> 0) and (Code <> 3010) then
  begin
    if not WizardSilent then
      MsgBox(FmtMessage(CustomMessage('InstallFailed'), [IntToStr(Code), Log]), mbError, MB_OK);
    RaiseException('msiexec ' + IntToStr(Code));
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
    InstallPackage;
end;
