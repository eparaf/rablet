//! Uygulama penceresinin içindeki tarayıcı görünümü (WebView2; Windows'la gelir).
//! Hepsi arayüz iş parçacığında çalışır: istekler hemen döner, sonuçlar pencere mesajlarıyla gelir.
use eframe::egui::{Context, Rect};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use std::result::Result;
use webview2_com::*;
use windows::core::{Interface, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, SetWindowRgn, RGN_DIFF};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Default)]
struct Inner {
    ctl: Option<ICoreWebView2Controller>,
    web: Option<ICoreWebView2>,
    url: Option<String>,
    msgs: Vec<String>,
    err: Option<String>,
    shown: bool,
    size: (i32, i32),
}

pub struct Web {
    i: Rc<RefCell<Inner>>,
    /// Görünümü taşıyan alt pencere: üstüne açılan menüler için delinebilir.
    host: isize,
    placed: Vec<[i32; 4]>,
}

type Env = Rc<RefCell<(Option<ICoreWebView2Environment>, Vec<Box<dyn FnOnce(Result<ICoreWebView2Environment, String>)>>)>>;

/// Görünümlerin ortak tarayıcı süreci
#[derive(Default, Clone)]
pub struct Browser(Env);

fn profile() -> PathBuf {
    match std::env::var_os("RABLET_DATA") {
        Some(d) => PathBuf::from(d).join("web"),
        None => PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into())).join("Rablet").join("web"),
    }
}

const NO_RUNTIME: &str = "Video görünümü açılamadı. Microsoft Edge WebView2 kurulu olmalı";

impl Browser {
    fn with(&self, f: impl FnOnce(Result<ICoreWebView2Environment, String>) + 'static) {
        let ready = self.0.borrow().0.clone();
        if let Some(e) = ready {
            return f(Ok(e));
        }
        let first = {
            let mut b = self.0.borrow_mut();
            b.1.push(Box::new(f));
            b.1.len() == 1
        };
        if !first {
            return;
        }
        let me = self.0.clone();
        let done = move |r: Result<ICoreWebView2Environment, String>| {
            let wait = {
                let mut b = me.borrow_mut();
                b.0 = r.as_ref().ok().cloned();
                std::mem::take(&mut b.1)
            };
            wait.into_iter().for_each(|w| w(r.clone()));
        };
        let opt = CoreWebView2EnvironmentOptions::default();
        unsafe {
            // Gizli denemede ses çıkmasın.
            let mute = if std::env::var_os("RABLET_HIDDEN").is_some() { " --mute-audio" } else { "" };
            opt.set_additional_browser_arguments(format!("--autoplay-policy=no-user-gesture-required{mute}"));
            opt.set_language("tr".into());
        }
        let opt: ICoreWebView2EnvironmentOptions = opt.into();
        let cb = done.clone();
        let h = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |r, e| {
            cb(match (r, e) {
                (Ok(()), Some(e)) => Ok(e),
                (Err(e), _) => Err(format!("{NO_RUNTIME} ({}).", e.code())),
                _ => Err(format!("{NO_RUNTIME}.")),
            });
            Ok(())
        }));
        if let Err(e) = unsafe { CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &HSTRING::from(profile().as_os_str()), &opt, &h) } {
            done(Err(format!("{NO_RUNTIME} ({}).", e.code())));
        }
    }
}

impl Web {
    pub fn new(b: &Browser, parent: isize, script: &str, ctx: &Context) -> Self {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SS_NOTIFY (0x100): boşluğa tıklama ana pencereye düşmesin.
        let host = unsafe { CreateWindowExW(0, class.as_ptr(), std::ptr::null(), WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | 0x100, 0, 0, 640, 360, parent as _, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null()) } as isize;
        let i = Rc::new(RefCell::new(Inner { size: (640, 360), ..Default::default() }));
        let (weak, script, ctx) = (Rc::downgrade(&i), script.to_string(), ctx.clone());
        b.with(move |env| {
            let Some(i) = weak.upgrade() else { return };
            let fail = |i: &Rc<RefCell<Inner>>, e: String| {
                i.borrow_mut().err = Some(e);
                ctx.request_repaint();
            };
            let env = match env {
                Ok(e) => e,
                Err(e) => return fail(&i, e),
            };
            let (weak, c2) = (Rc::downgrade(&i), ctx.clone());
            let h = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |r, ctl| {
                // Bu arada kapatıldıysa boşta kalan görünümü de kapat.
                let Some(i) = weak.upgrade() else {
                    if let Some(c) = ctl {
                        unsafe { c.Close()? };
                    }
                    return Ok(());
                };
                let r = r.and_then(|_| ctl.ok_or_else(windows::core::Error::empty)).and_then(|c| unsafe { setup(&i, c, &script, &c2) });
                if let Err(e) = r {
                    i.borrow_mut().err = Some(format!("{NO_RUNTIME} ({}).", e.code()));
                }
                c2.request_repaint();
                Ok(())
            }));
            if let Err(e) = unsafe { env.CreateCoreWebView2Controller(HWND(host as _), &h) } {
                fail(&i, format!("{NO_RUNTIME} ({}).", e.code()));
            }
        });
        Self { i, host, placed: vec![] }
    }

    pub fn go(&self, url: &str) {
        let web = {
            let mut i = self.i.borrow_mut();
            i.msgs.clear();
            i.url = i.web.is_none().then(|| url.to_string());
            i.web.clone()
        };
        if let Some(w) = web {
            let _ = unsafe { w.Navigate(&HSTRING::from(url)) };
        }
    }

    pub fn run(&self, js: &str) {
        let web = self.i.borrow().web.clone();
        if let Some(w) = web {
            let _ = unsafe { w.ExecuteScript(&HSTRING::from(js), &ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())))) };
        }
    }

    pub fn msgs(&self) -> Vec<String> {
        std::mem::take(&mut self.i.borrow_mut().msgs)
    }

    pub fn take_err(&self) -> Option<String> {
        self.i.borrow_mut().err.take()
    }

    /// Görünümü yerleştirir; `holes` üstüne açılmış menülerdir, oralar delinir. `None`: gizle.
    pub fn place(&mut self, at: Option<Rect>, holes: &[Rect], ppp: f32) {
        let px = |r: Rect| [(r.min.x * ppp).round() as i32, (r.min.y * ppp).round() as i32, (r.max.x * ppp).round() as i32, (r.max.y * ppp).round() as i32];
        let want: Vec<[i32; 4]> = at.into_iter().chain(holes.iter().copied().filter(|_| at.is_some())).map(px).collect();
        if want == self.placed {
            return;
        }
        self.placed = want;
        let ctl = self.i.borrow().ctl.clone();
        let h = self.host as _;
        let Some(&[x0, y0, x1, y1]) = self.placed.first() else {
            unsafe { ShowWindow(h, SW_HIDE) };
            self.i.borrow_mut().shown = false;
            if let Some(c) = ctl {
                let _ = unsafe { c.SetIsVisible(false) };
            }
            return;
        };
        let (w, t) = (x1 - x0, y1 - y0);
        unsafe {
            if self.placed.len() > 1 {
                let all = CreateRectRgn(0, 0, w, t);
                for q in &self.placed[1..] {
                    let hole = CreateRectRgn(q[0] - x0, q[1] - y0, q[2] - x0, q[3] - y0);
                    CombineRgn(all, all, hole, RGN_DIFF);
                    DeleteObject(hole as _);
                }
                SetWindowRgn(h, all, 1); // bölgenin sahibi artık pencere
            } else {
                SetWindowRgn(h, std::ptr::null_mut(), 1);
            }
            SetWindowPos(h, HWND_TOP, x0, y0, w, t, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
        let mut i = self.i.borrow_mut();
        (i.size, i.shown) = ((w, t), true);
        drop(i);
        if let Some(c) = ctl {
            unsafe {
                let _ = c.SetBounds(RECT { left: 0, top: 0, right: w, bottom: t });
                let _ = c.SetIsVisible(true);
            }
        }
    }

    /// Geliştirme: görünümün içeriğini PNG olarak kaydeder.
    #[cfg(feature = "dev")]
    pub fn shot(&self, to: PathBuf) {
        use windows::Win32::System::Com::{STGM_CREATE, STGM_READWRITE};
        let Some(w) = self.i.borrow().web.clone() else { return };
        unsafe {
            let Ok(s) = windows::Win32::UI::Shell::SHCreateStreamOnFileEx(&HSTRING::from(to.as_os_str()), (STGM_CREATE | STGM_READWRITE).0, 0x80, true, None) else { return };
            let keep = s.clone();
            let h = CapturePreviewCompletedHandler::create(Box::new(move |_| {
                let _ = &keep;
                Ok(())
            }));
            let _ = w.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &s, &h);
        }
    }
}

impl Drop for Web {
    fn drop(&mut self) {
        let ctl = self.i.borrow_mut().ctl.take();
        self.i.borrow_mut().web = None;
        if let Some(c) = ctl {
            let _ = unsafe { c.Close() };
        }
        unsafe { DestroyWindow(self.host as _) };
    }
}

unsafe fn setup(i: &Rc<RefCell<Inner>>, c: ICoreWebView2Controller, script: &str, ctx: &Context) -> windows::core::Result<()> {
    let web = c.CoreWebView2()?;
    if let Ok(c2) = c.cast::<ICoreWebView2Controller2>() {
        c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 0, G: 0, B: 0 })?;
    }
    let s = web.Settings()?;
    s.SetIsStatusBarEnabled(false)?;
    s.SetAreDevToolsEnabled(cfg!(feature = "dev"))?;
    s.SetIsZoomControlEnabled(false)?;
    let mut tok = 0i64;
    let (weak, cx) = (Rc::downgrade(i), ctx.clone());
    web.add_WebMessageReceived(
        &WebMessageReceivedEventHandler::create(Box::new(move |_, a| {
            let (Some(i), Some(a)) = (weak.upgrade(), a) else { return Ok(()) };
            // Yalnızca YouTube'un sayfaları konuşabilir.
            let mut src = PWSTR::null();
            a.Source(&mut src)?;
            if !take_pwstr(src).starts_with("https://www.youtube.com/") {
                return Ok(());
            }
            let mut m = PWSTR::null();
            a.TryGetWebMessageAsString(&mut m)?;
            i.borrow_mut().msgs.push(take_pwstr(m));
            cx.request_repaint();
            Ok(())
        })),
        &mut tok,
    )?;
    // Videodaki bağlantılar yeni pencere açmak yerine varsayılan tarayıcıya gider.
    web.add_NewWindowRequested(
        &NewWindowRequestedEventHandler::create(Box::new(|_, a| {
            if let Some(a) = a {
                let mut u = PWSTR::null();
                a.Uri(&mut u)?;
                a.SetHandled(true)?;
                super::browse(&take_pwstr(u));
            }
            Ok(())
        })),
        &mut tok,
    )?;
    let (weak, cx) = (Rc::downgrade(i), ctx.clone());
    web.add_ProcessFailed(
        &ProcessFailedEventHandler::create(Box::new(move |_, _| {
            if let Some(i) = weak.upgrade() {
                i.borrow_mut().err = Some("Video görünümü kapandı. Videoya yeniden bas.".into());
                cx.request_repaint();
            }
            Ok(())
        })),
        &mut tok,
    )?;
    // İlk sayfa, betik yerleştikten sonra açılır; yoksa betiksiz yüklenebilir.
    let weak = Rc::downgrade(i);
    let w2 = web.clone();
    let h = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |_, _| {
        if let Some(i) = weak.upgrade() {
            let url = {
                let mut b = i.borrow_mut();
                b.web = Some(w2.clone());
                b.url.take()
            };
            if let Some(u) = url {
                w2.Navigate(&HSTRING::from(u))?;
            }
        }
        Ok(())
    }));
    web.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(script), &h)?;
    let mut b = i.borrow_mut();
    let (w, t) = b.size;
    let shown = b.shown;
    b.ctl = Some(c.clone());
    drop(b);
    c.SetBounds(RECT { left: 0, top: 0, right: w, bottom: t })?;
    c.SetIsVisible(shown)
}
