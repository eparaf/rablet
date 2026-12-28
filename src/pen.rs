//! Grafik tablet girişi. Birincil yol Windows Ink (WM_POINTER): pencere mesajları winit'ten önce
//! yakalanır, ara örnekler (history) ve alt piksel konum kaybolmaz. Sürücüde Windows Ink kapalıysa
//! aynı sürücünün Wintab arayüzüne geçilir.
//!
//! Yan tuşlar XP-Pen tabletin ham HID raporundan okunur: sürücüde tuşlara ne atanmış olursa olsun
//! ikisi de ayrı ayrı görülür. Ham rapor gelmiyorsa Windows Ink bayrağına düşülür.
use eframe::egui;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
use windows_sys::Win32::UI::Controls::SetWindowFeedbackSetting;
use windows_sys::Win32::UI::Input::Pointer::{GetPointerPenInfoHistory, GetPointerType, POINTER_PEN_INFO};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, GetRawInputDeviceInfoW, RegisterRawInputDevices, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RIDI_DEVICEINFO, RID_DEVICE_INFO, RID_INPUT,
    RIM_TYPEHID,
};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Ink,
    Wintab,
}

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    /// İstemci alanında fiziksel piksel (kesirli)
    pub x: f32,
    pub y: f32,
    /// 0..1
    pub pressure: f32,
    pub contact: bool,
    pub eraser: bool,
    pub barrel: bool,
    /// Ham rapor canlı: tuşlar ayrıca `Pen::drain` ile gelir, bayraklara bakılmaz
    pub raw: bool,
    /// Kalem algılama alanından çıktı
    pub gone: bool,
    /// Saniye
    pub t: f64,
    pub src: Source,
}

/// Tabletin ham raporundan son durum
#[derive(Default)]
struct Raw {
    at: Option<Instant>,
    /// Sinyalin geldiği kanal (rapor numarası)
    id: u8,
    tip: bool,
    down: [bool; 2],
    edge: Option<Instant>,
}

impl Raw {
    fn live(&self) -> bool {
        self.at.is_some_and(|t| t.elapsed().as_millis() < 300)
    }
    /// Durum baytı: 0xA0 kalem yakın, bit0 uç, bit1 ve bit2 yan tuşlar; 0xC0 kalem uzaklaştı.
    /// Tablet her tuş bırakılışında önce 0xC0 yollar, kalem yüksekteyse ardından 0xA0 hiç gelmez.
    /// Bu yüzden 0xC0 bırakma sayılır; yoksa art arda basışlar tek uzun basışa dönüşür.
    /// Bir tuştan öbürüne arada 0xC0 olmadan geçiş, parmağın kaymasıdır: ilk basılan tuş geçerli kalır.
    fn report(&mut self, f: u8, out: &mut Vec<(usize, bool)>) {
        self.at = Some(Instant::now());
        let near = f & 0xE0 == 0xA0;
        self.tip = near && f & 1 != 0;
        let bits = if near { (f >> 1) & 3 } else { 0 };
        let edge = match (self.down.iter().position(|d| *d), bits) {
            (Some(b), 0) => (b, false),
            (None, 1..) => (if bits & 1 != 0 { 0 } else { 1 }, true),
            _ => return,
        };
        self.down[edge.0] = edge.1;
        self.edge = Some(Instant::now());
        out.push(edge);
    }
    /// Sürücünün yan tuş için ürettiği tıklama: uç değmiyor, tuş az önce oynadı.
    fn fake_click(&self) -> bool {
        self.live() && !self.tip && (self.down != [false; 2] || self.edge.is_some_and(|t| t.elapsed().as_millis() < 300))
    }
    fn fix(&self, s: &mut Sample) {
        if self.live() {
            s.raw = true;
            s.contact &= self.tip;
            s.barrel = false;
            // Standart kanalda 2. tuş Windows'a "silgi ucu" diye de bildirilir.
            if self.down[1] || self.edge.is_some_and(|t| t.elapsed().as_millis() < 300) {
                s.eraser = false;
            }
        }
    }
    /// Tablet sinyali sürücünün durumuna göre iki kanaldan birinden yollar: XP-Pen'e özel (2) ya da standart
    /// kalem (7). Durum baytı ikisinde aynıdır. İkisi birden gelirse yalnız canlı olan dinlenir.
    fn accept(&mut self, id: u8) -> bool {
        if !matches!(id, 2 | 7) || id != self.id && self.live() {
            return false;
        }
        self.id = id;
        true
    }
}

#[derive(Default)]
struct Queue {
    samples: Vec<Sample>,
    /// (tuş 0/1, basıldı)
    buttons: Vec<(usize, bool)>,
    raw: Raw,
    /// Aygıt tanıtıcısı -> XP-Pen mi
    ours: HashMap<usize, bool>,
    last_ink: Option<Instant>,
    wintab: Option<Wintab>,
}

struct Shared {
    q: Mutex<Queue>,
    ctx: egui::Context,
    start: Instant,
    freq: f64,
}

#[derive(Clone)]
pub struct Pen {
    s: Arc<Shared>,
    hwnd: isize,
}

const WM_POINTERUPDATE: u32 = 0x0245;
const WM_POINTERDOWN: u32 = 0x0246;
const WM_POINTERUP: u32 = 0x0247;
const WM_POINTERLEAVE: u32 = 0x024A;
const WM_POINTERCAPTURECHANGED: u32 = 0x024C;
const WM_TABLET_QUERYSYSTEMGESTURESTATUS: u32 = 0x02CC;
const WM_INPUT: u32 = 0x00FF;
const PT_PEN: i32 = 3;
const XPPEN: u32 = 0x28BD;
/// Tabletin sinyal yolladığı HID sayfaları: XP-Pen'e özel ve standart kalem
pub const CHANNELS: [(u16, u16); 2] = [(0xFF0A, 1), (0x0D, 2)];

impl Pen {
    pub fn attach(hwnd: isize, ctx: egui::Context) -> Self {
        let mut f = 0i64;
        unsafe { perf::QueryPerformanceFrequency(&mut f) };
        let s = Arc::new(Shared { q: Default::default(), ctx, start: Instant::now(), freq: f.max(1) as f64 });
        unsafe {
            SetWindowSubclass(hwnd as HWND, Some(proc), 0x5AB1, Arc::into_raw(s.clone()) as usize);
            // Tek tek kaydet: biri desteklenmezse öbürü yine çalışsın.
            for (page, usage) in CHANNELS {
                let r = RAWINPUTDEVICE { usUsagePage: page, usUsage: usage, dwFlags: 0, hwndTarget: hwnd as HWND };
                RegisterRawInputDevices(&r, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32);
            }
            // Windows'un kalem halkaları, basılı tutma animasyonu vb. çizim gecikmesine yol açar.
            for fb in [2, 3, 4, 5, 6] {
                let off = 0i32;
                SetWindowFeedbackSetting(hwnd as HWND, fb, 0, 4, &off as *const i32 as *const c_void);
            }
        }
        Self { s, hwnd }
    }

    pub fn drain(&self) -> (Vec<Sample>, Vec<(usize, bool)>) {
        let mut q = self.s.q.lock().unwrap();
        // Tuş basılıyken tabletin sesi kesildiyse (kablo, uyku) bırakılmış say; yakınlaştırma takılı kalmasın.
        if q.raw.at.is_some_and(|t| t.elapsed().as_millis() > 500) && q.raw.down.contains(&true) {
            let q = &mut *q;
            q.raw.report(0xC0, &mut q.buttons);
        }
        (std::mem::take(&mut q.samples), std::mem::take(&mut q.buttons))
    }

    /// Geliştirme: gerçek tablet olmadan, imlece dokunmadan aynı yoldan veri ver.
    #[cfg(feature = "dev")]
    pub fn inject(&self, flags: Option<u8>, mut s: Sample) {
        let mut q = self.s.q.lock().unwrap();
        let q = &mut *q;
        if let Some(f) = flags {
            q.raw.report(f, &mut q.buttons);
        }
        s.t = self.s.start.elapsed().as_secs_f64();
        q.raw.fix(&mut s);
        q.samples.push(s);
    }

    pub fn hwnd(&self) -> isize {
        self.hwnd
    }

    /// Klavye odağı videodaysa geri alır; kalem tuşları ve kısayollar yine Rablet'e gelir.
    pub fn refocus(&self) {
        let h = self.hwnd as HWND;
        unsafe {
            if windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() == h && windows_sys::Win32::UI::Input::KeyboardAndMouse::GetFocus() != h {
                windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus(h);
            }
        }
    }

    pub fn wintab_open(&self) -> bool {
        self.s.q.lock().unwrap().wintab.is_some()
    }

    /// Wintab bağlamını açar ya da kapatır.
    pub fn set_wintab(&self, on: bool) -> Result<(), String> {
        let old = {
            let mut q = self.s.q.lock().unwrap();
            if on == q.wintab.is_some() {
                return Ok(());
            }
            q.wintab.take()
        };
        // Sürücü çağrıları sırasında pencere mesajı gelebilir; kilit tutulmadan yapılır.
        drop(old);
        if on {
            let w = Wintab::open(self.hwnd as HWND)?;
            self.s.q.lock().unwrap().wintab = Some(w);
        }
        Ok(())
    }
}

mod perf {
    #[link(name = "kernel32")]
    extern "system" {
        pub fn QueryPerformanceFrequency(f: *mut i64) -> i32;
    }
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, data: usize) -> LRESULT {
    let s = &*(data as *const Shared);
    match msg {
        WM_POINTERUPDATE | WM_POINTERDOWN | WM_POINTERUP | WM_POINTERLEAVE | WM_POINTERCAPTURECHANGED => {
            let id = (wp & 0xFFFF) as u32;
            let mut ty = 0i32;
            if GetPointerType(id, &mut ty) != 0 && ty == PT_PEN {
                ink(s, h, id, msg);
                if msg == WM_POINTERDOWN && s.q.lock().unwrap().raw.fake_click() {
                    return 0;
                }
            }
        }
        // Basılı tut, sağ tık halkası, hareket kısayolları (flick) kapalı.
        WM_TABLET_QUERYSYSTEMGESTURESTATUS => return 0x0001 | 0x0008 | 0x0010 | 0x0001_0000,
        // Sürücünün yan tuştan türettiği tıklamalar arayüze ulaşmasın (0x201.. sol, 0x204.. sağ).
        0x0201 | 0x0203 | 0x0204 | 0x0206 if s.q.lock().unwrap().raw.fake_click() => return 0,
        WM_INPUT => raw_input(s, lp),
        WT_PACKET => {
            let mut q = s.q.lock().unwrap();
            // Windows Ink çalışıyorsa aynı hareketi ikinci kez işleme.
            let ink_live = q.last_ink.is_some_and(|t| t.elapsed().as_millis() < 500);
            let t = s.start.elapsed().as_secs_f64();
            let got = q.wintab.as_ref().map(|w| w.read(h, t)).unwrap_or_default();
            if !ink_live && !got.is_empty() {
                let q = &mut *q;
                q.samples.extend(got.into_iter().map(|mut s| {
                    q.raw.fix(&mut s);
                    s
                }));
                s.ctx.request_repaint();
            }
            return 0;
        }
        _ => {}
    }
    DefSubclassProc(h, msg, wp, lp)
}

unsafe fn raw_input(s: &Shared, lp: LPARAM) {
    let mut b = [0u64; 64];
    let mut n = std::mem::size_of_val(&b) as u32;
    let got = GetRawInputData(lp as _, RID_INPUT, b.as_mut_ptr() as _, &mut n, std::mem::size_of::<RAWINPUTHEADER>() as u32);
    if got == u32::MAX || got == 0 {
        return;
    }
    let r = &*(b.as_ptr() as *const RAWINPUT);
    if r.header.dwType != RIM_TYPEHID || r.data.hid.dwSizeHid < 8 {
        return;
    }
    let mut q = s.q.lock().unwrap();
    let q = &mut *q;
    let ours = *q.ours.entry(r.header.hDevice as usize).or_insert_with(|| {
        let mut i: RID_DEVICE_INFO = std::mem::zeroed();
        let mut z = std::mem::size_of::<RID_DEVICE_INFO>() as u32;
        i.cbSize = z;
        GetRawInputDeviceInfoW(r.header.hDevice, RIDI_DEVICEINFO, &mut i as *mut _ as _, &mut z) != u32::MAX
            && i.dwType == RIM_TYPEHID
            && i.Anonymous.hid.dwVendorId == XPPEN
    });
    let p = r.data.hid.bRawData.as_ptr();
    let (size, count) = (r.data.hid.dwSizeHid as usize, r.data.hid.dwCount as usize);
    let end = std::mem::size_of_val(&b) - (p as usize - b.as_ptr() as usize);
    if !ours || size * count > end {
        return;
    }
    for k in 0..count {
        let d = std::slice::from_raw_parts(p.add(k * size), size);
        if q.raw.accept(d[0]) {
            q.raw.report(d[1], &mut q.buttons);
        }
    }
    if !q.buttons.is_empty() {
        s.ctx.request_repaint();
    }
}

unsafe fn ink(s: &Shared, h: HWND, id: u32, msg: u32) {
    let mut buf: [POINTER_PEN_INFO; 64] = std::mem::zeroed();
    let mut n = buf.len() as u32;
    if GetPointerPenInfoHistory(id, &mut n, buf.as_mut_ptr()) == 0 {
        n = 0;
    }
    let n = (n as usize).min(buf.len());
    let mut o = POINT { x: 0, y: 0 };
    ScreenToClient(h, &mut o); // ekran -> istemci kayması
    let mut out = Vec::with_capacity(n + 1);
    for i in buf[..n].iter().rev() {
        let p = &i.pointerInfo;
        let (mut dev, mut disp): (RECT, RECT) = std::mem::zeroed();
        let ok = windows_sys::Win32::UI::Input::Pointer::GetPointerDeviceRects(p.sourceDevice, &mut dev, &mut disp) != 0
            && dev.right > dev.left
            && dev.bottom > dev.top;
        let (x, y) = if ok {
            // Himetrik konum pikselden çok daha ince; ince yazıda basamaklanmayı önler.
            let r = p.ptHimetricLocationRaw;
            (
                disp.left as f64 + (r.x - dev.left) as f64 * (disp.right - disp.left) as f64 / (dev.right - dev.left) as f64,
                disp.top as f64 + (r.y - dev.top) as f64 * (disp.bottom - disp.top) as f64 / (dev.bottom - dev.top) as f64,
            )
        } else {
            (p.ptPixelLocationRaw.x as f64, p.ptPixelLocationRaw.y as f64)
        };
        // Himetrik eşleme bazı sanal aygıtlarda tutarsız olabilir; piksele uymuyorsa pikseli kullan.
        let (px, py) = (p.ptPixelLocationRaw.x as f64, p.ptPixelLocationRaw.y as f64);
        let (x, y) = if (x - px).abs() > 3.0 || (y - py).abs() > 3.0 { (px, py) } else { (x, y) };
        let t = if p.PerformanceCount > 0 { p.PerformanceCount as f64 / s.freq } else { s.start.elapsed().as_secs_f64() };
        out.push(Sample {
            x: x as f32 + o.x as f32,
            y: y as f32 + o.y as f32,
            pressure: if i.penMask & 1 != 0 { i.pressure as f32 / 1024.0 } else { 0.5 },
            contact: p.pointerFlags & 0x4 != 0,
            eraser: i.penFlags & (0x2 | 0x4) != 0,
            barrel: i.penFlags & 0x1 != 0,
            raw: false,
            gone: false,
            t,
            src: Source::Ink,
        });
    }
    let mut q = s.q.lock().unwrap();
    q.last_ink = Some(Instant::now());
    if matches!(msg, WM_POINTERLEAVE | WM_POINTERCAPTURECHANGED) {
        if let Some(mut l) = out.pop().or(q.samples.last().copied()) {
            l.contact = false;
            l.gone = true;
            out = vec![l];
        }
    }
    if out.is_empty() {
        return;
    }
    out.iter_mut().for_each(|x| q.raw.fix(x));
    q.samples.append(&mut out);
    drop(q);
    s.ctx.request_repaint();
}

// ---------------------------------------------------------------- Wintab

const WT_BASE: u32 = 0x7FF0;
const WT_PACKET: u32 = WT_BASE;

#[repr(C)]
#[derive(Clone, Copy)]
struct LogContext {
    name: [u8; 40],
    options: u32,
    status: u32,
    locks: u32,
    msg_base: u32,
    device: u32,
    pkt_rate: u32,
    pkt_data: u32,
    pkt_mode: u32,
    move_mask: u32,
    btn_dn: u32,
    btn_up: u32,
    in_org: [i32; 3],
    in_ext: [i32; 3],
    out_org: [i32; 3],
    out_ext: [i32; 3],
    sens: [i32; 3],
    sys_mode: i32,
    sys_org: [i32; 2],
    sys_ext: [i32; 2],
    sys_sens: [i32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Packet {
    status: u32,
    time: u32,
    buttons: u32,
    x: i32,
    y: i32,
    pressure: u32,
}

type WtInfo = unsafe extern "system" fn(u32, u32, *mut c_void) -> u32;
type WtOpen = unsafe extern "system" fn(HWND, *const LogContext, i32) -> *mut c_void;
type WtClose = unsafe extern "system" fn(*mut c_void) -> i32;
type WtGet = unsafe extern "system" fn(*mut c_void, i32, *mut c_void) -> i32;

struct Wintab {
    ctx: *mut c_void,
    close: WtClose,
    get: WtGet,
    org: [f32; 2],
    ext: [f32; 2],
    max_p: f32,
}

// Yalnızca pencere iş parçacığında kullanılır.
unsafe impl Send for Wintab {}

const OUT: i32 = 1 << 20;

impl Wintab {
    fn open(h: HWND) -> Result<Self, String> {
        unsafe {
            let lib = LoadLibraryA(c"Wintab32.dll".as_ptr() as _);
            if lib.is_null() {
                return Err("Wintab sürücüsü bulunamadı.".into());
            }
            let f = |n: &std::ffi::CStr| GetProcAddress(lib, n.as_ptr() as _).ok_or("Wintab arayüzü eksik.".to_string());
            let info: WtInfo = std::mem::transmute(f(c"WTInfoA")?);
            let open: WtOpen = std::mem::transmute(f(c"WTOpenA")?);
            let close: WtClose = std::mem::transmute(f(c"WTClose")?);
            let get: WtGet = std::mem::transmute(f(c"WTPacketsGet")?);
            if info(0, 0, std::ptr::null_mut()) == 0 {
                return Err("Wintab hizmeti çalışmıyor (tablet sürücüsü kapalı olabilir).".into());
            }
            let mut c: LogContext = std::mem::zeroed();
            if info(4, 0, &mut c as *mut _ as _) == 0 {
                return Err("Wintab bağlamı okunamadı.".into());
            }
            let mut axis = [0i32; 4];
            info(100, 15, axis.as_mut_ptr() as _);
            c.options |= 0x1 | 0x4; // imleci sürmeye devam et + pencereye mesaj gönder
            c.msg_base = WT_BASE;
            // STATUS | TIME | BUTTONS | X | Y | NORMAL_PRESSURE
            c.pkt_data = 0x2 | 0x4 | 0x40 | 0x80 | 0x100 | 0x400;
            c.pkt_mode = 0;
            c.move_mask = c.pkt_data;
            c.btn_up = c.btn_dn;
            c.out_org = [0; 3];
            c.out_ext[0] = OUT;
            c.out_ext[1] = -OUT; // y aşağı doğru artsın
            let ctx = open(h, &c, 1);
            if ctx.is_null() {
                return Err("Wintab bağlamı açılamadı.".into());
            }
            Ok(Self {
                ctx,
                close,
                get,
                org: [c.sys_org[0] as f32, c.sys_org[1] as f32],
                ext: [c.sys_ext[0] as f32, c.sys_ext[1] as f32],
                max_p: if axis[1] > 0 { axis[1] as f32 } else { 8191.0 },
            })
        }
    }

    fn read(&self, h: HWND, now: f64) -> Vec<Sample> {
        let mut buf = [Packet::default(); 64];
        let n = unsafe { (self.get)(self.ctx, 64, buf.as_mut_ptr() as _) }.clamp(0, 64) as usize;
        let mut o = POINT { x: 0, y: 0 };
        unsafe { ScreenToClient(h, &mut o) };
        let last = buf[..n].last().map_or(0, |p| p.time);
        buf[..n]
            .iter()
            .map(|p| {
                let pressure = p.pressure as f32 / self.max_p;
                Sample {
                    x: self.org[0] + p.x as f32 / OUT as f32 * self.ext[0] + o.x as f32,
                    y: self.org[1] + p.y as f32 / OUT as f32 * self.ext[1] + o.y as f32,
                    pressure,
                    contact: p.pressure > 0 && p.status & 1 == 0,
                    eraser: p.status & 0x10 != 0,
                    barrel: p.buttons & 0x2 != 0,
                    raw: false,
                    gone: p.status & 1 != 0,
                    t: now - last.wrapping_sub(p.time) as f64 / 1000.0,
                    src: Source::Wintab,
                }
            })
            .collect()
    }
}

impl Drop for Wintab {
    fn drop(&mut self) {
        unsafe { (self.close)(self.ctx) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_reports_give_one_edge_per_press() {
        // Gerçek G640 kayıtları.
        let mut r = Raw::default();
        let mut run = |v: &[u8]| {
            let mut o = vec![];
            v.iter().for_each(|f| r.report(*f, &mut o));
            o
        };
        // Yakında 1. tuş (basarken uç da değiyor), sonra 2. tuş.
        assert_eq!(run(&[0xa0, 0xc0, 0xa2, 0xa3, 0xa2, 0xc0, 0xa0, 0xa1, 0xa0, 0xc0, 0xa4, 0xc0, 0xa0]), [(0, true), (0, false), (1, true), (1, false)]);
        // Kalem yüksekteyken üç basış: arada 0xA0 yok.
        assert_eq!(run(&[0xc0, 0xa4, 0xc0, 0xa4, 0xc0, 0xa4, 0xc0]), [(1, true), (1, false), (1, true), (1, false), (1, true), (1, false)]);
        // 2. tuşa basarken parmak 1. tuşa kayıyor: tek basış, 2. tuş.
        assert_eq!(run(&[0xa0, 0xa4, 0xa5, 0xa4, 0xa2, 0xa3, 0xa2, 0xa4, 0xa0]), [(1, true), (1, false)]);
        let mut o = vec![];
        assert!(!r.tip && r.fake_click());
        r.report(0xa1, &mut o);
        assert!(!r.fake_click(), "uç değiyorsa tıklama gerçektir");
        // Kanal: canlı olan bitmeden öbürü sayılmaz, bitince geçilir.
        let mut r = Raw::default();
        assert!(!r.accept(6) && r.accept(7));
        r.report(0xa4, &mut o);
        assert!(!r.accept(2) && r.accept(7));
        r.at = Some(Instant::now() - std::time::Duration::from_secs(1));
        assert!(r.accept(2));
    }
}
