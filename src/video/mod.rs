//! Video modu: YouTube listeleri, izleme durumu ve oynatıcının yönetimi.
//! Videolar gömme penceresinde değil kendi YouTube sayfasında oynar; bu yüzden sahibinin gömmeye
//! kapattığı videolar da açılır.
mod kes;
mod panel;
mod web;

use crate::app::App;
use crate::store::data_dir;
use eframe::egui::{Context, Rect};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const HAZIR: &str = include_str!("../../assets/videolar/hazir.json");
/// Tek tek eklenen videoların listesi
const TEKLER: &str = "videolarim";

#[derive(Clone, Serialize, Deserialize)]
pub struct Video {
    pub id: String,
    pub title: String,
    pub secs: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct List {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub channel: String,
    pub videos: Vec<Video>,
    /// Kalınan video
    #[serde(default)]
    pub at: Option<String>,
    /// Bu listenin not defteri
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Seen {
    pub t: f32,
    pub done: bool,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Place {
    Top,
    Left,
    Right,
    /// Notların üstünde yüzen, sürüklenen pencere
    Free,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Side {
    Start,
    Mid,
    End,
}

pub const SIZES: [(f32, &str); 3] = [(0.36, "Küçük"), (0.50, "Orta"), (0.64, "Büyük")];

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct View {
    pub place: Place,
    /// Üstteyken yatay yeri
    pub side: Side,
    /// Ekrandan aldığı pay
    pub size: f32,
    /// Yüzerken sol üst köşesi ve genişliği (nota ayrılan alana göre)
    pub free: [f32; 3],
    pub list: bool,
    pub auto: bool,
    pub rate: f32,
}

impl Default for View {
    fn default() -> Self {
        Self { place: Place::Top, side: Side::Mid, size: SIZES[1].0, free: [120.0, 60.0, 560.0], list: true, auto: true, rate: 1.0 }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    /// Hazır listeler bir kez eklenir; kaldırılan geri gelmez
    pub seeded: u32,
    pub lists: Vec<List>,
    pub seen: HashMap<String, Seen>,
    pub last: Option<String>,
    pub view: View,
}

fn file() -> PathBuf {
    data_dir().join("videolar.json")
}

impl Store {
    fn load() -> Self {
        let p = file();
        let mut s: Self = match std::fs::read(&p) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|_| {
                let _ = std::fs::rename(&p, p.with_extension("bozuk.json"));
                Self::default()
            }),
            Err(_) => Self::default(),
        };
        if s.seeded == 0 {
            s.seeded = 1;
            for l in serde_json::from_str::<Vec<List>>(HAZIR).unwrap_or_default() {
                if !s.lists.iter().any(|x| x.id == l.id) {
                    s.lists.push(l);
                }
            }
        }
        s
    }

    /// Yeni liste başa girer; zaten varsa videoları yenilenir, kalınan yer ve defter korunur.
    fn put(&mut self, new: List) -> String {
        let id = if new.id.is_empty() { TEKLER.to_string() } else { new.id.clone() };
        match self.lists.iter_mut().find(|l| l.id == id) {
            Some(l) if id == TEKLER => {
                for v in new.videos {
                    l.videos.retain(|x| x.id != v.id);
                    l.videos.insert(0, v);
                }
            }
            Some(l) => l.videos = new.videos,
            None if id == TEKLER => self.lists.insert(0, List { id: id.clone(), title: "Videolarım".into(), channel: "Tek tek eklediklerin".into(), ..new }),
            None => self.lists.insert(0, new),
        }
        id
    }
}

/// Bağlantıdan liste ya da video kimliği: (kimlik, tek video mu)
pub fn parse(s: &str) -> Option<(String, bool)> {
    let s = s.trim();
    let tok = |t: &str| t.chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-')).collect::<String>();
    let after = |k: &str| s.find(k).map(|i| tok(&s[i + k.len()..])).filter(|t| !t.is_empty());
    let param = |k: &str| after(&format!("?{k}=")).or_else(|| after(&format!("&{k}=")));
    let bare = tok(s) == s;
    // Karışımlar (RD…) ve kişisel listeler dışarıya kapalı; içlerindeki video yine açılır.
    let list = param("list").or_else(|| (bare && s.len() > 11 && s.starts_with("PL")).then(|| s.to_string())).filter(|l| !l.starts_with("RD") && l != "WL" && l != "LL");
    if let Some(l) = list {
        return Some((l, false));
    }
    let v = param("v").or_else(|| ["youtu.be/", "/shorts/", "/live/", "/embed/"].into_iter().find_map(after)).or_else(|| bare.then(|| s.to_string()));
    v.filter(|v| v.len() == 11).map(|v| (v, true))
}

/// Bağlantıyı varsayılan tarayıcıda açar.
pub fn browse(url: &str) {
    if url.starts_with("https://") || url.starts_with("http://") {
        let w: Vec<u16> = url.encode_utf16().chain([0]).collect();
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        unsafe { windows_sys::Win32::UI::Shell::ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), w.as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
    }
}

/// Oynatıcının son bildirdiği durum
#[derive(Default, Clone, Deserialize)]
#[serde(default)]
pub struct Live {
    pub id: String,
    pub s: String,
    pub t: f32,
    pub d: f32,
    pub h: f32,
    pub m: String,
    pub n: String,
    /// Kesmek için alınan görüntü (JPEG, base64)
    pub kare: String,
}

#[derive(Deserialize)]
struct Got {
    liste: Option<List>,
    hata: Option<String>,
}

struct Reader {
    web: web::Web,
    at: Instant,
    /// Yenilenen liste; yeni eklenende boş
    renew: bool,
}

pub struct Videos {
    pub st: Store,
    pub open: bool,
    /// Listede açık olan sayfa; `None`: listelerin listesi
    pub shown: Option<String>,
    /// Oynayan: (liste, video)
    pub cur: Option<(String, String)>,
    pub live: Live,
    pub input: String,
    pub jump: bool,
    /// Video tutulmuş, taşınıyor
    pub moving: bool,
    pub snip: Option<kes::Snip>,
    rated: Option<Instant>,
    browser: web::Browser,
    web: Option<web::Web>,
    reader: Option<Reader>,
    /// Bu karede videonun yeri
    pub rect: Option<Rect>,
    dirty: Option<Instant>,
}

impl Default for Videos {
    fn default() -> Self {
        Self {
            st: Store::load(),
            open: false,
            shown: None,
            cur: None,
            live: Live::default(),
            input: String::new(),
            jump: false,
            moving: false,
            snip: None,
            rated: None,
            browser: Default::default(),
            web: None,
            reader: None,
            rect: None,
            dirty: None,
        }
    }
}

impl Videos {
    pub fn touch(&mut self) {
        self.dirty.get_or_insert_with(Instant::now);
    }
    pub fn list(&self, id: &str) -> Option<&List> {
        self.st.lists.iter().find(|l| l.id == id)
    }
    pub fn video(&self) -> Option<(&List, usize)> {
        let (l, v) = self.cur.as_ref()?;
        let l = self.list(l)?;
        Some((l, l.videos.iter().position(|x| x.id == *v)?))
    }
    pub fn playing(&self) -> bool {
        self.web.is_some() && matches!(self.live.s.as_str(), "oynuyor" | "reklam")
    }
    pub fn reading(&self) -> bool {
        self.reader.is_some()
    }
    /// Oynatıcıya komut: `oynat()`, `git(30)`…
    pub fn tell(&self, what: &str) {
        if let Some(w) = &self.web {
            w.run(&format!("window.__rablet&&__rablet.{what}"));
        }
    }
    /// Kaydedilecek hâl: değişeli birkaç saniye olduysa ya da `now`
    pub fn to_save(&mut self, now: bool) -> Option<(PathBuf, Vec<u8>)> {
        self.dirty.filter(|t| now || t.elapsed() > Duration::from_secs(5))?;
        self.dirty = None;
        Some((file(), serde_json::to_vec(&self.st).ok()?))
    }
    fn mark(&mut self, id: &str, t: f32, d: f32, end: bool) {
        let s = self.st.seen.entry(id.into()).or_default();
        s.t = if end { 0.0 } else { t };
        s.done |= end || d > 30.0 && t > d * 0.93;
        self.touch();
    }
    #[cfg(feature = "dev")]
    pub fn shot(&self, to: PathBuf) {
        if let Some(w) = &self.web {
            w.shot(to);
        }
    }
}

impl App {
    /// Listeyi kaldığı yerden açar. Açık belge yoksa altına listenin defteri gelir.
    pub fn video_open(&mut self, ctx: &Context, list: &str) {
        let Some(l) = self.video.list(list).cloned() else { return };
        if self.active.is_none() {
            let known = l.notes.as_ref().and_then(|k| self.st.recents.iter().find(|r| r.key == *k)).cloned();
            match known {
                Some(r) => self.open_recent(ctx, &r),
                None => {
                    let key = self.notebook(format!("{} notları", l.title));
                    if let Some(x) = self.video.st.lists.iter_mut().find(|x| x.id == l.id) {
                        x.notes = Some(key);
                    }
                }
            }
        }
        self.video.open = true;
        let at = l.at.filter(|v| l.videos.iter().any(|x| x.id == *v)).or(l.videos.first().map(|v| v.id.clone()));
        if let Some(v) = at {
            if self.video.cur != Some((l.id.clone(), v.clone())) || self.video.web.is_none() {
                self.video_play(ctx, &l.id, &v);
            }
        }
    }

    pub fn video_play(&mut self, ctx: &Context, list: &str, video: &str) {
        let Some(hwnd) = self.pen.as_ref().map(|p| p.hwnd()) else { return };
        let v = &mut self.video;
        let Some(l) = v.st.lists.iter_mut().find(|l| l.id == list) else { return };
        l.at = Some(video.into());
        v.st.last = Some(list.into());
        v.cur = Some((list.into(), video.into()));
        v.live = Live::default();
        v.rated = None;
        v.snip = None;
        (v.shown, v.jump, v.open) = (Some(list.into()), true, true);
        v.touch();
        // Bitmiş video baştan, yarım kalan kaldığı yerden açılır.
        let t = v.st.seen.get(video).filter(|s| !s.done).map_or(0, |s| s.t as u32);
        let w = v.web.get_or_insert_with(|| web::Web::new(&v.browser, hwnd, include_str!("oynatici.js"), ctx));
        w.go(&format!("https://www.youtube.com/watch?v={video}{}", if t > 5 { format!("&t={}s", t - 2) } else { String::new() }));
    }

    /// Listede ileri ya da geri.
    pub fn video_step(&mut self, ctx: &Context, by: i32) {
        let to = self.video.video().and_then(|(l, i)| Some((l.id.clone(), l.videos.get(usize::try_from(i as i32 + by).ok()?)?.id.clone())));
        if let Some((l, v)) = to {
            self.video_play(ctx, &l, &v);
        }
    }

    pub fn video_toggle(&mut self, ctx: &Context) {
        if self.video.open {
            return self.video_close();
        }
        self.video.open = true;
        match self.video.st.last.clone().filter(|l| self.video.list(l).is_some()) {
            Some(l) => self.video_open(ctx, &l),
            None => (self.video.shown, self.video.st.view.list) = (None, true),
        }
    }

    pub fn video_close(&mut self) {
        let v = &mut self.video;
        (v.open, v.web, v.cur, v.live, v.rect, v.snip) = (false, None, None, Live::default(), None, None);
    }

    /// Yapıştırılan bağlantıyı okuyup kitaplığa ekler.
    pub fn video_add(&mut self, ctx: &Context, link: &str) {
        match parse(link) {
            Some((id, one)) => self.video_read(ctx, &id, one, false),
            None => self.toast("Bu bir YouTube playlist ya da video bağlantısı değil.", true),
        }
    }

    pub fn video_read(&mut self, ctx: &Context, id: &str, one: bool, renew: bool) {
        if self.video.reader.is_some() {
            return;
        }
        let Some(hwnd) = self.pen.as_ref().map(|p| p.hwnd()) else { return };
        let js = format!(
            "{}\nif(window.top===window&&location.hostname==='www.youtube.com'){{const y=o=>chrome.webview.postMessage(JSON.stringify(o));rabletListe('{id}',{one}).then(liste=>y({{liste}}),e=>y({{hata:typeof e==='string'?e:'Liste okunamadı ('+(e&&e.message)+').'}}))}}",
            include_str!("liste.js")
        );
        let web = web::Web::new(&self.video.browser, hwnd, &js, ctx);
        web.go("https://www.youtube.com/robots.txt");
        self.video.reader = Some(Reader { web, at: Instant::now(), renew });
    }

    pub fn video_remove(&mut self, id: &str) {
        if self.video.cur.as_ref().is_some_and(|c| c.0 == id) {
            self.video_close();
            self.video.open = self.active.is_some();
        }
        let v = &mut self.video;
        v.st.lists.retain(|l| l.id != id);
        v.shown = None;
        v.touch();
        self.toast("Liste kaldırıldı. Defterin ve izleme kaydın duruyor.", false);
    }

    /// Her karede: oynatıcıdan ve liste okuyucudan gelenler.
    pub fn video_pump(&mut self, ctx: &Context) {
        if let Some(r) = &self.video.reader {
            let got = r.web.msgs().into_iter().find_map(|m| serde_json::from_str::<Got>(&m).ok());
            let late = r.at.elapsed() > Duration::from_secs(45);
            let err = r.web.take_err().or(late.then(|| "YouTube yanıt vermedi. İnternetini denetleyip yeniden dene.".into()));
            let renew = r.renew;
            ctx.request_repaint_after(Duration::from_millis(500));
            if got.is_some() || err.is_some() {
                self.video.reader = None;
            }
            if let Some(l) = got.as_ref().and_then(|g| g.liste.clone()) {
                let n = l.videos.len();
                let id = self.video.st.put(l);
                self.video.touch();
                let name = self.video.list(&id).map_or(String::new(), |l| l.title.clone());
                self.toast(if renew { format!("“{name}” yenilendi: {n} video.") } else { format!("“{name}” eklendi: {n} video.") }, false);
                self.video.shown = Some(id);
                if !renew {
                    self.video.input.clear();
                }
            } else if let Some(e) = err.or(got.and_then(|g| g.hata)) {
                self.toast(e, true);
            }
        }
        let Some(w) = &self.video.web else { return };
        let (msgs, err) = (w.msgs(), w.take_err());
        if let Some(e) = err {
            self.toast(e, true);
            self.video.web = None;
            self.video.live = Live::default();
            return;
        }
        for m in msgs {
            let Ok(l) = serde_json::from_str::<Live>(&m) else { continue };
            if l.s == "kare" {
                self.snip_got(ctx, &l.kare);
                continue;
            }
            let Some((list, cur)) = self.video.cur.clone() else { return };
            if l.id != cur {
                // Oynatıcıdaki bir karttan listedeki başka videoya geçildiyse onu izle.
                if l.s == "oynuyor" && self.video.list(&list).is_some_and(|x| x.videos.iter().any(|v| v.id == l.id)) {
                    self.video.cur = Some((list.clone(), l.id.clone()));
                    if let Some(x) = self.video.st.lists.iter_mut().find(|x| x.id == list) {
                        x.at = Some(l.id.clone());
                    }
                }
                continue;
            }
            let v = &mut self.video;
            match l.s.as_str() {
                "bitti" => {
                    v.mark(&cur, 0.0, l.d, true);
                    v.live = l;
                    if v.st.view.auto {
                        self.video_step(ctx, 1);
                        return;
                    }
                }
                "hata" => {
                    let m = if l.m.is_empty() { "Video açılamadı.".into() } else { format!("YouTube: {}", l.m) };
                    v.live = l;
                    self.toast(m, true);
                }
                "reklam" => v.live = Live { t: v.live.t, d: v.live.d, ..l },
                _ => {
                    match v.rated {
                        None => {
                            v.rated = Some(Instant::now());
                            if (l.h - v.st.view.rate).abs() > 0.01 {
                                v.tell(&format!("hiz({})", v.st.view.rate));
                            }
                        }
                        // Hız oynatıcının kendi menüsünden değiştirilmiş.
                        Some(t) if t.elapsed() > Duration::from_secs(4) && l.h > 0.0 && l.h != v.st.view.rate => v.st.view.rate = l.h,
                        _ => {}
                    }
                    if l.d > 0.0 {
                        if let Some(x) = v.st.lists.iter_mut().find(|x| x.id == list).and_then(|x| x.videos.iter_mut().find(|x| x.id == cur && x.secs == 0)) {
                            x.secs = l.d as u32;
                        }
                        // Gömmesi kapalı tek videonun adı ancak oynarken öğrenilir.
                        if !l.n.is_empty() {
                            if let Some(x) = v.st.lists.iter_mut().find(|x| x.id == list).and_then(|x| x.videos.iter_mut().find(|x| x.id == cur && x.title == format!("Video {cur}"))) {
                                x.title = l.n.clone();
                                v.dirty.get_or_insert_with(Instant::now);
                            }
                        }
                        // Baştaki 0 kaydı, kalınan yeri silmesin.
                        if l.s == "oynuyor" && l.t > 3.0 {
                            v.mark(&cur, l.t, l.d, false);
                        }
                    }
                    v.live = l;
                }
            }
        }
    }

    pub fn video_rate(&mut self, r: f32) {
        self.video.st.view.rate = r;
        self.video.rated = Some(Instant::now());
        self.video.tell(&format!("hiz({r})"));
        self.video.touch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_recognised() {
        let l = |s: &str| parse(s);
        let pl = Some(("PLYh67QmhXVyA".to_string(), false));
        let v = Some(("8F-ojRKYTVU".to_string(), true));
        assert_eq!(l("https://www.youtube.com/playlist?list=PLYh67QmhXVyA&si=x"), pl);
        assert_eq!(l("https://www.youtube.com/watch?v=8F-ojRKYTVU&list=PLYh67QmhXVyA&index=2"), pl);
        assert_eq!(l(" PLYh67QmhXVyA "), pl);
        assert_eq!(l("https://youtu.be/8F-ojRKYTVU?si=abc"), v);
        assert_eq!(l("https://www.youtube.com/watch?v=8F-ojRKYTVU&list=RD8F-ojRKYTVU"), v);
        assert_eq!(l("https://youtube.com/live/8F-ojRKYTVU"), v);
        assert_eq!(l("8F-ojRKYTVU"), v);
        for bad in ["", "merhaba", "https://example.com/", "https://www.youtube.com/@MertHoca", "x');alert(1)//"] {
            assert_eq!(l(bad), None, "{bad}");
        }
    }

    #[test]
    fn renewing_a_list_keeps_place_and_singles_collect() {
        let v = |id: &str| Video { id: id.into(), title: id.into(), secs: 1 };
        let mk = |id: &str, vs: &[&str]| List { id: id.into(), title: "t".into(), channel: String::new(), videos: vs.iter().map(|x| v(x)).collect(), at: None, notes: None };
        let mut s = Store::default();
        s.put(mk("PLa", &["1", "2"]));
        (s.lists[0].at, s.lists[0].notes) = (Some("2".into()), Some("defter-1".into()));
        s.put(mk("PLa", &["1", "2", "3"]));
        assert_eq!((s.lists.len(), s.lists[0].videos.len(), s.lists[0].at.as_deref(), s.lists[0].notes.as_deref()), (1, 3, Some("2"), Some("defter-1")));
        s.put(mk("", &["9"]));
        s.put(mk("", &["8"]));
        s.put(mk("", &["9"]));
        assert_eq!(s.lists[0].videos.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(), ["9", "8"]);
    }

    #[test]
    fn built_in_lists_are_complete() {
        let v: Vec<List> = serde_json::from_str(HAZIR).unwrap();
        assert!(v.len() == 8 && v.iter().all(|l| !l.videos.is_empty() && l.videos.iter().all(|v| v.id.len() == 11 && v.secs > 0)));
        assert!(v.iter().any(|l| l.title.starts_with("TYT Matematik") && l.videos.len() > 150));
        assert!(v.iter().any(|l| l.title.starts_with("AYT Matematik") && l.videos.len() > 150));
    }
}
