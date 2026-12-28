//! Uygulamayla gelen ders kitapları. Kaynakları `dersler/` klasöründe; PDF'ler exe'ye gömülür.
use crate::store;
use std::path::PathBuf;

pub struct Ders {
    /// Kitaplıkta görünen ad (dosya adı)
    pub name: &'static str,
    pub sub: &'static str,
    pub tint: [u8; 3],
    bytes: &'static [u8],
}

pub static DERSLER: [Ders; 6] = [
    Ders { name: "AYT Matematik", sub: "Çizimli konu anlatımı", tint: [88, 86, 214], bytes: include_bytes!("../assets/dersler/ayt-matematik.pdf") },
    Ders { name: "AYT Çıkmış Sorular", sub: "2018-2026, 360 soru çözümlü", tint: [214, 50, 58], bytes: include_bytes!("../assets/dersler/ayt-cikmis.pdf") },
    Ders { name: "AYT İlk 10 Soru Rehberi", sub: "EBOB-EKOK, asal, küme, mantık", tint: [11, 143, 156], bytes: include_bytes!("../assets/dersler/ilk-10-soru.pdf") },
    Ders { name: "TYT Dil Bilgisi", sub: "Her kural, 72 çıkmış soru", tint: [31, 95, 208], bytes: include_bytes!("../assets/dersler/tyt-dil-bilgisi.pdf") },
    Ders { name: "TYT Kimya", sub: "Fotoğraflı, sayfada tek fikir", tint: [217, 104, 10], bytes: include_bytes!("../assets/dersler/tyt-kimya.pdf") },
    Ders { name: "TYT Biyoloji", sub: "Fotoğraflı, sayfada tek fikir", tint: [18, 138, 76], bytes: include_bytes!("../assets/dersler/tyt-biyoloji.pdf") },
];

impl Ders {
    /// Kitabı veri klasörüne yazar (yoksa ya da eskiyse) ve yolunu verir. Eski sürümdeki notlar
    /// kaybolmaz: kitaplık her belgeyi içeriğine göre ayrı saklar.
    pub fn file(&self) -> std::io::Result<PathBuf> {
        let dir = store::data_dir().join("dersler");
        let p = dir.join(format!("{}.pdf", self.name));
        if std::fs::read(&p).map_or(true, |b| b != self.bytes) {
            std::fs::create_dir_all(&dir)?;
            std::fs::write(&p, self.bytes)?;
        }
        Ok(p)
    }
}
