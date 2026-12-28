# Rablet'i derler ve kurulum paketini üretir. Kullanım: paketle.ps1 [-Surucu <XPPenWin_*.exe>] [-Derleme]
# Sürücü verilmezse sürücüsüz güncelleme paketi çıkar (GitHub sürümü).
param([string]$Surucu, [string]$Cikti = "$env:LOCALAPPDATA\rablet-build\paket", [switch]$Derleme)
$ErrorActionPreference = 'Stop'
$kok = Split-Path $PSScriptRoot
# Paketi imzası bozuk ya da başka firmaya ait bir sürücüyle üretme.
if ($Surucu) {
$imza = Get-AuthenticodeSignature $Surucu
if ($imza.Status -ne 'Valid' -or $imza.SignerCertificate.Subject -notmatch 'Hanvon Ugee') { throw "Sürücü imzası geçersiz: $($imza.Status)" }
}
$hedef = "$env:LOCALAPPDATA\rablet-build\dagitim"
# Dağıtılan exe'de bu bilgisayarın klasör yolları görünmesin. Bu değişken .cargo/config.toml'daki bayrakların yerine geçer.
$env:RUSTFLAGS = "-C target-feature=+crt-static --remap-path-prefix=$env:USERPROFILE=~"
if ($Derleme) { Push-Location $kok; cargo build --release --bin rablet --target-dir $hedef; Pop-Location; if ($LASTEXITCODE) { throw 'Derleme hatası' } }
$iscc = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
$ek = @(if ($Surucu) { "/DSurucu=$Surucu" })
& $iscc /Qp "/DExe=$hedef\release\rablet.exe" @ek "/O$Cikti" "$PSScriptRoot\rablet.iss"
if ($LASTEXITCODE) { throw 'Paket hatası' }
Get-ChildItem $Cikti -Filter *.exe | Select-Object FullName, Length
