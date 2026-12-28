//! Uygulama kabuğu: belgeler, kısayollar, kayıt ve arka plan işleri.
use crate::canvas::{Canvas, Do};
use crate::doc::{Doc, Fit, State};
use crate::driver;
use crate::model::{next_id, Page, Source};
use crate::pen::{Pen, Source as PenSource};
use crate::store::{self, Notes, PenInput, Recent, Settings, Tool};
use crate::sync::{self, Ask, Finder, Incoming, Item, Job, Listener, Parcel};
use crate::theme;
use crate::worker::{Cmd, Reply, Worker};
use eframe::egui::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub enum Msg {
    Picked(Vec<PathBuf>),
    /// `key`: kitaplıktan açılıyorsa bilinen anahtar
    Read { path: Option<PathBuf>, title: String, key: Option<String>, res: Result<(Arc<Vec<u8>>, String, Result<Option<Notes>, String>), String> },
    /// Açılmadan kitaplığa eklendi (ya da eski kayıt tamamlandı)
    Imported { path: Option<PathBuf>, title: String, key: String },
    Error(String),
    /// Tablet alanı değiştirildi
    Area(Result<(), String>),
    ExportTo { doc: u64, path: PathBuf },
    SaveFailed { key: String, err: String },
    /// Tanınmayan bir bilgisayar PDF göndermek istiyor
    SyncAsk(Ask),
    /// Ağdan belge geldi
    SyncIn(Incoming),
    /// Gelen notlar yazıldı; belge açıktı, yeniden açılsın
    Reopen(String),
}

/// Not yazan iş parçacığının sırası. Aynı belgeye yazmalar böylece birbirini ezmez.
enum Save {
    Notes(String, Notes),
    /// Eşitlemeyle gelen: eskisini yedekle, yaz, sonucu bildir
    File(PathBuf, Vec<u8>),
    Replace { key: String, notes: Notes, reopen: bool, done: Sender<Result<(), String>> },
}

/// PDF eşitleme penceresi ve bağlantıları
#[derive(Default)]
pub struct Sync {
    pub open: bool,
    pub picked: HashSet<String>,
    /// Seçimi elle değiştirilen bilgisayarlar
    pub targets: HashMap<String, bool>,
    pub finder: Option<Finder>,
    pub jobs: Vec<Job>,
    pub ask: Option<Ask>,
    listener: Option<Listener>,
}

pub struct Toast {
    pub text: String,
    pub bad: bool,
    pub at: Instant,
    pub reveal: Option<PathBuf>,
}

#[derive(Default)]
pub struct Timer {
    pub down: bool,
    pub acc: Duration,
    pub since: Option<Instant>,
    pub rang: bool,
}

impl Timer {
    pub fn elapsed(&self) -> Duration {
        self.acc + self.since.map_or(Duration::ZERO, |t| t.elapsed())
    }
    pub fn toggle(&mut self) {
        match self.since.take() {
            Some(t) => self.acc += t.elapsed(),
            None => self.since = Some(Instant::now()),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum SideTab {
    Library,
    Pages,
    Outline,
    Flags,
}

pub struct App {
    pub st: Settings,
    saved: String,
    saved_at: Instant,
    pub docs: Vec<Doc>,
    /// `None`: başlangıç ekranı
    pub active: Option<usize>,
    pub canvas: Canvas,
    pub worker: Worker,
    pub pen: Option<Pen>,
    pub driver: driver::Shared,
    driver_at: Instant,
    pub area_busy: bool,
    /// Kurulumda seçilen alan bu açılışta denendi
    area_tried: bool,
    pub tx: Sender<Msg>,
    rx: Receiver<Msg>,
    saver: Option<(Sender<Save>, std::thread::JoinHandle<()>)>,
    pending: HashMap<u64, Notes>,
    pub toasts: Vec<Toast>,
    pub previews: crate::preview::Previews,
    pub sync: Sync,
    pub video: crate::video::Videos,
    pub timer: Timer,
    pub side: SideTab,
    pub settings_open: bool,
    pub help_open: bool,
    pub fullscreen: bool,
    pub exporting: bool,
    pub fatal: Option<String>,
    /// Silgi/kaydırma modundan dönülecek yazma aracı
    pub last_ink: Tool,
    pub tutorial: Option<crate::tutorial::Tutorial>,
    pub scroll_thumb: bool,
    /// V'ye basıldığı ya da yapıştırıldığı görüldü; bırakılışı yeniden yapıştırmasın
    v_seen: bool,
    /// Önceki oturumdan yüklenmesi süren sekmeler, sırasıyla
    restoring: Vec<String>,
    order: Vec<String>,
    light: Option<bool>,
    #[cfg(feature = "dev")]
    pub dev: crate::dev::Dev,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, files: Vec<PathBuf>) -> Self {
        let ctx = &cc.egui_ctx;
        theme::fonts(ctx);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let st = Settings::load();
        let pen = match cc.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => Some(Pen::attach(h.hwnd.get(), ctx.clone())),
            _ => None,
        };
        let (tx, rx) = channel();
        let (stx, srx) = channel::<Save>();
        let (etx, ectx) = (tx.clone(), ctx.clone());
        let saver = std::thread::spawn(move || {
            for s in srx {
                match s {
                    Save::Notes(key, n) => {
                        if let Err(err) = n.save(&key) {
                            let _ = etx.send(Msg::SaveFailed { key, err });
                        }
                    }
                    Save::File(p, b) => {
                        if let Err(e) = store::write_atomic(&p, &b) {
                            let _ = etx.send(Msg::Error(e));
                        }
                    }
                    Save::Replace { key, notes, reopen, done } => {
                        let _ = done.send(store::replace_notes(&key, &notes));
                        if reopen {
                            let _ = etx.send(Msg::Reopen(key));
                        }
                    }
                }
                ectx.request_repaint();
            }
        });
        let mut a = Self {
            saved: String::new(),
            saved_at: Instant::now(),
            docs: vec![],
            active: None,
            canvas: Canvas::default(),
            worker: Worker::start(ctx.clone()),
            pen,
            driver: Default::default(),
            driver_at: Instant::now(),
            area_busy: false,
            area_tried: false,
            tx,
            rx,
            saver: Some((stx, saver)),
            pending: HashMap::new(),
            toasts: vec![],
            previews: Default::default(),
            sync: Default::default(),
            video: Default::default(),
            timer: Timer::default(),
            side: SideTab::Library,
            settings_open: false,
            help_open: false,
            fullscreen: false,
            exporting: false,
            fatal: None,
            last_ink: if matches!(st.tool, Tool::Pen | Tool::Highlighter | Tool::Shape) { st.tool } else { Tool::Pen },
            tutorial: None,
            scroll_thumb: true,
            v_seen: false,
            restoring: vec![],
            order: vec![],
            light: None,
            st,
            #[cfg(feature = "dev")]
            dev: Default::default(),
        };
        a.saved = serde_json::to_string(&a.st).unwrap_or_default();
        driver::refresh(&a.driver, ctx);
        a.apply_input();
        if files.is_empty() && !a.st.tutorial_seen {
            a.start_tutorial();
        }
        a.restore(ctx);
        a.add_files(ctx, files);
        a
    }

    pub fn toast(&mut self, text: impl Into<String>, bad: bool) {
        self.toasts.push(Toast { text: text.into(), bad, at: Instant::now(), reveal: None });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn apply_input(&mut self) {
        let Some(p) = &self.pen else { return };
        if let Err(e) = p.set_wintab(self.st.input == PenInput::Wintab) {
            self.st.input = PenInput::Auto;
            self.toast(e, true);
        }
    }

    // ------------------------------------------------------------ belgeler

    pub fn pick(&self, ctx: &Context) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            if let Some(v) = rfd::FileDialog::new().set_title("PDF aç").add_filter("PDF", &["pdf"]).pick_files() {
                let _ = tx.send(Msg::Picked(v));
                ctx.request_repaint();
            }
        });
    }

    /// Seçilen dosyalar: ilki açılır, hepsi kitaplığa girer.
    pub fn add_files(&mut self, ctx: &Context, files: Vec<PathBuf>) {
        let mut v = files.into_iter();
        if let Some(p) = v.next() {
            self.open_path(ctx, p);
        }
        let rest: Vec<PathBuf> = v.collect();
        if !rest.is_empty() {
            self.import(ctx, rest.into_iter().map(|p| (Some(p), None)).collect());
        }
    }

    /// Dosyaları açmadan kitaplığa kopyalar. Anahtarı bilinen eski kayıtların eksik kopyasını tamamlar.
    fn import(&self, ctx: &Context, v: Vec<(Option<PathBuf>, Option<String>)>) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            for (path, known) in v {
                let copy = known.as_deref().map(store::pdf_path).filter(|p| p.exists());
                let Some(from) = copy.or(path.clone()) else { continue };
                let m = match std::fs::read(&from) {
                    Ok(b) => {
                        let key = store::hash_hex(&b)[..32].to_string();
                        // Dosya sonradan değişmişse eski kayda başka içerik bağlama.
                        if known.as_ref().is_some_and(|k| *k != key) {
                            continue;
                        }
                        match store::keep_copy(&key, &b) {
                            Ok(()) => Msg::Imported { title: title_of(path.as_deref()), path, key },
                            Err(e) => Msg::Error(e),
                        }
                    }
                    Err(_) if known.is_some() => continue,
                    Err(e) => Msg::Error(format!("{} okunamadı: {e}", from.display())),
                };
                let _ = tx.send(m);
                ctx.request_repaint();
            }
        });
    }

    /// Önceki oturumun sekmelerini geri açar, kitaplıkta eksik kopya ve önizlemeleri tamamlar.
    fn restore(&mut self, ctx: &Context) {
        let list: Vec<Recent> = self.st.open.iter().filter_map(|k| self.st.recents.iter().find(|r| r.key == *k)).cloned().collect();
        self.order = list.iter().map(|r| r.key.clone()).collect();
        self.restoring = self.order.clone();
        for r in &list {
            self.open_recent(ctx, r);
        }
        let lack = self.st.recents.iter().filter(|r| r.path.is_some() && (!store::pdf_path(&r.key).exists() || !crate::preview::path(&r.key).exists()));
        let lack: Vec<_> = lack.map(|r| (r.path.clone(), Some(r.key.clone()))).collect();
        if !lack.is_empty() {
            self.import(ctx, lack);
        }
    }

    pub fn open_path(&mut self, ctx: &Context, path: PathBuf) {
        if let Some(i) = self.docs.iter().position(|d| d.path.as_ref() == Some(&path)) {
            self.switch(Some(i));
            return;
        }
        self.read(ctx, Some(path), None);
    }

    /// Uygulamayla gelen ders kitabını açar.
    pub fn open_ders(&mut self, ctx: &Context, d: &crate::dersler::Ders) {
        match d.file() {
            Ok(p) => self.open_path(ctx, p),
            Err(e) => self.toast(format!("“{}” hazırlanamadı: {e}", d.name), true),
        }
    }

    fn read(&self, ctx: &Context, path: Option<PathBuf>, known: Option<Recent>) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let key = known.as_ref().map(|r| r.key.clone());
            let copy = key.as_deref().map(store::pdf_path).filter(|p| p.exists());
            let title = known.map_or_else(|| title_of(path.as_deref()), |r| r.title);
            let res = match copy.or(path.clone()) {
                None => Err(format!("“{title}” artık bulunamıyor.")),
                Some(from) => std::fs::read(&from).map_err(|e| format!("“{title}” okunamadı: {e}")).map(|b| {
                    let key = store::hash_hex(&b)[..32].to_string();
                    if let Err(e) = store::keep_copy(&key, &b) {
                        let _ = tx.send(Msg::Error(e));
                    }
                    let notes = Notes::load(&key);
                    (Arc::new(b), key, notes)
                }),
            };
            let _ = tx.send(Msg::Read { path, title, key, res });
            ctx.request_repaint();
        });
    }

    /// Belgeyi listeden çıkarır; notlar kalır. Özgün dosya yerinde değilse Rablet'teki kopya da korunur.
    pub fn forget(&mut self, key: &str) {
        if let Some(i) = self.docs.iter().position(|d| d.key == key) {
            self.close_doc(i);
        }
        let Some(i) = self.st.recents.iter().position(|r| r.key == key) else { return };
        let r = self.st.recents.remove(i);
        let copy = store::pdf_path(key);
        if r.path.as_ref().is_some_and(|p| *p != copy && p.exists()) {
            let _ = std::fs::remove_file(store::pdf_path(key));
        }
        self.toast(format!("“{}” listeden çıkarıldı. Notların duruyor.", r.title), false);
    }

    pub fn new_notebook(&mut self) {
        let n = self.st.recents.iter().filter(|r| r.path.is_none()).count() + 1;
        self.notebook(format!("Defter {n}"));
    }

    /// Boş defter açar, anahtarını verir.
    pub fn notebook(&mut self, title: String) -> String {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        let key = format!("defter-{ms}");
        let mut d = Doc::new(title, None, key.clone(), None);
        d.pages = vec![Page::new(Source::Blank(self.st.paper), 595.0, 842.0)];
        d.ready(&[], None);
        d.touch();
        self.add_doc(d);
        key
    }

    pub fn open_recent(&mut self, ctx: &Context, r: &Recent) {
        if let Some(i) = self.docs.iter().position(|d| d.key == r.key) {
            self.switch(Some(i));
        } else if r.path.is_some() {
            self.read(ctx, r.path.clone(), Some(r.clone()));
        } else {
            match Notes::load(&r.key) {
                Ok(Some(n)) if !n.pages.is_empty() => {
                    let mut d = Doc::new(n.title.clone(), None, r.key.clone(), None);
                    d.ready(&[], Some(n));
                    self.add_doc(d);
                }
                Ok(_) => {
                    self.st.recents.retain(|x| x.key != r.key);
                    self.toast("Bu defter artık bulunamıyor.", true);
                }
                Err(e) => self.toast(e, true),
            }
        }
    }

    pub fn add_doc(&mut self, d: Doc) {
        let old = self.restoring.iter().position(|k| *k == d.key).map(|i| self.restoring.remove(i));
        if !d.temp && old.is_none() {
            self.st.touch_recent(Recent { title: d.title.clone(), path: d.path.clone(), key: d.key.clone(), page: 0, pages: 0 });
        }
        let id = d.id;
        let front = old.is_none() || self.st.front.as_ref() == Some(&d.key);
        let was = self.active.map(|i| self.docs[i].id);
        self.docs.push(d);
        if old.is_some() {
            // Okumalar karışık sırada biter; sekmeleri eski yerlerine diz.
            let order = &self.order;
            self.docs.sort_by_key(|d| order.iter().position(|k| *k == d.key).unwrap_or(usize::MAX));
        }
        let at = |id: u64| self.docs.iter().position(|d| d.id == id);
        if front {
            let to = at(id);
            self.active = was.and_then(at);
            self.switch(to);
        } else {
            self.active = was.and_then(at);
        }
    }

    /// Açık sekmeleri ve kalınan sayfaları ayarlara yansıtır.
    fn sync_session(&mut self) {
        for d in self.docs.iter().filter(|d| d.state == State::Ready && !d.temp) {
            if let Some(r) = self.st.recents.iter_mut().find(|r| r.key == d.key) {
                (r.page, r.pages) = (d.cur, d.pages.len());
            }
        }
        if self.restoring.is_empty() {
            self.st.open = self.docs.iter().filter(|d| !d.temp).map(|d| d.key.clone()).collect();
            self.st.front = self.active.map(|i| &self.docs[i]).filter(|d| !d.temp).map(|d| d.key.clone());
        }
    }

    pub fn switch(&mut self, to: Option<usize>) {
        if let Some(d) = self.active.and_then(|i| self.docs.get_mut(i)) {
            self.canvas.finish(d, &self.st);
        }
        self.canvas.cancel();
        self.active = to;
        self.previews.forget_missing();
        self.scroll_thumb = true;
    }

    fn save_doc(&mut self, i: usize) {
        let d = &mut self.docs[i];
        if d.state != State::Ready {
            return;
        }
        d.dirty = None;
        if d.temp {
            return;
        }
        if let Some((tx, _)) = &self.saver {
            let _ = tx.send(Save::Notes(d.key.clone(), d.notes()));
        }
    }

    pub fn close_doc(&mut self, i: usize) {
        if self.active == Some(i) {
            self.canvas.finish(&mut self.docs[i], &self.st);
        }
        self.save_doc(i);
        self.sync_session();
        let d = self.docs.remove(i);
        self.worker.send(Cmd::Close(d.id));
        self.canvas.cancel();
        self.active = match self.active {
            _ if self.docs.is_empty() => None,
            Some(a) if a > i || a >= self.docs.len() => Some(a - 1),
            a => a,
        };
    }

    pub fn unlock(&mut self, i: usize) {
        let d = &mut self.docs[i];
        d.password = Some(std::mem::take(&mut d.pw_input));
        d.state = State::Loading;
        if let Some(b) = &d.bytes {
            self.worker.send(Cmd::Open { doc: d.id, key: d.key.clone(), bytes: b.clone(), password: d.password.clone() });
        }
    }

    pub fn export_dialog(&mut self, ctx: &Context) {
        let Some(d) = self.active.and_then(|i| self.docs.get(i)).filter(|d| d.state == State::Ready) else { return };
        let (tx, ctx, id, name) = (self.tx.clone(), ctx.clone(), d.id, d.default_export());
        let dir = d.path.as_ref().filter(|p| **p != store::pdf_path(&d.key)).and_then(|p| p.parent()).map(|p| p.to_path_buf());
        std::thread::spawn(move || {
            let mut f = rfd::FileDialog::new().set_title("Çözümlü PDF'i kaydet").add_filter("PDF", &["pdf"]).set_file_name(name);
            if let Some(d) = dir {
                f = f.set_directory(d);
            }
            if let Some(mut path) = f.save_file() {
                if path.extension().is_none() {
                    path.set_extension("pdf");
                }
                let _ = tx.send(Msg::ExportTo { doc: id, path });
                ctx.request_repaint();
            }
        });
    }

    pub fn export_to(&mut self, doc: u64, path: PathBuf) {
        if self.docs.iter().any(|d| d.path.as_ref() == Some(&path)) {
            self.toast("Açık olan özgün PDF'in üstüne yazılmaz. Başka bir ad seç.", true);
            return;
        }
        let Some(i) = self.docs.iter().position(|d| d.id == doc) else { return };
        if self.active == Some(i) {
            self.canvas.finish(&mut self.docs[i], &self.st);
        }
        let d = &self.docs[i];
        self.exporting = true;
        self.worker.send(Cmd::Export {
            bytes: d.bytes.clone(),
            password: d.password.clone(),
            pages: d.pages.clone(),
            margin: d.margin,
            path,
        });
    }

    // ------------------------------------------------------------ mesajlar

    fn pump(&mut self, ctx: &Context) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Picked(v) => self.add_files(ctx, v),
                Msg::Error(e) => self.toast(e, true),
                Msg::Area(r) => {
                    self.area_busy = false;
                    driver::refresh(&self.driver, ctx);
                    match r {
                        Ok(()) => {
                            self.st.area_wanted = None;
                            self.toast("Tablet alanı ayarlandı.", false);
                        }
                        Err(e) => self.toast(e, true),
                    }
                }
                Msg::Imported { path, title, key } => {
                    if !self.st.recents.iter().any(|r| r.key == key) {
                        self.st.touch_recent(Recent { title, path, key: key.clone(), page: 0, pages: 0 });
                    }
                    self.worker.send(Cmd::Preview(key));
                }
                Msg::Read { path, title, key: known, res } => match res {
                    Err(e) => {
                        self.restoring.retain(|k| Some(k) != known.as_ref());
                        self.toast(e, true);
                    }
                    Ok((bytes, key, notes)) => {
                        if let Some(i) = self.docs.iter().position(|d| d.key == key) {
                            self.restoring.retain(|k| *k != key);
                            self.switch(Some(i));
                            continue;
                        }
                        let d = Doc::new(title, path, key, Some(bytes.clone()));
                        match notes {
                            Ok(Some(n)) => {
                                self.pending.insert(d.id, n);
                            }
                            Ok(None) => {}
                            Err(e) => self.toast(e, true),
                        }
                        self.worker.send(Cmd::Open { doc: d.id, key: d.key.clone(), bytes, password: None });
                        self.add_doc(d);
                    }
                },
                Msg::SyncAsk(a) => {
                    ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(UserAttentionType::Informational));
                    self.sync.ask = Some(a);
                }
                Msg::SyncIn(i) => self.sync_in(i),
                Msg::Reopen(key) => {
                    if let Some(r) = self.st.recents.iter().find(|r| r.key == key).cloned() {
                        self.open_recent(ctx, &r);
                    }
                }
                Msg::ExportTo { doc, path } => self.export_to(doc, path),
                Msg::SaveFailed { key, err } => {
                    if let Some(d) = self.docs.iter_mut().find(|d| d.key == key) {
                        d.dirty = Some(Instant::now() + Duration::from_secs(8)); // sonra yeniden dene
                    }
                    self.toast(format!("Kaydedilemedi, yeniden denenecek: {err}"), true);
                }
            }
        }
        while let Ok(r) = self.worker.rx.try_recv() {
            match r {
                Reply::Opened { doc, sizes, outline } => {
                    let n = self.pending.remove(&doc);
                    if let Some(d) = self.docs.iter_mut().find(|d| d.id == doc) {
                        d.ready(&sizes, n);
                        d.outline = outline;
                    }
                    self.previews.forget_missing();
                }
                Reply::NeedPassword { doc, wrong } => {
                    if let Some(d) = self.docs.iter_mut().find(|d| d.id == doc) {
                        d.state = State::Password { wrong };
                    }
                }
                Reply::OpenFailed { doc, err } => {
                    if let Some(i) = self.docs.iter().position(|d| d.id == doc) {
                        let key = self.docs[i].key.clone();
                        self.st.recents.retain(|r| r.key != key);
                        self.close_doc(i);
                    }
                    self.toast(err, true);
                }
                Reply::Rendered { key, tex } => {
                    if let Some(d) = self.docs.iter_mut().find(|d| d.id == key.doc) {
                        if key.full[0] == crate::ui::THUMB_PX {
                            d.thumbs.insert(key.page, (key, tex));
                        } else {
                            let t = d.tex.entry(key.page).or_default();
                            if key.reg[..2] == [0, 0] && key.reg[2..] == key.full {
                                t.base = Some((key, tex));
                            } else {
                                t.detail = Some((key, tex));
                            }
                        }
                    }
                }
                Reply::RenderFailed(k) => self.toast(format!("{}. sayfa çizilemedi.", k.page + 1), true),
                Reply::Found { doc, gen, page, hits } => {
                    if let Some(d) = self.docs.iter_mut().find(|d| d.id == doc && d.find.gen == gen) {
                        let first = d.find.hits.is_empty();
                        d.find.hits.extend(hits.into_iter().map(|h| (page, h)));
                        if first {
                            self.goto_hit(doc);
                        }
                    }
                }
                Reply::SearchDone { doc, gen } => {
                    if let Some(d) = self.docs.iter_mut().find(|d| d.id == doc && d.find.gen == gen) {
                        d.find.busy = false;
                    }
                }
                Reply::Exported(r) => {
                    self.exporting = false;
                    match r {
                        Ok(p) => {
                            let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                            self.toast(format!("Kaydedildi: {name}"), false);
                            self.toasts.last_mut().unwrap().reveal = Some(p);
                        }
                        Err(e) => self.toast(e, true),
                    }
                }
                Reply::Previewed(key, n) => {
                    self.previews.forget_missing();
                    if let Some(r) = self.st.recents.iter_mut().find(|r| r.key == key) {
                        r.pages = r.pages.max(n);
                    }
                }
                Reply::Fatal(e) => self.fatal = Some(e),
            }
        }
    }

    // ------------------------------------------------------------ eşitleme

    pub fn open_sync(&mut self) {
        if self.st.sync_id.is_empty() {
            (self.st.sync_id, self.st.sync_secret) = (sync::random_hex(), sync::random_hex());
            self.st.sync_on = true;
        }
        self.sync.open = true;
        self.sync.jobs.retain(Job::busy);
        // Üstünde çalışılan belge seçili gelsin.
        self.sync.picked = self.active.map(|i| &self.docs[i]).filter(|d| !d.temp).map(|d| d.key.clone()).into_iter().collect();
    }

    /// Seçilen belgeleri seçilen bilgisayarlara yollar.
    pub fn sync_send(&mut self, ctx: &Context, to: &[sync::Peer]) {
        if let Some(i) = self.active {
            self.canvas.finish(&mut self.docs[i], &self.st);
        }
        self.sync_session();
        let mut v = vec![];
        for r in self.st.recents.iter().filter(|r| self.sync.picked.contains(&r.key)) {
            let pdf = r.path.as_ref().and_then(|_| std::fs::metadata(store::pdf_path(&r.key)).ok()).map(|m| m.len());
            // Açık belgenin son çizgileri henüz diske yazılmamış olabilir.
            let notes = match self.docs.iter().find(|d| d.key == r.key && d.state == State::Ready) {
                Some(d) => serde_json::to_vec(&d.notes()).ok(),
                None => std::fs::read(store::notes_path(&r.key)).ok(),
            };
            if pdf.is_none() && (r.path.is_some() || notes.is_none()) {
                self.toasts.push(Toast { text: format!("“{}” dosyası bulunamadı, atlandı.", r.title), bad: true, at: Instant::now(), reveal: None });
                continue;
            }
            let item = Item { key: r.key.clone(), title: r.title.clone(), page: r.page, pages: r.pages, pdf, notes: notes.as_ref().map(|b| store::hash_hex(b)) };
            v.push(Parcel { item, notes: notes.map(Arc::new) });
        }
        if v.is_empty() {
            return;
        }
        let v = Arc::new(v);
        self.sync.jobs = to.iter().map(|p| sync::send(p, self.st.sync_id.clone(), self.st.sync_secret.clone(), v.clone(), ctx.clone())).collect();
        for p in to {
            if !self.st.sync_known.contains(&p.id) {
                self.st.sync_known.push(p.id.clone());
            }
        }
    }

    pub fn sync_answer(&mut self, yes: bool) {
        let Some(a) = self.sync.ask.take() else { return };
        if a.reply.send(yes).is_ok() && yes {
            self.st.sync_trust.retain(|t| t.id != a.from.id);
            self.st.sync_trust.push(a.from);
        }
    }

    /// Ağdan gelen belgeleri kitaplığa koyar. Açık olan belge kapanır, notları değişince yeniden açılır.
    fn sync_in(&mut self, m: Incoming) {
        let n = m.items.len();
        for (it, notes) in m.items.into_iter().rev() {
            if let Some(notes) = notes {
                let at = self.docs.iter().position(|d| d.key == it.key);
                if let Some(i) = at {
                    let front = self.active == Some(i);
                    self.order = self.docs.iter().map(|d| d.key.clone()).collect();
                    self.close_doc(i);
                    if !front {
                        self.restoring.push(it.key.clone());
                    }
                }
                if let Some((tx, _)) = &self.saver {
                    let _ = tx.send(Save::Replace { key: it.key.clone(), notes, reopen: at.is_some(), done: m.done.clone() });
                }
            }
            match self.st.recents.iter_mut().find(|r| r.key == it.key) {
                Some(r) => (r.page, r.pages) = (it.page, it.pages),
                None => {
                    let path = it.pdf.map(|_| store::pdf_path(&it.key));
                    self.st.recents.insert(0, Recent { title: it.title, path, key: it.key.clone(), page: it.page, pages: it.pages });
                }
            }
            if it.pdf.is_some() && !crate::preview::path(&it.key).exists() {
                self.worker.send(Cmd::Preview(it.key));
            }
        }
        self.toast(format!("{} bilgisayarından {n} belge alındı.", m.from), false);
    }

    /// Alıcıyı ayara göre açar, kapatır; pencere açıkken ağı arar.
    fn sync_keep(&mut self, ctx: &Context) {
        if self.st.sync_on != self.sync.listener.is_some() && self.restoring.is_empty() {
            self.sync.listener = None;
            if self.st.sync_on {
                match Listener::start(self.st.sync_id.clone(), self.st.sync_trust.clone(), self.tx.clone(), ctx.clone()) {
                    Ok(l) => self.sync.listener = Some(l),
                    Err(e) => {
                        self.st.sync_on = false;
                        self.toast(e, true);
                    }
                }
            }
        }
        if self.sync.open != self.sync.finder.is_some() {
            self.sync.finder = self.sync.open.then(|| Finder::start(self.st.sync_id.clone(), ctx.clone()));
        }
        if self.sync.ask.as_ref().is_some_and(Ask::expired) {
            self.sync.ask = None;
        }
        if self.sync.open || self.sync.ask.is_some() {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }

    pub fn start_search(&mut self) {
        let Some(d) = self.active.and_then(|i| self.docs.get_mut(i)) else { return };
        let f = &mut d.find;
        f.sent = f.query.clone();
        f.gen = next_id();
        f.hits.clear();
        f.at = 0;
        f.busy = !f.query.trim().is_empty();
        // Bulunduğun sayfadan başla, sona gelince başa dön.
        let mut pages: Vec<u32> = d.pages.iter().filter_map(|p| if let Source::Pdf(n) = p.src { Some(n) } else { None }).collect();
        let here = d.pages[d.cur..].iter().find_map(|p| if let Source::Pdf(n) = p.src { Some(n) } else { None }).unwrap_or(0);
        let at = pages.iter().position(|n| *n == here).unwrap_or(0);
        pages.rotate_left(at);
        let c = Cmd::Search { doc: d.id, gen: f.gen, query: f.query.trim().into(), pages };
        self.worker.send(c);
    }

    fn goto_hit(&mut self, doc: u64) {
        let Some(d) = self.docs.iter_mut().find(|d| d.id == doc) else { return };
        let Some((pg, parts)) = d.find.hits.get(d.find.at).cloned() else { return };
        let Some(i) = d.pages.iter().position(|p| p.src == Source::Pdf(pg)) else { return };
        let safe = self.canvas.safe;
        d.go(i, safe, self.st.single_page);
        if let Some(r) = parts.first() {
            d.tcam.y = d.layout[i].min.y + (r[1] + r[3]) / 2.0 * d.pages[i].h;
        }
    }

    pub fn step_hit(&mut self, by: i32) {
        let Some(d) = self.active.and_then(|i| self.docs.get_mut(i)) else { return };
        let n = d.find.hits.len() as i32;
        if n > 0 {
            d.find.at = (d.find.at as i32 + by).rem_euclid(n) as usize;
            let id = d.id;
            self.goto_hit(id);
        }
    }

    // ------------------------------------------------------------ eylemler

    /// Tabletin kullanılan alanını arka planda değiştirir.
    pub fn set_area(&mut self, a: driver::Area, ctx: &eframe::egui::Context) {
        self.area_busy = true;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Area(driver::set_area(a)));
            ctx.request_repaint();
        });
    }

    pub fn set_tool(&mut self, t: Tool) {
        if matches!(t, Tool::Pen | Tool::Highlighter | Tool::Shape) {
            self.last_ink = t;
        }
        if t != Tool::Lasso {
            if let Some(d) = self.active.and_then(|i| self.docs.get_mut(i)) {
                d.sel = None;
            }
        }
        self.st.tool = t;
        self.canvas.pair = None;
        self.canvas.say(tool_name(t));
    }

    pub fn act(&mut self, a: Do) {
        let (safe, single) = (self.canvas.safe, self.st.single_page);
        match a {
            Do::Tool(t) => return self.set_tool(t),
            Do::Shape(k) => {
                self.st.shape = k;
                return self.set_tool(Tool::Shape);
            }
            Do::Restore(t) => {
                self.st.tool = t;
                return;
            }
            Do::Cycle(by) => {
                let st = &mut self.st;
                if !matches!(st.tool, Tool::Pen | Tool::Highlighter | Tool::Shape) {
                    st.tool = self.last_ink;
                }
                let (list, cur) = if st.tool == Tool::Highlighter { (&st.hl_colors, &mut st.hl_color) } else { (&st.pen_colors, &mut st.pen_color) };
                let n = list.len() as i32;
                let i = list.iter().position(|c| c == cur).map_or(0, |i| (i as i32 + by).rem_euclid(n));
                *cur = list[i as usize];
                return;
            }
            Do::Width(k) => {
                let st = &mut self.st;
                let (w, lo, hi) = match st.tool {
                    Tool::Highlighter => (&mut st.hl_w, 4.0, 50.0),
                    Tool::Eraser => (&mut st.eraser_w, 5.0, 80.0),
                    _ => (&mut st.pen_w, 0.4, 12.0),
                };
                *w = (*w * k).clamp(lo, hi);
                return;
            }
            Do::Toggle(t) => {
                let to = if self.st.tool == t { self.last_ink } else { t };
                // Zaten o yazma aracındaysak (fosforlu) kaleme dön.
                return self.set_tool(if to == self.st.tool { Tool::Pen } else { to });
            }
            Do::Color(c) => {
                if self.st.tool == Tool::Lasso {
                    if let Some(d) = self.active.and_then(|i| self.docs.get_mut(i)).filter(|d| d.sel.is_some()) {
                        return d.sel_recolor(c);
                    }
                }
                // Renk, o anki aracın rengidir; üst çubuk, rıhtım ve hızlı menü aynı değeri kullanır.
                if self.st.tool == Tool::Highlighter {
                    self.st.hl_color = c;
                } else {
                    self.st.pen_color = c;
                    if !matches!(self.st.tool, Tool::Pen | Tool::Shape) {
                        self.set_tool(Tool::Pen);
                    }
                }
                return;
            }
            _ => {}
        }
        let Some(d) = self.active.and_then(|i| self.docs.get_mut(i)).filter(|d| d.state == State::Ready) else { return };
        let was = d.cur;
        match a {
            Do::Undo | Do::Redo => {
                self.canvas.finish(d, &self.st);
                if let Some(at) = d.step_history(a == Do::Redo) {
                    d.relayout(single);
                    // Değişiklik ekranda değilse oraya git.
                    let off = !d.layout[at].is_positive() || {
                        let y0 = d.to_screen(safe, d.layout[at].min).y;
                        let y1 = d.to_screen(safe, d.layout[at].max).y;
                        y1 < safe.min.y || y0 > safe.max.y
                    };
                    if off {
                        d.go(at, safe, single);
                    }
                }
                self.canvas.say(if a == Do::Undo { "Geri alındı" } else { "Yinelendi" });
            }
            Do::Next if d.cur + 1 < d.pages.len() => d.go(d.cur + 1, safe, single),
            Do::Prev => {
                // Sayfanın ortasındaysan önce başına dön.
                let top = d.layout[d.cur].min.y + safe.height() / 2.0 / d.tzoom;
                let to = if d.tcam.y > top + 60.0 / d.tzoom && d.cur + 1 < d.pages.len() { d.cur } else { d.cur.saturating_sub(1) };
                d.go(to, safe, single);
            }
            Do::Goto(i) => d.go(i, safe, single),
            Do::Center => d.center(),
            Do::Screen(k) => {
                let half = safe.height() / 2.0 / d.tzoom;
                let r = d.layout[d.cur];
                if single && k > 0.0 && d.tcam.y + half >= r.max.y - 2.0 && d.cur + 1 < d.pages.len() {
                    d.go(d.cur + 1, safe, single);
                } else if single && k < 0.0 && d.tcam.y - half <= r.min.y + 2.0 && d.cur > 0 {
                    d.go(d.cur - 1, safe, single);
                } else {
                    d.tcam.y += k * 2.0 * half;
                }
            }
            Do::AddBlank => {
                d.insert_blank(d.cur, self.st.paper);
                d.relayout(single);
                let to = d.cur + 1;
                d.go(to, safe, single);
                self.scroll_thumb = true;
            }
            Do::Flag => {
                let c = d.cur;
                let p = &mut d.pages[c];
                p.flag = !p.flag;
                d.touch();
            }
            _ => {}
        }
        self.scroll_thumb |= d.cur != was;
    }

    fn shortcuts(&mut self, ctx: &Context) {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F11)) {
            self.fullscreen ^= true;
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
        }
        let cmd = Modifiers::COMMAND;
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        let hit = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));
        if hit(cmd, Key::O) {
            self.pick(ctx);
        }
        if hit(cmd, Key::W) {
            if let Some(i) = self.active {
                self.close_doc(i);
            }
        }
        if hit(cmd, Key::Tab) && !self.docs.is_empty() {
            let n = self.docs.len();
            self.switch(Some(self.active.map_or(0, |a| (a + 1) % n)));
        }
        let Some(ai) = self.active else { return };
        if self.docs[ai].state != State::Ready {
            return;
        }
        if hit(cmd, Key::F) {
            let f = &mut self.docs[ai].find;
            (f.open, f.focus) = (true, true);
        }
        if hit(cmd, Key::E) {
            self.export_dialog(ctx);
        }
        if hit(cmd, Key::S) {
            self.save_doc(ai);
            self.toast("Notlar kaydedildi. PDF olarak almak için Ctrl+E.", false);
        }
        if ctx.wants_keyboard_input() {
            return;
        }
        let safe = self.canvas.safe;
        let mut acts = vec![];
        for (m, k, a) in [
            (cs, Key::Z, Do::Redo),
            (cmd, Key::Z, Do::Undo),
            (cmd, Key::Y, Do::Redo),
            (Modifiers::NONE, Key::ArrowRight, Do::Next),
            (Modifiers::NONE, Key::ArrowLeft, Do::Prev),
            (Modifiers::NONE, Key::PageDown, Do::Screen(0.85)),
            (Modifiers::NONE, Key::PageUp, Do::Screen(-0.85)),
            (Modifiers::NONE, Key::ArrowDown, Do::Screen(0.2)),
            (Modifiers::NONE, Key::ArrowUp, Do::Screen(-0.2)),
            (Modifiers::NONE, Key::Home, Do::Goto(0)),
            (Modifiers::NONE, Key::End, Do::Goto(usize::MAX)),
            (Modifiers::NONE, Key::P, Do::Tool(Tool::Pen)),
            (Modifiers::NONE, Key::H, Do::Tool(Tool::Highlighter)),
            (Modifiers::NONE, Key::E, Do::Toggle(Tool::Eraser)),
            (Modifiers::NONE, Key::S, Do::Tool(Tool::Shape)),
            (Modifiers::NONE, Key::L, Do::Tool(Tool::Lasso)),
            (Modifiers::NONE, Key::M, Do::Toggle(Tool::Hand)),
            (Modifiers::NONE, Key::B, Do::AddBlank),
            (Modifiers::NONE, Key::F, Do::Flag),
            (Modifiers::NONE, Key::C, Do::Center),
        ] {
            if hit(m, k) {
                acts.push(a);
            }
        }
        if hit(Modifiers::NONE, Key::V) {
            self.video_toggle(ctx);
        }
        if self.video.open {
            if hit(Modifiers::NONE, Key::X) {
                self.snip_start();
            }
            for (k, what) in [(Key::K, "oynat()"), (Key::Comma, "atla(-10)"), (Key::Period, "atla(10)")] {
                if hit(Modifiers::NONE, k) {
                    self.video.tell(what);
                }
            }
        }
        for (i, k) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6].into_iter().enumerate() {
            if hit(Modifiers::NONE, k) {
                let list = if self.st.tool == Tool::Highlighter { &self.st.hl_colors } else { &self.st.pen_colors };
                if let Some(c) = list.get(i) {
                    acts.push(Do::Color(*c));
                }
            }
        }
        if hit(Modifiers::NONE, Key::N) {
            self.st.night ^= true;
        }
        for (k, f) in [(Key::OpenBracket, 0.85), (Key::CloseBracket, 1.18)] {
            if hit(Modifiers::NONE, k) {
                acts.push(Do::Width(f));
            }
        }
        let zin = hit(cmd, Key::Plus) || hit(cmd, Key::Equals) || hit(cs, Key::Plus);
        let zout = hit(cmd, Key::Minus);
        let (z0, z9) = (hit(cmd, Key::Num0), hit(cmd, Key::Num9));
        let (del, esc) = (hit(Modifiers::NONE, Key::Delete) || hit(Modifiers::NONE, Key::Backspace), hit(Modifiers::NONE, Key::Escape));
        let d = &mut self.docs[ai];
        if zin || zout {
            d.zoom_at(safe, safe.center(), if zin { 1.2 } else { 1.0 / 1.2 });
        }
        if z0 || z9 {
            d.fit = if z0 { Fit::Width } else { Fit::Page };
        }
        if del {
            d.sel_delete();
        }
        if esc {
            self.canvas.pair = None;
            d.sel = None;
        }
        for e in ctx.input(|i| i.events.clone()) {
            match e {
                Event::Copy | Event::Cut if d.sel.is_some() => {
                    self.canvas.clipboard = d.sel_strokes();
                    ctx.copy_text("[Rablet çizimi]".into());
                    if matches!(e, Event::Cut) {
                        d.sel_delete();
                    }
                }
                // Panoda resim varken Ctrl+V olayı gelmez, yalnız V'nin bırakıldığı görülür.
                Event::Key { key: Key::V, pressed: true, .. } => self.v_seen = true,
                Event::Paste(_) | Event::Key { key: Key::V, pressed: false, .. } => {
                    let paste = matches!(e, Event::Paste(_));
                    if std::mem::replace(&mut self.v_seen, paste) && !paste || self.canvas.clipboard.is_empty() {
                        continue;
                    }
                    let c = self.canvas.clipboard.clone();
                    let (cur, at) = (d.cur, d.to_content(safe, safe.center()));
                    let o = d.layout[cur].min.to_vec2();
                    d.paste(cur, &c, Some(at - o));
                    self.st.tool = Tool::Lasso;
                }
                _ => {}
            }
        }
        acts.into_iter().for_each(|a| self.act(a));
    }

    fn housekeeping(&mut self, ctx: &Context) {
        self.sync_keep(ctx);
        self.save_videos(false);
        if !self.canvas.busy() {
            for i in 0..self.docs.len() {
                if self.docs[i].dirty.is_some_and(|t| t.elapsed() > Duration::from_millis(1500)) {
                    self.save_doc(i);
                }
            }
        }
        if self.docs.iter().any(|d| d.dirty.is_some()) {
            ctx.request_repaint_after(Duration::from_millis(800));
        }
        if self.saved_at.elapsed() > Duration::from_secs(3) {
            self.saved_at = Instant::now();
            self.save_settings();
        }
        if let Some(a) = self.st.area_wanted.filter(|_| !self.area_tried && !self.area_busy) {
            // Tablet laptopa ilk takıldığında sürücü onu tanıyınca bir kez uygulanır.
            if self.driver.lock().unwrap().ready {
                self.area_tried = true;
                self.set_area(a, ctx);
            }
            ctx.request_repaint_after(Duration::from_secs(2));
        }
        if (self.settings_open || self.st.area_wanted.is_some()) && self.driver_at.elapsed() > Duration::from_secs(2) {
            self.driver_at = Instant::now();
            driver::refresh(&self.driver, ctx);
        }
        // Windows Ink'ten hiç mesaj gelmiyor ama tabletle fare gibi çiziliyorsa Wintab'a geç.
        if std::mem::take(&mut self.canvas.mouse_ink) && self.canvas.last_sample.is_none() && self.st.input == PenInput::Auto {
            let s = self.driver.lock().unwrap().clone();
            if s.running && s.ink_enabled == Some(false) {
                self.st.input = PenInput::Wintab;
                self.apply_input();
                if self.st.input == PenInput::Wintab {
                    self.toast("Sürücüde Windows Ink kapalı; basınç için Wintab'a geçildi.", false);
                }
            }
        }
    }

    fn save_videos(&mut self, now: bool) {
        if let (Some((tx, _)), Some((p, b))) = (&self.saver, self.video.to_save(now)) {
            let _ = tx.send(Save::File(p, b));
        }
    }

    fn save_settings(&mut self) {
        self.sync_session();
        let j = serde_json::to_string(&self.st).unwrap_or_default();
        if j != self.saved {
            match self.st.save() {
                Ok(()) => self.saved = j,
                Err(e) => self.toast(e, true),
            }
        }
    }

    pub fn pen_source(&self) -> &'static str {
        match self.canvas.last_sample {
            Some((s, _)) if s.src == PenSource::Ink => "Windows Ink",
            Some(_) => "Wintab",
            None if self.pen.as_ref().is_some_and(|p| p.wintab_open()) => "Wintab (kalem bekleniyor)",
            None => "Kalem bekleniyor",
        }
    }
}

fn title_of(p: Option<&std::path::Path>) -> String {
    p.and_then(|p| p.file_stem()).map_or("PDF".into(), |s| s.to_string_lossy().into_owned())
}

pub fn tool_name(t: Tool) -> &'static str {
    match t {
        Tool::Pen => "Kalem",
        Tool::Highlighter => "Fosforlu",
        Tool::Eraser => "Silgi",
        Tool::Shape => "Şekil",
        Tool::Lasso => "Kement",
        Tool::Hand => "Gezinme",
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _f: &mut eframe::Frame) {
        #[cfg(feature = "dev")]
        self.dev.cpu(_f.info().cpu_usage);
        if self.light != Some(self.st.light_ui) {
            self.light = Some(self.st.light_ui);
            let p = theme::pal(self.st.light_ui);
            theme::apply(ctx, &p);
            #[cfg(windows)]
            if let Some(q) = &self.pen {
                theme::caption(q.hwnd(), &p);
            }
        }
        self.pump(ctx);
        self.video_pump(ctx);
        let drops: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"))).collect());
        self.add_files(ctx, drops);
        #[cfg(feature = "dev")]
        crate::dev::tick(self, ctx);
        self.shortcuts(ctx);
        self.ui(ctx);
        self.housekeeping(ctx);
    }

    #[cfg(feature = "dev")]
    fn raw_input_hook(&mut self, _ctx: &Context, i: &mut RawInput) {
        i.events.append(&mut self.dev.mouse);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(i) = self.active {
            self.canvas.finish(&mut self.docs[i], &self.st);
        }
        for i in 0..self.docs.len() {
            self.save_doc(i);
        }
        self.save_settings();
        self.save_videos(true);
        self.video_close();
        if let Some((tx, h)) = self.saver.take() {
            drop(tx);
            let _ = h.join();
        }
        self.worker.finish();
    }
}
