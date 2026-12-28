//! PDFium'un tek sahibi olan iş parçacığı. Arayüz her karede istediği görüntülerin güncel listesini
//! verir; eskimiş istekler böylece hiç işlenmez ve kaydırma sırasında kuyruk birikmez.
use crate::model::Page;
use crate::pdfium::{self, Api, OpenError, Outline, PdfDoc};
use eframe::egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Key {
    pub doc: u64,
    pub page: u32,
    pub full: [u32; 2],
    /// Sayfa görüntüsü içindeki bölge: x, y, w, h
    pub reg: [u32; 4],
    pub night: bool,
}

pub enum Cmd {
    Open { doc: u64, key: String, bytes: Arc<Vec<u8>>, password: Option<String> },
    Close(u64),
    /// Açmadan yalnız önizleme üret
    Preview(String),
    Search { doc: u64, gen: u64, query: String, pages: Vec<u32> },
    Export { bytes: Option<Arc<Vec<u8>>>, password: Option<String>, pages: Vec<Page>, margin: f32, path: PathBuf },
}

pub enum Reply {
    Opened { doc: u64, sizes: Vec<(f32, f32)>, outline: Vec<Outline> },
    NeedPassword { doc: u64, wrong: bool },
    OpenFailed { doc: u64, err: String },
    Rendered { key: Key, tex: TextureHandle },
    RenderFailed(Key),
    Found { doc: u64, gen: u64, page: u32, hits: Vec<Vec<[f32; 4]>> },
    SearchDone { doc: u64, gen: u64 },
    Exported(Result<PathBuf, String>),
    /// (anahtar, sayfa sayısı)
    Previewed(String, usize),
    Fatal(String),
}

#[derive(Default)]
struct Inbox {
    cmds: VecDeque<Cmd>,
    want: Vec<Key>,
    quit: bool,
}

pub struct Worker {
    inbox: Arc<(Mutex<Inbox>, Condvar)>,
    pub rx: Receiver<Reply>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Worker {
    pub fn start(ctx: Context) -> Self {
        let inbox: Arc<(Mutex<Inbox>, Condvar)> = Default::default();
        let (tx, rx) = channel();
        let ib = inbox.clone();
        let handle = std::thread::Builder::new()
            .name("pdf".into())
            .stack_size(16 << 20) // karmaşık PDF'lerde pdfium derin özyineleme yapar
            .spawn(move || run(ib, tx, ctx))
            .ok();
        Self { inbox, rx, handle }
    }
    pub fn send(&self, c: Cmd) {
        let mut g = self.inbox.0.lock().unwrap();
        // Toplu eklemede önizlemeler, kullanıcının beklediği işlerin önüne geçmesin.
        let at = if matches!(c, Cmd::Preview(_)) { g.cmds.len() } else { g.cmds.iter().position(|x| matches!(x, Cmd::Preview(_))).unwrap_or(g.cmds.len()) };
        g.cmds.insert(at, c);
        drop(g);
        self.inbox.1.notify_one();
    }
    /// Önem sırasıyla istenen görüntüler.
    pub fn want(&self, keys: Vec<Key>) {
        let mut g = self.inbox.0.lock().unwrap();
        if g.want != keys {
            g.want = keys;
            self.inbox.1.notify_one();
        }
    }
    /// Sıradaki komutları (dışa aktarma dahil) bitirip kapanır.
    pub fn finish(&mut self) {
        let mut g = self.inbox.0.lock().unwrap();
        g.quit = true;
        g.cmds.retain(|c| !matches!(c, Cmd::Preview(_)));
        drop(g);
        self.inbox.1.notify_one();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

struct Search {
    doc: u64,
    gen: u64,
    query: String,
    pages: VecDeque<u32>,
}

fn run(inbox: Arc<(Mutex<Inbox>, Condvar)>, tx: Sender<Reply>, ctx: Context) {
    let dir = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("Rablet");
    let api = match pdfium::init(&dir) {
        Ok(a) => a,
        Err(e) => {
            let _ = tx.send(Reply::Fatal(e));
            ctx.request_repaint();
            return;
        }
    };
    let mut docs: HashMap<u64, PdfDoc> = HashMap::new();
    let mut done: HashSet<Key> = HashSet::new();
    let mut search: Option<Search> = None;
    loop {
        enum Job {
            Cmd(Cmd),
            Render(Key),
            Search,
        }
        let job = {
            let mut g = inbox.0.lock().unwrap();
            loop {
                if let Some(c) = g.cmds.pop_front() {
                    break Job::Cmd(c);
                }
                if g.quit {
                    return;
                }
                let want = &g.want;
                done.retain(|k| want.contains(k));
                if let Some(k) = want.iter().find(|k| !done.contains(k) && docs.contains_key(&k.doc)) {
                    break Job::Render(*k);
                }
                if search.is_some() {
                    break Job::Search;
                }
                g = inbox.1.wait(g).unwrap();
            }
        };
        let reply = match job {
            Job::Cmd(c) => command(&api, &mut docs, &mut search, c),
            Job::Render(k) => {
                done.insert(k);
                Some(match render(&api, docs.get_mut(&k.doc).unwrap(), k) {
                    Some(img) => {
                        let tex = ctx.load_texture("sayfa", img, TextureOptions::LINEAR);
                        Reply::Rendered { key: k, tex }
                    }
                    None => Reply::RenderFailed(k),
                })
            }
            Job::Search => {
                let s = search.as_mut().unwrap();
                match (s.pages.pop_front(), docs.get_mut(&s.doc)) {
                    (Some(page), Some(d)) => {
                        let hits = api.search(d, page, &s.query);
                        (!hits.is_empty()).then(|| Reply::Found { doc: s.doc, gen: s.gen, page, hits })
                    }
                    _ => {
                        let s = search.take().unwrap();
                        Some(Reply::SearchDone { doc: s.doc, gen: s.gen })
                    }
                }
            }
        };
        if let Some(r) = reply {
            if tx.send(r).is_err() {
                return;
            }
            ctx.request_repaint();
        }
    }
}

fn preview(api: &Api, d: &mut PdfDoc, key: &str) {
    if d.sizes.is_empty() || crate::preview::path(key).exists() {
        return;
    }
    let w = crate::preview::WIDTH;
    let h = (w as f32 * d.sizes[0].1 / d.sizes[0].0).clamp(1.0, 900.0) as u32;
    if let Some(px) = api.render(d, 0, [w, h], [0, 0, w, h]) {
        crate::preview::write(key, w, h, &px);
    }
}

fn command(api: &Api, docs: &mut HashMap<u64, PdfDoc>, search: &mut Option<Search>, c: Cmd) -> Option<Reply> {
    match c {
        Cmd::Open { doc, key, bytes, password } => Some(match api.open(bytes, password.as_deref()) {
            Ok(mut d) => {
                // Parolalı PDF'in önizlemesi diske yazılmaz.
                if password.is_none() {
                    preview(api, &mut d, &key);
                }
                let r = Reply::Opened { doc, sizes: d.sizes.clone(), outline: api.outline(&d) };
                docs.insert(doc, d);
                r
            }
            Err(OpenError::Password) => Reply::NeedPassword { doc, wrong: password.is_some() },
            Err(OpenError::Other(err)) => Reply::OpenFailed { doc, err },
        }),
        Cmd::Preview(key) => {
            let bytes = std::fs::read(crate::store::pdf_path(&key)).ok()?;
            let mut d = api.open(Arc::new(bytes), None).ok()?;
            let n = d.sizes.len();
            preview(api, &mut d, &key);
            api.close(d);
            Some(Reply::Previewed(key, n))
        }
        Cmd::Close(doc) => {
            if let Some(d) = docs.remove(&doc) {
                api.close(d);
            }
            None
        }
        Cmd::Search { doc, gen, query, pages } => {
            *search = (!query.is_empty()).then(|| Search { doc, gen, query, pages: pages.into() });
            None
        }
        Cmd::Export { bytes, password, pages, margin, path } => Some(Reply::Exported(
            api.export(bytes.as_ref(), password.as_deref(), &pages, margin)
                .and_then(|b| crate::store::write_atomic(&path, &b))
                .map(|_| path),
        )),
    }
}

fn render(api: &Api, d: &mut PdfDoc, k: Key) -> Option<ColorImage> {
    let px = api.render(d, k.page, k.full, k.reg)?;
    let px = px
        .into_iter()
        .map(|[r, g, b, _]| if k.night { night([r, g, b]) } else { Color32::from_rgb(r, g, b) })
        .collect();
    Some(ColorImage::new([k.reg[2] as usize, k.reg[3] as usize], px))
}

/// Gece modu: parlaklığı çevirir, renk tonunu korur (kırmızı kırmızı kalır), siyahı yumuşatır.
pub fn night([r, g, b]: [u8; 3]) -> Color32 {
    let s = r.max(g).max(b) as i32 + r.min(g).min(b) as i32;
    let f = |c: u8| {
        let v = (c as i32 + 255 - s).clamp(0, 255);
        (26 + v * 209 / 255) as u8
    };
    Color32::from_rgb(f(r), f(g), f(b))
}
