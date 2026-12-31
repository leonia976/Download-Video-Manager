#define MyAppName "DvM"
#define MyAppFullName "Download Video Manager"
#define MyAppVersion "1.8.5"
#define MyAppExeName "DvM.exe"
#define MyCopy "by Alfonso Leoni"
#define Creator "AL"

[Setup]
AppName={#MyAppFullName}
AppPublisher={#Creator}
AppVerName={#MyAppName}
AppCopyright={#MyCopy}
AppVersion={#MyAppVersion}
AppId={{8F3B2A10-4D9E-4B1C-9E2A-7C5D8E1F0A2B}
VersionInfoVersion={#MyAppVersion}
VersionInfoDescription={#MyAppFullName} Plus
DefaultDirName={localappdata}\{#MyAppName}
DefaultGroupName={#MyAppName}
PrivilegesRequired=lowest
CloseApplications=force
CloseApplicationsFilter=*.exe
RestartApplications=no
OutputDir=..\dist-installer
OutputBaseFilename=DvM-Setup-{#MyAppVersion}
SetupIconFile=..\src-tauri\icons\setup.ico
Compression=lzma2/ultra64
WizardStyle=dark
ArchitecturesInstallIn64BitMode=x64compatible
DisableWelcomePage=yes
DisableFinishedPage=yes
DisableProgramGroupPage=yes
DirExistsWarning=no
ShowLanguageDialog=no
LanguageDetectionMethod=uilanguage

[Languages]
Name: "ita"; MessagesFile: "isp\Languages\Italian.isl"
Name: "eng"; MessagesFile: "isp\Default.isl"

[CustomMessages]
; Italiano
ita.PrevDetected=È stata rilevata una versione precedente di %1.%n%n• Clicca SÌ per ELIMINARE la versione esistente prima di installare (installazione pulita).%n• Clicca NO per SOVRASCRIVERE i file esistenti.%n• Clicca ANNULLA per interrompere l'installazione.
ita.PrevUninstallError=Errore durante la rimozione della versione precedente.
ita.DestFolder=Cartella di destinazione
ita.CreateDesktop=Crea un'icona sul desktop
ita.ExtractingFiles=Estrazione dei file in corso...
ita.InstallingTitle=Installazione di %1 %2
ita.InstallHeader=Installa %1
ita.VersionLabel=Versione %1
ita.InstallingSimple=Installazione di %1

; English
eng.PrevDetected=A previous version of %1 was detected.%n%n• Click YES to REMOVE the existing version before installing (clean install).%n• Click NO to OVERWRITE existing files.%n• Click CANCEL to abort installation.
eng.PrevUninstallError=Error while removing the previous version.
eng.DestFolder=Destination folder
eng.CreateDesktop=Create a desktop icon
eng.ExtractingFiles=Extracting files...
eng.InstallingTitle=Installing %1 %2
eng.InstallHeader=Install %1
eng.VersionLabel=Version %1
eng.InstallingSimple=Installing %1

[Files]
Source: "..\src-tauri\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\trackers.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\lng\*"; DestDir: "{app}\languages"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\plugins\*"; DestDir: "{app}\bin\yt-dlp-plugins"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autodesktop}\{#MyAppFullName}"; Filename: "{app}\{#MyAppExeName}"; Check: WantsDesktopIcon

[Run]
Filename: "{app}\{#MyAppExeName}"; Flags: nowait skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{localappdata}\{#MyAppName}"

[Code]
const
  Amber = $3BA2E9;
  AmberLight = $004F8A;
  Track = $1A3548;
  TrackLight = $ACCDD9;
  Paper = $D8E5EC;
  PaperLight = $151A1D;
  Pencil = $84939C;
  PencilLight = $53626B;
  BM_CLICK = $00F5;

type
  TLook = (lkPlain, lkWindow, lkCard);

var
  Asked: Boolean;
  LastPercent, PlainWidth, PlainHeight: Integer;
  ButtonLeft, ButtonTop: array [0..2] of Integer;
  Icon, TrackBar, FillBar: TBitmapImage;
  Title, Status, PercentText, FolderLabel: TNewStaticText;
  DesktopIcon: TNewCheckBox;

function PostMessage(Wnd: HWND; Msg: UINT; W, L: LongInt): BOOL;
  external 'PostMessageW@user32.dll stdcall';

function GetUninstallString(): String;
var
  sUnInstPath: String;
  sUnInstallString: String;
begin
  sUnInstPath := ExpandConstant('Software\Microsoft\Windows\CurrentVersion\Uninstall\{#emit SetupSetting("AppId")}_is1');
  sUnInstallString := '';
  if not RegQueryStringValue(HKCU, sUnInstPath, 'UninstallString', sUnInstallString) then
    RegQueryStringValue(HKLM, sUnInstPath, 'UninstallString', sUnInstallString);
  Result := sUnInstallString;
end;

function InitializeSetup(): Boolean;
var
  sUnInstallString: String;
  iResultCode: Integer;
  UserChoice: Integer;
begin
  Result := True;
  sUnInstallString := GetUninstallString();
  
  if sUnInstallString <> '' then
  begin
    if not WizardSilent then
    begin
      UserChoice := MsgBox(
        FmtMessage(CustomMessage('PrevDetected'), ['{#MyAppFullName}']),
        mbConfirmation, MB_YESNOCANCEL
      );

      if UserChoice = IDCANCEL then
      begin
        Result := False;
        exit;
      end;
    end
    else
    begin
      UserChoice := IDNO;
    end;

    Exec('taskkill.exe', '/F /IM {#MyAppExeName}', '', SW_HIDE, ewWaitUntilTerminated, iResultCode);

    if UserChoice = IDYES then
    begin
      sUnInstallString := RemoveQuotes(sUnInstallString);
      if not Exec(sUnInstallString, '/VERYSILENT /NORESTART /SUPPRESSMSGBOXES', '', SW_HIDE, ewWaitUntilTerminated, iResultCode) then
      begin
        if not WizardSilent then
          MsgBox(CustomMessage('PrevUninstallError'), mbError, MB_OK);
        Result := False;
      end;
    end;
  end;
end;

function Pick(Dark, Light: Integer): Integer;
begin
  if IsDarkInstallMode then
    Result := Dark
  else
    Result := Light;
end;

function NewBar(Color: Integer): TBitmapImage;
var
  Dot: TRect;
begin
  Result := TBitmapImage.Create(WizardForm);
  Result.Parent := WizardForm;
  Result.Stretch := True;
  Result.Bitmap.Width := 1;
  Result.Bitmap.Height := 1;
  Dot.Right := 1;
  Dot.Bottom := 1;
  Result.Bitmap.Canvas.Brush.Color := Color;
  Result.Bitmap.Canvas.FillRect(Dot);
end;

function NewText(Color: Integer): TNewStaticText;
begin
  Result := TNewStaticText.Create(WizardForm);
  Result.Parent := WizardForm;
  Result.StyleElements := Result.StyleElements - [seFont];
  Result.Font.Color := Color;
end;

procedure Place(T: TNewStaticText; Left, Top: Integer);
begin
  T.Top := ScaleY(Top);
  if Left = 0 then
    T.Left := (WizardForm.ClientWidth - T.Width) div 2
  else
    T.Left := ScaleX(Left);
end;

procedure ShowPercent(Percent: Integer);
begin
  FillBar.SetBounds(TrackBar.Left, TrackBar.Top, TrackBar.Width * Percent div 100, TrackBar.Height);
  PercentText.Caption := IntToStr(Percent) + '%';
  if WizardForm.BorderStyle = bsNone then
    PercentText.Left := WizardForm.ClientWidth - ScaleX(16) - PercentText.Width
  else
    PercentText.Left := (WizardForm.ClientWidth - PercentText.Width) div 2;
end;

procedure InitializeWizard;
begin
  PlainWidth := WizardForm.ClientWidth;
  PlainHeight := WizardForm.ClientHeight;
  ButtonLeft[0] := WizardForm.NextButton.Left;
  ButtonTop[0] := WizardForm.NextButton.Top;
  ButtonLeft[1] := WizardForm.CancelButton.Left;
  ButtonTop[1] := WizardForm.CancelButton.Top;
  ButtonLeft[2] := WizardForm.BackButton.Left;
  ButtonTop[2] := WizardForm.BackButton.Top;

  Icon := TBitmapImage.Create(WizardForm);
  Icon.Parent := WizardForm;
  Icon.Stretch := True;
  Icon.BackColor := WizardForm.WizardSmallBitmapImage.BackColor;
  Icon.PngImage := WizardForm.WizardSmallBitmapImage.PngImage;
  Title := NewText(Pick(Paper, PaperLight));
  Title.Font.Size := 11;
  Status := NewText(Pick(Pencil, PencilLight));
  PercentText := NewText(Pick(Amber, AmberLight));
  FolderLabel := NewText(Pick(Pencil, PencilLight));
  FolderLabel.Caption := CustomMessage('DestFolder');
  TrackBar := NewBar(Pick(Track, TrackLight));
  FillBar := NewBar(Pick(Amber, AmberLight));
  DesktopIcon := TNewCheckBox.Create(WizardForm);
  DesktopIcon.Parent := WizardForm;
  DesktopIcon.Caption := CustomMessage('CreateDesktop');
  DesktopIcon.Checked := True;
end;

function WantsDesktopIcon: Boolean;
begin
  Result := DesktopIcon.Checked;
end;

procedure SetLook(Look: TLook; Working: Boolean);
var
  CenterX, CenterY, W, H: Integer;
  Custom, Choosing: Boolean;
begin
  Custom := Look <> lkPlain;
  Choosing := (Look = lkWindow) and not Working;
  CenterX := WizardForm.Left + WizardForm.Width div 2;
  CenterY := WizardForm.Top + WizardForm.Height div 2;
  W := PlainWidth;
  H := PlainHeight;
  if Look = lkWindow then
  begin
    W := ScaleX(480);
    H := ScaleY(320);
  end;
  if Look = lkCard then
  begin
    W := ScaleX(380);
    H := ScaleY(140);
    WizardForm.BorderStyle := bsNone;
  end
  else if WizardForm.BorderStyle = bsNone then
    WizardForm.BorderStyle := bsDialog;
  WizardForm.ClientWidth := W;
  WizardForm.ClientHeight := H;
  WizardForm.Left := CenterX - WizardForm.Width div 2;
  WizardForm.Top := CenterY - WizardForm.Height div 2;

  WizardForm.DirEdit.ReadOnly := True;
  WizardForm.DirBrowseButton.Enabled := False;

  WizardForm.OuterNotebook.Visible := not Custom;
  Icon.Visible := Custom;
  Title.Visible := Custom;
  Status.Visible := Custom;
  TrackBar.Visible := Custom and not Choosing;
  FillBar.Visible := TrackBar.Visible;
  PercentText.Visible := TrackBar.Visible;
  FolderLabel.Visible := Choosing;
  DesktopIcon.Visible := Choosing;
  WizardForm.DirEdit.Visible := Choosing;
  WizardForm.DirBrowseButton.Visible := Choosing;

  if not Custom then
  begin
    WizardForm.NextButton.Left := ButtonLeft[0];
    WizardForm.NextButton.Top := ButtonTop[0];
    WizardForm.CancelButton.Left := ButtonLeft[1];
    WizardForm.CancelButton.Top := ButtonTop[1];
    WizardForm.BackButton.Left := ButtonLeft[2];
    WizardForm.BackButton.Top := ButtonTop[2];
    exit;
  end;

  WizardForm.BackButton.Visible := False;
  WizardForm.CancelButton.Left := W - ScaleX(16) - WizardForm.CancelButton.Width;
  WizardForm.CancelButton.Top := H - ScaleY(14) - WizardForm.CancelButton.Height;
  WizardForm.NextButton.Left := WizardForm.CancelButton.Left - ScaleX(8) - WizardForm.NextButton.Width;
  WizardForm.NextButton.Top := WizardForm.CancelButton.Top;
  Status.Caption := CustomMessage('ExtractingFiles');
  
  if Look = lkCard then
  begin
    WizardForm.NextButton.Visible := False;
    Title.Caption := FmtMessage(CustomMessage('InstallingTitle'), ['{#MyAppFullName}', '{#MyAppVersion}']);
    Icon.SetBounds(ScaleX(16), ScaleY(16), ScaleX(48), ScaleY(48));
    Place(Title, 76, 20);
    Place(Status, 76, 44);
    PercentText.Top := ScaleY(44);
    TrackBar.SetBounds(ScaleX(16), ScaleY(80), W - ScaleX(32), ScaleY(3));
  end
  else if Choosing then
  begin
    Title.Caption := FmtMessage(CustomMessage('InstallHeader'), ['{#MyAppFullName}']);
    WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall);
    Status.Caption := FmtMessage(CustomMessage('VersionLabel'), ['{#MyAppVersion}']);
    Icon.SetBounds((W - ScaleX(56)) div 2, ScaleY(24), ScaleX(56), ScaleY(56));
    Place(Title, 0, 92);
    Place(Status, 0, 116);
    Place(FolderLabel, 40, 152);
    WizardForm.DirEdit.Parent := WizardForm;
    WizardForm.DirBrowseButton.Parent := WizardForm;
    WizardForm.DirEdit.SetBounds(ScaleX(40), ScaleY(172), ScaleX(304), WizardForm.DirEdit.Height);
    WizardForm.DirBrowseButton.SetBounds(ScaleX(352), ScaleY(172) + (WizardForm.DirEdit.Height - WizardForm.DirBrowseButton.Height) div 2,
      ScaleX(88), WizardForm.DirBrowseButton.Height);
    DesktopIcon.SetBounds(ScaleX(40), ScaleY(208), ScaleX(400), ScaleY(20));
  end
  else
  begin
    WizardForm.NextButton.Visible := False;
    Title.Caption := FmtMessage(CustomMessage('InstallingSimple'), ['{#MyAppFullName}']);
    Icon.SetBounds((W - ScaleX(56)) div 2, ScaleY(64), ScaleX(56), ScaleY(56));
    Place(Title, 0, 132);
    Place(Status, 0, 156);
    TrackBar.SetBounds((W - ScaleX(200)) div 2, ScaleY(190), ScaleX(200), ScaleY(3));
    PercentText.Top := ScaleY(202);
  end;
  if not Choosing then
    ShowPercent(0);
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if WizardSilent then
    exit;
  WizardForm.Caption := '{#MyAppFullName}';
  if CurPageID = wpSelectDir then
  begin
    Asked := True;
    SetLook(lkWindow, False);
  end
  else if CurPageID = wpReady then
  begin
    if Asked then
      SetLook(lkWindow, True)
    else
      SetLook(lkCard, True);
    PostMessage(WizardForm.NextButton.Handle, BM_CLICK, 0, 0);
  end
  else if (CurPageID = wpInstalling) and Asked then
    SetLook(lkWindow, True)
  else if CurPageID = wpInstalling then
    SetLook(lkCard, True)
  else
    SetLook(lkPlain, False);
end;

procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
var
  Path: String;
  Percent: Integer;
begin
  if MaxProgress <= 0 then
    exit;
  Percent := Round(CurProgress * 100.0 / MaxProgress);
  if Percent = LastPercent then
    exit;
  LastPercent := Percent;
  if not WizardSilent then
    ShowPercent(Percent);
  Path := ExpandConstant('{param:PROGRESS|}');
  if Path <> '' then
    SaveStringToFile(Path, IntToStr(Percent) + #10, True);
end;
