# Rablet

Grafik tablet (XP-Pen Star G640) için PDF çözüm uygulaması. Rust, egui, PDFium.

- Çalıştır: `Rablet.exe` (tek dosya, kurulum yok). PDF'i pencereye bırakabilir ya da "Birlikte aç" ile seçebilirsin.
- Notlar: `%APPDATA%\Rablet\notlar`. PDF'in içeriğine bağlıdır, dosya taşınsa da bulunur. Özgün PDF değişmez.
- Kitaplık: eklenen PDF'ler `%APPDATA%\Rablet\pdf` altına kopyalanır; açık sekmeler sonraki açılışta geri gelir.
- Çözümlü PDF: Ctrl+E.
- PDF eşitle: ana ekranda sağ üstteki, belge açıkken üst çubuktaki düğme; seçtiğin PDF ve defterleri notlarıyla birlikte aynı ağdaki öbür Rablet'lere yazar. Öbür bilgisayarda Rablet açık olmalı ve bir kez "PDF eşitle"ye basılmış olmalı. İlk gönderimde orada kod onaylanır. Üstüne yazılan notların son 5 hâli `notlar\yedek` altında kalır. Aktarım şifresizdir; güvendiğin ağda kullan.
- Kalem tuşları, yazarken: 1. tuşa çift basış silgi/kalem, 2. tuşa basış gezinme modu, birini basılı tutmak hızlı menü. Gezinmede: kalem kaydırır, 1. tuş basılı tuttukça yakınlaştırır, 2. tuş basılı tuttukça uzaklaştırır, 2. tuşa kısa basış yazmaya döndürür; hızlı menü açılmaz. Kalemin yanındaki kart o an hangi tuşun ne yaptığını gösterir.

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
| `dersler.rs` | Uygulamayla gelen ders kitapları |
| `ui.rs`, `app.rs`, `doc.rs`, `store.rs` | Arayüz, belgeler, kayıt |
