; Rablet kurulum paketi. Derleme: kurulum\paketle.ps1
; /DSurucu verilmezse sürücüsüz paket çıkar (GitHub sürümü). Eski kurulumun üstüne kurulur; notlar ve ayarlar %APPDATA%\Rablet içindedir, dokunulmaz.
; Yönetici izni istemez; yalnızca XP-Pen sürücüsü kendi iznini ister.
#define Surum "1.1.0"
#ifndef Exe
  #error Exe yolu verilmedi (/DExe=...)
#endif

[Setup]
AppId={{6C1F0E52-3B7A-4C5E-9E1D-7A2B5C8D1F40}
AppName=Rablet
AppVersion={#Surum}
AppVerName=Rablet {#Surum}
DefaultDirName={localappdata}\Programs\Rablet
DefaultGroupName=Rablet
DisableProgramGroupPage=yes
DisableDirPage=auto
DisableWelcomePage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
WizardStyle=modern dynamic
WizardSizePercent=110
SetupIconFile=..\assets\rablet.ico
UninstallDisplayIcon={app}\Rablet.exe
OutputBaseFilename=Rablet-Kurulum-{#Surum}
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"

[Messages]
#ifdef Surucu
tr.WelcomeLabel2=Bu sihirbaz Rablet'i, istersen XP-Pen tablet sürücüsünü kurar ve tablet ayarlarını senin seçimine göre yapar.%n%nSürücüyü kuracaksan tableti şimdilik çıkar, kurulum bitince tak.
#else
tr.WelcomeLabel2=Bu sihirbaz Rablet {#Surum} sürümünü kurar. Rablet zaten kuruluysa onu günceller; PDF'lerin, notların ve ayarların olduğu gibi kalır.
#endif

#ifdef Surucu
[Types]
Name: "secmeli"; Description: "Seçmeli kurulum"; Flags: iscustom

[Components]
Name: "rablet"; Description: "Rablet"; Types: secmeli; Flags: fixed
Name: "surucu"; Description: "XP-Pen tablet sürücüsü 4.0.22 (yönetici izni ister)"; Types: secmeli; Check: SurucuYok
Name: "surucuyeni"; Description: "XP-Pen tablet sürücüsü 4.0.22 (zaten kurulu; yeniden kur)"; Check: SurucuVar
#endif

[Tasks]
Name: "masaustu"; Description: "Masaüstüne kısayol koy"
Name: "pdf"; Description: "PDF'lerde sağ tık › Birlikte aç listesine Rablet'i ekle"

[Files]
Source: "{#Exe}"; DestDir: "{app}"; DestName: "Rablet.exe"; Flags: ignoreversion
#ifdef Surucu
Source: "{#Surucu}"; DestDir: "{tmp}"; DestName: "XPPen-surucu.exe"; Components: surucu surucuyeni; Flags: deleteafterinstall
#endif

[Icons]
Name: "{autoprograms}\Rablet"; Filename: "{app}\Rablet.exe"
Name: "{autoprograms}\Rablet tuş testi"; Filename: "{app}\Rablet.exe"; Parameters: "--tus-testi"
Name: "{autodesktop}\Rablet"; Filename: "{app}\Rablet.exe"; Tasks: masaustu

[Registry]
Root: HKCU; Subkey: "Software\Classes\Applications\Rablet.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "Rablet"; Flags: uninsdeletekey; Tasks: pdf
Root: HKCU; Subkey: "Software\Classes\Applications\Rablet.exe\SupportedTypes"; ValueType: string; ValueName: ".pdf"; ValueData: ""; Tasks: pdf
Root: HKCU; Subkey: "Software\Classes\Applications\Rablet.exe\shell\open\command"; ValueType: string; ValueData: """{app}\Rablet.exe"" ""%1"""; Tasks: pdf
Root: HKCU; Subkey: "Software\Classes\Rablet.pdf\shell\open\command"; ValueType: string; ValueData: """{app}\Rablet.exe"" ""%1"""; Flags: uninsdeletekey; Tasks: pdf
Root: HKCU; Subkey: "Software\Classes\.pdf\OpenWithProgids"; ValueType: string; ValueName: "Rablet.pdf"; ValueData: ""; Flags: uninsdeletevalue; Tasks: pdf

[Run]
Filename: "{app}\Rablet.exe"; Parameters: "--kur {code:Secimler}"; Flags: runhidden; StatusMsg: "Seçimlerin kaydediliyor..."; Check: SecimVar
#ifdef Surucu
Filename: "{tmp}\XPPen-surucu.exe"; Parameters: "/SILENT /NORESTART"; Flags: shellexec waituntilterminated; StatusMsg: "XP-Pen sürücüsü kuruluyor (izin penceresinde Evet'e bas)..."; Components: surucu surucuyeni
#endif
Filename: "{app}\Rablet.exe"; Description: "Rablet'i aç"; Flags: nowait postinstall skipifsilent

[Code]
var
  Alan, Cift, Tema: TInputOptionWizardPage;

function SurucuVar: Boolean;
begin
  Result := FileExists(ExpandConstant('{commonpf64}\XPPen\XPPenTablet.exe'));
end;

function SurucuYok: Boolean;
begin
  Result := not SurucuVar;
end;

function EskiAyar: Boolean;
begin
  Result := FileExists(ExpandConstant('{userappdata}\Rablet\settings.json'));
end;

procedure InitializeWizard;
begin
  Alan := CreateInputOptionPage(wpSelectTasks, 'Tablet alanı', 'Tabletin ekrana nasıl eşlensin?',
    'Seçimin, tableti ilk taktığında bu bilgisayarın ekranına göre uygulanır. Rablet''in ayarlarından istediğin zaman değiştirebilirsin.', True, False);
  Alan.Add('Ekranla orantılı (önerilen): daire yuvarlak çıkar');
  Alan.Add('Bütün yüzey: en geniş alan, çizgiler bir yöne hafifçe uzayabilir');
  Alan.Add('Küçük alan: elin daha az hareket eder');
  Alan.Add('Sürücü ayarına dokunma');
  Cift := CreateInputOptionPage(Alan.ID, 'Kalem tuşları', '1. tuşa art arda iki basış ne yapsın?',
    '2. tuşa basış gezinme modunu açar, iki tuştan birini basılı tutmak hızlı menüyü açar.', True, False);
  Cift.Add('Silgi ve kalem arasında geçiş');
  Cift.Add('Kement');
  Cift.Add('Fosforlu kalem');
  Cift.Add('Hiçbir şey');
  Tema := CreateInputOptionPage(Cift.ID, 'Görünüm', 'Rablet nasıl görünsün?', '', True, False);
  Tema.Add('Açık');
  Tema.Add('Koyu');
  Cift.SelectedValueIndex := 0;
  Tema.SelectedValueIndex := 0;
  if EskiAyar then Alan.SelectedValueIndex := 3 else Alan.SelectedValueIndex := 0;
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  { Rablet daha önce kullanıldıysa kişisel ayarların üstüne yazma. }
  Result := EskiAyar and ((PageID = Alan.ID) or (PageID = Cift.ID) or (PageID = Tema.ID));
end;

function Secimler(Param: String): String;
begin
  Result := '';
  case Alan.SelectedValueIndex of
    0: Result := ' alan=oran';
    1: Result := ' alan=tam';
    2: Result := ' alan=kucuk';
  end;
  if not EskiAyar then begin
    case Cift.SelectedValueIndex of
      0: Result := Result + ' cift=silgi';
      1: Result := Result + ' cift=kement';
      2: Result := Result + ' cift=fosforlu';
      3: Result := Result + ' cift=bos';
    end;
    if Tema.SelectedValueIndex = 0 then Result := Result + ' tema=acik' else Result := Result + ' tema=koyu';
  end;
end;

function SecimVar: Boolean;
begin
  Result := Secimler('') <> '';
end;

function UpdateReadyMemo(Space, NewLine, MemoUserInfoInfo, MemoDirInfo, MemoTypeInfo, MemoComponentsInfo, MemoGroupInfo, MemoTasksInfo: String): String;
begin
  Result := MemoDirInfo + NewLine + NewLine + MemoComponentsInfo + NewLine + NewLine + MemoTasksInfo + NewLine + NewLine +
    'Tablet alanı:' + NewLine + Space + Alan.CheckListBox.ItemCaption[Alan.SelectedValueIndex];
  if not EskiAyar then
    Result := Result + NewLine + NewLine + '1. tuşa çift basış:' + NewLine + Space + Cift.CheckListBox.ItemCaption[Cift.SelectedValueIndex] +
      NewLine + NewLine + 'Görünüm:' + NewLine + Space + Tema.CheckListBox.ItemCaption[Tema.SelectedValueIndex];
end;

#ifdef Surucu
function NeedRestart: Boolean;
begin
  Result := WizardIsComponentSelected('surucu') or WizardIsComponentSelected('surucuyeni');
end;
#endif
