//! Tuş testi: tabletin ham raporunu olduğu gibi gösteren ayrı pencere (`Rablet.exe --tus-testi`).
//! Rablet'in tuş mantığından geçmez; tabletin gerçekten ne bildirdiğini gösterir ve dosyaya yazar.
use crate::theme::{self, bold, medium, Pal};
use eframe::egui::*;
use std::collections::VecDeque;
use std::io::Write;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Instant;
use windows_sys::Win32::UI::Input::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Zaman çizgisinde görünen süre (sn)
const SPAN: f32 = 8.0;

/// (an, rapor baytları)
type Report = (Instant, Vec<u8>);

/// Pencere öndeyken de arkadayken de tabletin raporlarını dinler.
fn listen(tx: Sender<Report>, ctx: Context) {
    unsafe {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let h = CreateWindowExW(0, class.as_ptr(), std::ptr::null(), 0, 0, 0, 0, 0, HWND_MESSAGE, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
        for (page, usage) in crate::pen::CHANNELS {
            let r = RAWINPUTDEVICE { usUsagePage: page, usUsage: usage, dwFlags: RIDEV_INPUTSINK, hwndTarget: h };
            RegisterRawInputDevices(&r, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32);
        }
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
            if m.message == WM_INPUT {
                let mut b = [0u64; 64];
                let mut n = std::mem::size_of_val(&b) as u32;
                let got = GetRawInputData(m.lParam as _, RID_INPUT, b.as_mut_ptr() as _, &mut n, std::mem::size_of::<RAWINPUTHEADER>() as u32);
                let r = &*(b.as_ptr() as *const RAWINPUT);
                if got != u32::MAX && got > 0 && r.header.dwType == RIM_TYPEHID {
                    let (size, count) = (r.data.hid.dwSizeHid as usize, r.data.hid.dwCount as usize);
                    let p = r.data.hid.bRawData.as_ptr();
                    let room = std::mem::size_of_val(&b) - (p as usize - b.as_ptr() as usize);
                    if size >= 2 && size * count <= room {
                        for k in 0..count {
                            let d = std::slice::from_raw_parts(p.add(k * size), size);
                            if tx.send((Instant::now(), d.to_vec())).is_err() {
                                return;
                            }
                        }
                        ctx.request_repaint();
                    }
                }
            }
            DispatchMessageW(&m);
        }
    }
}

/// Bir satırın zaman çizgisi: kapanmış aralıklar ve sürüyorsa başlangıcı
#[derive(Default)]
struct Lane {
    spans: VecDeque<(Instant, Instant)>,
    on: Option<Instant>,
    count: u32,
    longest: f32,
}

impl Lane {
    fn set(&mut self, on: bool, at: Instant) {
        match (self.on, on) {
            (None, true) => {
                self.on = Some(at);
                self.count += 1;
            }
            (Some(t), false) => {
                self.on = None;
                self.longest = self.longest.max((at - t).as_secs_f32());
                self.spans.push_back((t, at));
                if self.spans.len() > 400 {
                    self.spans.pop_front();
                }
            }
            _ => {}
        }
    }
    fn now(&self) -> f32 {
        self.on.map_or(0.0, |t| t.elapsed().as_secs_f32())
    }
}

pub struct KeyTest {
    rx: Receiver<Report>,
    /// 1. tuş, 2. tuş, uç, kalem yok
    lanes: [Lane; 4],
    last: Option<Report>,
    log: Option<std::io::BufWriter<std::fs::File>>,
    start: Instant,
    pal: Pal,
    #[cfg(feature = "dev")]
    fake: Option<Sender<Report>>,
}

impl KeyTest {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        let ctx = cc.egui_ctx.clone();
        theme::fonts(&ctx);
        let pal = theme::pal(true);
        theme::apply(&ctx, &pal);
        let (tx, rx) = channel();
        #[cfg(feature = "dev")]
        let fake = std::env::var_os("RABLET_HIDDEN").map(|_| tx.clone());
        std::thread::spawn(move || listen(tx, ctx));
        let log = std::env::var_os("LOCALAPPDATA").and_then(|d| std::fs::File::create(std::path::Path::new(&d).join("rablet-tus-testi.txt")).ok()).map(std::io::BufWriter::new);
        Self {
            rx,
            lanes: Default::default(),
            last: None,
            log,
            start: Instant::now(),
            pal,
            #[cfg(feature = "dev")]
            fake,
        }
    }

    fn feed(&mut self, r: Report) {
        let (at, d) = (r.0, &r.1);
        if let Some(f) = &mut self.log {
            let hex: String = d.iter().map(|b| format!("{b:02x} ")).collect();
            let _ = writeln!(f, "{} {hex}", (at - self.start).as_millis());
        }
        if matches!(d[0], 2 | 7) {
            let f = d[1];
            let near = f & 0xE0 == 0xA0;
            for (l, on) in self.lanes.iter_mut().zip([near && f & 2 != 0, near && f & 4 != 0, near && f & 1 != 0, !near]) {
                l.set(on, at);
            }
        }
        self.last = Some(r);
    }
}

impl eframe::App for KeyTest {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        while let Ok(r) = self.rx.try_recv() {
            self.feed(r);
        }
        if let Some(f) = &mut self.log {
            let ms = self.start.elapsed().as_millis();
            for e in ctx.input(|i| i.events.clone()) {
                match e {
                    Event::Touch { phase, force, .. } => {
                        let _ = writeln!(f, "{ms} windows {phase:?} {force:?}");
                    }
                    // Ham konumla karşılaştırıp tabletin ekrana nasıl eşlendiğini ölçmek için
                    Event::PointerMoved(c) => {
                        let k = ctx.pixels_per_point();
                        let _ = writeln!(f, "{ms} konum {:.1} {:.1}", c.x * k, c.y * k);
                    }
                    _ => {}
                }
            }
            let _ = f.flush();
        }
        #[cfg(feature = "dev")]
        self.fake_input(ctx);
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
        let p = self.pal;
        // Tablet sustuysa son durum artık geçerli değildir.
        let silent = self.last.as_ref().is_none_or(|r| r.0.elapsed().as_millis() > 300);
        CentralPanel::default().frame(Frame::new().fill(p.group).inner_margin(24)).show(ctx, |ui| {
            ui.label(RichText::new("Kalem tuşu testi").font(theme::title(24.0)));
            ui.label(RichText::new("Kalemi tabletin hemen üstünde tut. 2. tuşu 3 saniye basılı tut, bırak. Sonra ucu tablete değdirip aynısını yap.").size(14.0).color(p.dim));
            ui.add_space(12.0);
            let w = (ui.available_width() - 12.0) / 2.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                for b in 0..2 {
                    let (r, _) = ui.allocate_exact_size(vec2(w, 150.0), Sense::hover());
                    let l = &self.lanes[b];
                    let on = l.on.is_some() && !silent;
                    let (fill, text, dim) = if on { (p.accent, p.on_accent, p.on_accent) } else { (p.panel, p.text, p.dim) };
                    let q = ui.painter();
                    q.rect_filled(r, 24.0, fill);
                    q.text(r.min + vec2(22.0, 32.0), Align2::LEFT_CENTER, format!("{}. tuş", b + 1), bold(20.0), text);
                    let state = if on { format!("BASILI  {:.1} sn", l.now()) } else { "Basılı değil".into() };
                    q.text(r.min + vec2(22.0, 76.0), Align2::LEFT_CENTER, state, bold(26.0), text);
                    q.text(r.min + vec2(22.0, 120.0), Align2::LEFT_CENTER, format!("{} basış  ·  en uzunu {:.2} sn", l.count, l.longest.max(if on { l.now() } else { 0.0 })), medium(14.0), dim);
                }
            });
            ui.add_space(14.0);
            let (msg, col) = match () {
                _ if self.last.is_none() => ("Tabletten henüz sinyal gelmedi. Kalemi tablete yaklaştır.", p.dim),
                _ if silent => ("Tablet şu an sinyal yollamıyor (kalem uzakta).", p.dim),
                _ if self.lanes[3].on.is_some() => ("Tablet kalemi görmüyor. Tuş basılıyken bu yazıyorsa sinyal burada kesiliyor.", p.bad),
                _ if self.lanes[2].on.is_some() => ("Kalem tablete değiyor.", p.good),
                _ => ("Kalem yakında, tablet görüyor.", p.good),
            };
            ui.label(RichText::new(msg).font(medium(15.0)).color(col));
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 172.0), Sense::hover());
            let q = ui.painter();
            q.rect_filled(r, 20.0, p.panel);
            let x0 = r.min.x + 108.0;
            let wide = r.max.x - 18.0 - x0;
            let now = Instant::now();
            let x = |t: Instant| x0 + wide * (1.0 - (now - t).as_secs_f32() / SPAN).clamp(0.0, 1.0);
            for (i, (name, col)) in [("1. tuş", p.accent), ("2. tuş", p.accent), ("Uç değiyor", p.good), ("Kalem yok", p.bad)].into_iter().enumerate() {
                let y = r.min.y + 28.0 + i as f32 * 38.0;
                q.text(pos2(r.min.x + 18.0, y), Align2::LEFT_CENTER, name, medium(13.0), p.dim);
                q.rect_filled(Rect::from_min_max(pos2(x0, y - 11.0), pos2(x0 + wide, y + 11.0)), 6.0, p.raised);
                let l = &self.lanes[i];
                for (a, b) in l.spans.iter().copied().chain(l.on.map(|t| (t, now))) {
                    if (now - b).as_secs_f32() < SPAN {
                        q.rect_filled(Rect::from_min_max(pos2(x(a), y - 11.0), pos2(x(b).max(x(a) + 2.0), y + 11.0)), 4.0, col);
                    }
                }
            }
            ui.add_space(10.0);
            let raw = self.last.as_ref().map_or("-".into(), |r| r.1.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" "));
            ui.label(RichText::new(format!("Son 8 saniye · ham sinyal: {raw}")).size(12.5).color(p.dim));
        });
    }
}

#[cfg(feature = "dev")]
impl KeyTest {
    /// Ekran görüntüsü için sahte sinyal: 1. tuş uzun, 2. tuş kesik.
    fn fake_input(&mut self, ctx: &Context) {
        let Some(tx) = self.fake.clone() else { return };
        let t = self.start.elapsed().as_secs_f32();
        let f = match t {
            t if t < 1.0 => 0xa0u8,
            t if t < 2.4 => 0xa2,
            t if t < 3.0 => 0xa1,
            t if t < 3.1 => 0xa4,
            t if t < 4.0 => 0xc0,
            _ => 0xa4,
        };
        let _ = tx.send((Instant::now(), vec![2, f, 0, 0, 0, 0, 0, 0]));
        if t > 5.0 {
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
        }
        if let Some(img) = ctx.input(|i| i.events.iter().find_map(|e| if let Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None })) {
            let out: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
            let _ = std::fs::write(std::env::var("RABLET_SHOT").unwrap_or_default(), [&(img.size[0] as u32).to_le_bytes()[..], &(img.size[1] as u32).to_le_bytes()[..], &out[..]].concat());
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}
