//! Çizim yüzeyi: kalem/fare olaylarını araçlara çevirir, sayfaları ve mürekkebi çizer.
use crate::doc::{ink_color, Doc, Selection};
use crate::ink::{self, Shape as Shp, Smoother};
use crate::model::{Kind, Page, Pt, Source, Stroke as Ink};
use crate::pdfium::paper_rects;
use crate::pen::Sample;
use crate::store::{PenAct, Settings, Tool};
use crate::theme::{self, Pal};
use crate::tutorial;
use crate::worker::{Key, Worker};
use eframe::egui::{self, *};
use eframe::egui_glow;
use crate::gpu::Gpu;
use crate::icons as ic;
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Uygulamanın yürüteceği istekler (klavye, radyal menü, araç çubuğu ortak kullanır).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Tool(Tool),
    Color([u8; 3]),
    Undo,
    Redo,
    Next,
    Prev,
    Screen(f32),
    Goto(usize),
    AddBlank,
    Flag,
    /// Araca geçer; zaten o araçtaysa yazmaya geri döner
    Toggle(Tool),
    /// Basış sayısı arttı: önceki kademenin araç değişikliğini sessizce geri al
    Restore(Tool),
    /// Listedeki sonraki/önceki renk
    Cycle(i32),
    /// Kalınlığı çarp
    Width(f32),
    /// Sayfayı ortala ve genişliğe sığdır
    Center,
    /// Şekil aracına bu şekille geç
    Shape(Shp),
}

/// Tamamlanan kalem hareketleri; eğitim bunları izler.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gest {
    Drew,
    Erased,
    Panned,
    /// Yan tuşa kısa basış
    Press(usize),
    /// 1. tuşa art arda iki basış
    Twice,
    /// Basılı tutup hızlı menüyü açtı
    Menu,
    Picked,
    /// İki tuşlu modda bir adım
    Step(usize),
    /// Kâğıda dokunup iki tuşlu moddan çıkıldı
    Left,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Down,
    Move,
    Up,
}

#[derive(Clone, Copy, Debug)]
struct Ev {
    pos: Pos2,
    p: f32,
    t: f64,
    phase: Phase,
    eraser: bool,
    barrel: bool,
    pen: bool,
}

enum Act {
    None,
    Ink {
        page: usize,
        kind: Kind,
        smooth: Smoother,
        pts: Vec<Pt>,
        raw_tip: Pt,
        /// Son belirgin hareketin yeri ve anı ("çiz ve bekle" için)
        still: (Pos2, Instant),
        shape: Option<(Shp, (f32, f32), (f32, f32))>,
    },
    Shape { page: usize, a: (f32, f32), b: (f32, f32), lock: bool },
    Erase { page: usize, last: (f32, f32), before: Option<Vec<Arc<Ink>>> },
    Lasso { page: usize, poly: Vec<(f32, f32)> },
    MoveSel { page: usize, from: Pos2, before: Vec<Arc<Ink>>, anchor: Pos2, scale: Option<f32>, moved: bool },
    /// `vel`: bırakınca kaymanın sürmesi için ekran hızı (nokta/sn)
    /// `side`: yana da kayıyor; düz aşağı çekişte küçük sapmalar sayfayı yana kaçırmaz
    Pan { from: Pos2, cam: Vec2, last: (Pos2, f64), vel: Vec2, side: bool },
}

struct Radial {
    at: Pos2,
    since: Instant,
    /// Menüyü basılı tutarak açan tuş: bırakınca kalemin üstünde durduğu şey seçilir
    held: Option<usize>,
    /// Seçenekleri açık olan araç (RADIAL sırası)
    open: Option<usize>,
}

/// Basılı duran yan tuş. Kısa basış atanmış işi yapar, uzayan basış hızlı menüyü açar.
#[derive(Clone, Copy)]
struct Press {
    btn: usize,
    at: Instant,
    pos: Pos2,
    /// Basıldığı andaki iki tuşlu mod
    mode: Option<PenAct>,
    /// İşi basınca yapıldı; bırakınca bir şey kalmadı
    done: bool,
    /// Gezinmede 2. tuşa basıldığı andaki görünüm; kısa basışta buna dönülür
    view: Option<(u64, crate::doc::View)>,
    /// Basış uzarsa geri dönülecek araç
    tool: Option<Tool>,
    /// Gezinmede yakınlaştırma ya da uzaklaştırma başladı
    began: bool,
}

/// Kâğıda ayrılan alanın kenar boşlukları (sol üst, sağ alt): rıhtım ve sayfa düğmeleri oraya oturur
pub const PAD: (Vec2, Vec2) = (vec2(104.0, 72.0), vec2(82.0, 16.0));

/// Tuş bu kadar basılı tutulunca hızlı menü açılır (sn)
const HOLD: f32 = 0.42;
/// Gezinmede 2. tuşa bundan kısa basmak moddan çıkarır; bu arada oynayan sayfa eski yerine döner (sn)
const TAP: f32 = 0.3;
/// Çift basışta bırakıştan ikinci basışa en uzun ara (ms)
const GAP: u128 = 400;
/// Moda giren tuşa bu süre içinde yeniden basmak adım sayılmaz: alışkanlıkla yapılan çift basış (ms)
const TWICE: u128 = 450;

/// Kalem örnekleri ve yan tuş hareketleri
pub type Input = (Vec<Sample>, Vec<(usize, bool)>);

pub struct Canvas {
    /// Kısa basışla gezinmeden çıkılınca dönülecek görünüm
    rewind: Option<(u64, crate::doc::View)>,
    act: Act,
    radial: Option<Radial>,
    pen_down: bool,
    /// Kalemin havadaki ya da değen son konumu
    pen_pos: Option<Pos2>,
    pub last_sample: Option<(Sample, Instant)>,
    pub pressure_log: std::collections::VecDeque<f32>,
    /// Basılı duran tuşların basılma anı
    down: [Option<Instant>; 2],
    press: Option<Press>,
    /// 1. tuşa son kısa basışın bitişi
    tapped: Option<Instant>,
    /// Son moda giriş: (tuş, an)
    entered: (usize, Instant),
    /// Bu karede tuşla araç değişti
    fresh: bool,
    /// Araç değişimini bekleyen olaylar
    later: Vec<Ev>,
    /// Açık iki tuşlu mod (yakınlaştırma, sayfa, renk…)
    pub pair: Option<PenAct>,
    steps: Vec<(usize, Pos2)>,
    /// Ham rapor en son ne zaman geldi
    raw_at: Option<Instant>,
    /// Son tuş hareketi ve kaynağı (true: fare sağ tıkı); yalnız ham rapor yokken
    edge: (Instant, bool),
    /// Tuş basılıyken başlayan dokunuş; gerçekten çizmeye başlayana kadar bekletilir
    pend: Option<Ev>,
    restart: bool,
    /// Göstergede yanan son basış
    shown: (usize, Instant),
    /// Boş tuşa basıldı: kısa ipucu
    hint: Option<Instant>,
    pub log: Vec<Gest>,
    fling: Vec2,
    ghost: Option<Instant>,
    mouse_down: bool,
    skip_mouse: bool,
    pen_owned_press: bool,
    /// Fareyle çizim denendi, hiç kalem mesajı gelmedi: Wintab'a geçme işareti
    pub mouse_ink: bool,
    pub over_canvas: bool,
    pub safe: Rect,
    pub clipboard: Vec<Arc<Ink>>,
    hud: Option<(String, Instant)>,
    switched: Instant,
    temp_tool: Option<Tool>,
    gl: Arc<Mutex<Option<Gpu>>>,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            rewind: None,
            act: Act::None,
            radial: None,
            pen_down: false,
            pen_pos: None,
            last_sample: None,
            pressure_log: Default::default(),
            down: [None; 2],
            press: None,
            tapped: None,
            entered: (0, Instant::now()),
            fresh: false,
            later: vec![],
            pair: None,
            steps: vec![],
            raw_at: None,
            edge: (Instant::now(), false),
            pend: None,
            restart: false,
            shown: (0, Instant::now()),
            hint: None,
            log: vec![],
            fling: Vec2::ZERO,
            ghost: None,
            mouse_down: false,
            skip_mouse: false,
            pen_owned_press: false,
            mouse_ink: false,
            over_canvas: false,
            safe: Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0)),
            clipboard: vec![],
            hud: None,
            switched: Instant::now(),
            temp_tool: None,
            gl: Default::default(),
        }
    }
}

/// Hızlı menü: rıhtımdaki araçların aynısı, aynı sırayla.
const RADIAL: [(Do, &str, &str); 8] = [
    (Do::Tool(Tool::Pen), ic::PEN, "Kalem"),
    (Do::Tool(Tool::Highlighter), ic::HIGHLIGHTER, "Fosforlu"),
    (Do::Tool(Tool::Eraser), ic::ERASER, "Silgi"),
    (Do::Tool(Tool::Shape), ic::SHAPES, "Şekil"),
    (Do::Tool(Tool::Lasso), ic::LASSO, "Kement"),
    (Do::Tool(Tool::Hand), ic::HAND, "Gezin"),
    (Do::Undo, ic::ARROW_U_UP_LEFT, "Geri al"),
    (Do::Redo, ic::ARROW_U_UP_RIGHT, "Yinele"),
];

pub const SHAPES: [(Shp, &str, &str); 4] = [
    (Shp::Line, ic::LINE_SEGMENT, "Çizgi"),
    (Shp::Arrow, ic::ARROW_UP_RIGHT, "Ok"),
    (Shp::Rect, ic::RECTANGLE, "Dikdörtgen"),
    (Shp::Ellipse, ic::CIRCLE, "Elips"),
];

/// Menü diskinin yarıçapı ve seçenek halkasının uzaklığı
const DISC: f32 = 116.0;
const RING: f32 = 146.0;

enum Opt {
    /// (renk, seçili mi)
    Ink([u8; 3], bool),
    Shape(Shp, &'static str, &'static str, bool),
}

impl Canvas {
    pub fn busy(&self) -> bool {
        !matches!(self.act, Act::None)
    }

    pub fn say(&mut self, s: &str) {
        self.hud = Some((s.into(), Instant::now()));
        self.switched = Instant::now();
    }

    /// Yarım kalan hareketi bırakır (belge değişince).
    pub fn cancel(&mut self) {
        self.act = Act::None;
        self.radial = None;
        self.temp_tool = None;
        self.pend = None;
        self.restart = false;
        self.pair = None;
        self.press = None;
    }

    /// Göstergede yazan araç: geçici olan (silgi ucu) dahil.
    pub fn shown_tool(&self, st: &Settings) -> Tool {
        let live = self.last_sample.filter(|(s, t)| !s.gone && t.elapsed().as_millis() < 1500);
        self.temp_tool.unwrap_or(match live {
            Some((s, _)) if s.eraser => Tool::Eraser,
            _ => st.tool,
        })
    }

    /// Son araç değişimi ya da tuş basışından bu yana geçen saniye
    pub fn since_switch(&self) -> f32 {
        self.switched.max(self.shown.1).elapsed().as_secs_f32()
    }

    /// Tuşa yeni basıldıysa 1, sönerek 0
    pub fn glow(&self, btn: usize) -> f32 {
        if self.shown.0 == btn { 1.0 - (self.shown.1.elapsed().as_secs_f32() / 0.4).min(1.0) } else { 0.0 }
    }

    /// Açık hızlı menünün kapladığı yer
    pub fn menu_rect(&self) -> Option<Rect> {
        self.radial.as_ref().map(|r| Rect::from_center_size(r.at, Vec2::splat(2.0 * RING + 52.0)))
    }

    fn rect(&self) -> Rect {
        Rect::from_min_max(self.safe.min - PAD.0, self.safe.max + PAD.1)
    }

    /// Kalem yakındaysa yeri. Tablet her tuş hareketinde kısa süre "uzaklaştı" der; o arada da yakın sayılır.
    pub fn pen_at(&self) -> Option<Pos2> {
        let (s, t) = self.last_sample.as_ref()?;
        self.pen_pos.filter(|_| t.elapsed().as_millis() < if s.gone { 200 } else { 1500 })
    }

    /// Tuşların iki yönlü çalıştığı mod. Kaydırma aracı aynı zamanda yakınlaştırma modudur ve başka araç
    /// seçilene kadar sürer; öbürleri yazmaya başlayınca kapanır.
    pub fn mode(&self, st: &Settings) -> Option<PenAct> {
        self.pair.or((st.tool == Tool::Hand).then_some(PenAct::Zoom))
    }

    fn tool(&self, st: &Settings) -> Tool {
        self.temp_tool.unwrap_or(st.tool)
    }

    // ------------------------------------------------------------ giriş

    /// Kalem örneklerini ve fare olaylarını tek bir akışa çevirir.
    fn events(&mut self, ui: &Ui, rect: Rect, layer: LayerId, input: &Input, st: &Settings, picks: &mut Vec<Do>) -> Vec<Ev> {
        let ctx = ui.ctx();
        let ppp = ctx.pixels_per_point();
        let on_canvas = |p: Pos2| rect.contains(p) && ctx.layer_id_at(p).is_none_or(|l| l == layer);
        let mut evs = vec![];
        if input.1.iter().any(|b| b.1) || input.0.iter().any(|s| s.raw) {
            self.raw_at = Some(Instant::now());
        }
        let raw = self.raw_at.is_some_and(|t| t.elapsed().as_millis() < 1500);
        for (b, down) in &input.1 {
            let pos = self.pen_at().or(ctx.input(|i| i.pointer.latest_pos())).unwrap_or(rect.center());
            self.key(*b, *down, pos, st, picks);
        }
        for s in &input.0 {
            let pos = pos2(s.x / ppp, s.y / ppp);
            // Basınçsız temas gerçek dokunuş değildir: sürücünün yan tuşla ürettiği tıklamadır.
            let ghost = s.contact && s.pressure <= 0.0 && !self.pen_down;
            let contact = s.contact && !ghost;
            let was = self.last_sample.map(|(l, _)| l.contact && l.pressure <= 0.0).unwrap_or(false);
            if ghost && !was && !s.barrel && !raw && self.down[0].is_none() && on_canvas(pos) {
                self.ghost_tap(pos, st, picks);
            }
            self.last_sample = Some((*s, Instant::now()));
            self.pen_pos = Some(pos);
            if s.contact {
                self.pressure_log.push_back(s.pressure);
                if self.pressure_log.len() > 240 {
                    self.pressure_log.pop_front();
                }
            }
            let ev = |phase| Ev { pos, p: s.pressure, t: s.t, phase, eraser: s.eraser, barrel: self.press.is_some() || !s.raw && (s.barrel || self.down[0].is_some()), pen: true };
            if contact && !self.pen_down {
                self.pen_down = true;
                if on_canvas(pos) || self.radial.is_some() {
                    evs.push(ev(Phase::Down));
                }
            } else if contact {
                evs.push(ev(Phase::Move));
            } else if self.pen_down {
                self.pen_down = false;
                evs.push(ev(Phase::Up));
            }
            if !raw && (s.barrel || !self.edge.1) {
                self.barrel_edge(s.barrel, pos, false, st, picks);
            }
        }

        let near = self.last_sample.is_some_and(|(s, t)| !s.gone && t.elapsed().as_millis() < 1500);
        let (events, time, hover) = ui.input(|i| (i.events.clone(), i.time, i.pointer.latest_pos()));
        for e in &events {
            match e {
                // Kalemin kendisi de egui'ye dokunma olarak ulaşır; onu ikinci kez işleme.
                Event::Touch { phase: TouchPhase::Start, .. } => self.skip_mouse = true,
                Event::Touch { phase: TouchPhase::End, .. } => self.skip_mouse = true,
                Event::PointerButton { pos, button: PointerButton::Primary, pressed, .. } => {
                    if std::mem::take(&mut self.skip_mouse) {
                        self.pen_owned_press = *pressed;
                        continue;
                    }
                    let raw_now = self.raw_at.is_some_and(|t| t.elapsed().as_millis() < 500);
                    if *pressed && (near || raw_now) && !self.pen_down {
                        // Kalem havadayken gelen sol tık: sürücünün "çift tık" tuşu.
                        if !raw && on_canvas(*pos) {
                            self.ghost_tap(*pos, st, picks);
                        }
                        continue;
                    }
                    let ev = |phase| Ev { pos: *pos, p: 0.5, t: time, phase, eraser: false, barrel: false, pen: false };
                    if *pressed && !self.pen_down && on_canvas(*pos) {
                        self.mouse_down = true;
                        self.mouse_ink = true;
                        evs.push(ev(Phase::Down));
                    } else if !*pressed && std::mem::take(&mut self.mouse_down) {
                        evs.push(ev(Phase::Up));
                    }
                }
                Event::PointerButton { pos, button: PointerButton::Secondary, pressed, .. } => {
                    if raw || *pressed && !on_canvas(*pos) && !near {
                        continue;
                    }
                    if *pressed || self.edge.1 {
                        self.barrel_edge(*pressed, *pos, true, st, picks);
                    }
                }
                Event::PointerMoved(p) if self.mouse_down => {
                    evs.push(Ev { pos: *p, p: 0.5, t: time, phase: Phase::Move, eraser: false, barrel: false, pen: false });
                }
                _ => {}
            }
        }
        if ui.input(|i| !i.focused) && self.mouse_down {
            self.mouse_down = false;
            evs.push(Ev { pos: hover.unwrap_or_default(), p: 0.0, t: time, phase: Phase::Up, eraser: false, barrel: false, pen: false });
        }
        self.over_canvas = self.pen_at().or(hover).is_some_and(on_canvas);
        evs
    }

    /// Ham rapor yokken 1. tuş. Sürücü aynı basışı hem kalem bayrağı hem sağ tık olarak yollayabilir
    /// (`mouse`); kısa sürede öbür yoldan gelen kopya sayılmaz.
    fn barrel_edge(&mut self, down: bool, pos: Pos2, mouse: bool, st: &Settings, out: &mut Vec<Do>) {
        if down == self.down[0].is_some() {
            return;
        }
        if down {
            let (t, src) = self.edge;
            if src != mouse && t.elapsed().as_millis() < 150 {
                return;
            }
        }
        self.edge = (Instant::now(), mouse);
        self.key(0, down, pos, st, out);
    }

    /// Ham rapor yokken 2. tuş: sürücü onu varsayılan olarak sol çift tıka çevirir.
    fn ghost_tap(&mut self, pos: Pos2, st: &Settings, out: &mut Vec<Do>) {
        if self.ghost.is_some_and(|t| t.elapsed().as_millis() < 600) {
            self.ghost = None;
            self.key(1, true, pos, st, out);
            self.key(1, false, pos, st, out);
        } else {
            self.ghost = Some(Instant::now());
        }
    }

    /// Yan tuş basıldı ya da bırakıldı.
    fn key(&mut self, btn: usize, down: bool, pos: Pos2, st: &Settings, out: &mut Vec<Do>) {
        self.down[btn] = down.then(Instant::now);
        if !down {
            // Menüyü tuşla açık tutuyordu: bıraktığı yerdeki seçilir. Ortada bıraktıysa menü açık kalır.
            if let Some(r) = self.radial.as_mut().filter(|r| r.held == Some(btn)) {
                r.held = None;
                if (pos - r.at).length() > 44.0 {
                    self.radial_pick(pos, st, out);
                }
            }
            if let Some(p) = self.press.take_if(|p| p.btn == btn) {
                self.release(p, st, out);
            }
            return;
        }
        // Menü açıkken tuş yalnızca menüye çalışır: gösterileni seçer, ortadaysa kapatır.
        if let Some(r) = &self.radial {
            if r.held.is_none() {
                self.radial_pick(pos, st, out);
            }
            return;
        }
        if self.press.is_some() {
            return;
        }
        let mode = self.mode(st);
        let mut p = Press { btn, at: Instant::now(), pos, mode, done: false, view: None, tool: None, began: false };
        self.shown = (btn, Instant::now());
        let twice = self.tapped.take().is_some_and(|t| btn == 0 && t.elapsed().as_millis() < GAP) && mode.is_none();
        if twice {
            self.hint = None;
            self.log.push(Gest::Twice);
        }
        let a = if twice { st.twice } else { st.press[btn] };
        if mode.is_some() {
            // Süren kayma dursun; yazmaya dönünce sayfa kaymaya devam etmesin.
            self.fling = Vec2::ZERO;
            // Yakınlaştırma tuş basılı durdukça `run_keys` içinde sürer.
            p.done = self.entered.0 == btn && self.entered.1.elapsed().as_millis() < TWICE;
        } else if a == PenAct::Hand || a.is_pair() || tutorial::target(a).is_some() {
            // Mod ve araç bırakmayı beklemeden değişir.
            p.done = true;
            p.tool = Some(st.tool);
            self.entered = (btn, Instant::now());
            self.fresh = true;
            self.pen_act(a, pos, out);
            // Kalem değiyorken basıldı: süren çizgi biter, hareket yeni modla devam eder.
            self.restart = self.pen_down && self.busy();
        }
        self.press = Some(p);
    }

    /// Kısa basış bitti.
    fn release(&mut self, p: Press, st: &Settings, out: &mut Vec<Do>) {
        if p.mode == Some(PenAct::Zoom) {
            // `done`: moda girerken alışkanlıkla yapılan çift basış, hemen çıkarmasın.
            if p.btn == 1 && !p.done && p.at.elapsed().as_secs_f32() < TAP {
                self.rewind = p.view;
                out.push(Do::Toggle(Tool::Hand));
                self.log.push(Gest::Press(1));
            }
            return;
        }
        if p.mode.is_none() {
            self.log.push(Gest::Press(p.btn));
        }
        if p.done {
            return;
        }
        if p.mode.is_some() {
            self.steps.push((p.btn, p.pos));
        } else if st.press[p.btn] == PenAct::None {
            self.tapped = Some(Instant::now()).filter(|_| p.btn == 0 && st.twice != PenAct::None);
            self.hint = Some(Instant::now()).filter(|_| !self.pen_down);
        } else {
            self.pen_act(st.press[p.btn], p.pos, out);
        }
    }

    /// Uzayan basışta hızlı menüyü açar, iki tuşlu modun bekleyen adımlarını uygular.
    fn run_keys(&mut self, ctx: &Context, d: &mut Doc, st: &Settings, out: &mut Vec<Do>) {
        // Kısa basıp yazmaya döndü: sayfa bastığı andaki yerinde dursun.
        if let Some((_, v)) = self.rewind.take().filter(|r| r.0 == d.id) {
            d.set_view(v);
        }
        if let Some(p) = self.press.as_mut().filter(|p| p.mode == Some(PenAct::Zoom)) {
            let (t, dt) = (p.at.elapsed().as_secs_f32(), ctx.input(|i| i.stable_dt).min(0.05));
            if p.btn == 1 {
                p.view.get_or_insert_with(|| (d.id, d.view()));
            }
            let first = !std::mem::replace(&mut p.began, true);
            // Başlayınca hemen tepki verir, basılı kaldıkça hızlanır.
            let rate = 0.4 + 0.8 * (t / 0.8).min(1.0);
            let f = match (p.btn, first) {
                (0, true) => 1.1,
                (0, _) => (rate * dt).exp(),
                (_, true) => 1.0 / 1.1,
                _ => (-rate * dt).exp(),
            };
            let at = if self.safe.expand(80.0).contains(p.pos) { p.pos } else { self.safe.center() };
            let b = p.btn;
            d.zoom_at(self.safe, at, f);
            // Sürüklerken yakınlaştırıyor: sürükleme yeni ölçekten devam etsin.
            self.restart = self.pen_down && self.busy();
            self.switched = Instant::now();
            if self.log.last() != Some(&Gest::Step(b)) {
                self.log.push(Gest::Step(b));
            }
            ctx.request_repaint();
        } else if let Some(p) = self.press {
            // Parmak tuşun üstündeyken yazıyor ya da sayfayı sürüklüyor: menü araya girmesin.
            let moving = self.pen_down && self.pen_pos.is_some_and(|q| (q - p.pos).length() > 12.0);
            if moving {
                self.press = None;
                if !p.done {
                    self.hint = None;
                }
            } else if p.at.elapsed().as_secs_f32() >= HOLD {
                // Menü istiyordu: basınca yapılanı geri al.
                if let Some(t) = p.tool {
                    self.pair = None;
                    out.push(Do::Restore(t));
                }
                self.finish(d, st);
                self.restart = false;
                self.press = None;
                self.open_menu(p.pos, Some(p.btn));
                self.log.push(Gest::Menu);
            }
            ctx.request_repaint();
        }
        let steps = std::mem::take(&mut self.steps);
        let Some(m) = self.mode(st) else { return };
        for (b, _) in steps {
            let up = b == 0;
            match m {
                PenAct::Pages => out.push(if up { Do::Next } else { Do::Prev }),
                PenAct::Colors => out.push(Do::Cycle(if up { 1 } else { -1 })),
                PenAct::Widths => out.push(Do::Width(if up { 1.2 } else { 1.0 / 1.2 })),
                PenAct::History => out.push(if up { Do::Undo } else { Do::Redo }),
                _ => {}
            }
            self.switched = Instant::now();
            self.log.push(Gest::Step(b));
        }
    }

    pub fn close_menu(&mut self) {
        self.radial = None;
    }

    fn open_menu(&mut self, pos: Pos2, held: Option<usize>) {
        self.hint = None;
        let rect = self.rect();
        // Menü ekran kenarında kesilmesin.
        let r = rect.shrink(RING + 34.0);
        let at = if r.is_positive() { r.clamp(pos) } else { rect.center() };
        self.radial = Some(Radial { at, since: Instant::now(), held, open: None });
    }

    fn pen_act(&mut self, a: PenAct, pos: Pos2, out: &mut Vec<Do>) {
        out.push(match a {
            PenAct::None => return,
            PenAct::Zoom | PenAct::Hand => Do::Tool(Tool::Hand),
            a if a.is_pair() => {
                self.pair = Some(a);
                self.switched = Instant::now();
                return;
            }
            PenAct::Menu => return self.open_menu(pos, None),
            PenAct::Eraser => Do::Toggle(Tool::Eraser),
            PenAct::Lasso => Do::Toggle(Tool::Lasso),
            PenAct::Highlighter => Do::Toggle(Tool::Highlighter),
            PenAct::Undo => Do::Undo,
            PenAct::Redo => Do::Redo,
            PenAct::Next => Do::Next,
            _ => Do::Prev,
        });
    }

    // ------------------------------------------------------------ araçlar

    fn page_at(d: &Doc, c: Pos2) -> Option<usize> {
        let i = d.layout.partition_point(|r| r.max.y < c.y).min(d.layout.len().saturating_sub(1));
        // Tek sayfa görünümünde diğer sayfalar boş dikdörtgendir.
        if d.layout[i].contains(c) { Some(i) } else { d.layout.iter().position(|r| r.contains(c)) }
    }

    fn local(d: &Doc, safe: Rect, page: usize, p: Pos2) -> (f32, f32) {
        let c = d.to_content(safe, p) - d.layout[page].min;
        (c.x.clamp(0.0, d.page_w(page)), c.y.clamp(0.0, d.pages[page].h))
    }

    fn handle(&mut self, d: &mut Doc, st: &Settings, ev: Ev, shift: bool, pan_key: bool, out: &mut Vec<Do>, pal: &Pal) {
        let safe = self.safe;
        if std::mem::take(&mut self.restart) && ev.phase == Phase::Move {
            self.finish(d, st);
            return self.handle(d, st, Ev { phase: Phase::Down, ..ev }, shift, pan_key, out, pal);
        }
        if ev.pen {
            match (ev.phase, self.pend) {
                (Phase::Down, _) if ev.barrel => {
                    self.finish(d, st);
                    self.pend = Some(ev);
                    return;
                }
                (Phase::Move, Some(p)) if (ev.pos - p.pos).length() > 6.0 => {
                    self.pend = None;
                    self.handle(d, st, Ev { barrel: false, ..p }, shift, pan_key, out, pal);
                }
                (Phase::Move, Some(_)) => return,
                (Phase::Up, Some(_)) => {
                    self.pend = None;
                    return;
                }
                _ => self.pend = None,
            }
        }
        if self.radial.is_some() {
            if ev.phase == Phase::Down {
                self.radial_pick(ev.pos, st, out);
            }
            return;
        }
        match ev.phase {
            Phase::Down => {
                self.finish(d, st);
                self.fling = Vec2::ZERO;
                // Yazmaya başlamak iki tuşlu modu kapatır; bu dokunuş boşa gitmez, çizgiye dönüşür.
                if self.pair.take().is_some() {
                    self.log.push(Gest::Left);
                }
                self.temp_tool = if pan_key {
                    Some(Tool::Hand)
                } else if ev.eraser {
                    Some(Tool::Eraser)
                } else {
                    None
                };
                let tool = self.tool(st);
                let c = d.to_content(safe, ev.pos);
                // Seçimin üstünden başlayan hareket onu taşır ya da ölçekler.
                if tool == Tool::Lasso {
                    if let Some((page, b)) = d.sel_bbox() {
                        let o = d.layout[page].min;
                        let b = b.translate(o.to_vec2());
                        let handle = (c - b.max).length() * d.zoom < 20.0;
                        if handle || b.expand(8.0 / d.zoom).contains(c) {
                            self.act = Act::MoveSel {
                                page,
                                from: c,
                                before: d.pages[page].strokes.clone(),
                                anchor: b.min - o.to_vec2(),
                                scale: handle.then(|| (b.max - b.min).length().max(1.0)),
                                moved: false,
                            };
                            return;
                        }
                    }
                }
                d.sel = None;
                let page = Self::page_at(d, c);
                let (Some(page), true) = (page, tool != Tool::Hand) else {
                    self.act = Act::Pan { from: ev.pos, cam: d.tcam, last: (ev.pos, ev.t), vel: Vec2::ZERO, side: false };
                    return;
                };
                let l = Self::local(d, safe, page, ev.pos);
                self.act = match tool {
                    Tool::Pen | Tool::Highlighter => {
                        let kind = if tool == Tool::Pen { Kind::Pen } else { Kind::Highlighter };
                        let mut smooth = Smoother::new(st.smoothing);
                        let (_, _, p) = smooth.push(ev.pos.x, ev.pos.y, ev.p, ev.t);
                        let pt = Pt::new(l.0, l.1, Self::width(st, kind, p, ev.pen));
                        Act::Ink { page, kind, smooth, pts: vec![pt], raw_tip: pt, still: (ev.pos, Instant::now()), shape: None }
                    }
                    Tool::Shape => Act::Shape { page, a: l, b: l, lock: shift },
                    Tool::Eraser => {
                        let mut before = None;
                        Self::erase(d, st, page, l, l, &mut before);
                        Act::Erase { page, last: l, before }
                    }
                    Tool::Lasso => Act::Lasso { page, poly: vec![l] },
                    Tool::Hand => unreachable!(),
                };
            }
            Phase::Move => match &mut self.act {
                Act::None => {}
                Act::Pan { from, cam, last, vel, side } => {
                    let dt = (ev.t - last.1) as f32;
                    if dt > 0.002 {
                        *vel += ((ev.pos - last.0) / dt - *vel) * (dt * 25.0).min(1.0);
                        *last = (ev.pos, ev.t);
                    }
                    let mut v = ev.pos - *from;
                    if !*side && v.x.abs() > 14.0 && v.x.abs() > v.y.abs() * 0.5 {
                        *side = true;
                        // Eşik kadar sıçramasın: kaydırma buradan başlasın.
                        from.x = ev.pos.x;
                        v.x = 0.0;
                    } else if !*side {
                        v.x = 0.0;
                    }
                    d.tcam = *cam - v / d.zoom;
                    d.cam = d.tcam;
                }
                Act::Ink { page, kind, smooth, pts, raw_tip, still, shape } => {
                    let page = *page;
                    if (ev.pos - still.0).length() > 4.0 {
                        *still = (ev.pos, Instant::now());
                    }
                    let l = Self::local(d, safe, page, ev.pos);
                    if let Some((k, a, b)) = shape {
                        // Şekle dönüştükten sonra uç nokta kalemi izler.
                        if *k == Shp::Line {
                            *b = l;
                        }
                        let _ = a;
                        return;
                    }
                    let (x, y, p) = smooth.push(ev.pos.x, ev.pos.y, ev.p, ev.t);
                    let w = Self::width(st, *kind, p, ev.pen);
                    let f = Self::local(d, safe, page, pos2(x, y));
                    let pt = Pt::new(f.0, f.1, w);
                    *raw_tip = Pt::new(l.0, l.1, w);
                    if pts.last().is_none_or(|q| q.dist(pt) * d.zoom > 0.6) {
                        pts.push(pt);
                    }
                }
                Act::Shape { page, b, lock, .. } => {
                    *b = Self::local(d, safe, *page, ev.pos);
                    *lock = shift;
                }
                Act::Erase { page, last, before } => {
                    // Silgi sayfa sınırını geçebilir.
                    let c = d.to_content(safe, ev.pos);
                    if let Some(i) = Self::page_at(d, c).filter(|i| i != page) {
                        if let Some(b) = before.take() {
                            d.hist.record(d.pages[*page].id, b);
                        }
                        *page = i;
                        *last = Self::local(d, safe, i, ev.pos);
                    }
                    let l = Self::local(d, safe, *page, ev.pos);
                    Self::erase(d, st, *page, *last, l, before);
                    *last = l;
                }
                Act::Lasso { page, poly } => {
                    let l = Self::local(d, safe, *page, ev.pos);
                    if poly.last().is_none_or(|q| (q.0 - l.0).hypot(q.1 - l.1) * d.zoom > 2.0) {
                        poly.push(l);
                    }
                }
                Act::MoveSel { page, from, before, anchor, scale, moved } => {
                    let c = d.to_content(safe, ev.pos);
                    let v = c - *from;
                    if !*moved && v.length() * d.zoom < 3.0 {
                        return;
                    }
                    *moved = true;
                    let (k, dv) = match scale {
                        Some(diag) => {
                            let o = d.layout[*page].min + anchor.to_vec2();
                            (((c - o).length() / *diag).clamp(0.1, 10.0), (0.0, 0.0))
                        }
                        None => (1.0, (v.x, v.y)),
                    };
                    if let Some(s) = &d.sel {
                        let mut new = before.clone();
                        for i in &s.idx {
                            if let Some(x) = new.get_mut(*i) {
                                *x = Arc::new(x.transformed((anchor.x, anchor.y), k, dv));
                            }
                        }
                        d.pages[*page].strokes = new;
                        d.changed(*page);
                    }
                }
            },
            Phase::Up => {
                if let Act::Lasso { page, poly } = &self.act {
                    // Kısa dokunuş: altındaki çizgiyi seç.
                    let (page, tap) = (*page, poly.iter().all(|p| (p.0 - poly[0].0).hypot(p.1 - poly[0].1) * d.zoom < 6.0));
                    let st = &d.pages[page].strokes;
                    let idx: Vec<usize> = if tap {
                        st.iter().rposition(|s| ink::hits(s, poly[0], poly[0], 6.0 / d.zoom)).into_iter().collect()
                    } else {
                        (0..st.len()).filter(|i| ink::lassoed(&st[*i], poly)).collect()
                    };
                    d.sel = (!idx.is_empty()).then(|| Selection { page: d.pages[page].id, idx });
                    self.act = Act::None;
                }
                self.finish(d, st);
                self.temp_tool = None;
            }
        }
    }

    fn width(st: &Settings, k: Kind, p: f32, pen: bool) -> f32 {
        match k {
            Kind::Highlighter => st.hl_w,
            _ if !pen => st.pen_w,
            _ => ink::width_for(st.pen_w, p, st.sensitivity, st.gamma),
        }
    }

    fn erase(d: &mut Doc, st: &Settings, page: usize, a: (f32, f32), b: (f32, f32), before: &mut Option<Vec<Arc<Ink>>>) {
        // Silgi boyutu ekranda sabittir: yakınlaştırınca daha ince siler.
        let r = st.eraser_w * 0.5 / d.zoom;
        let old = &d.pages[page].strokes;
        let mut new = Vec::with_capacity(old.len());
        let mut ch = false;
        for s in old {
            // Silgi resme değmez; resim kementle seçilip silinir.
            if s.kind == Kind::Image {
                new.push(s.clone());
            } else if st.erase_whole {
                if ink::hits(s, a, b, r) {
                    ch = true;
                } else {
                    new.push(s.clone());
                }
            } else if let Some(parts) = ink::erase_part(s, a, b, r) {
                ch = true;
                new.extend(parts.into_iter().map(Arc::new));
            } else {
                new.push(s.clone());
            }
        }
        if ch {
            let old = std::mem::replace(&mut d.pages[page].strokes, new);
            before.get_or_insert(old);
            d.changed(page);
        }
    }

    fn live_shape(st: &Settings, kind: Kind, s: &(Shp, (f32, f32), (f32, f32))) -> Ink {
        let (c, w) = if kind == Kind::Pen { (st.pen_color, st.pen_w) } else { (st.hl_color, st.hl_w) };
        Ink::new(kind, c, s.0 == Shp::Ellipse, ink::shape_pts(s.0, s.1, s.2, w, false))
    }

    /// Süren hareketi belgeye işler.
    pub fn finish(&mut self, d: &mut Doc, st: &Settings) {
        match std::mem::replace(&mut self.act, Act::None) {
            Act::Ink { page, kind, mut pts, raw_tip, shape, .. } => {
                let s = if let Some(s) = &shape {
                    Self::live_shape(st, kind, s)
                } else {
                    if pts.last().is_some_and(|q| q.dist(raw_tip) * d.zoom > 0.8) {
                        pts.push(raw_tip);
                    }
                    let len: f32 = pts.windows(2).map(|w| w[0].dist(w[1])).sum();
                    if len * d.zoom < 1.5 {
                        let w = pts.iter().map(|p| p.w).fold(0.0, f32::max);
                        pts = vec![Pt { w, ..pts[0] }];
                    }
                    let pts = ink::simplify(&pts, 0.2 / d.zoom.max(0.5));
                    Ink::new(kind, if kind == Kind::Pen { st.pen_color } else { st.hl_color }, true, pts)
                };
                Self::commit(d, page, s);
                self.log.push(Gest::Drew);
            }
            Act::Shape { page, a, b, lock } if (a.0 - b.0).hypot(a.1 - b.1) * d.zoom > 4.0 => {
                let s = Ink::new(Kind::Pen, st.pen_color, st.shape == Shp::Ellipse, ink::shape_pts(st.shape, a, b, st.pen_w, lock));
                Self::commit(d, page, s);
            }
            Act::Erase { page, before: Some(b), .. } => {
                self.log.push(Gest::Erased);
                d.hist.record(d.pages[page].id, b);
            }
            Act::Pan { mut vel, from, last, side, .. } => {
                if !side {
                    vel.x = 0.0;
                }
                if (last.0 - from).length() > 30.0 {
                    self.log.push(Gest::Panned);
                }
                self.fling = if vel.length() > 120.0 { vel.clamp(Vec2::splat(-6000.0), Vec2::splat(6000.0)) } else { Vec2::ZERO };
            }
            Act::MoveSel { page, before, moved: true, .. } => d.hist.record(d.pages[page].id, before),
            _ => {}
        }
    }

    fn commit(d: &mut Doc, page: usize, s: Ink) {
        d.hist.before_strokes(&d.pages[page]);
        d.pages[page].strokes.push(Arc::new(s));
        d.changed(page);
    }

    /// Araç `k` için dış halkadaki seçenekler
    fn options(k: usize, st: &Settings) -> Vec<Opt> {
        match RADIAL[k].0 {
            Do::Tool(Tool::Pen) => st.pen_colors.iter().map(|c| Opt::Ink(*c, *c == st.pen_color)).collect(),
            Do::Tool(Tool::Highlighter) => st.hl_colors.iter().map(|c| Opt::Ink(*c, *c == st.hl_color)).collect(),
            Do::Tool(Tool::Shape) => SHAPES.iter().map(|s| Opt::Shape(s.0, s.1, s.2, s.0 == st.shape)).collect(),
            _ => vec![],
        }
    }

    fn option_pos(at: Pos2, k: usize, i: usize, n: usize) -> Pos2 {
        let a = Self::item_angle(k) + (i as f32 - (n as f32 - 1.0) / 2.0) * 0.31;
        at + Vec2::angled(a) * RING
    }

    fn item_angle(k: usize) -> f32 {
        -std::f32::consts::FRAC_PI_2 + k as f32 * TAU / RADIAL.len() as f32
    }

    /// Kalemin menüde gösterdiği yer: (araç, dış halkadaki seçenek)
    fn aim(r: &Radial, pos: Pos2, st: &Settings) -> (Option<usize>, Option<usize>) {
        let v = pos - r.at;
        let d = v.length();
        if d < 44.0 {
            return (None, None);
        }
        if d < DISC {
            let n = RADIAL.len();
            let k = ((v.angle() + std::f32::consts::FRAC_PI_2).rem_euclid(TAU) / (TAU / n as f32)).round() as usize % n;
            return (Some(k), None);
        }
        let Some(k) = r.open else { return (None, None) };
        let n = Self::options(k, st).len();
        let o = (0..n).map(|i| (i, (pos - Self::option_pos(r.at, k, i, n)).length())).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| x.1 < 27.0);
        (o.map(|_| k), o.map(|x| x.0))
    }

    fn radial_pick(&mut self, pos: Pos2, st: &Settings, out: &mut Vec<Do>) {
        let Some(r) = self.radial.take() else { return };
        let (Some(k), o) = Self::aim(&r, pos, st) else { return };
        match o.map(|i| Self::options(k, st).remove(i)) {
            Some(Opt::Ink(c, _)) => out.extend([RADIAL[k].0, Do::Color(c)]),
            Some(Opt::Shape(s, ..)) => out.push(Do::Shape(s)),
            None => out.push(RADIAL[k].0),
        }
        self.log.push(Gest::Picked);
    }

    // ------------------------------------------------------------ kare

    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, ui: &mut Ui, d: &mut Doc, st: &Settings, pal: &Pal, input: &Input, worker: &Worker, modal: bool) -> Vec<Do> {
        let mut out = vec![];
        let rect = ui.max_rect();
        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
        let layer = resp.layer_id;
        let ctx = ui.ctx().clone();
        let ppp = ctx.pixels_per_point();
        self.safe = Rect::from_min_max(rect.min + PAD.0, rect.max - PAD.1);
        let safe = self.safe;
        d.relayout(st.single_page);

        // --- giriş
        let mut evs = std::mem::take(&mut self.later);
        evs.extend(self.events(ui, rect, layer, input, st, &mut out));
        if std::mem::take(&mut self.fresh) && evs.iter().any(|e| e.phase == Phase::Down) {
            // Araç bu karenin sonunda değişecek; dokunuş yeni araçla başlasın.
            self.later = std::mem::take(&mut evs);
            ctx.request_repaint();
        }
        self.run_keys(&ctx, d, st, &mut out);
        let typing = ctx.wants_keyboard_input();
        let (shift, space, mid, wheel, zoomd, dt, ptr) = ui.input(|i| {
            (
                i.modifiers.shift,
                i.key_down(Key_::Space) && !typing,
                i.pointer.middle_down().then(|| i.pointer.delta()),
                i.smooth_scroll_delta,
                i.zoom_delta(),
                i.stable_dt.min(0.05),
                i.pointer.latest_pos(),
            )
        });
        if !modal {
            for e in evs {
                self.handle(d, st, e, shift, space, &mut out, pal);
            }
            if self.over_canvas && !self.busy() {
                if zoomd != 1.0 {
                    d.zoom_at(safe, ptr.unwrap_or(safe.center()), zoomd);
                } else if wheel != Vec2::ZERO {
                    if st.single_page {
                        // Sayfa sonunda tekerlek sonraki sayfaya geçirir.
                        let half = safe.height() / 2.0 / d.tzoom;
                        let r = d.layout[d.cur];
                        let (at_end, at_top) = (d.tcam.y + half >= r.max.y - 1.0, d.tcam.y - half <= r.min.y + 1.0);
                        let raw = ui.input(|i| i.events.iter().any(|e| matches!(e, Event::MouseWheel { .. })));
                        if wheel.y < 0.0 && at_end {
                            raw.then(|| out.push(Do::Next));
                        } else if wheel.y > 0.0 && at_top {
                            raw.then(|| out.push(Do::Prev));
                        } else {
                            d.tcam -= wheel / d.zoom;
                        }
                    } else {
                        d.tcam -= wheel / d.zoom;
                    }
                }
                if let Some(m) = mid {
                    d.tcam -= m / d.zoom;
                    d.cam = d.tcam;
                }
            }
        } else {
            self.finish(d, st);
        }
        if self.fling != Vec2::ZERO {
            d.tcam -= self.fling * dt / d.zoom;
            d.cam = d.tcam;
            self.fling *= (-dt * 4.2).exp();
            if self.fling.length() < 25.0 {
                self.fling = Vec2::ZERO;
            }
            ctx.request_repaint();
        }
        // "Çiz ve bekle": kalem yarım saniye durursa çizim düzgün şekle döner.
        if let Act::Ink { pts, still, shape, .. } = &mut self.act {
            let len: f32 = pts.windows(2).map(|w| w[0].dist(w[1])).sum();
            if st.hold_shape && shape.is_none() && len * d.zoom > 45.0 {
                let el = still.1.elapsed().as_millis() as u64;
                if el > 520 {
                    *shape = ink::recognize(pts);
                    still.1 = Instant::now();
                }
                ctx.request_repaint_after(std::time::Duration::from_millis(530u64.saturating_sub(el).max(16)));
            }
        }
        d.lock_x = st.lock_center;
        if d.animate(safe, dt, st.single_page) {
            ctx.request_repaint();
        }

        // --- çizim
        let p = ui.painter().with_clip_rect(rect);
        p.rect_filled(rect, 0.0, pal.desk);
        self.request_textures(d, st, rect, ppp, worker);
        let settle = (d.zoom / d.tzoom - 1.0).abs() < 1e-3;
        let paper = if st.night { crate::worker::night([255; 3]) } else { Color32::WHITE };
        for i in 0..d.pages.len() {
            let Some(r) = Self::screen_rect(d, safe, i, ppp) else { continue };
            if !r.intersects(rect) {
                continue;
            }
            p.add(theme::shadow(pal).as_shape(r, 2.0));
            p.rect_filled(r, 0.0, paper);
            let pw = Rect::from_min_size(r.min, vec2(d.pages[i].w * d.zoom, r.height()));
            self.paint_page(&p, d, st, i, r, pw, rect);
            self.paint_ink(&p, d, st, i, r, rect, ppp, settle);
            if d.pages[i].flag {
                let c = r.right_top() + vec2(-22.0, 0.0);
                let f = |x: f32, y: f32| c + vec2(x, y);
                p.add(egui::Shape::convex_polygon(vec![f(-9., 0.), f(9., 0.), f(9., 26.), f(-9., 26.)], pal.accent, Stroke::NONE));
                p.add(egui::Shape::convex_polygon(vec![f(-9., 26.), f(0., 18.), f(9., 26.)], paper, Stroke::NONE));
            }
        }
        self.paint_selection(&p, d, safe, pal);
        if !modal {
            self.paint_cursor(&ctx, &p, d, st, pal, ptr);
        }
        self.paint_radial(&ctx, st, pal);
        self.hint = self.hint.filter(|t| t.elapsed().as_secs_f32() < 2.4);
        if self.hint.is_some() || self.glow(0) + self.glow(1) > 0.0 {
            ctx.request_repaint();
        }
        if self.log.len() > 64 {
            self.log.clear();
        }
        out
    }

    /// Sayfanın piksele oturtulmuş ekran dikdörtgeni; yazı bulanıklaşmaz.
    fn screen_rect(d: &Doc, safe: Rect, i: usize, ppp: f32) -> Option<Rect> {
        let l = d.layout[i];
        if !l.is_positive() {
            return None;
        }
        let o = d.to_screen(safe, l.min);
        let o = pos2((o.x * ppp).round() / ppp, (o.y * ppp).round() / ppp);
        Some(Rect::from_min_size(o, l.size() * d.zoom))
    }

    fn request_textures(&mut self, d: &mut Doc, st: &Settings, rect: Rect, ppp: f32, worker: &Worker) {
        let settle = (d.zoom / d.tzoom - 1.0).abs() < 1e-3;
        let ahead = rect.expand2(vec2(0.0, rect.height() * 0.8));
        let mut want: Vec<(f32, Key)> = vec![];
        for i in 0..d.pages.len() {
            let Source::Pdf(n) = d.pages[i].src else { continue };
            // Tek sayfa görünümünde komşu sayfalar da hazır beklesin.
            let r = match Self::screen_rect(d, self.safe, i, ppp) {
                Some(r) if r.intersects(ahead) => r,
                None if i.abs_diff(d.cur) == 1 => Rect::from_center_size(rect.center() + vec2(0.0, 9000.0), Vec2::splat(1.0)),
                _ => continue,
            };
            let k = d.tzoom * ppp;
            let (fw, fh) = (d.pages[i].w * k, d.pages[i].h * k);
            let cap = (3000.0 / fw.max(fh)).min(1.0);
            let full = |c: f32| [(fw * c).round().max(1.0) as u32, (fh * c).round().max(1.0) as u32];
            let b = full(cap);
            let pr = (r.center() - rect.center()).length();
            let base = Key { doc: d.id, page: n, full: b, reg: [0, 0, b[0], b[1]], night: st.night };
            let t = d.tex.entry(n).or_default();
            t.used = d.frame;
            if t.base.as_ref().map(|(k, _)| *k) != Some(base) && (settle || t.base.is_none()) {
                want.push((pr, base));
            }
            if cap < 1.0 && settle && r.intersects(rect) {
                // Çok yakınken yalnızca görünen bölgeyi tam çözünürlükte çiz.
                let f = full(1.0);
                let v = r.intersect(rect);
                let to = |v: f32, o: f32, m: u32| (((v - o) * ppp).max(0.0) as u32).min(m);
                let (x0, y0) = (to(v.min.x, r.min.x, f[0]), to(v.min.y, r.min.y, f[1]));
                let (x1, y1) = (to(v.max.x, r.min.x, f[0]), to(v.max.y, r.min.y, f[1]));
                let ok = t.detail.as_ref().is_some_and(|(k, _)| {
                    k.full == f && k.night == st.night && k.reg[0] <= x0 && k.reg[1] <= y0 && k.reg[0] + k.reg[2] >= x1 && k.reg[1] + k.reg[3] >= y1
                });
                if !ok && x1 > x0 && y1 > y0 {
                    // 256'lık ızgaraya oturt: kaydırırken her piksel için yeni istek çıkmasın.
                    let (a, b) = ((x0 / 256) * 256, (y0 / 256) * 256);
                    let (c, e) = ((x1 / 256 + 1) * 256, (y1 / 256 + 1) * 256);
                    let (c, e) = (c.min(f[0]), e.min(f[1]));
                    want.push((pr - 1e6, Key { doc: d.id, page: n, full: f, reg: [a, b, c - a, e - b], night: st.night }));
                }
            } else if cap >= 1.0 {
                t.detail = None;
            }
        }
        want.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut keys: Vec<Key> = want.into_iter().map(|w| w.1).collect();
        // Küçük resimler sayfalardan sonra gelir (app.rs doldurur).
        keys.append(&mut std::mem::take(&mut *THUMB_WANT.lock().unwrap()));
        worker.want(keys);
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_page(&self, p: &Painter, d: &Doc, st: &Settings, i: usize, full: Rect, r: Rect, clip: Rect) {
        let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        match d.pages[i].src {
            Source::Pdf(n) => {
                if let Some(t) = d.tex.get(&n) {
                    if let Some((_, tx)) = &t.base {
                        p.image(tx.id(), r, uv, Color32::WHITE);
                    }
                    if let Some((k, tx)) = &t.detail {
                        let s = vec2(r.width() / k.full[0] as f32, r.height() / k.full[1] as f32);
                        let o = r.min + vec2(k.reg[0] as f32, k.reg[1] as f32) * s;
                        p.image(tx.id(), Rect::from_min_size(o, vec2(k.reg[2] as f32, k.reg[3] as f32) * s), uv, Color32::WHITE);
                    }
                }
                if let Some((_, _)) = d.find.hits.first() {
                    let mut k = 0;
                    for (pg, parts) in &d.find.hits {
                        if *pg == n {
                            let on = k == d.find.at;
                            let c = if on { Color32::from_rgba_unmultiplied(255, 122, 40, 120) } else { Color32::from_rgba_unmultiplied(255, 210, 60, 80) };
                            for h in parts {
                                let q = Rect::from_min_max(
                                    r.min + vec2(h[0] * r.width(), h[1] * r.height()),
                                    r.min + vec2(h[2] * r.width(), h[3] * r.height()),
                                );
                                p.rect_filled(q.expand(2.0), 3.0, c);
                            }
                        }
                        k += 1;
                    }
                }
                if d.margin > 0.0 {
                    let c = if st.night { Color32::from_gray(70) } else { Color32::from_gray(222) };
                    p.vline(r.max.x, r.y_range(), Stroke::new(1.0, c));
                }
            }
            Source::Blank(k) => {
                let c = if st.night { Color32::from_rgb(52, 58, 68) } else { Color32::from_rgb(205, 214, 226) };
                let z = d.zoom;
                for q in paper_rects(k, full.width() / z, d.pages[i].h) {
                    let mut q = Rect::from_min_max(full.min + vec2(q[0], q[1]) * z, full.min + vec2(q[2], q[3]) * z);
                    if !q.intersects(clip) {
                        continue;
                    }
                    if q.width() < 1.0 {
                        q = Rect::from_center_size(q.center(), vec2(1.0, q.height()));
                    }
                    if q.height() < 1.0 {
                        q = Rect::from_center_size(q.center(), vec2(q.width(), 1.0));
                    }
                    p.rect_filled(q, 0.0, c);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_ink(&mut self, p: &Painter, d: &mut Doc, st: &Settings, i: usize, r: Rect, clip: Rect, ppp: f32, settle: bool) {
        let z = d.zoom;
        d.paint_pics(&p.with_clip_rect(r.intersect(clip)), i, r.min, z);
        let c = d.ink.entry(d.pages[i].id).or_default();
        c.update(&d.pages[i], z, ppp, st.night, settle);
        let k = c.factor(z);
        let hl: Vec<_> = c.hl.clone();
        let mesh = c.gpu_mesh();
        let area = p.with_clip_rect(r.intersect(clip));
        for (col, tris) in hl {
            self.highlight(&area, clip, r.min, k, col, tris, st.night);
        }
        // Çizilmekte olan çizgi
        let live = match &self.act {
            Act::Ink { page, kind, pts, raw_tip, shape, .. } if *page == i => Some(match shape {
                Some(s) => Self::live_shape(st, *kind, s),
                None => {
                    let mut v = pts.clone();
                    v.push(*raw_tip); // uç her zaman kalemin altında: süzgeç gecikmesi görünmez
                    Ink::new(*kind, if *kind == Kind::Pen { st.pen_color } else { st.hl_color }, true, v)
                }
            }),
            Act::Shape { page, a, b, lock } if *page == i => {
                Some(Ink::new(Kind::Pen, st.pen_color, st.shape == Shp::Ellipse, ink::shape_pts(st.shape, *a, *b, st.pen_w, *lock)))
            }
            _ => None,
        };
        if let Some(l) = live.as_ref().filter(|l| l.kind == Kind::Highlighter) {
            let mut t = vec![];
            ink::highlighter_tris(&mut t, l, z, ppp);
            self.highlight(&area, clip, r.min, 1.0, l.color, Arc::new(t), st.night);
        }
        if let Some(m) = mesh {
            let (gl_state, o, size) = (self.gl.clone(), r.min - clip.min, clip.size());
            area.add(PaintCallback {
                rect: clip,
                callback: Arc::new(egui_glow::CallbackFn::new(move |_, painter| {
                    let gl = painter.gl();
                    let mut g = gl_state.lock().unwrap();
                    if g.is_none() {
                        *g = Gpu::new(gl);
                    }
                    if let Some(h) = g.as_ref() {
                        h.mesh(gl, &m.0, &mut m.1.lock().unwrap(), [o.x, o.y, k], [size.x, size.y]);
                    }
                })),
            });
        }
        if let Some(l) = live.filter(|l| l.kind == Kind::Pen) {
            let mut m = Mesh::default();
            ink::pen_mesh(&mut m, &l, z, ppp, ink_color(l.color, st.night));
            m.translate(r.min.to_vec2());
            area.add(egui::Shape::mesh(m));
        }
        if let Act::Lasso { page, poly } = &self.act {
            if *page == i && poly.len() > 1 {
                let mut v: Vec<Pos2> = poly.iter().map(|q| r.min + vec2(q.0, q.1) * z).collect();
                v.push(v[0]);
                p.extend(egui::Shape::dashed_line(&v, Stroke::new(1.8, theme::pal(false).accent), 7.0, 5.0));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn highlight(&self, p: &Painter, view: Rect, origin: Pos2, k: f32, c: [u8; 3], tris: Arc<Vec<[f32; 2]>>, night: bool) {
        if tris.is_empty() {
            return;
        }
        let gl_state = self.gl.clone();
        let o = origin - view.min;
        let size = view.size();
        let f = |v: u8| v as f32 / 255.0 * if night { 0.5 } else { 1.0 };
        let col = [f(c[0]), f(c[1]), f(c[2])];
        p.add(PaintCallback {
            rect: view,
            callback: Arc::new(egui_glow::CallbackFn::new(move |_, painter| {
                let gl = painter.gl();
                let mut g = gl_state.lock().unwrap();
                if g.is_none() {
                    *g = Gpu::new(gl);
                }
                if let Some(h) = g.as_ref() {
                    h.highlighter(gl, &tris, [o.x, o.y, k], [size.x, size.y], col, night);
                }
            })),
        });
    }

    fn paint_selection(&self, p: &Painter, d: &Doc, safe: Rect, pal: &Pal) {
        let Some((i, b)) = d.sel_bbox() else { return };
        let o = d.layout[i].min.to_vec2();
        let r = Rect::from_min_max(d.to_screen(safe, b.min + o), d.to_screen(safe, b.max + o)).expand(5.0);
        p.rect_filled(r, 4.0, pal.accent.gamma_multiply(0.10));
        theme::dashed_rect(p, r, pal.accent);
        p.circle(r.max, 7.0, Color32::WHITE, Stroke::new(2.0, pal.accent));
    }

    pub fn selection_rect(&self, d: &Doc) -> Option<Rect> {
        if self.busy() {
            return None;
        }
        let (i, b) = d.sel_bbox()?;
        let o = d.layout[i].min.to_vec2();
        Some(Rect::from_min_max(d.to_screen(self.safe, b.min + o), d.to_screen(self.safe, b.max + o)))
    }

    fn paint_cursor(&mut self, ctx: &Context, p: &Painter, d: &Doc, st: &Settings, pal: &Pal, mouse: Option<Pos2>) {
        let pos = self.pen_at().or(mouse);
        let Some(pos) = pos else { return };
        let shown = self.paint_keys(ctx, d, st, pal, pos);
        if shown && self.mode(st).is_some() {
            self.hud = None;
        }
        if let Some((s, t)) = self.hud.as_ref().filter(|_| !shown) {
            let a = 1.0 - ((t.elapsed().as_secs_f32() - 0.8) / 0.4).clamp(0.0, 1.0);
            if a > 0.0 {
                let g = p.layout_no_wrap(s.clone(), theme::medium(13.5), pal.text.gamma_multiply(a));
                let r = Rect::from_min_size(pos + vec2(18.0, -44.0), g.size() + vec2(24.0, 14.0));
                theme::plate(p, r, r.height() / 2.0, pal, a);
                p.galley(r.min + vec2(12.0, 7.0), g, pal.text);
                ctx.request_repaint();
            } else {
                self.hud = None;
            }
        }
        if !self.over_canvas && !self.busy() || self.radial.is_some() {
            return;
        }
        let tool = self.shown_tool(st);
        let sel_hot = tool == Tool::Lasso && self.selection_rect(d).is_some_and(|r| r.expand(8.0).contains(pos));
        let mut icon = CursorIcon::None;
        let dot = |c: [u8; 3], w: f32, sq: bool| {
            let r = (w * d.zoom * 0.5).max(1.6);
            let c = ink_color(c, st.night);
            if sq {
                p.circle(pos, r, c.gamma_multiply(0.45), Stroke::new(1.0, pal.dim));
            } else {
                p.circle(pos, r, c, Stroke::new(1.0, Color32::from_white_alpha(150)));
                if r < 4.0 {
                    // İnce uçta imleci kaybetmemek için küçük bir halka.
                    p.circle_stroke(pos, 7.0, Stroke::new(1.0, pal.dim.gamma_multiply(0.6)));
                }
            }
        };
        match tool {
            Tool::Pen => {
                if !matches!(self.act, Act::Ink { .. }) {
                    dot(st.pen_color, st.pen_w, false);
                }
            }
            Tool::Highlighter => dot(st.hl_color, st.hl_w, true),
            Tool::Eraser => {
                p.circle(pos, st.eraser_w * 0.5, Color32::from_white_alpha(70), Stroke::new(1.6, pal.accent));
            }
            Tool::Shape | Tool::Lasso if !sel_hot => {
                let s = Stroke::new(1.5, if tool == Tool::Lasso { pal.accent } else { ink_color(st.pen_color, st.night) });
                p.line_segment([pos - vec2(8.0, 0.0), pos + vec2(8.0, 0.0)], s);
                p.line_segment([pos - vec2(0.0, 8.0), pos + vec2(0.0, 8.0)], s);
            }
            Tool::Hand => icon = if self.busy() { CursorIcon::Grabbing } else { CursorIcon::Grab },
            _ => icon = CursorIcon::Move,
        }
        ctx.set_cursor_icon(icon);
    }

    /// Kalemin yanındaki gösterge. Tuşa basılırken seçilebilecek modlar sırayla dizilir; basılı
    /// tuttukça halka dolar ve hızlı menü açılır. İki tuşlu modda hangi tuşun ne yaptığını gösterir.
    fn paint_keys(&self, ctx: &Context, d: &Doc, st: &Settings, pal: &Pal, pos: Pos2) -> bool {
        let q = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("tuslar")));
        let area = self.safe.expand2(vec2(60.0, 40.0));
        let place = |size: Vec2, at: Pos2| {
            let r = Rect::from_min_size(at, size);
            let lo = area.min.to_vec2() - r.min.to_vec2();
            let hi = area.max.to_vec2() - r.max.to_vec2();
            r.translate(vec2(lo.x.max(0.0) + hi.x.min(0.0), lo.y.max(0.0) + hi.y.min(0.0)))
        };
        if self.radial.is_some() {
            return false;
        }
        let mode = self.mode(st);
        let nav = mode == Some(PenAct::Zoom);
        // Basılı duran tuşun ne yapacağı ve dolan çubuğu
        let held = self.press.map(|p| (p, p.at.elapsed().as_secs_f32()));
        let bar = match held {
            Some((p, _)) if p.mode == Some(PenAct::Zoom) => None,
            Some((_, t)) => (t > 0.08).then(|| ("Basılı tut, hızlı menü açılıyor", (t - 0.08) / (HOLD - 0.08))),
            None => None,
        };
        // Yazarken kart yalnızca tuşa basınca, boş basıştan sonra ve araç değişince görünür.
        let life = 2.4;
        let age = if bar.is_some() || held.is_some_and(|h| h.0.mode.is_some()) || self.pair.is_some() {
            0.0
        } else if self.busy() {
            life
        } else if let Some(t) = self.hint.map(|t| t.elapsed().as_secs_f32()).filter(|t| *t > 0.4) {
            t
        } else if nav {
            self.since_switch() - 1.2
        } else if self.pen_at().is_some() && self.hud.as_ref().is_some_and(|h| h.0 == crate::app::tool_name(st.tool)) {
            self.hud.as_ref().map_or(life, |h| h.1.elapsed().as_secs_f32())
        } else {
            life
        };
        if age >= life {
            return false;
        }
        ctx.request_repaint();
        let a = 1.0 - ((age - life + 0.3) / 0.3).clamp(0.0, 1.0);

        let (col, w) = match st.tool {
            Tool::Highlighter => (st.hl_color, st.hl_w),
            Tool::Eraser => (st.pen_color, st.eraser_w),
            _ => (st.pen_color, st.pen_w),
        };
        let zoom = format!("%{:.0}", d.tzoom * 100.0);
        let title = match (mode, held) {
            (Some(PenAct::Zoom), Some((p, _))) if p.began => format!("{}  {zoom}", ["Yakınlaşıyor", "Uzaklaşıyor"][p.btn]),
            (Some(PenAct::Zoom), _) => format!("Gezinme  {zoom}"),
            (Some(PenAct::Pages), _) => format!("Sayfa {} / {}", d.cur + 1, d.pages.len()),
            (Some(PenAct::Widths), _) => format!("Kalınlık {w:.1}"),
            (Some(m), _) => m.name().to_string(),
            _ => crate::app::tool_name(st.tool).to_string(),
        };
        let g = q.layout_no_wrap(title, theme::bold(16.0), pal.text);
        let label = bar.map(|b| (q.layout_no_wrap(b.0.into(), theme::medium(12.5), pal.accent), b.1.clamp(0.0, 1.0)));
        let rows: Vec<_> = tutorial::key_rows(st, mode).into_iter().map(|(k, t)| (k, q.layout_no_wrap(t, theme::medium(12.5), pal.text))).collect();
        let wide = rows.iter().map(|r| r.1.size().x + 72.0).fold(g.size().x + 60.0, f32::max).max(label.as_ref().map_or(0.0, |l| l.0.size().x + 30.0)).max(200.0);
        let tall = 48.0 + rows.len() as f32 * 23.0 + if label.is_some() { 34.0 } else { 0.0 };
        let r = place(vec2(wide, tall), pos + vec2(22.0, 24.0));
        theme::plate(&q, r, 18.0, pal, a);
        let c = r.min + vec2(24.0, 23.0);
        match mode {
            Some(PenAct::Colors) => {
                q.circle(c, 9.0, Color32::from_rgb(col[0], col[1], col[2]), theme::hairline(pal));
            }
            Some(PenAct::Widths) => {
                q.circle_filled(c, (w * if st.tool == Tool::Pen { d.zoom } else { 0.4 } / 2.0).clamp(1.5, 12.0), Color32::from_rgb(col[0], col[1], col[2]));
            }
            m => ic::draw(&q, c, 21.0, m.map_or(tutorial::tool_icon(st.tool), tutorial::act_icon), pal.accent.gamma_multiply(a), 1.0),
        }
        q.galley_with_override_text_color(pos2(r.min.x + 42.0, c.y - g.size().y / 2.0), g, pal.text.gamma_multiply(a));
        let mut y = r.min.y + 42.0;
        if let Some((l, f)) = label {
            q.galley(pos2(r.min.x + 15.0, y - 1.0), l, pal.accent);
            let track = Rect::from_min_size(pos2(r.min.x + 15.0, y + 18.0), vec2(wide - 30.0, 6.0));
            q.rect_filled(track, 3.0, pal.line);
            q.rect_filled(Rect::from_min_size(track.min, vec2((track.width() * f).max(6.0), 6.0)), 3.0, pal.accent);
            y += 34.0;
        }
        for (i, (keys, t)) in rows.into_iter().enumerate() {
            let mid = y + 10.0;
            // Şu an çalışan satır vurgulanır; gezinmede basılı tuşun yakınlaştırma satırı.
            let on = held.is_some_and(|(p, _)| match (p.mode, bar.is_some()) {
                (Some(PenAct::Zoom), _) => i == p.btn,
                (_, true) => keys.len() == 2,
                _ => keys == [p.btn],
            });
            for (n, k) in keys.iter().enumerate() {
                theme::keycap(&q, pos2(r.min.x + 24.0 + n as f32 * 21.0, mid), ["1", "2"][*k], pal, if on { 1.0 } else { 0.0 });
            }
            let c = if on { pal.accent } else { pal.dim };
            let x = r.min.x + if keys.is_empty() { 15.0 } else { 19.0 + keys.len() as f32 * 21.0 };
            q.galley_with_override_text_color(pos2(x, mid - t.size().y / 2.0), t, c.gamma_multiply(a));
            y += 23.0;
        }
        true
    }

    fn paint_radial(&mut self, ctx: &Context, st: &Settings, pal: &Pal) {
        let ptr = self.pen_at().or(ctx.input(|i| i.pointer.latest_pos()));
        let Some(r) = &mut self.radial else { return };
        if ctx.input(|i| i.key_pressed(Key_::Escape)) {
            self.radial = None;
            return;
        }
        let at = r.at;
        let ptr = ptr.unwrap_or(at);
        let cur = RADIAL.iter().position(|x| x.0 == Do::Tool(st.tool));
        // Üstüne gelinen aracın seçenekleri açılır; dış halkaya geçince açık kalır.
        let (hot, opt) = Self::aim(r, ptr, st);
        if hot.is_some() && opt.is_none() {
            r.open = hot;
        } else if r.open.is_none() {
            r.open = cur;
        }
        let open = r.open;
        let k = (r.since.elapsed().as_secs_f32() / 0.14).min(1.0);
        if k < 1.0 {
            ctx.request_repaint();
        }
        let e = 1.0 - (1.0 - k).powi(3);
        let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("radyal")));
        theme::plate(&p, Rect::from_center_size(at, Vec2::splat(2.0 * DISC * e)), DISC * e, pal, e);
        let mut name = hot.map(|k| RADIAL[k].2);
        for (i, (_, icon, _)) in RADIAL.iter().enumerate() {
            let c = at + Vec2::angled(Self::item_angle(i)) * 82.0 * e;
            let t = ctx.animate_bool_with_time(Id::new(("radyal", i)), hot == Some(i), 0.1);
            let cur = cur == Some(i);
            if cur {
                p.circle_filled(c, 26.0 * e, theme::soft(pal));
            }
            if t > 0.0 {
                p.circle_filled(c, (20.0 + 6.0 * t) * e, pal.accent.gamma_multiply(t));
            }
            let fg = theme::mix(if cur { pal.accent } else { pal.text }, pal.on_accent, t);
            ic::draw(&p, c, (25.0 * e).round().max(2.0), icon, fg, if cur { 1.0 } else { t });
        }
        if let Some(k) = open {
            let v = Self::options(k, st);
            let n = v.len();
            for (i, o) in v.iter().enumerate() {
                let q = at + (Self::option_pos(at, k, i, n) - at) * (0.85 + 0.15 * e);
                let on = opt == Some(i);
                let g = ctx.animate_bool_with_time(Id::new(("radyal-sec", i)), on, 0.1);
                let rad = (17.0 + 3.0 * g) * e;
                theme::plate(&p, Rect::from_center_size(q, Vec2::splat(rad * 2.0 + 4.0)), rad + 2.0, pal, e);
                match o {
                    Opt::Ink(c, sel) => {
                        p.circle_filled(q, rad - 4.0, Color32::from_rgb(c[0], c[1], c[2]));
                        if *sel || on {
                            p.circle_stroke(q, rad - 0.5, Stroke::new(2.0, pal.accent));
                        }
                    }
                    Opt::Shape(_, icon, s, sel) => {
                        if on {
                            p.circle_filled(q, rad, pal.accent);
                            name = Some(s);
                        }
                        let c = if on { pal.on_accent } else if *sel { pal.accent } else { pal.text };
                        ic::draw(&p, q, 20.0, icon, c, 0.0);
                    }
                }
            }
        }
        if let Some(s) = name {
            p.text(at, Align2::CENTER_CENTER, s, theme::medium(13.0), pal.text.gamma_multiply(e));
        } else {
            ic::draw(&p, at, 16.0, ic::X, pal.dim, 0.0);
        }
        ctx.set_cursor_icon(CursorIcon::Default);
    }
}

use eframe::egui::Key as Key_;

/// Küçük resim istekleri; kenar çubuğu doldurur, tuval ana isteklerin arkasına ekler.
pub static THUMB_WANT: Mutex<Vec<Key>> = Mutex::new(vec![]);

pub fn thumb_key(doc: u64, p: &Page, n: u32, w: f32, night: bool) -> Key {
    let full = [w.round() as u32, (w * p.h / p.w).round().clamp(1.0, 2000.0) as u32];
    Key { doc, page: n, full, reg: [0, 0, full[0], full[1]], night }
}
