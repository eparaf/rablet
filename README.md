# Rablet

Grafik tablet (XP-Pen Star G640) için PDF çözüm uygulaması. Rust, egui, PDFium.

- Çalıştır: `Rablet.exe` (tek dosya, kurulum yok). PDF'i pencereye bırakabilir ya da "Birlikte aç" ile seçebilirsin.
- Notlar: `%APPDATA%\Rablet\notlar`. PDF'in içeriğine bağlıdır, dosya taşınsa da bulunur. Özgün PDF değişmez.
- Kitaplık: eklenen PDF'ler `%APPDATA%\Rablet\pdf` altına kopyalanır; açık sekmeler sonraki açılışta geri gelir.
- Çözümlü PDF: Ctrl+E.
- PDF eşitle: ana ekranda sağ üstteki, belge açıkken üst çubuktaki düğme; seçtiğin PDF ve defterleri notlarıyla birlikte aynı ağdaki öbür Rablet'lere yazar. Öbür bilgisayarda Rablet açık olmalı ve bir kez "PDF eşitle"ye basılmış olmalı. İlk gönderimde orada kod onaylanır. Üstüne yazılan notların son 5 hâli `notlar\yedek` altında kalır. Aktarım şifresizdir; güvendiğin ağda kullan.
- Kalem tuşları, yazarken: 1. tuşa çift basış silgi/kalem, 2. tuşa basış gezinme modu, birini basılı tutmak hızlı menü. Gezinmede: kalem kaydırır, 1. tuş basılı tuttukça yakınlaştırır, 2. tuş basılı tuttukça uzaklaştırır, 2. tuşa kısa basış yazmaya döndürür (sayfa bastığın andaki yerinde kalır); hızlı menü açılmaz. Kalemin yanındaki kart o an hangi tuşun ne yaptığını gösterir.
- Sayfalar paneli: "Sayfa ekle", çoğalt, sil ve kâğıt türü (kareli, çizgili, noktalı, düz) seçili sayfaya uygulanır. Küçük resmi tutup sürükleyince sıra değişir; sağ tık öne ya da arkaya ekler. PDF'in kendi sayfaları yerinde kalır, yalnız defter sayfaları ve sonradan eklenenler taşınır, silinir. Hepsi Ctrl+Z ile geri alınır.

## Video dersler

Ana ekrandaki "Video dersler" bölümü ya da belge açıkken üst çubuktaki kamera düğmesi (V). Video ve notlar aynı pencerede durur, notlar kendi başına kayar.

- Hazır listeler: Mert Hoca TYT, AYT ve geometri (`assets/videolar/hazir.json`). Yeni liste için playlist ya da video bağlantısını yapıştır; listedeki yenile düğmesi sonradan eklenen videoları getirir.
- Yer: üstte, solda, sağda ya da serbest. Videoyu adından tutup sürükle, ekranın kenarına bırakınca oraya oturur. Boyu kenarından, notlarla arasındaki çubuktan ya da Küçük / Orta / Büyük düğmelerinden değişir.
- Tuşlar: K oynat-duraklat, `,` ve `.` 10 saniye geri-ileri. Kalınan yer, hız ve izlenenler `%APPDATA%\Rablet\videolar.json` içinde.
- Videodan kesme: makas düğmesi ya da X. Video durur, alan çizilir (dokunuş bütün kareyi alır), resim sayfaya yapışır ve Windows panosuna da kopyalanır. Kementle taşınır, köşesinden boyutlanır, silinir; dışa aktarılan PDF'e de yazılır. Silgi resme değmez.
- Reklamlar oynatıcıya ulaşmadan ayıklanır; kaçan olursa sesi kapatılıp sonuna atlanır (`oynatici.js`). YouTube düzenini değiştirirse bu betik güncellenmelidir.
- Video, gömme penceresinde değil kendi YouTube sayfasında oynar (WebView2, Windows'la gelir); gömmeye kapalı videolar da açılır. YouTube hesabı isteyen gizli, üyelere özel ya da yaş sınırlı videolar açılmaz.

## Ders kitapları

Ana sayfadaki altı kart, exe'ye gömülü PDF'leri açar (`src/dersler.rs`, PDF'ler `assets/dersler/`):

- **AYT Matematik**: çizimli konu anlatımı, 12 bölüm, çözümlü alıştırmalar
- **AYT Çıkmış Sorular**: 2018-2026, 360 sorunun çözümü, takılma yerleri, trik ve "derece gözü"
- **AYT İlk 10 Soru Rehberi**: sayılar, asal, EBOB-EKOK, üslü, eşitsizlik, küme, mantık
- **TYT Dil Bilgisi**: 12 bölüm kural anlatımı, 78 alıştırma, 2018-2026'nın 72 dil bilgisi sorusu (kurallar TDK'nin güncel kılavuzundan)
- **TYT Kimya**: 6 bölüm, 123 sayfa, 53 çıkmış soru. Sayfada tek fikir, gerçek fotoğraflar, 3B atom modelleri. Mol ve tepkime hesabı, kanunlar, günlük kimya elendi (kolay/orta/elendi ayrımı bizim)
- **TYT Biyoloji**: 6 bölüm, 121 sayfa, 54 çıkmış soru, aynı düzen

Kaynakları `dersler/` altında. Yeniden dizmek için (WSL, Node; modüller `~/.cache/rablet-ders`):
`cd dersler/ayt-matematik && node build.mjs ../../assets/dersler/ayt-matematik.pdf`, öteki kitaplar için başına `KAYNAK=../ayt-cikmis`, `KAYNAK=../ilk-10-soru` ya da `KAYNAK=../tyt-dil-bilgisi`. TYT Kimya ve TYT Biyoloji ayrı dizgiyle: `cd dersler/ferah && node build.mjs kimya ../../assets/dersler/tyt-kimya.pdf` (ya da `biyoloji`). Görselleri `dersler/ferah/gorsel/`, fotoğraf kaynakları `gorsel/kaynak.json`, 3B çizimlerin kodu `uret/`. `dersler/tyt-kimya-biyoloji/` ilk birleşik sürüm; `ferah` onun formül dizicisini kullanır, silme. "SORUN" satırları taşan sayfayı ya da formülü gösterir. PDF değişince kitaplıkta yeni kayıt açılır; eskisindeki notlar eski kayıtta kalır.

## Kurulum paketi

GitHub sürümü: `kurulum\paketle.ps1 -Derleme` (sürücüsüz; eski kurulumun üstüne kurulur, notlar ve ayarlar kalır). Sürüm numarası `Cargo.toml` ve `rablet.iss` içinde. Sürücülü paket: `kurulum\paketle.ps1 -Surucu <XPPenWin_*.exe> [-Derleme]`, `Rablet-Kurulum-<sürüm>.exe` üretir (Inno Setup 6 gerekir). Seçenekler: XP-Pen sürücüsü, kısayol, PDF "Birlikte aç", tablet alanı, 1. tuşa çift basış, tema. Seçimler `Rablet.exe --kur anahtar=değer` ile kaydedilir; tablet alanı, tablet ilk tanındığında uygulanır (`driver::set_area`). Kaldırınca notlar silinmez.

## Geliştirme

- Derle: `cargo build --release`, çıktı `%LOCALAPPDATA%\rablet-build\release\rablet.exe`
- Test: `cargo test`
- Gerçek kalem girişi denemesi: `cargo run --example kalem -- dosya.txt` (Windows'a sanal kalem ekler)
- `--features dev` ve `RABLET_DEV=<klasör>`: `do.txt` ile uzaktan komut ve ekran görüntüsü (`src/dev.rs`). `RABLET_HIDDEN=1` pencereyi ekran dışında açar, `play` ham kalem akışı oynatır

| Dosya | Görev |
|---|---|
| `pen.rs` | Windows Ink örnekleri, yan tuşlar için tabletin ham HID raporu, Wintab yedeği |
| `ink.rs` | Yumuşatma, basınç, geometri, silgi, kement, şekil tanıma |
| `canvas.rs`, `gpu.rs` | Etkileşim ve çizim |
| `sync.rs` | Yerel ağda PDF eşitleme (kapı 47831, UDP arama, TCP aktarım) |
| `worker.rs`, `pdfium.rs` | PDF çizimi, arama, dışa aktarma |
| `icons.rs`, `theme.rs`, `preview.rs` | SVG ikonlar ve kalem çizimleri, tema, kitaplık önizlemeleri |
| `keytest.rs` | Tuş testi penceresi (`Rablet.exe --tus-testi`), kaydı `%LOCALAPPDATA%\rablet-tus-testi.txt` |
| `tutorial.rs` | Eğitim ve mod göstergesi |
| `video/` | Video modu: listeler ve izleme kaydı (`mod.rs`), arayüz (`panel.rs`), videodan kesme (`kes.rs`), gömülü tarayıcı (`web.rs`), YouTube betikleri (`oynatici.js`, `liste.js`) |
| `dersler.rs` | Uygulamayla gelen ders kitapları |
| `ui.rs`, `app.rs`, `doc.rs`, `store.rs` | Arayüz, belgeler, kayıt |
