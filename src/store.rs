//! Ayarlar, son dosyalar ve notların diske yazılması.
use crate::ink::Shape;
use crate::model::{Page, Paper};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub fn hash_hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect()
}

/// Kalıcı veri klasörü. `RABLET_DATA` testler içindir.
pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("RABLET_DATA") {
        return d.into();
    }
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_else(|| ".".into())).join("Rablet")
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Tool {
    Pen,
    Highlighter,
    Eraser,
    Shape,
    Lasso,
    Hand,
}

/// Kalem tuşuna atanabilen eylemler.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PenAct {
    None,
    Eraser,
    Menu,
    Hand,
    Lasso,
    Highlighter,
    Undo,
    Redo,
    Next,
    Prev,
    Zoom,
    Pages,
    Colors,
    Widths,
    History,
}

impl PenAct {
    pub const ALL: [(PenAct, &'static str); 14] = [
        (PenAct::None, "Boş"),
        (PenAct::Zoom, "Gezinme"),
        (PenAct::Eraser, "Silgi"),
        (PenAct::Pages, "Sayfa çevirme"),
        (PenAct::Colors, "Renk değiştirme"),
        (PenAct::Widths, "Kalınlık"),
        (PenAct::History, "Geri al / yinele"),
        (PenAct::Menu, "Hızlı menü"),
        (PenAct::Lasso, "Kement"),
        (PenAct::Highlighter, "Fosforlu"),
        (PenAct::Undo, "Geri al (tek sefer)"),
        (PenAct::Redo, "Yinele (tek sefer)"),
        (PenAct::Next, "Sonraki sayfa"),
        (PenAct::Prev, "Önceki sayfa"),
    ];
    /// İki tuşlu modlar: 1. tuş artı, 2. tuş eksi yönde çalışır; kâğıda dokununca biter.
    pub fn is_pair(self) -> bool {
        self.pair_keys().is_some()
    }
    /// (1. tuş, 2. tuş) görevleri
    pub fn pair_keys(self) -> Option<(&'static str, &'static str)> {
        Some(match self {
            PenAct::Zoom | PenAct::Hand => ("Yakınlaştır", "Uzaklaştır"),
            PenAct::Pages => ("Sonraki", "Önceki"),
            PenAct::Colors => ("Sonraki renk", "Önceki renk"),
            PenAct::Widths => ("Kalınlaştır", "İncelt"),
            PenAct::History => ("Geri al", "Yinele"),
            _ => return None,
        })
    }
    /// Çift basışa atanabilenler: araca geçirir, yineleyince kaleme döndürür
    pub const TWICE: [PenAct; 4] = [PenAct::Eraser, PenAct::Lasso, PenAct::Highlighter, PenAct::None];
    pub fn name(self) -> &'static str {
        // Kaydırma ve yakınlaştırma tek moddur; eski ayarlarda ayrı durabilir.
        let me = if self == PenAct::Hand { PenAct::Zoom } else { self };
        Self::ALL.iter().find(|a| a.0 == me).map_or("", |a| a.1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PenInput {
    Auto,
    Wintab,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub light_ui: bool,
    pub night: bool,
    pub single_page: bool,
    pub panel: bool,
    /// Sayfa yanlara kaymasın
    pub lock_center: bool,
    pub tool: Tool,
    pub pen_color: [u8; 3],
    pub hl_color: [u8; 3],
    pub pen_colors: Vec<[u8; 3]>,
    pub hl_colors: Vec<[u8; 3]>,
    pub pen_w: f32,
    pub hl_w: f32,
    pub eraser_w: f32,
    pub erase_whole: bool,
    pub shape: Shape,
    pub sensitivity: f32,
    pub gamma: f32,
    pub smoothing: f32,
    pub hold_shape: bool,
    /// Yan tuşlara kısa basış; basılı tutmak hep hızlı menüdür
    pub press: [PenAct; 2],
    /// 1. tuşa art arda iki basış; kısa basışı boşken çalışır
    pub twice: PenAct,
    pub input: PenInput,
    /// Kurulumda seçilen tablet alanı; tablet ilk tanındığında bir kez uygulanır
    pub area_wanted: Option<crate::driver::Area>,
    pub paper: Paper,
    pub timer_min: u32,
    pub tutorial_seen: bool,
    /// Kitaplık: eklenen bütün belgeler, en son açılan başta
    pub recents: Vec<Recent>,
    /// Kapanırken açık olan sekmeler ve öndeki
    pub open: Vec<String>,
    pub front: Option<String>,
    /// PDF eşitleme: bu bilgisayarın kimliği ve gönderirken kullandığı sır (ilk açılışta üretilir)
    pub sync_id: String,
    pub sync_secret: String,
    /// Öbür bilgisayarlardan PDF alınsın
    pub sync_on: bool,
    /// Göndermesine izin verilenler
    pub sync_trust: Vec<Trust>,
    /// Daha önce gönderilenler: listede seçili gelir
    pub sync_known: Vec<String>,
}

/// PDF göndermesine izin verilen bilgisayar
#[derive(Clone, Serialize, Deserialize)]
pub struct Trust {
    pub id: String,
    pub name: String,
    pub secret: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Recent {
    pub title: String,
    pub path: Option<PathBuf>,
    pub key: String,
    /// Kalınan sayfa (0'dan) ve sayfa sayısı
    #[serde(default)]
    pub page: usize,
    #[serde(default)]
    pub pages: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            light_ui: false,
            night: false,
            single_page: false,
            panel: true,
            lock_center: false,
            tool: Tool::Pen,
            pen_color: [27, 73, 196],
            hl_color: [255, 226, 77],
            pen_colors: vec![[24, 26, 32], [27, 73, 196], [214, 40, 40], [22, 138, 74], [122, 60, 200], [232, 116, 12]],
            hl_colors: vec![[255, 226, 77], [152, 236, 150], [140, 214, 255], [255, 172, 206], [255, 196, 120]],
            pen_w: 1.6,
            hl_w: 13.0,
            eraser_w: 16.0,
            erase_whole: false,
            shape: Shape::Line,
            sensitivity: 0.6,
            gamma: 1.0,
            smoothing: 0.45,
            hold_shape: true,
            press: [PenAct::None, PenAct::Zoom],
            twice: PenAct::Eraser,
            input: PenInput::Auto,
            area_wanted: None,
            paper: Paper::Grid,
            timer_min: 40,
            tutorial_seen: false,
            recents: vec![],
            open: vec![],
            front: None,
            sync_id: String::new(),
            sync_secret: String::new(),
            sync_on: false,
            sync_trust: vec![],
            sync_known: vec![],
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let p = data_dir().join("settings.json");
        match std::fs::read(&p) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|_| {
                let _ = std::fs::rename(&p, p.with_extension("bozuk.json"));
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }
    pub fn save(&self) -> Result<(), String> {
        write_atomic(&data_dir().join("settings.json"), &serde_json::to_vec_pretty(self).unwrap())
    }
    /// Belgeyi kitaplığa ekler ya da başa taşır; kaldığın sayfa korunur.
    pub fn touch_recent(&mut self, mut r: Recent) {
        if let Some(i) = self.recents.iter().position(|x| x.key == r.key) {
            let old = self.recents.remove(i);
            (r.page, r.pages) = (old.page, old.pages);
        }
        self.recents.insert(0, r);
    }
}

#[derive(Serialize, Deserialize, Default)]
pub struct Notes {
    pub version: u32,
    pub title: String,
    pub path: Option<PathBuf>,
    pub margin: f32,
    pub last_page: usize,
    pub pages: Vec<Page>,
}

/// Kitaplıktaki PDF'in Rablet'teki kopyası: özgün dosya taşınsa da silinse de açılır.
pub fn pdf_path(key: &str) -> PathBuf {
    data_dir().join("pdf").join(format!("{key}.pdf"))
}

pub fn notes_path(key: &str) -> PathBuf {
    data_dir().join("notlar").join(format!("{key}.json"))
}

impl Notes {
    pub fn load(key: &str) -> Result<Option<Self>, String> {
        let p = notes_path(key);
        let b = match std::fs::read(&p) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("Notlar okunamadı: {e}")),
        };
        match serde_json::from_slice(&b) {
            Ok(n) => Ok(Some(n)),
            Err(e) => {
                // Bozuk dosyanın üstüne yazma; kenara al.
                let keep = p.with_extension(format!("bozuk-{}.json", std::process::id()));
                let _ = std::fs::rename(&p, &keep);
                Err(format!("Not dosyası bozuk ({e}); yedeği: {}", keep.display()))
            }
        }
    }
    pub fn save(&self, key: &str) -> Result<(), String> {
        write_atomic(&notes_path(key), &serde_json::to_vec(self).map_err(|e| e.to_string())?)
    }
}

/// Eşitlemeyle gelen notları yazar; bu bilgisayardaki önceki hâl `notlar/yedek` altında kalır (son 5).
pub fn replace_notes(key: &str, n: &Notes) -> Result<(), String> {
    let old = notes_path(key);
    if old.exists() {
        let dir = data_dir().join("notlar").join("yedek");
        let err = |e: std::io::Error| format!("Eski notlar yedeklenemedi: {e}");
        std::fs::create_dir_all(&dir).map_err(err)?;
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        std::fs::copy(&old, dir.join(format!("{key}-{ms}.json"))).map_err(err)?;
        let mine = |p: &PathBuf| p.file_name().is_some_and(|f| f.to_string_lossy().starts_with(&format!("{key}-")));
        let mut v: Vec<PathBuf> = std::fs::read_dir(&dir).map_err(err)?.flatten().map(|e| e.path()).filter(mine).collect();
        v.sort();
        for p in v.iter().rev().skip(5) {
            let _ = std::fs::remove_file(p);
        }
    }
    n.save(key)
}

pub fn keep_copy(key: &str, b: &[u8]) -> Result<(), String> {
    let to = pdf_path(key);
    if std::fs::metadata(&to).is_ok_and(|m| m.len() == b.len() as u64) {
        return Ok(());
    }
    write_atomic(&to, b).map_err(|e| format!("Kitaplığa kopyalanamadı: {e}"))
}

/// Yarım kalan yazma eski dosyayı bozmasın: önce geçici dosya, sonra yer değiştirme.
pub fn write_atomic(p: &Path, b: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let err = |e: std::io::Error| format!("{} yazılamadı: {e}", p.display());
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(err)?;
    }
    let mut name = p.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.tmp", crate::model::next_id()));
    let tmp = p.with_file_name(name);
    let r = std::fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(b).and_then(|_| f.sync_all()))
        .and_then(|_| std::fs::rename(&tmp, p));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r.map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_settings_load_and_library_keeps_every_document() {
        // Önceki sürümün dosyası: bilinmeyen alanlar atlanır, kitaplık kaybolmaz.
        let old = r#"{"light_ui":true,"sidebar":false,"barrel_tool":"Eraser","btn1":["Eraser","Menu","Hand"],"btn2":"Undo",
            "recents":[{"title":"a","path":"C:\\a.pdf","key":"k0"}]}"#;
        let mut s: Settings = serde_json::from_str(old).unwrap();
        assert!(s.light_ui && s.panel);
        assert_eq!(s.recents[0].key, "k0");
        s.recents[0].page = 7;
        for i in 1..60 {
            s.touch_recent(Recent { title: "b".into(), path: None, key: format!("k{i}"), page: 0, pages: 0 });
        }
        s.touch_recent(Recent { title: "a".into(), path: None, key: "k0".into(), page: 0, pages: 0 });
        assert_eq!((s.recents.len(), s.recents[0].page), (60, 7));
    }
}
