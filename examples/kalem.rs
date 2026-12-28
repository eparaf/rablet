//! Sınama aracı: Windows'a sanal kalem ekleyip Rablet penceresine gerçek WM_POINTER girişi yollar.
//! Kullanım: kalem <dosya>. Satır: `x y basınç bayraklar [ms]` (istemci pikseli; c temas, b yan tuş, e silgi) ya da `bekle ms`.
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::Input::Pointer::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn main() {
    let f = std::fs::read_to_string(std::env::args().nth(1).expect("dosya")).unwrap();
    let title: Vec<u16> = "Rablet-dev\0".encode_utf16().collect();
    unsafe {
        windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let h = FindWindowW(std::ptr::null(), title.as_ptr());
        assert!(!h.is_null(), "Rablet penceresi yok");
        SetForegroundWindow(h);
        let dev = CreateSyntheticPointerDevice(PT_PEN, 1, POINTER_FEEDBACK_NONE);
        assert!(!dev.is_null(), "sanal kalem oluşturulamadı");
        let (mut was, mut near) = (false, false);
        let mut lost = 0;
        for l in f.lines() {
            let w: Vec<&str> = l.split_whitespace().collect();
            if w.is_empty() {
                continue;
            }
            if w[0] == "bekle" {
                std::thread::sleep(std::time::Duration::from_millis(w[1].parse().unwrap()));
                continue;
            }
            let mut p = POINT { x: w[0].parse().unwrap(), y: w[1].parse().unwrap() };
            ClientToScreen(h, &mut p);
            // Başka bir pencereye asla girdi yollama.
            if GetAncestor(WindowFromPoint(p), GA_ROOT) != h {
                eprintln!("nokta Rablet'in üstünde değil, durduruldu");
                std::process::exit(2);
            }
            let fl = w[3];
            let c = fl.contains('c');
            let mut i: POINTER_TYPE_INFO = std::mem::zeroed();
            i.r#type = PT_PEN;
            let q = &mut i.Anonymous.penInfo;
            q.pointerInfo.pointerType = PT_PEN;
            q.pointerInfo.pointerId = 0;
            q.pointerInfo.ptPixelLocation = p;
            q.pointerInfo.pointerFlags = POINTER_FLAG_INRANGE
                | match (was, c) {
                    (false, true) => POINTER_FLAG_INCONTACT | POINTER_FLAG_DOWN,
                    (true, true) => POINTER_FLAG_INCONTACT | POINTER_FLAG_UPDATE,
                    (true, false) => POINTER_FLAG_UP,
                    (false, false) => POINTER_FLAG_UPDATE,
                };
            q.penMask = PEN_MASK_PRESSURE;
            q.pressure = if c { (w[2].parse::<f32>().unwrap() * 1024.0) as u32 } else { 0 };
            q.penFlags = if fl.contains('b') { PEN_FLAG_BARREL } else { 0 } | if fl.contains('e') { PEN_FLAG_ERASER | PEN_FLAG_INVERTED } else { 0 };
            if InjectSyntheticPointerInput(dev, &i, 1) == 0 {
                lost += 1;
            }
            (was, near) = (c, true);
            std::thread::sleep(std::time::Duration::from_millis(w.get(4).map_or(5, |m| m.parse().unwrap())));
        }
        let _ = near;
        DestroySyntheticPointerDevice(dev);
        println!("tamam, reddedilen: {lost}");
    }
}
