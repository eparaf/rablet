//! Belge modeli: sayfalar, çizgiler, geri alma geçmişi.
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Sayfa koordinatında bir nokta (PDF puntosu, sol üst köşe orijin). `w` tam kalınlıktır.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
    pub w: f32,
}

impl Pt {
    pub fn new(x: f32, y: f32, w: f32) -> Self {
        Self { x, y, w }
    }
    pub fn dist(self, o: Pt) -> f32 {
        (self.x - o.x).hypot(self.y - o.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Pen,
    Highlighter,
    /// Sayfaya yapıştırılmış resim: `pts` sol üst ve sağ alt köşesidir
    Image,
}

/// Yapıştırılan resmin verisi (JPEG). Taşınınca, kopyalanınca paylaşılır.
#[derive(Debug)]
pub struct Pic {
    pub id: u64,
    pub jpg: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(from = "StrokeData", into = "StrokeData")]
pub struct Stroke {
    pub kind: Kind,
    pub color: [u8; 3],
    /// true: noktalar arası eğriyle yumuşatılır; false: köşeler keskin kalır (şekiller).
    pub smooth: bool,
    pub pts: Vec<Pt>,
    /// Kalınlık dahil sınır kutusu: x0, y0, x1, y1
    pub bbox: [f32; 4],
    pub pic: Option<Arc<Pic>>,
}

#[derive(Serialize, Deserialize)]
struct StrokeData {
    k: Kind,
    c: [u8; 3],
    s: bool,
    p: Vec<f32>,
    /// Resim, base64. Türü `Pen` yazılır: eski Rablet sürümleri not dosyasını bozuk saymasın.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    i: Option<String>,
}

impl From<StrokeData> for Stroke {
    fn from(d: StrokeData) -> Self {
        let pts = d.p.chunks_exact(3).map(|c| Pt::new(c[0], c[1], c[2])).collect();
        if let Some(jpg) = d.i.and_then(|i| B64.decode(i).ok()).filter(|_| d.p.len() == 6) {
            return Stroke::image(Arc::new(Pic { id: next_id(), jpg }), pts);
        }
        Stroke::new(d.k, d.c, d.s, pts)
    }
}

impl From<Stroke> for StrokeData {
    fn from(s: Stroke) -> Self {
        let r = |v: f32| (v * 100.0).round() / 100.0;
        let p = s.pts.iter().flat_map(|p| [r(p.x), r(p.y), r(p.w)]).collect();
        let k = if s.kind == Kind::Image { Kind::Pen } else { s.kind };
        StrokeData { k, c: s.color, s: s.smooth, p, i: s.pic.map(|q| B64.encode(&q.jpg)) }
    }
}

impl Stroke {
    pub fn new(kind: Kind, color: [u8; 3], smooth: bool, pts: Vec<Pt>) -> Self {
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for p in &pts {
            let h = p.w * 0.5;
            b[0] = b[0].min(p.x - h);
            b[1] = b[1].min(p.y - h);
            b[2] = b[2].max(p.x + h);
            b[3] = b[3].max(p.y + h);
        }
        Self { kind, color, smooth, pts, bbox: b, pic: None }
    }

    pub fn image(pic: Arc<Pic>, corners: Vec<Pt>) -> Self {
        Self { pic: Some(pic), ..Self::new(Kind::Image, [0; 3], false, corners) }
    }

    /// `origin` etrafında ölçekleyip taşır.
    pub fn transformed(&self, origin: (f32, f32), scale: f32, d: (f32, f32)) -> Stroke {
        let pts = self
            .pts
            .iter()
            .map(|p| {
                Pt::new(
                    origin.0 + (p.x - origin.0) * scale + d.0,
                    origin.1 + (p.y - origin.1) * scale + d.1,
                    p.w * scale,
                )
            })
            .collect();
        Stroke { pic: self.pic.clone(), ..Stroke::new(self.kind, self.color, self.smooth, pts) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Paper {
    Plain,
    Grid,
    Lined,
    Dots,
}

impl Paper {
    pub const ALL: [(Paper, &'static str); 4] = [
        (Paper::Grid, "Kareli"),
        (Paper::Lined, "Çizgili"),
        (Paper::Dots, "Noktalı"),
        (Paper::Plain, "Düz"),
    ];
    pub const STEP: f32 = 17.0;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    Pdf(u32),
    Blank(Paper),
}

static NEXT: AtomicU64 = AtomicU64::new(1);
pub fn next_id() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Page {
    #[serde(skip, default = "next_id")]
    pub id: u64,
    /// Çizgiler her değiştiğinde yenilenir; önbellekler buna bakar.
    #[serde(skip, default = "next_id")]
    pub rev: u64,
    pub src: Source,
    pub w: f32,
    pub h: f32,
    #[serde(default)]
    pub flag: bool,
    #[serde(default)]
    pub strokes: Vec<Arc<Stroke>>,
}

impl Page {
    pub fn new(src: Source, w: f32, h: f32) -> Self {
        Self { id: next_id(), rev: next_id(), src, w, h, flag: false, strokes: vec![] }
    }
}

/// Bir geri alma adımı, değişiklikten önceki durumu tutar. Çizgiler `Arc` olduğu için kopya ucuzdur.
enum Snap {
    Strokes { page: u64, strokes: Vec<Arc<Stroke>> },
    Pages(Vec<Page>),
}

#[derive(Default)]
pub struct History {
    undo: Vec<Snap>,
    redo: Vec<Snap>,
}

const MAX_UNDO: usize = 300;

impl History {
    fn push(&mut self, s: Snap) {
        self.undo.push(s);
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    pub fn before_strokes(&mut self, p: &Page) {
        self.push(Snap::Strokes { page: p.id, strokes: p.strokes.clone() });
    }
    /// Değişiklik öncesi durum dışarıda saklandıysa (sürükleme, silgi) bununla eklenir.
    pub fn record(&mut self, page: u64, strokes: Vec<Arc<Stroke>>) {
        self.push(Snap::Strokes { page, strokes });
    }
    pub fn before_pages(&mut self, pages: &[Page]) {
        self.push(Snap::Pages(pages.to_vec()));
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    /// Değişen sayfanın sırasını döndürür.
    pub fn undo(&mut self, pages: &mut Vec<Page>) -> Option<usize> {
        let s = self.undo.pop()?;
        let (inv, at) = apply(s, pages);
        self.redo.push(inv);
        Some(at)
    }
    pub fn redo(&mut self, pages: &mut Vec<Page>) -> Option<usize> {
        let s = self.redo.pop()?;
        let (inv, at) = apply(s, pages);
        self.undo.push(inv);
        Some(at)
    }
}

fn apply(s: Snap, pages: &mut Vec<Page>) -> (Snap, usize) {
    match s {
        Snap::Strokes { page, strokes } => {
            let i = pages.iter().position(|p| p.id == page).unwrap_or(0);
            let old = std::mem::replace(&mut pages[i].strokes, strokes);
            pages[i].rev = next_id();
            (Snap::Strokes { page, strokes: old }, i)
        }
        Snap::Pages(mut new) => {
            std::mem::swap(pages, &mut new);
            let at = pages
                .iter()
                .zip(&new)
                .position(|(a, b)| a.id != b.id)
                .unwrap_or(pages.len().min(new.len()).saturating_sub(1))
                .min(pages.len() - 1);
            (Snap::Pages(new), at)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(x: f32) -> Arc<Stroke> {
        Arc::new(Stroke::new(Kind::Pen, [1, 2, 3], true, vec![Pt::new(x, 0.0, 1.0), Pt::new(x + 5.0, 5.0, 2.0)]))
    }

    #[test]
    fn undo_redo_strokes_and_pages() {
        let mut pages = vec![Page::new(Source::Pdf(0), 100.0, 100.0), Page::new(Source::Pdf(1), 100.0, 100.0)];
        let mut h = History::default();
        h.before_strokes(&pages[1]);
        pages[1].strokes.push(st(1.0));
        h.before_pages(&pages);
        pages.insert(1, Page::new(Source::Blank(Paper::Grid), 100.0, 100.0));
        assert_eq!(pages.len(), 3);
        assert_eq!(h.undo(&mut pages), Some(1));
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[1].strokes.len(), 1);
        assert_eq!(h.undo(&mut pages), Some(1));
        assert!(pages[1].strokes.is_empty());
        h.redo(&mut pages);
        h.redo(&mut pages);
        assert_eq!(pages.len(), 3);
        assert_eq!(pages[2].strokes.len(), 1);
        assert!(!h.can_redo());
    }

    #[test]
    fn image_survives_json_and_moves_whole() {
        let s = Stroke::image(Arc::new(Pic { id: 1, jpg: vec![255, 216, 0, 7] }), vec![Pt::new(10.0, 20.0, 0.0), Pt::new(110.0, 70.0, 0.0)]);
        let j = serde_json::to_string(&s).unwrap();
        assert!(j.contains("\"k\":\"Pen\""), "eski sürüm okuyabilmeli");
        let b: Stroke = serde_json::from_str(&j).unwrap();
        assert_eq!((b.kind, b.pic.as_ref().unwrap().jpg.as_slice()), (Kind::Image, &[255u8, 216, 0, 7][..]));
        let m = b.transformed((10.0, 20.0), 2.0, (5.0, 0.0));
        assert_eq!((m.bbox, m.pic.is_some()), ([15.0, 20.0, 215.0, 120.0], true));
    }

    #[test]
    fn stroke_json_roundtrip() {
        let s = st(3.333);
        let j = serde_json::to_string(&*s).unwrap();
        let b: Stroke = serde_json::from_str(&j).unwrap();
        assert_eq!(b.pts.len(), 2);
        assert!((b.pts[0].x - 3.33).abs() < 0.001);
        assert_eq!(b.color, [1, 2, 3]);
    }
}
