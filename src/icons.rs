//! SVG ikonlar (Phosphor, MIT) ve rıhtımdaki kalem çizimleri. Hepsi ekrandaki piksel boyutunda çizilir,
//! büyütülmez; bu yüzden her ölçekte nettir. İkonun ince çizgili ve dolu iki hali vardır, seçilince
//! birinden öbürüne geçer.
#![allow(dead_code)]
use crate::store::Tool;
use eframe::egui::*;
use resvg::{tiny_skia, usvg};
use std::cell::RefCell;
use std::collections::HashMap;

pub const ALIGN_CENTER_HORIZONTAL: &str = "align-center-horizontal";
pub const ARROW_COUNTER_CLOCKWISE: &str = "arrow-counter-clockwise";
pub const ARROW_U_UP_LEFT: &str = "arrow-u-up-left";
pub const ARROW_U_UP_RIGHT: &str = "arrow-u-up-right";
pub const ARROW_UP_RIGHT: &str = "arrow-up-right";
pub const ARROWS_HORIZONTAL: &str = "arrows-horizontal";
pub const ARROWS_IN_LINE_HORIZONTAL: &str = "arrows-in-line-horizontal";
pub const BOOKS: &str = "books";
pub const CARET_DOWN: &str = "caret-down";
pub const CARET_LEFT: &str = "caret-left";
pub const CARET_RIGHT: &str = "caret-right";
pub const CARET_UP: &str = "caret-up";
pub const CHECK: &str = "check";
pub const CIRCLE: &str = "circle";
pub const CLOCK_COUNTER_CLOCKWISE: &str = "clock-counter-clockwise";
pub const COPY: &str = "copy";
pub const COPY_SIMPLE: &str = "copy-simple";
pub const CORNERS_OUT: &str = "corners-out";
pub const CROSSHAIR_SIMPLE: &str = "crosshair-simple";
pub const CURSOR_CLICK: &str = "cursor-click";
pub const DOTS_THREE_CIRCLE: &str = "dots-three-circle";
pub const ERASER: &str = "eraser";
pub const EXPORT: &str = "export";
pub const FILE_PDF: &str = "file-pdf";
pub const FILE_PLUS: &str = "file-plus";
pub const FILES: &str = "files";
pub const FLAG: &str = "flag";
pub const FOLDER_OPEN: &str = "folder-open";
pub const FRAME_CORNERS: &str = "frame-corners";
pub const GEAR_SIX: &str = "gear-six";
pub const GRADUATION_CAP: &str = "graduation-cap";
pub const HAND: &str = "hand";
pub const HAND_GRABBING: &str = "hand-grabbing";
pub const HIGHLIGHTER: &str = "highlighter";
pub const HOUSE: &str = "house";
pub const KEYBOARD: &str = "keyboard";
pub const LASSO: &str = "lasso";
pub const LINE_SEGMENT: &str = "line-segment";
pub const LIST_BULLETS: &str = "list-bullets";
pub const MAGNIFYING_GLASS: &str = "magnifying-glass";
pub const MAGNIFYING_GLASS_MINUS: &str = "magnifying-glass-minus";
pub const MAGNIFYING_GLASS_PLUS: &str = "magnifying-glass-plus";
pub const MINUS: &str = "minus";
pub const MOON: &str = "moon";
pub const NOTEBOOK: &str = "notebook";
pub const PALETTE: &str = "palette";
pub const PAUSE: &str = "pause";
pub const PEN: &str = "pen";
pub const PEN_NIB: &str = "pen-nib";
pub const PENCIL_SIMPLE_LINE: &str = "pencil-simple-line";
pub const PLAY: &str = "play";
pub const PLUS: &str = "plus";
pub const RECTANGLE: &str = "rectangle";
pub const SHAPES: &str = "shapes";
pub const SIDEBAR_SIMPLE: &str = "sidebar-simple";
pub const SLIDERS_HORIZONTAL: &str = "sliders-horizontal";
pub const SQUARE_HALF: &str = "square-half";
pub const SUN: &str = "sun";
pub const TIMER: &str = "timer";
pub const TRASH: &str = "trash";
pub const WARNING: &str = "warning";
pub const WAVE_SINE: &str = "wave-sine";
pub const ARROWS_CLOCKWISE: &str = "arrows-clockwise";
pub const LAYOUT: &str = "layout";
pub const SKIP_BACK: &str = "skip-back";
pub const SKIP_FORWARD: &str = "skip-forward";
pub const VIDEO_CAMERA: &str = "video-camera";
pub const YOUTUBE_LOGO: &str = "youtube-logo";
pub const SCISSORS: &str = "scissors";
pub const X: &str = "x";

const SVGS: &[(&str, &str, &str)] = &[
    ("scissors", include_str!("../assets/icons/scissors.svg"), include_str!("../assets/icons/scissors-fill.svg")),
    ("youtube-logo", include_str!("../assets/icons/youtube-logo.svg"), include_str!("../assets/icons/youtube-logo-fill.svg")),
    ("video-camera", include_str!("../assets/icons/video-camera.svg"), include_str!("../assets/icons/video-camera-fill.svg")),
    ("skip-forward", include_str!("../assets/icons/skip-forward.svg"), include_str!("../assets/icons/skip-forward-fill.svg")),
    ("skip-back", include_str!("../assets/icons/skip-back.svg"), include_str!("../assets/icons/skip-back-fill.svg")),
    ("layout", include_str!("../assets/icons/layout.svg"), include_str!("../assets/icons/layout-fill.svg")),
    ("arrows-clockwise", include_str!("../assets/icons/arrows-clockwise.svg"), include_str!("../assets/icons/arrows-clockwise-fill.svg")),
    ("align-center-horizontal", include_str!("../assets/icons/align-center-horizontal.svg"), include_str!("../assets/icons/align-center-horizontal-fill.svg")),
    ("arrow-counter-clockwise", include_str!("../assets/icons/arrow-counter-clockwise.svg"), include_str!("../assets/icons/arrow-counter-clockwise-fill.svg")),
    ("arrow-u-up-left", include_str!("../assets/icons/arrow-u-up-left.svg"), include_str!("../assets/icons/arrow-u-up-left-fill.svg")),
    ("arrow-u-up-right", include_str!("../assets/icons/arrow-u-up-right.svg"), include_str!("../assets/icons/arrow-u-up-right-fill.svg")),
    ("arrow-up-right", include_str!("../assets/icons/arrow-up-right.svg"), include_str!("../assets/icons/arrow-up-right-fill.svg")),
    ("arrows-horizontal", include_str!("../assets/icons/arrows-horizontal.svg"), include_str!("../assets/icons/arrows-horizontal-fill.svg")),
    ("arrows-in-line-horizontal", include_str!("../assets/icons/arrows-in-line-horizontal.svg"), include_str!("../assets/icons/arrows-in-line-horizontal-fill.svg")),
    ("books", include_str!("../assets/icons/books.svg"), include_str!("../assets/icons/books-fill.svg")),
    ("caret-down", include_str!("../assets/icons/caret-down.svg"), include_str!("../assets/icons/caret-down-fill.svg")),
    ("caret-left", include_str!("../assets/icons/caret-left.svg"), include_str!("../assets/icons/caret-left-fill.svg")),
    ("caret-right", include_str!("../assets/icons/caret-right.svg"), include_str!("../assets/icons/caret-right-fill.svg")),
    ("caret-up", include_str!("../assets/icons/caret-up.svg"), include_str!("../assets/icons/caret-up-fill.svg")),
    ("check", include_str!("../assets/icons/check.svg"), include_str!("../assets/icons/check-fill.svg")),
    ("circle", include_str!("../assets/icons/circle.svg"), include_str!("../assets/icons/circle-fill.svg")),
    ("clock-counter-clockwise", include_str!("../assets/icons/clock-counter-clockwise.svg"), include_str!("../assets/icons/clock-counter-clockwise-fill.svg")),
    ("copy", include_str!("../assets/icons/copy.svg"), include_str!("../assets/icons/copy-fill.svg")),
    ("copy-simple", include_str!("../assets/icons/copy-simple.svg"), include_str!("../assets/icons/copy-simple-fill.svg")),
    ("corners-out", include_str!("../assets/icons/corners-out.svg"), include_str!("../assets/icons/corners-out-fill.svg")),
    ("crosshair-simple", include_str!("../assets/icons/crosshair-simple.svg"), include_str!("../assets/icons/crosshair-simple-fill.svg")),
    ("cursor-click", include_str!("../assets/icons/cursor-click.svg"), include_str!("../assets/icons/cursor-click-fill.svg")),
    ("dots-three-circle", include_str!("../assets/icons/dots-three-circle.svg"), include_str!("../assets/icons/dots-three-circle-fill.svg")),
    ("eraser", include_str!("../assets/icons/eraser.svg"), include_str!("../assets/icons/eraser-fill.svg")),
    ("export", include_str!("../assets/icons/export.svg"), include_str!("../assets/icons/export-fill.svg")),
    ("file-pdf", include_str!("../assets/icons/file-pdf.svg"), include_str!("../assets/icons/file-pdf-fill.svg")),
    ("file-plus", include_str!("../assets/icons/file-plus.svg"), include_str!("../assets/icons/file-plus-fill.svg")),
    ("files", include_str!("../assets/icons/files.svg"), include_str!("../assets/icons/files-fill.svg")),
    ("flag", include_str!("../assets/icons/flag.svg"), include_str!("../assets/icons/flag-fill.svg")),
    ("folder-open", include_str!("../assets/icons/folder-open.svg"), include_str!("../assets/icons/folder-open-fill.svg")),
    ("frame-corners", include_str!("../assets/icons/frame-corners.svg"), include_str!("../assets/icons/frame-corners-fill.svg")),
    ("gear-six", include_str!("../assets/icons/gear-six.svg"), include_str!("../assets/icons/gear-six-fill.svg")),
    ("graduation-cap", include_str!("../assets/icons/graduation-cap.svg"), include_str!("../assets/icons/graduation-cap-fill.svg")),
    ("hand", include_str!("../assets/icons/hand.svg"), include_str!("../assets/icons/hand-fill.svg")),
    ("hand-grabbing", include_str!("../assets/icons/hand-grabbing.svg"), include_str!("../assets/icons/hand-grabbing-fill.svg")),
    ("highlighter", include_str!("../assets/icons/highlighter.svg"), include_str!("../assets/icons/highlighter-fill.svg")),
    ("house", include_str!("../assets/icons/house.svg"), include_str!("../assets/icons/house-fill.svg")),
    ("keyboard", include_str!("../assets/icons/keyboard.svg"), include_str!("../assets/icons/keyboard-fill.svg")),
    ("lasso", include_str!("../assets/icons/lasso.svg"), include_str!("../assets/icons/lasso-fill.svg")),
    ("line-segment", include_str!("../assets/icons/line-segment.svg"), include_str!("../assets/icons/line-segment-fill.svg")),
    ("list-bullets", include_str!("../assets/icons/list-bullets.svg"), include_str!("../assets/icons/list-bullets-fill.svg")),
    ("magnifying-glass", include_str!("../assets/icons/magnifying-glass.svg"), include_str!("../assets/icons/magnifying-glass-fill.svg")),
    ("magnifying-glass-minus", include_str!("../assets/icons/magnifying-glass-minus.svg"), include_str!("../assets/icons/magnifying-glass-minus-fill.svg")),
    ("magnifying-glass-plus", include_str!("../assets/icons/magnifying-glass-plus.svg"), include_str!("../assets/icons/magnifying-glass-plus-fill.svg")),
    ("minus", include_str!("../assets/icons/minus.svg"), include_str!("../assets/icons/minus-fill.svg")),
    ("moon", include_str!("../assets/icons/moon.svg"), include_str!("../assets/icons/moon-fill.svg")),
    ("notebook", include_str!("../assets/icons/notebook.svg"), include_str!("../assets/icons/notebook-fill.svg")),
    ("palette", include_str!("../assets/icons/palette.svg"), include_str!("../assets/icons/palette-fill.svg")),
    ("pause", include_str!("../assets/icons/pause.svg"), include_str!("../assets/icons/pause-fill.svg")),
    ("pen", include_str!("../assets/icons/pen.svg"), include_str!("../assets/icons/pen-fill.svg")),
    ("pen-nib", include_str!("../assets/icons/pen-nib.svg"), include_str!("../assets/icons/pen-nib-fill.svg")),
    ("pencil-simple-line", include_str!("../assets/icons/pencil-simple-line.svg"), include_str!("../assets/icons/pencil-simple-line-fill.svg")),
    ("play", include_str!("../assets/icons/play.svg"), include_str!("../assets/icons/play-fill.svg")),
    ("plus", include_str!("../assets/icons/plus.svg"), include_str!("../assets/icons/plus-fill.svg")),
    ("rectangle", include_str!("../assets/icons/rectangle.svg"), include_str!("../assets/icons/rectangle-fill.svg")),
    ("shapes", include_str!("../assets/icons/shapes.svg"), include_str!("../assets/icons/shapes-fill.svg")),
    ("sidebar-simple", include_str!("../assets/icons/sidebar-simple.svg"), include_str!("../assets/icons/sidebar-simple-fill.svg")),
    ("sliders-horizontal", include_str!("../assets/icons/sliders-horizontal.svg"), include_str!("../assets/icons/sliders-horizontal-fill.svg")),
    ("square-half", include_str!("../assets/icons/square-half.svg"), include_str!("../assets/icons/square-half-fill.svg")),
    ("sun", include_str!("../assets/icons/sun.svg"), include_str!("../assets/icons/sun-fill.svg")),
    ("timer", include_str!("../assets/icons/timer.svg"), include_str!("../assets/icons/timer-fill.svg")),
    ("trash", include_str!("../assets/icons/trash.svg"), include_str!("../assets/icons/trash-fill.svg")),
    ("warning", include_str!("../assets/icons/warning.svg"), include_str!("../assets/icons/warning-fill.svg")),
    ("wave-sine", include_str!("../assets/icons/wave-sine.svg"), include_str!("../assets/icons/wave-sine-fill.svg")),
    ("x", include_str!("../assets/icons/x.svg"), include_str!("../assets/icons/x-fill.svg")),
];

type Art = (Tool, [u8; 3], u32);

thread_local! {
    static CACHE: RefCell<HashMap<(&'static str, u32), [TextureHandle; 2]>> = RefCell::new(HashMap::new());
    static ART: RefCell<HashMap<Art, TextureHandle>> = RefCell::new(HashMap::new());
}

fn raster(svg: &str, w: u32) -> Option<tiny_skia::Pixmap> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).ok()?;
    let k = w as f32 / tree.size().width();
    let mut pm = tiny_skia::Pixmap::new(w, (tree.size().height() * k).round().max(1.0) as u32)?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(k, k), &mut pm.as_mut());
    Some(pm)
}

fn image(svg: &str, w: u32, mask: bool) -> ColorImage {
    let Some(pm) = raster(svg, w) else { return ColorImage::filled([1, 1], Color32::TRANSPARENT) };
    let px = |c: &[u8]| if mask { Color32::from_rgba_premultiplied(c[3], c[3], c[3], c[3]) } else { Color32::from_rgba_premultiplied(c[0], c[1], c[2], c[3]) };
    ColorImage::new([pm.width() as usize, pm.height() as usize], pm.data().chunks_exact(4).map(px).collect())
}

/// Piksele oturt: ince çizgiler bulanıklaşmasın.
fn snap(p: Pos2, ppp: f32) -> Pos2 {
    pos2((p.x * ppp).round() / ppp, (p.y * ppp).round() / ppp)
}

const UV: Rect = Rect { min: Pos2::ZERO, max: pos2(1.0, 1.0) };

/// `on`: 0 ince çizgili, 1 dolu.
pub fn draw(p: &Painter, c: Pos2, size: f32, name: &'static str, col: Color32, on: f32) {
    let ppp = p.ctx().pixels_per_point();
    let px = (size * ppp).round().max(1.0) as u32;
    CACHE.with_borrow_mut(|m| {
        let t = m.entry((name, px)).or_insert_with(|| {
            let (_, a, b) = SVGS.iter().find(|s| s.0 == name).copied().unwrap_or_default();
            [a, b].map(|s| p.ctx().load_texture(name, image(s, px, true), TextureOptions::LINEAR))
        });
        let s = px as f32 / ppp;
        let r = Rect::from_min_size(snap(c - Vec2::splat(s / 2.0), ppp), Vec2::splat(s));
        if on < 1.0 {
            p.image(t[0].id(), r, UV, col.gamma_multiply(1.0 - on));
        }
        if on > 0.0 {
            p.image(t[1].id(), r, UV, col.gamma_multiply(on));
        }
    });
}

/// Satır içinde dolu ikon.
pub fn show(ui: &mut Ui, name: &'static str, size: f32, col: Color32) -> Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    draw(ui.painter(), r.center(), size, name, col, 1.0);
    resp
}

/// Kalem çiziminin en/boy oranı ve ucun yeri (genişliğe oran)
pub const ART_ASPECT: f32 = 120.0 / 44.0;
pub const ART_TIP: f32 = 110.0 / 120.0;

fn art_svg(t: Tool, c: [u8; 3]) -> String {
    let col = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
    let body = |x1: i32, y: i32| {
        let h = 44 - 2 * y;
        format!(r##"<rect x="-9" y="{}" width="{}" height="{h}" fill="#000" opacity=".10"/><rect x="-10" y="{y}" width="{}" height="{h}" fill="url(#b)" stroke="#000" stroke-opacity=".14"/>"##, y + 2, x1 + 9, x1 + 10)
    };
    let s = match t {
        Tool::Pen => body(72, 9) + &format!(
            r##"<rect x="57" y="9.5" width="8" height="25" fill="{col}"/><rect x="57" y="9.5" width="8" height="25" fill="url(#s)"/>
            <path d="M72 9.5 97 18v8L72 34.500z" fill="url(#g)" stroke="#000" stroke-opacity=".14"/>
            <path d="M97 18 108.500 20.800q1.800 1.200 0 2.400L97 26z" fill="{col}" stroke="#000" stroke-opacity=".22" stroke-width=".8"/>"##),
        Tool::Highlighter => body(64, 6) + &format!(
            r##"<rect x="48" y="6.500" width="9" height="31" fill="{col}"/><rect x="48" y="6.500" width="9" height="31" fill="url(#s)"/>
            <path d="M64 6.500 78 12v20L64 37.500z" fill="url(#g)" stroke="#000" stroke-opacity=".14"/>
            <path d="M78 13.500h15q2.500 0 4 2l11 12.500q2 2.500-1.500 2.500H78z" fill="{col}" stroke="#000" stroke-opacity=".2" stroke-width=".8"/>
            <path d="M78 13.500h15q2.500 0 4 2l2.500 3H78z" fill="#fff" opacity=".28"/>"##),
        Tool::Eraser => body(62, 8)
            + r##"<rect x="62" y="8" width="15" height="28" fill="url(#m)" stroke="#000" stroke-opacity=".18"/>
            <path d="M66.500 8.500v27M72.500 8.500v27" stroke="#000" stroke-opacity=".2"/>
            <path d="M77 9h20q12 0 12 13t-12 13H77z" fill="url(#p)" stroke="#8a2f45" stroke-opacity=".3"/>"##,
        Tool::Shape => {
            let ticks: String = (0..11).map(|i| format!("M{} 9.500v{}", 6 + i * 9, if i % 2 == 0 { 11 } else { 7 })).collect();
            format!(r##"<rect x="-9" y="10" width="118" height="27" rx="5" fill="#000" opacity=".10"/>
            <rect x="-10" y="8.500" width="119" height="27" rx="5" fill="url(#y)" stroke="#7a5300" stroke-opacity=".35"/>
            <path d="{ticks}" stroke="#5c3f00" stroke-opacity=".6" stroke-width="1.500"/>"##)
        }
        _ => body(66, 9)
            + r##"<path d="M44 9.500h5l-5 9zM56 9.500 44 31v3.500h1.500L58 12V9.500zM58 20l-8 14.500h6L58 31z" fill="#0a84ff"/>
            <path d="M66 9.500 84 17v10l-18 7.500z" fill="url(#g)" stroke="#000" stroke-opacity=".14"/>
            <ellipse cx="97" cy="22" rx="12" ry="10.500" fill="#0a84ff" fill-opacity=".14" stroke="#0a84ff" stroke-width="2.600" stroke-dasharray="5 3.200" stroke-linecap="round"/>"##,
    };
    let g = |id: &str, a: &str, b: &str, c: &str| {
        format!(r#"<linearGradient id="{id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{a}"/><stop offset=".45" stop-color="{b}"/><stop offset="1" stop-color="{c}"/></linearGradient>"#)
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 44"><defs>{}{}{}{}{}<linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".35"/><stop offset=".5" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".22"/></linearGradient></defs>{s}</svg>"##,
        g("b", "#ffffff", "#f5f5f7", "#cfcfd6"),
        g("g", "#dcdce2", "#c3c3ca", "#8e8e96"),
        g("m", "#f4f4f6", "#c9c9d0", "#85858e"),
        g("p", "#ffc4d0", "#ff9fb2", "#e8718a"),
        g("y", "#ffe9a8", "#ffd666", "#f0b429"),
    )
}

/// Yatık duran kalemi, ucu `tip` noktasına gelecek biçimde çizer.
pub fn tool_art(p: &Painter, t: Tool, c: [u8; 3], tip: Pos2, h: f32) {
    let ppp = p.ctx().pixels_per_point();
    let w = (h * ART_ASPECT * ppp).round().max(1.0) as u32;
    ART.with_borrow_mut(|m| {
        // Renk seçici sürüklenirken birikmesin.
        if m.len() > 60 {
            m.clear();
        }
        let x = m.entry((t, c, w)).or_insert_with(|| p.ctx().load_texture("kalem", image(&art_svg(t, c), w, false), TextureOptions::LINEAR));
        let s = x.size_vec2() / ppp;
        let r = Rect::from_min_size(snap(pos2(tip.x - s.x * ART_TIP, tip.y - s.y / 2.0), ppp), s);
        p.image(x.id(), r, UV, Color32::WHITE);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_and_tool_renders() {
        for (n, a, b) in SVGS {
            let ink = |s: &str| image(s, 48, true).pixels.iter().filter(|c| c.a() > 128).count();
            assert!(ink(a) > 40, "{n}: çizgi yok");
            assert!(ink(b) > 40, "{n}: dolu hali yok");
        }
        for t in [Tool::Pen, Tool::Highlighter, Tool::Eraser, Tool::Shape, Tool::Lasso] {
            let i = image(&art_svg(t, [214, 40, 40]), 240, false);
            assert_eq!(i.size, [240, 88], "{t:?}");
            assert!(i.pixels.iter().filter(|c| c.a() > 200).count() > 6000, "{t:?}");
        }
    }
}
