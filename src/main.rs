#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Rablet: grafik tablet için PDF çözüm uygulaması.
mod app;
mod canvas;
#[cfg(feature = "dev")]
mod dev;
mod dersler;
mod doc;
mod driver;
mod gpu;
mod icons;
mod preview;
mod ink;
mod keytest;
mod model;
mod pdfium;
mod pen;
mod store;
mod sync;
mod theme;
mod tutorial;
mod ui;
mod video;
mod worker;

/// Kurulum sihirbazındaki seçimleri kaydeder: `--kur tema=acik alan=oran cift=silgi egitim=evet`
fn setup(args: impl Iterator<Item = String>) {
    use driver::Area;
    use store::PenAct;
    let mut st = store::Settings::load();
    for a in args {
        match a.split_once('=').unwrap_or_default() {
            ("tema", v) => st.light_ui = v == "acik",
            ("egitim", v) => st.tutorial_seen = v != "evet",
            ("cift", "silgi") => st.twice = PenAct::Eraser,
            ("cift", "kement") => st.twice = PenAct::Lasso,
            ("cift", "fosforlu") => st.twice = PenAct::Highlighter,
            ("cift", "bos") => st.twice = PenAct::None,
            ("alan", "tam") => st.area_wanted = Some(Area::Full),
            ("alan", "oran") => st.area_wanted = Some(Area::Ratio),
            ("alan", "kucuk") => st.area_wanted = Some(Area::Small),
            _ => {}
        }
    }
    let _ = st.save();
}

fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--kur") {
        setup(args);
        return Ok(());
    }
    let files = std::env::args_os().skip(1).map(std::path::PathBuf::from).filter(|p| p.is_file()).collect();
    let icon = eframe::egui::IconData { rgba: theme::app_icon(64), width: 64, height: 64 };
    // Testler kullanıcının ekranına çıkmasın, odağı almasın.
    let hidden = std::env::var_os("RABLET_HIDDEN").is_some();
    let opt = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(if cfg!(feature = "dev") { "Rablet-dev" } else { "Rablet" })
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([760.0, 520.0])
            .with_maximized(std::env::var_os("RABLET_WINDOWED").is_none())
            .with_icon(icon)
            .with_drag_and_drop(true),
        multisampling: 4,
        centered: !hidden,
        ..Default::default()
    };
    let opt = if hidden {
        eframe::NativeOptions { viewport: opt.viewport.with_position([-6000.0, 100.0]).with_active(false).with_taskbar(false), ..opt }
    } else {
        opt
    };
    if std::env::args().any(|a| a == "--tus-testi") {
        let v = opt.viewport.with_title("Rablet tuş testi").with_inner_size([780.0, 560.0]).with_maximized(std::env::args().any(|a| a == "--tam")).with_drag_and_drop(false);
        return eframe::run_native("Rablet tuş testi", eframe::NativeOptions { viewport: v, ..opt }, Box::new(|cc| Ok(Box::new(keytest::KeyTest::new(cc)))));
    }
    eframe::run_native("Rablet", opt, Box::new(|cc| Ok(Box::new(app::App::new(cc, files)))))
}
