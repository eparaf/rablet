//! XP-Pen sürücüsünün durumu ve tabletin kullanılan alanı. Sürücünün ayar dosyasında yalnızca alan
//! (`TabletPannel`) değiştirilir; ilk değişiklikten önce dosyanın yedeği alınır.
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;

#[derive(Clone, Default, Debug)]
pub struct Status {
    pub checked: bool,
    pub exe: Option<PathBuf>,
    pub running: bool,
    /// Sürücü ayar dosyasındaki "Windows Ink" kutusu
    pub ink_enabled: Option<bool>,
    pub model: Option<String>,
    /// Tabletin şu an kullanılan alanı; sürücü henüz ölçmediyse yok
    pub area: Option<Area>,
    /// Sürücü tableti tanıdı, alan değiştirilebilir
    pub ready: bool,
}

/// Tabletin ekrana eşlenen alanı
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Area {
    /// Bütün yüzey; ekranla oranı farklıysa çizgiler bir yöne uzar
    Full,
    /// Ekranın oranında en büyük alan
    Ratio,
    /// Aynı oranın ortadaki %70'i: el daha az hareket eder
    Small,
}

/// (x, y, en, boy), sürücünün birimiyle
type Panel = [i32; 4];

impl Area {
    fn panel(self, full: (i32, i32), screen: (i32, i32)) -> Panel {
        let (fw, fh) = (full.0 as f64, full.1 as f64);
        let k = (fw / screen.0 as f64).min(fh / screen.1 as f64);
        let (w, h) = match self {
            Area::Full => (fw, fh),
            Area::Ratio => (screen.0 as f64 * k, screen.1 as f64 * k),
            Area::Small => (screen.0 as f64 * k * 0.7, screen.1 as f64 * k * 0.7),
        };
        let (w, h) = (w.round() as i32, h.round() as i32);
        [(full.0 - w) / 2, (full.1 - h) / 2, w, h]
    }
}

/// `<tag>sayı</tag>` içindeki sayı
fn num(s: &str, tag: &str) -> Option<i32> {
    s.split_once(&format!("<{tag}>"))?.1.split_once("</")?.0.trim().parse().ok()
}

/// Tablet bölümündeki alan, bütün yüzey ve ekran
fn mapping(sec: &str, body: &str) -> Option<(Panel, (i32, i32), (i32, i32))> {
    let cur = [num(body, "TX")?, num(body, "TY")?, num(body, "TW")?, num(body, "TH")?];
    let screen = (num(body, "SW")?, num(body, "SH")?);
    if cur[2] <= 0 || cur[3] <= 0 || screen.0 <= 0 || screen.1 <= 0 {
        return None;
    }
    // Bütün yüzeyin ölçüsü dosyada yazmaz. Alan hep ortalandığı için kenar boşluklarından bulunur.
    let full = if sec == "G640" { (629, 393) } else { (cur[2] + 2 * cur[0], cur[3] + 2 * cur[1]) };
    Some((cur, full, screen))
}

fn with_panel(cfg: &str, sec: &str, to: Panel) -> Option<String> {
    let (a, b) = (cfg.find(&format!("<{sec}>"))?, cfg.find(&format!("</{sec}>"))?);
    let mut body = cfg.get(a..b)?.to_string();
    for (tag, v) in ["TX", "TY", "TW", "TH"].into_iter().zip(to) {
        let i = body.find(&format!("<{tag}>"))? + tag.len() + 2;
        let j = i + body[i..].find("</")?;
        body.replace_range(i..j, &v.to_string());
    }
    Some([&cfg[..a], &body, &cfg[b..]].concat())
}

/// Tabletin alanını değiştirir ve sürücüyü yeniden başlatır (kalem birkaç saniye durur).
pub fn set_area(area: Area) -> Result<(), String> {
    let st = probe();
    let exe = st.exe.ok_or("XPPen sürücüsü kurulu değil.")?;
    let path = config_dir().ok_or("Sürücü ayarları bulunamadı.")?.join("config.xml");
    let sec = section().ok_or("Tablet takılı görünmüyor.")?.1;
    let read = || std::fs::read_to_string(&path).map_err(|e| format!("Sürücü ayarları okunamadı: {e}"));
    let plan = |cfg: &str| {
        let (cur, full, screen) = mapping(&sec, block(cfg, &sec)?)?;
        Some((cur, area.panel(full, screen)))
    };
    let (cur, to) = plan(&read()?).ok_or("Sürücü tableti henüz tanımadı. Tableti takıp yeniden dene.")?;
    if near(cur, to) {
        return Ok(());
    }
    let hide = 0x0800_0000;
    let name = exe.file_name().unwrap_or_default().to_owned();
    let kill = std::process::Command::new("taskkill").args(["/F", "/IM"]).arg(&name).creation_flags(hide).output();
    for _ in 0..20 {
        if !running(&NAMES) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    if running(&NAMES) {
        return Err(format!("Sürücü durdurulamadı ({}). Bilgisayarı yeniden başlatıp dene.", kill.map_or_else(|e| e.to_string(), |o| o.status.to_string())));
    }
    // Sürücü kapandı; dosyaya artık yalnız biz yazıyoruz.
    let done = read().and_then(|cfg| {
        let new = with_panel(&cfg, &sec, to).ok_or("Sürücü ayar dosyası beklenen biçimde değil.")?;
        let keep = path.with_file_name("config.rablet-yedek.xml");
        if !keep.exists() {
            std::fs::write(&keep, &cfg).map_err(|e| format!("Yedek alınamadı: {e}"))?;
        }
        crate::store::write_atomic(&path, new.as_bytes())
    });
    let start = std::process::Command::new(&exe).arg("/mini").creation_flags(hide).spawn();
    done?;
    start.map(|_| ()).map_err(|e| format!("Sürücü yeniden açılamadı: {e}"))
}

fn near(a: Panel, b: Panel) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 2)
}

const NAMES: [&str; 2] = ["XPPenTablet.exe", "PenTablet.exe"];

fn config_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("XPPen"))
}

/// Son bağlanan tablet: (ad, ayar dosyasındaki bölümü). Günlük satırı: EnmuTabeltDevice: "Star G640" -- "G640"
fn section() -> Option<(String, String)> {
    let log = std::fs::read(config_dir()?.join("log.txt")).ok()?;
    let log = String::from_utf8_lossy(&log).into_owned();
    let (_, r) = log.lines().rev().find_map(|l| l.split_once("EnmuTabeltDevice: "))?;
    let mut q = r.split('"').skip(1).step_by(2);
    Some((q.next()?.to_owned(), q.next()?.to_owned()))
}

fn block<'a>(cfg: &'a str, sec: &str) -> Option<&'a str> {
    Some(cfg.split_once(&format!("<{sec}>"))?.1.split_once(&format!("</{sec}>"))?.0)
}

pub type Shared = Arc<Mutex<Status>>;

/// Arka planda durumu tazeler.
pub fn refresh(s: &Shared, ctx: &eframe::egui::Context) {
    let (s, ctx) = (s.clone(), ctx.clone());
    std::thread::spawn(move || {
        let st = probe();
        *s.lock().unwrap() = st;
        ctx.request_repaint();
    });
}

fn probe() -> Status {
    let exe = [r"C:\Program Files\XPPen\XPPenTablet.exe", r"C:\Program Files\Pentablet\PenTablet.exe"]
        .iter()
        .map(PathBuf::from)
        .find(|p| p.exists());
    let (mut model, mut ink, mut area, mut ready) = (None, None, None, false);
    if let Some((name, sec)) = section() {
        model = Some(name);
        let cfg = config_dir().and_then(|d| std::fs::read_to_string(d.join("config.xml")).ok()).unwrap_or_default();
        if let Some(b) = block(&cfg, &sec) {
            ink = b.split_once("<TablePC>").map(|(_, r)| r.starts_with('1'));
            // Oranlar eşitse Tam ile Orantılı aynı alandır; Orantılı say.
            let map = mapping(&sec, b);
            ready = map.is_some();
            area = map.and_then(|(cur, full, screen)| [Area::Ratio, Area::Full, Area::Small].into_iter().find(|a| near(cur, a.panel(full, screen))));
        }
    }
    Status { checked: true, exe, running: running(&NAMES), ink_enabled: ink, model, area, ready }
}

fn running(names: &[&str]) -> bool {
    unsafe {
        let h = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(h, &mut e) != 0;
        let mut found = false;
        while ok && !found {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            let name = String::from_utf16_lossy(&e.szExeFile[..n]);
            found = names.iter().any(|x| x.eq_ignore_ascii_case(&name));
            ok = Process32NextW(h, &mut e) != 0;
        }
        windows_sys::Win32::Foundation::CloseHandle(h);
        found
    }
}

/// XPPen ayar penceresini açar (yönetici izni istenirse Windows sorar).
pub fn open_panel(exe: &std::path::Path) -> std::io::Result<()> {
    std::process::Command::new("explorer.exe").arg(exe).creation_flags(0x0800_0000).spawn().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_keeps_screen_ratio_and_edits_only_its_tablet() {
        let full = (629, 393);
        assert_eq!(Area::Ratio.panel(full, (1920, 1080)), [0, 19, 629, 354]);
        // 16:10 laptop: neredeyse bütün yüzey; 3:2 ekranda yanlar boş kalır.
        assert_eq!(Area::Ratio.panel(full, (2560, 1600)), [0, 0, 629, 393]);
        let p = Area::Ratio.panel(full, (2256, 1504));
        assert!(p[0] > 0 && p[1] == 0 && (p[2] as f64 / p[3] as f64 - 1.5).abs() < 0.01);
        let tab = |s: &str, w, h| format!("<{s}><SW>1920</SW><SH>1080</SH><TabletPannel Orientation=\"0\"><TX>0</TX><TY>0</TY><TW>{w}</TW><TH>{h}</TH></TabletPannel></{s}>");
        let cfg = format!("<L>{}{}</L>", tab("G430", 5, 6), tab("G640", 629, 393));
        let new = with_panel(&cfg, "G640", [0, 19, 629, 354]).unwrap();
        assert_eq!(block(&new, "G430"), block(&cfg, "G430"));
        assert_eq!(mapping("G640", block(&new, "G640").unwrap()).unwrap().0, [0, 19, 629, 354]);
        // Tablet hiç takılmadıysa ölçüler sıfırdır.
        assert!(mapping("G640", &tab("G640", 0, 0)).is_none());
    }
}
