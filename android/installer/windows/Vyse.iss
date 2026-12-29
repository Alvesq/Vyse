#define Version "2.0.6"
#ifndef SourceApp
  #define SourceApp "..\..\build\entrega-2.0.6-glass\Vyse-PC-2.0.6"
#endif
[Setup]
AppId={{3B0C80A4-A950-4A3E-A0B2-06D8F01F0327}
AppName=Vyse
AppVersion={#Version}
AppVerName=Vyse {#Version}
AppPublisher=Vyse
VersionInfoVersion={#Version}.0
VersionInfoDescription=Instalador do Vyse
VersionInfoProductName=Vyse
DefaultDirName={localappdata}\Programs\Vyse
DefaultGroupName=Vyse
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DisableWelcomePage=no
DisableDirPage=no
DisableProgramGroupPage=yes
DisableReadyPage=no
DisableFinishedPage=no
AllowNoIcons=yes
UsePreviousTasks=yes
UsePreviousAppDir=yes
UninstallDisplayIcon={app}\Vyse.exe
UninstallDisplayName=Vyse
SetupIconFile=Vyse.ico
WizardStyle=modern dark hidebevels includetitlebar
WizardBackColor=#060608
WizardImageFile=VysePanel.png
WizardSmallImageFile=VyseMark.png
WizardImageBackColor=#060608
WizardSmallImageBackColor=#060608
WizardSizePercent=118,114
WizardResizable=yes
ShowLanguageDialog=no
ShowTasksTreeLines=no
OutputDir=..\..\build\entrega-2.0.6-glass
OutputBaseFilename=Vyse-Setup-{#Version}
Compression=lzma2/fast
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
SetupLogging=no

[Languages]
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Messages]
SetupWindowTitle=Vyse    /    Instalação
WelcomeLabel1=Instalar o Vyse
WelcomeLabel2=Sua música no Windows.%n%nEscolha onde instalar o aplicativo e quais atalhos criar. Você poderá conferir tudo antes de instalar.%n%nSe o Vyse estiver aberto, feche-o antes de continuar.
ButtonNext=&Continuar
ButtonBack=&Voltar
ButtonWizardBrowse=&Escolher...
WizardSelectDir=Pasta de instalação
SelectDirDesc=Onde você quer instalar o Vyse?
SelectDirLabel3=O aplicativo será instalado nesta pasta.
SelectDirBrowseLabel=Use a pasta sugerida ou clique em Escolher para alterar o destino.
DiskSpaceMBLabel=Espaço necessário em disco: [mb] MB
WizardSelectTasks=Atalhos
SelectTasksDesc=Como você quer acessar o Vyse?
SelectTasksLabel2=Escolha uma ou mais opções. Se preferir, deixe as duas desmarcadas.
WizardReady=Tudo pronto?
ReadyLabel1=Confira suas escolhas antes de instalar o Vyse.
ReadyLabel2a=Clique em Instalar para começar ou em Voltar para alterar suas escolhas.
ReadyMemoDir=Pasta de instalação
ReadyMemoTasks=Atalhos
WizardPreparing=Preparando a instalação
WizardInstalling=Instalando o Vyse
InstallingLabel=Aguarde enquanto os arquivos são copiados para a pasta escolhida.
FinishedHeadingLabel=Vyse instalado
FinishedLabel=Tudo pronto para ouvir suas músicas.
FinishedLabelNoIcons=Tudo pronto. Você pode abrir o Vyse pela pasta de instalação.
ClickFinish=Clique em Concluir para fechar o instalador.
ButtonFinish=&Concluir

[Tasks]
Name: "desktop"; Description: "Área de trabalho"; GroupDescription: "Criar atalhos"; Flags: unchecked
Name: "startmenu"; Description: "Menu Iniciar"; GroupDescription: "Criar atalhos"

[Files]
Source: "{#SourceApp}\Vyse.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceApp}\vyse-login.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceApp}\libmpv-2.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceApp}\LICENSE*"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceApp}\*.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userdesktop}\Vyse"; Filename: "{app}\Vyse.exe"; WorkingDir: "{app}"; Tasks: desktop
Name: "{userprograms}\Vyse"; Filename: "{app}\Vyse.exe"; WorkingDir: "{app}"; Tasks: startmenu

[Run]
Filename: "{app}\Vyse.exe"; WorkingDir: "{app}"; Description: "Abrir o Vyse agora"; Flags: nowait postinstall skipifsilent

[Code]
var
  StepText: TNewStaticText;

procedure InitializeWizard;
begin
  StepText := TNewStaticText.Create(WizardForm);
  StepText.Parent := WizardForm;
  StepText.Left := ScaleX(18);
  StepText.Top := WizardForm.NextButton.Top + (WizardForm.NextButton.Height - StepText.Height) div 2;
  StepText.Anchors := [akLeft, akBottom];
  StepText.Font.Color := $F2C7BC;
  StepText.Font.Style := [fsBold];
  WizardForm.WelcomeLabel1.Font.Name := 'Segoe UI Semibold';
  WizardForm.FinishedHeadingLabel.Font.Name := 'Segoe UI Semibold';
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  case CurPageID of
    wpSelectDir: StepText.Caption := '01   /   03';
    wpSelectTasks: StepText.Caption := '02   /   03';
    wpReady: StepText.Caption := '03   /   03';
    else StepText.Caption := '';
  end;
end;
