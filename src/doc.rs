//! Açık bir belge: sayfalar, kamera, görüntü ve çizgi önbellekleri.
use crate::ink;
use crate::model::*;
use crate::pdfium::Outline;
use crate::store::{Notes, Settings};
use crate::worker::{night, Key};
use eframe::egui::{pos2, vec2, Color32, ColorImage, Mesh, Painter, Pos2, Rect, TextureFilter, TextureHandle, TextureOptions, Vec2};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const GAP: f32 = 16.0;

#[derive(PartialEq, Clone, Copy)]
pub enum State {
    Loading,
    Password { wrong: bool },
    Ready,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fit {
    Width,
    Page,
    Free,
}

#[derive(Default)]
pub struct Tex {
    pub base: Option<(Key, TextureHandle)>,
    pub detail: Option<(Key, TextureHandle)>,
    pub used: u64,
}

pub struct Selection {
    pub page: u64,
    pub idx: Vec<usize>,
}

#[derive(Default)]
pub struct Find {
    pub open: bool,
    pub focus: bool,
    pub query: String,
    pub sent: String,
    pub gen: u64,
    pub busy: bool,
    /// (pdf sayfası, parçalar), sayfa sırasında
    pub hits: Vec<(u32, Vec<[f32; 4]>)>,
    pub at: usize,
}

/// Bir sayfanın çizgilerinin hazır üçgenleri. Yeni çizgi eklenince yalnız o eklenir.
#[derive(Default)]
pub struct InkCache {
    rev: u64,
    scale: f32,
    night: bool,
    done: Vec<Arc<Stroke>>,
    mesh: Arc<Mesh>,
    /// Örgünün ekran kartındaki kopyası; yalnız örgü değişince yeniden yüklenir.
    gpu: Arc<Mutex<crate::gpu::Buf>>,
    placed: Arc<Mesh>,
    placed_at: (Pos2, f32),
    /// Renk başına fosforlu üçgenleri (sayfa orijinine göre, `scale` ölçeğinde)
    pub hl: Vec<([u8; 3], Arc<Vec<[f32; 2]>>)>,
}

/// Kameranın bir andaki hâli
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct View {
    cam: Vec2,
    zoom: f32,
    fit: Fit,
}

pub fn ink_color(c: [u8; 3], is_night: bool) -> Color32 {
    if is_night { night(c) } else { Color32::from_rgb(c[0], c[1], c[2]) }
}

impl InkCache {
    /// `settle`: yakınlaştırma sürerken false; eski örgü ölçeklenerek gösterilir.
    pub fn update(&mut self, p: &Page, scale: f32, ppp: f32, is_night: bool, settle: bool) {
        let same = self.night == is_night && (self.scale == scale || (!settle && self.scale > 0.0));
        if same && self.rev == p.rev {
            return;
        }
        let keep = same
            && self.done.len() <= p.strokes.len()
            && self.done.iter().zip(&p.strokes).all(|(a, b)| Arc::ptr_eq(a, b));
        if !keep {
            *self = InkCache { scale, night: is_night, ..Default::default() };
        }
        for s in &p.strokes[self.done.len()..] {
            match s.kind {
                Kind::Image => {}
                Kind::Pen => ink::pen_mesh(Arc::make_mut(&mut self.mesh), s, self.scale, ppp, ink_color(s.color, is_night)),
                Kind::Highlighter => {
                    let i = self.hl.iter().position(|(c, _)| *c == s.color).unwrap_or_else(|| {
                        self.hl.push((s.color, Default::default()));
                        self.hl.len() - 1
                    });
                    ink::highlighter_tris(Arc::make_mut(&mut self.hl[i].1), s, self.scale, ppp);
                }
            }
        }
        self.done = p.strokes.clone();
        self.rev = p.rev;
        self.gpu.lock().unwrap().stale = true;
        self.placed_at = (Pos2::ZERO, 0.0);
    }

    pub fn factor(&self, scale: f32) -> f32 {
        if self.scale > 0.0 { scale / self.scale } else { 1.0 }
    }

    pub fn gpu_mesh(&self) -> Option<(Arc<Mesh>, Arc<Mutex<crate::gpu::Buf>>)> {
        (!self.mesh.is_empty()).then(|| (self.mesh.clone(), self.gpu.clone()))
    }

    /// Küçük resimler için: örgüyü ekran konumuna taşınmış olarak verir.
    pub fn mesh_at(&mut self, origin: Pos2, scale: f32) -> Option<Arc<Mesh>> {
        if self.mesh.is_empty() {
            return None;
        }
        let k = self.factor(scale);
        if self.placed_at != (origin, k) {
            let mut m = Mesh::clone(&self.mesh);
            for v in &mut m.vertices {
                v.pos = origin + v.pos.to_vec2() * k;
            }
            self.placed = Arc::new(m);
            self.placed_at = (origin, k);
        }
        Some(self.placed.clone())
    }
}

pub struct Doc {
    pub id: u64,
    pub title: String,
    pub path: Option<PathBuf>,
    /// Not dosyasının anahtarı: PDF içeriğinin özeti. Dosya taşınsa da notlar bulunur.
    pub key: String,
    pub bytes: Option<Arc<Vec<u8>>>,
    pub password: Option<String>,
    pub pw_input: String,
    pub state: State,
    pub pages: Vec<Page>,
    pub margin: f32,
    pub outline: Vec<Outline>,
    pub hist: History,
    pub sel: Option<Selection>,
    pub find: Find,
    pub dirty: Option<Instant>,
    /// Eğitim sayfası: diske yazılmaz
    pub temp: bool,

    pub cur: usize,
    pub cam: Vec2,
    pub zoom: f32,
    pub tcam: Vec2,
    pub tzoom: f32,
    pub fit: Fit,
    /// Sayfa yatayda hep ortada dursun
    pub lock_x: bool,
    placed: bool,
    restore: usize,
    pub layout: Vec<Rect>,
    layout_sig: (usize, u64, u32, bool, usize),

    pub tex: HashMap<u32, Tex>,
    pub thumbs: HashMap<u32, (Key, TextureHandle)>,
    pub ink: HashMap<u64, InkCache>,
    pub thumb_ink: HashMap<u64, InkCache>,
    pub frame: u64,
    /// Yapıştırılmış resimlerin dokuları
    pub pics: HashMap<u64, (u64, Option<TextureHandle>)>,
}

impl Doc {
    pub fn new(title: String, path: Option<PathBuf>, key: String, bytes: Option<Arc<Vec<u8>>>) -> Self {
        Self {
            id: next_id(),
            title,
            path,
            key,
            bytes,
            password: None,
            pw_input: String::new(),
            state: State::Loading,
            pages: vec![],
            margin: 0.0,
            outline: vec![],
            hist: History::default(),
            sel: None,
            find: Find::default(),
            dirty: None,
            temp: false,
            cur: 0,
            cam: Vec2::ZERO,
            zoom: 1.0,
            tcam: Vec2::ZERO,
            tzoom: 1.0,
            fit: Fit::Width,
            lock_x: false,
            placed: false,
            restore: 0,
            layout: vec![],
            layout_sig: Default::default(),
            tex: HashMap::new(),
            thumbs: HashMap::new(),
            ink: HashMap::new(),
            thumb_ink: HashMap::new(),
            frame: 0,
            pics: HashMap::new(),
        }
    }

    /// PDF sayfa boyutları geldikten sonra kayıtlı notlarla birleştirir.
    pub fn ready(&mut self, sizes: &[(f32, f32)], notes: Option<Notes>) {
        if let Some(n) = notes {
            // Notlardaki PDF sayfaları eksiksiz ve sıralıysa olduğu gibi kullan.
            let pdf: Vec<u32> = n.pages.iter().filter_map(|p| if let Source::Pdf(i) = p.src { Some(i) } else { None }).collect();
            if !n.pages.is_empty() && pdf.iter().copied().eq(0..sizes.len() as u32) {
                self.pages = n.pages;
                self.margin = n.margin.clamp(0.0, 2.0);
                self.restore = n.last_page.min(self.pages.len() - 1);
            }
        }
        if self.pages.is_empty() {
            self.pages = sizes.iter().enumerate().map(|(i, s)| Page::new(Source::Pdf(i as u32), s.0, s.1)).collect();
        }
        self.state = State::Ready;
    }

    pub fn notes(&self) -> Notes {
        Notes {
            version: 1,
            title: self.title.clone(),
            path: self.path.clone(),
            margin: self.margin,
            last_page: self.cur,
            pages: self.pages.clone(),
        }
    }

    pub fn touch(&mut self) {
        self.dirty.get_or_insert_with(Instant::now);
    }

    pub fn changed(&mut self, page: usize) {
        self.pages[page].rev = next_id();
        self.touch();
    }

    pub fn page_w(&self, i: usize) -> f32 {
        self.pages[i].w * (1.0 + self.margin)
    }

    pub fn relayout(&mut self, single: bool) {
        let sig = (self.pages.len(), self.pages.iter().fold(0, |a: u64, p| a.wrapping_mul(31).wrapping_add(p.id)), self.margin.to_bits(), single, if single { self.cur } else { 0 });
        if sig == self.layout_sig && self.layout.len() == self.pages.len() {
            return;
        }
        self.layout_sig = sig;
        let mut y = 0.0;
        self.layout = (0..self.pages.len())
            .map(|i| {
                let (w, h) = (self.page_w(i), self.pages[i].h);
                if single {
                    return if i == self.cur { Rect::from_min_size(pos2(-w / 2.0, 0.0), vec2(w, h)) } else { Rect::NOTHING };
                }
                let r = Rect::from_min_size(pos2(-w / 2.0, y), vec2(w, h));
                y += h + GAP;
                r
            })
            .collect();
    }

    // ------------------------------------------------------------ kamera

    pub fn fit_zoom(&self, safe: Rect, fit: Fit) -> f32 {
        let i = self.cur.min(self.pages.len() - 1);
        let w = safe.width() / self.page_w(i);
        match fit {
            Fit::Page => w.min(safe.height() / self.pages[i].h),
            // Geniş ekranda sayfayı dev gibi göstermek yerine rahat okunur bir üst sınır koy.
            _ => w.min(2.4),
        }
        .clamp(0.1, 8.0)
    }

    fn clamp_cam(&mut self, safe: Rect) {
        let b = self.layout.iter().filter(|r| r.is_positive()).fold(Rect::NOTHING, |a, r| a.union(*r));
        if !b.is_positive() {
            return;
        }
        let half = safe.size() / 2.0 / self.tzoom;
        let ax = |c: f32, lo: f32, hi: f32, h: f32| if hi - lo <= 2.0 * h { (lo + hi) / 2.0 } else { c.clamp(lo + h, hi - h) };
        self.tcam.x = if self.lock_x {
            ax(self.tcam.x, b.min.x, b.max.x, half.x)
        } else {
            // Yanlara serbest; sayfanın en az bir şeridi ekranda kalsın.
            let keep = (b.width() * 0.5).min(half.x * 0.5);
            self.tcam.x.clamp(b.min.x - half.x + keep, b.max.x + half.x - keep)
        };
        self.tcam.y = ax(self.tcam.y, b.min.y, b.max.y, half.y);
    }

    pub fn animate(&mut self, safe: Rect, dt: f32, single: bool) -> bool {
        self.relayout(single);
        if self.fit != Fit::Free {
            let z = self.fit_zoom(safe, self.fit);
            if (z - self.tzoom).abs() > 1e-4 {
                self.tzoom = z;
            }
        }
        if !self.placed {
            self.placed = true;
            self.cur = self.restore;
            self.relayout(single);
            self.tzoom = self.fit_zoom(safe, self.fit);
            self.go(self.cur, safe, single);
            self.clamp_cam(safe);
            (self.cam, self.zoom) = (self.tcam, self.tzoom);
        }
        self.clamp_cam(safe);
        let k = 1.0 - (-dt * 20.0).exp();
        let (iz, tz) = (1.0 / self.zoom, 1.0 / self.tzoom);
        self.zoom = 1.0 / (iz + (tz - iz) * k);
        self.cam += (self.tcam - self.cam) * k;
        let still = (self.zoom / self.tzoom - 1.0).abs() < 5e-4 && ((self.tcam - self.cam) * self.zoom).length() < 0.3;
        if still {
            (self.cam, self.zoom) = (self.tcam, self.tzoom);
        }
        if !single {
            // Görünür alanın üst üçte birindeki sayfa "şu anki" sayfadır.
            let y = self.cam.y - safe.height() / self.zoom * 0.17;
            let n = self.layout.partition_point(|r| r.max.y + GAP * 0.5 < y);
            self.cur = n.min(self.pages.len() - 1);
        }
        !still
    }

    pub fn to_screen(&self, safe: Rect, p: Pos2) -> Pos2 {
        safe.center() + (p.to_vec2() - self.cam) * self.zoom
    }
    pub fn to_content(&self, safe: Rect, p: Pos2) -> Pos2 {
        (self.cam + (p - safe.center()) / self.zoom).to_pos2()
    }

    /// Sayfanın üstüne gider.
    pub fn go(&mut self, i: usize, safe: Rect, single: bool) {
        let i = i.min(self.pages.len() - 1);
        let dir = (i as f32 - self.cur as f32).clamp(-1.0, 1.0);
        self.sel = None;
        if single && i != self.cur {
            self.cur = i;
            self.relayout(true);
            if self.fit != Fit::Free {
                self.tzoom = self.fit_zoom(safe, self.fit);
            }
            self.tcam = vec2(self.tcam.x, self.layout[i].min.y + safe.height() / 2.0 / self.tzoom);
            self.clamp_cam(safe);
            self.zoom = self.tzoom;
            self.cam = self.tcam + vec2(0.0, -dir * 90.0 / self.zoom);
            return;
        }
        self.relayout(single);
        self.tcam = vec2(self.tcam.x, self.layout[i].min.y + safe.height() / 2.0 / self.tzoom);
        // Uzak sayfaya giderken aradaki yüzlerce sayfayı kaydırma, son ekran boyunu göster.
        let max = safe.height() * 1.2 / self.zoom;
        let d = self.tcam.y - self.cam.y;
        if d.abs() > max {
            self.cam.y = self.tcam.y - max * d.signum();
        }
        self.cur = i;
    }

    pub fn zoom_at(&mut self, safe: Rect, at: Pos2, factor: f32) {
        self.fit = Fit::Free;
        let c = self.tcam + (at - safe.center()) / self.tzoom;
        self.tzoom = (self.tzoom * factor).clamp(0.15, 10.0);
        let (was, w) = (self.tcam.x, self.page_w(self.cur) * self.tzoom);
        self.tcam = c - (at - safe.center()) / self.tzoom;
        // Ekrana sığan sayfa ortada kalsın; kullanıcı bilerek yana aldıysa dokunma.
        if w <= safe.width() && (was.abs() < 1.0 || w * (1.0 / factor) > safe.width()) {
            self.tcam.x = 0.0;
        }
    }

    pub fn view(&self) -> View {
        View { cam: self.tcam, zoom: self.tzoom, fit: self.fit }
    }

    /// Görünüme canlandırmadan döner: çizmeye başlanınca sayfa kalemin altında oynamaz.
    pub fn set_view(&mut self, v: View) {
        (self.tcam, self.tzoom, self.fit) = (v.cam, v.zoom, v.fit);
        (self.cam, self.zoom) = (v.cam, v.zoom);
    }

    /// Sayfayı yatayda ortalar ve genişliğe sığdırır; okunan yer korunur.
    pub fn center(&mut self) {
        self.fit = Fit::Width;
        self.tcam.x = 0.0;
    }

    pub fn centered(&self) -> bool {
        self.fit == Fit::Width && self.tcam.x.abs() * self.tzoom < 1.0
    }

    // ------------------------------------------------------------ düzenleme

    pub fn step_history(&mut self, redo: bool) -> Option<usize> {
        self.sel = None;
        let at = if redo { self.hist.redo(&mut self.pages) } else { self.hist.undo(&mut self.pages) }?;
        self.cur = self.cur.min(self.pages.len() - 1);
        self.touch();
        Some(at)
    }

    pub fn page_index(&self, id: u64) -> Option<usize> {
        self.pages.iter().position(|p| p.id == id)
    }

    pub fn insert_blank(&mut self, after: usize, paper: Paper) {
        self.hist.before_pages(&self.pages);
        let (w, h) = (self.pages[after].w, self.pages[after].h);
        self.pages.insert(after + 1, Page::new(Source::Blank(paper), w, h));
        self.touch();
    }

    pub fn delete_blank(&mut self, i: usize) {
        if self.pages.len() > 1 && matches!(self.pages[i].src, Source::Blank(_)) {
            self.hist.before_pages(&self.pages);
            self.pages.remove(i);
            self.cur = self.cur.min(self.pages.len() - 1);
            self.sel = None;
            self.touch();
        }
    }

    pub fn sel_bbox(&self) -> Option<(usize, Rect)> {
        let s = self.sel.as_ref()?;
        let i = self.page_index(s.page)?;
        let mut r = Rect::NOTHING;
        for k in &s.idx {
            let b = self.pages[i].strokes.get(*k)?.bbox;
            r = r.union(Rect::from_min_max(pos2(b[0], b[1]), pos2(b[2], b[3])));
        }
        r.is_finite().then_some((i, r))
    }

    pub fn sel_strokes(&self) -> Vec<Arc<Stroke>> {
        let Some(s) = &self.sel else { return vec![] };
        let Some(i) = self.page_index(s.page) else { return vec![] };
        s.idx.iter().filter_map(|k| self.pages[i].strokes.get(*k).cloned()).collect()
    }

    pub fn sel_delete(&mut self) {
        let Some(s) = self.sel.take() else { return };
        let Some(i) = self.page_index(s.page) else { return };
        self.hist.before_strokes(&self.pages[i]);
        let mut k = 0;
        self.pages[i].strokes.retain(|_| {
            k += 1;
            !s.idx.contains(&(k - 1))
        });
        self.changed(i);
    }

    pub fn sel_recolor(&mut self, c: [u8; 3]) {
        let Some(s) = &self.sel else { return };
        let Some(i) = self.page_index(s.page) else { return };
        self.hist.before_strokes(&self.pages[i]);
        for k in &s.idx {
            if let Some(st) = self.pages[i].strokes.get_mut(*k) {
                Arc::make_mut(st).color = c;
            }
        }
        self.changed(i);
    }

    /// Sayfadaki resimleri çizer; mürekkep üstlerine gelir.
    pub fn paint_pics(&mut self, p: &Painter, i: usize, at: Pos2, z: f32) {
        for s in &self.pages[i].strokes {
            let Some(pic) = &s.pic else { continue };
            let b = s.bbox;
            let r = Rect::from_min_max(at + vec2(b[0], b[1]) * z, at + vec2(b[2], b[3]) * z);
            if !r.intersects(p.clip_rect()) {
                continue;
            }
            let load = || {
                let i = image::load_from_memory(&pic.jpg).ok()?.into_rgb8();
                let c = ColorImage::from_rgb([i.width() as usize, i.height() as usize], i.as_raw());
                Some(p.ctx().load_texture("resim", c, TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR }))
            };
            let t = self.pics.entry(pic.id).or_insert_with(|| (0, load()));
            t.0 = self.frame;
            if let Some(t) = &t.1 {
                p.image(t.id(), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
            }
        }
    }

    /// Boş sayfanın taşınıp taşınamayacağı: PDF'in kendi sayfaları dosyadaki sırasında kalır.
    pub fn loose(&self, i: usize) -> bool {
        self.pages.get(i).is_some_and(|p| matches!(p.src, Source::Blank(_)))
    }

    /// Boş sayfayı `to` numaralı sayfanın önüne taşır (`to` = sayfa sayısı: sona). Yeni sırasını verir.
    pub fn move_page(&mut self, from: usize, to: usize) -> usize {
        let at = if to > from { to - 1 } else { to }.min(self.pages.len() - 1);
        if self.loose(from) && at != from {
            self.hist.before_pages(&self.pages);
            let p = self.pages.remove(from);
            self.pages.insert(at, p);
            self.sel = None;
            self.touch();
            return at;
        }
        from
    }

    /// `i` numaralı sayfanın önüne boş sayfa koyar.
    pub fn insert_before(&mut self, i: usize, paper: Paper) {
        self.hist.before_pages(&self.pages);
        let (w, h) = (self.pages[i].w, self.pages[i].h);
        self.pages.insert(i, Page::new(Source::Blank(paper), w, h));
        self.touch();
    }

    pub fn duplicate_blank(&mut self, i: usize) {
        if self.loose(i) {
            self.hist.before_pages(&self.pages);
            let mut p = self.pages[i].clone();
            (p.id, p.rev) = (crate::model::next_id(), crate::model::next_id());
            self.pages.insert(i + 1, p);
            self.touch();
        }
    }

    /// `i` numaralı boş sayfanın ya da (`None`) bütün boş sayfaların kâğıdını değiştirir.
    pub fn set_paper(&mut self, i: Option<usize>, k: Paper) {
        let hit = |n: usize, p: &Page| i.is_none_or(|i| i == n) && matches!(p.src, Source::Blank(q) if q != k);
        if self.pages.iter().enumerate().any(|(n, p)| hit(n, p)) {
            self.hist.before_pages(&self.pages);
            for (n, p) in self.pages.iter_mut().enumerate() {
                if hit(n, p) {
                    p.src = Source::Blank(k);
                }
            }
            self.touch();
        }
    }

    /// Çizgileri sayfaya ekleyip seçili bırakır; `at` verilirse oraya ortalar.
    pub fn paste(&mut self, i: usize, st: &[Arc<Stroke>], at: Option<Pos2>) {
        if st.is_empty() {
            return;
        }
        let mut b = Rect::NOTHING;
        for s in st {
            b = b.union(Rect::from_min_max(pos2(s.bbox[0], s.bbox[1]), pos2(s.bbox[2], s.bbox[3])));
        }
        let mut d = at.map_or(vec2(14.0, 14.0), |p| p - b.center());
        let (w, h) = (self.page_w(i), self.pages[i].h);
        d.x = d.x.clamp(-b.min.x, (w - b.max.x).max(-b.min.x));
        d.y = d.y.clamp(-b.min.y, (h - b.max.y).max(-b.min.y));
        self.hist.before_strokes(&self.pages[i]);
        let n = self.pages[i].strokes.len();
        self.pages[i].strokes.extend(st.iter().map(|s| Arc::new(s.transformed((0.0, 0.0), 1.0, (d.x, d.y)))));
        self.sel = Some(Selection { page: self.pages[i].id, idx: (n..n + st.len()).collect() });
        self.changed(i);
    }

    pub fn default_export(&self) -> String {
        format!("{} (çözülmüş).pdf", self.title)
    }

    /// Görünmeyen sayfaların dokularını bırak.
    pub fn trim(&mut self, _s: &Settings) {
        self.frame += 1;
        let f = self.frame;
        if self.pics.len() > 12 {
            self.pics.retain(|_, t| t.0 + 300 > f);
        }
        if self.tex.len() > 10 {
            let mut v: Vec<(u64, u32)> = self.tex.iter().map(|(k, t)| (t.used, *k)).collect();
            v.sort();
            for (used, k) in v.iter().take(self.tex.len() - 10) {
                if *used + 2 < f {
                    self.tex.remove(k);
                }
            }
        }
        if self.ink.len() > 24 {
            let keep: Vec<u64> = (self.cur.saturating_sub(5)..(self.cur + 6).min(self.pages.len())).map(|i| self.pages[i].id).collect();
            self.ink.retain(|k, _| keep.contains(k));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(n: usize) -> Doc {
        let mut d = Doc::new("t".into(), None, "k".into(), None);
        d.ready(&vec![(600.0, 800.0); n], None);
        d
    }
    const SAFE: Rect = Rect { min: Pos2 { x: 76.0, y: 60.0 }, max: Pos2 { x: 1276.0, y: 860.0 } };

    fn settle(d: &mut Doc, single: bool) {
        for _ in 0..200 {
            d.animate(SAFE, 1.0 / 60.0, single);
        }
    }

    #[test]
    fn page_navigation_lands_on_page_top() {
        for single in [false, true] {
            let mut d = doc(50);
            settle(&mut d, single);
            for i in [1, 2, 30, 3, 49] {
                d.go(i, SAFE, single);
                settle(&mut d, single);
                assert_eq!(d.cur, i, "tek sayfa: {single}");
                if i < 49 {
                    let y = d.to_screen(SAFE, d.layout[i].min).y;
                    assert!((y - SAFE.min.y).abs() < 1.0, "{y}");
                }
            }
        }
    }

    #[test]
    fn page_moves_sideways_until_centered_or_locked() {
        let mut d = doc(5);
        settle(&mut d, false);
        assert!(d.centered());
        d.tcam.x += 200.0;
        settle(&mut d, false);
        assert!((d.cam.x - 200.0).abs() < 0.5 && !d.centered());
        d.tcam.x += 1e6;
        settle(&mut d, false);
        assert!(d.to_screen(SAFE, d.layout[0].max).x > SAFE.min.x + 50.0, "sayfa ekrandan tümüyle çıkmaz");
        d.center();
        settle(&mut d, false);
        assert!(d.cam.x == 0.0 && d.centered());
        d.lock_x = true;
        d.tcam.x += 200.0;
        settle(&mut d, false);
        assert_eq!(d.cam.x, 0.0);
    }

    #[test]
    fn zoom_keeps_point_under_cursor() {
        let mut d = doc(5);
        settle(&mut d, false);
        d.go(2, SAFE, false);
        settle(&mut d, false);
        let at = pos2(700.0, 500.0);
        let c = d.to_content(SAFE, at);
        d.zoom_at(SAFE, at, 1.8);
        settle(&mut d, false);
        assert!((d.to_screen(SAFE, c) - at).length() < 1.0);
    }

    #[test]
    fn notes_merge_keeps_blank_pages_and_rejects_mismatch() {
        let mut d = doc(3);
        d.insert_blank(0, Paper::Grid);
        d.cur = 2;
        let n = d.notes();
        let j = serde_json::to_vec(&n).unwrap();
        let mut e = Doc::new("t".into(), None, "k".into(), None);
        e.ready(&vec![(600.0, 800.0); 3], Some(serde_json::from_slice(&j).unwrap()));
        assert_eq!(e.pages.len(), 4);
        assert_eq!(e.restore, 2);
        let mut f = Doc::new("t".into(), None, "k".into(), None);
        f.ready(&vec![(600.0, 800.0); 5], Some(serde_json::from_slice(&j).unwrap()));
        assert_eq!(f.pages.len(), 5);
    }

    #[test]
    fn selection_edit_and_undo() {
        let mut d = doc(1);
        let s = |x: f32| Arc::new(Stroke::new(Kind::Pen, [0; 3], true, vec![Pt::new(x, 10.0, 2.0), Pt::new(x + 9.0, 10.0, 2.0)]));
        d.paste(0, &[s(10.0), s(40.0)], None);
        assert_eq!(d.sel.as_ref().unwrap().idx, vec![0, 1]);
        d.sel_recolor([9, 9, 9]);
        assert_eq!(d.pages[0].strokes[1].color, [9, 9, 9]);
        d.sel_delete();
        assert!(d.pages[0].strokes.is_empty());
        d.step_history(false);
        d.step_history(false);
        assert_eq!(d.pages[0].strokes[1].color, [0, 0, 0]);
    }

    #[test]
    fn blank_pages_move_copy_and_change_paper() {
        let mut d = doc(2);
        d.insert_blank(1, Paper::Grid);
        let id = d.pages[2].id;
        assert_eq!(d.move_page(2, 0), 0);
        assert_eq!(d.pages[0].id, id);
        // PDF'in kendi sayfası yerinden oynamaz.
        assert_eq!(d.move_page(1, 0), 1);
        d.duplicate_blank(0);
        assert!(d.pages.len() == 4 && d.pages[1].id != id && d.loose(1));
        d.set_paper(None, Paper::Dots);
        assert!(d.pages[..2].iter().all(|p| p.src == Source::Blank(Paper::Dots)));
        assert_eq!(d.pages[2].src, Source::Pdf(0));
        assert_eq!(d.move_page(0, 4), 3);
        for _ in 0..5 {
            d.step_history(false);
        }
        assert!(d.pages.len() == 2 && (0..2).all(|k| d.pages[k].src == Source::Pdf(k as u32)));
    }
}
