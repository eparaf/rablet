//! Renkler, yazı tipi ve ortak arayüz parçaları.
use eframe::egui::{self, *};

#[derive(Clone, Copy)]
pub struct Pal {
    /// Kâğıdın durduğu zemin
    pub desk: Color32,
    pub bar: Color32,
    /// Gruplanmış pencere zemini; kartlar üstünde `panel` rengindedir
    pub group: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub good: Color32,
    pub bad: Color32,
    pub flag: Color32,
    pub light: bool,
}

/// Apple'ın sistem renkleriyle aynı aile: nötr griler, tek mavi vurgu.
pub fn pal(light: bool) -> Pal {
    let c = Color32::from_rgb;
    if light {
        Pal {
            desk: c(229, 229, 234), bar: c(249, 249, 251), group: c(242, 242, 247), panel: c(255, 255, 255), raised: c(232, 232, 238),
            hover: c(222, 222, 229), line: c(218, 218, 224), text: c(29, 29, 31), dim: c(110, 110, 115), accent: c(0, 113, 240),
            on_accent: c(255, 255, 255), good: c(40, 167, 69), bad: c(225, 45, 36), flag: c(255, 149, 0), light,
        }
    } else {
        Pal {
            desk: c(17, 17, 19), bar: c(28, 28, 30), group: c(28, 28, 30), panel: c(40, 40, 43), raised: c(56, 56, 60),
            hover: c(70, 70, 75), line: c(60, 60, 64), text: c(245, 245, 247), dim: c(155, 155, 162), accent: c(10, 132, 255),
            on_accent: c(255, 255, 255), good: c(48, 209, 88), bad: c(255, 85, 75), flag: c(255, 159, 10), light,
        }
    }
}

pub fn fonts(ctx: &Context) {
    let mut f = FontDefinitions::default();
    // Inter'de olmayan işaretler için sistem yazı tipi.
    let mut rest = f.families[&FontFamily::Proportional].clone();
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    if let Ok(b) = std::fs::read(format!(r"{dir}\Fonts\segoeui.ttf")) {
        f.font_data.insert("segoe".into(), FontData::from_owned(b).into());
        rest.insert(0, "segoe".into());
    }
    for (fam, data) in [
        (FontFamily::Proportional, &include_bytes!("../assets/fonts/Inter-Regular.ttf")[..]),
        (FontFamily::Name("medium".into()), &include_bytes!("../assets/fonts/Inter-Medium.ttf")[..]),
        (FontFamily::Name("bold".into()), &include_bytes!("../assets/fonts/Inter-SemiBold.ttf")[..]),
        (FontFamily::Name("title".into()), &include_bytes!("../assets/fonts/InterDisplay-Bold.ttf")[..]),
    ] {
        let n = format!("inter-{fam}");
        f.font_data.insert(n.clone(), FontData::from_static(data).into());
        let mut v = vec![n];
        v.extend(rest.iter().cloned());
        f.families.insert(fam, v);
    }
    ctx.set_fonts(f);
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}

pub fn title(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("title".into()))
}

/// Pencere başlığını araç çubuğuyla aynı renge boyar.
#[cfg(windows)]
pub fn caption(hwnd: isize, p: &Pal) {
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    let rgb = |c: Color32| c.r() as u32 | (c.g() as u32) << 8 | (c.b() as u32) << 16;
    // 20: koyu başlık, 35: zemin, 36: yazı (Windows 10'da 35 ve 36 yok sayılır)
    for (k, v) in [(20, !p.light as u32), (35, rgb(p.bar)), (36, rgb(p.dim))] {
        unsafe { DwmSetWindowAttribute(hwnd as _, k, &v as *const u32 as _, 4) };
    }
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn apply(ctx: &Context, p: &Pal) {
    let mut v = if p.light { Visuals::light() } else { Visuals::dark() };
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.window_stroke = Stroke::new(1.0, p.line);
    v.window_corner_radius = CornerRadius::same(20);
    v.menu_corner_radius = CornerRadius::same(16);
    v.window_shadow = shadow(p);
    v.popup_shadow = shadow(p);
    v.extreme_bg_color = p.raised;
    v.override_text_color = Some(p.text);
    v.selection.bg_fill = p.accent.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.slider_trailing_fill = true;
    v.hyperlink_color = p.accent;
    let cr = CornerRadius::same(10);
    for (w, bg, st) in [
        (&mut v.widgets.inactive, p.raised, p.raised),
        (&mut v.widgets.hovered, p.hover, p.line),
        (&mut v.widgets.active, p.hover, p.accent),
        (&mut v.widgets.open, p.hover, p.line),
    ] {
        w.bg_fill = bg;
        w.weak_bg_fill = bg;
        w.bg_stroke = Stroke::new(1.0, st);
        w.fg_stroke = Stroke::new(1.5, p.text);
        w.corner_radius = cr;
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, title(20.0)),
            (TextStyle::Body, FontId::proportional(14.5)),
            (TextStyle::Button, FontId::proportional(14.5)),
            (TextStyle::Small, FontId::proportional(12.0)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        s.spacing.button_padding = vec2(12.0, 7.0);
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.interact_size.y = 32.0;
        s.spacing.slider_width = 170.0;
        s.spacing.window_margin = Margin::same(16);
        s.spacing.menu_margin = Margin::same(12);
        s.spacing.scroll = style::ScrollStyle::floating();
        s.interaction.selectable_labels = false;
        s.interaction.tooltip_delay = 0.45;
    });
}

pub fn shadow(p: &Pal) -> Shadow {
    Shadow { offset: [0, 6], blur: 26, spread: 0, color: Color32::from_black_alpha(if p.light { 30 } else { 110 }) }
}

pub fn float(p: &Pal) -> Frame {
    Frame::new().fill(p.panel).stroke(hairline(p)).corner_radius(20).inner_margin(6).shadow(shadow(p))
}

pub fn hairline(p: &Pal) -> Stroke {
    Stroke::new(1.0, if p.light { Color32::from_black_alpha(18) } else { Color32::from_white_alpha(22) })
}

/// Tuval üstünde boyacıyla çizilen yüzen kapsül.
pub fn plate(q: &Painter, r: Rect, radius: f32, p: &Pal, a: f32) {
    let sh = shadow(p);
    q.add(Shadow { color: sh.color.gamma_multiply(a), ..sh }.as_shape(r, radius));
    q.rect(r, radius, p.panel.gamma_multiply(a), Stroke::new(1.0, hairline(p).color.gamma_multiply(a)), StrokeKind::Outside);
}

/// Küçük klavye tuşu görünümünde etiket; kalemin tuş numaraları için.
pub fn keycap(q: &Painter, c: Pos2, s: &str, p: &Pal, hot: f32) {
    let r = Rect::from_center_size(c, vec2(18.0, 18.0));
    q.rect_filled(r, 6.0, mix(p.raised, p.accent, hot));
    q.text(c, Align2::CENTER_CENTER, s, bold(11.5), mix(p.text, p.on_accent, hot));
}

pub fn card(p: &Pal) -> Frame {
    Frame::new().fill(p.panel).corner_radius(18).inner_margin(16)
}

/// İki rengi karıştırır (0: a, 1: b).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t)
}

pub fn soft(p: &Pal) -> Color32 {
    mix(p.panel, p.accent, if p.light { 0.13 } else { 0.17 })
}

/// Kalemle rahat basılacak büyüklükte ikon düğmesi. Zemin ve boyut yumuşakça değişir.
pub fn icon_btn(ui: &mut Ui, p: &Pal, icon: &'static str, tip: &str, on: bool, enabled: bool, size: f32) -> Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), if enabled { Sense::click() } else { Sense::hover() });
    let ctx = ui.ctx();
    let h = ctx.animate_bool_with_time(resp.id.with("h"), enabled && resp.hovered() && !on, 0.12);
    let d = ctx.animate_bool_with_time(resp.id.with("d"), enabled && resp.is_pointer_button_down_on(), 0.08);
    let s = ctx.animate_bool_with_time(resp.id.with("s"), on, 0.16);
    let cr = size * 0.3;
    if h > 0.0 {
        ui.painter().rect_filled(r, cr, p.hover.gamma_multiply(h));
    }
    if s > 0.0 {
        ui.painter().rect_filled(r, cr, soft(p).gamma_multiply(s));
    }
    let fg = if enabled { mix(p.text, p.accent, s) } else { p.dim.gamma_multiply(0.45) };
    crate::icons::draw(ui.painter(), r.center(), (size * 0.54).round() * (1.0 - 0.08 * d), icon, fg, s);
    let resp = resp.on_hover_text(tip);
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, on, tip));
    resp
}

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Main,
    Soft,
    Ghost,
}

/// İkonlu metin düğmesi.
pub fn btn(ui: &mut Ui, p: &Pal, icon: Option<&'static str>, text: &str, look: Look, h: f32) -> Response {
    let big = h >= 44.0;
    let fg = match look {
        Look::Main => p.on_accent,
        Look::Soft => p.text,
        Look::Ghost => p.dim,
    };
    let g = ui.painter().layout_no_wrap(text.into(), medium(if big { 16.0 } else { 14.0 }), fg);
    let isz = if big { 22.0 } else { 18.0 };
    let pad = if big { 20.0 } else { 13.0 };
    let w = pad * 2.0 + g.size().x + icon.map_or(0.0, |_| isz + 8.0);
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let down = resp.is_pointer_button_down_on();
    let bg = match look {
        Look::Main => mix(p.accent, if p.light { Color32::BLACK } else { Color32::WHITE }, 0.10 * t),
        Look::Soft => mix(p.raised, p.hover, t),
        Look::Ghost => p.hover.gamma_multiply(t),
    };
    let r2 = if down { r.shrink(1.0) } else { r };
    ui.painter().rect_filled(r2, (h * 0.32).min(14.0), bg);
    let mut x = r.left() + pad;
    if let Some(i) = icon {
        crate::icons::draw(ui.painter(), pos2(x + isz / 2.0, r.center().y), isz, i, fg, if look == Look::Main { 1.0 } else { 0.0 });
        x += isz + 8.0;
    }
    ui.painter().galley(pos2(x, r.center().y - g.size().y / 2.0), g, fg);
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, text));
    resp
}

pub fn swatch(ui: &mut Ui, p: &Pal, c: [u8; 3], on: bool, size: f32) -> Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id.with("s"), on, 0.16);
    let h = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let fill = Color32::from_rgb(c[0], c[1], c[2]);
    let rad = size * (0.33 + 0.03 * h - 0.05 * t);
    // Koyu renk koyu zeminde kaybolmasın.
    ui.painter().circle(r.center(), rad, fill, Stroke::new(1.0, p.text.gamma_multiply(0.22)));
    if t > 0.0 {
        let ring = if c.iter().map(|v| *v as u32).sum::<u32>() < 170 && !p.light { p.dim } else { fill };
        ui.painter().circle_stroke(r.center(), size * (0.36 + 0.07 * t), Stroke::new(2.0, ring.gamma_multiply(t)));
    }
    resp
}

/// Yan yana seçenekler; seçim zemini kayarak yer değiştirir.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, p: &Pal, val: &mut T, items: &[(T, &str)]) -> bool {
    let gs: Vec<_> = items.iter().map(|(_, t)| ui.painter().layout_no_wrap(t.to_string(), medium(13.0), Color32::PLACEHOLDER)).collect();
    let sum: f32 = gs.iter().map(|g| g.size().x).sum();
    let pad = ((ui.available_width() - 6.0 - sum) / items.len() as f32).clamp(8.0, 24.0);
    let ws: Vec<f32> = gs.iter().map(|g| g.size().x + pad).collect();
    let (r, resp) = ui.allocate_exact_size(vec2(ws.iter().sum::<f32>() + 6.0, 36.0), Sense::hover());
    ui.painter().rect_filled(r, 11.0, if p.light { p.raised } else { mix(p.panel, p.desk, 0.6) });
    let mut ch = false;
    let mut x = r.left() + 3.0;
    let mut cells = vec![];
    for (i, w) in ws.iter().enumerate() {
        let c = Rect::from_min_size(pos2(x, r.top() + 3.0), vec2(*w, 30.0));
        let b = ui.interact(c, resp.id.with(i), Sense::click());
        if b.clicked() && *val != items[i].0 {
            *val = items[i].0;
            ch = true;
        }
        cells.push((c, b.hovered()));
        x += w;
    }
    if let Some(i) = items.iter().position(|v| v.0 == *val) {
        let ctx = ui.ctx();
        // Konum çubuğa göre canlandırılır; pencere kayarken geride kalmaz.
        let l = ctx.animate_value_with_time(resp.id.with("l"), cells[i].0.left() - r.left(), 0.14);
        let w = ctx.animate_value_with_time(resp.id.with("w"), cells[i].0.width(), 0.14);
        let t = Rect::from_min_size(pos2(r.left() + l, r.top() + 3.0), vec2(w, 30.0));
        let sh = Shadow { offset: [0, 1], blur: 4, spread: 0, color: Color32::from_black_alpha(if p.light { 28 } else { 80 }) };
        ui.painter().add(sh.as_shape(t, 9.0));
        ui.painter().rect_filled(t, 9.0, if p.light { p.panel } else { mix(p.raised, p.hover, 0.8) });
    }
    for (i, ((c, hov), g)) in cells.iter().zip(gs).enumerate() {
        let on = items[i].0 == *val;
        let col = if on { p.text } else if *hov { mix(p.dim, p.text, 0.6) } else { p.dim };
        ui.painter().galley_with_override_text_color(c.center() - g.size() / 2.0, g, col);
    }
    ch
}

/// İnce kaydırıcı; tutamak kalemle yakalanacak kadar geniş bir alana sahiptir.
pub fn slider(ui: &mut Ui, p: &Pal, v: &mut f32, range: std::ops::RangeInclusive<f32>, log: bool, width: f32) -> Response {
    let (r, mut resp) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click_and_drag());
    let (a, b) = (*range.start(), *range.end());
    let track = r.x_range().shrink(9.0);
    if let Some(q) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) {
        let t = ((q.x - track.min) / track.span()).clamp(0.0, 1.0);
        let n = if log { a * (b / a).powf(t) } else { a + (b - a) * t };
        if n != *v {
            *v = n;
            resp.mark_changed();
        }
    }
    let t = if log { (*v / a).ln() / (b / a).ln() } else { (*v - a) / (b - a) }.clamp(0.0, 1.0);
    let x = track.min + track.span() * t;
    let y = r.center().y;
    let q = ui.painter();
    let bar = |x0: f32, x1: f32| Rect::from_min_max(pos2(x0, y - 2.0), pos2(x1, y + 2.0));
    q.rect_filled(bar(track.min, track.max), 2.0, p.hover);
    q.rect_filled(bar(track.min, x), 2.0, p.accent);
    let h = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered() || resp.dragged(), 0.12);
    if h > 0.0 {
        q.circle_filled(pos2(x, y), 9.0 + 5.0 * h, p.accent.gamma_multiply(0.18 * h));
    }
    q.circle_filled(pos2(x, y + 1.0), 8.5, Color32::from_black_alpha(60));
    q.circle_filled(pos2(x, y), 8.0, Color32::WHITE);
    resp
}

/// Aç/kapa anahtarı.
pub fn toggle(ui: &mut Ui, p: &Pal, v: &mut bool, text: &str) -> Response {
    let g = ui.painter().layout_no_wrap(text.into(), FontId::proportional(14.0), p.text);
    let (r, mut resp) = ui.allocate_exact_size(vec2(48.0 + g.size().x, 32.0), Sense::click());
    if resp.clicked() {
        *v = !*v;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id.with("t"), *v, 0.14);
    let b = Rect::from_center_size(pos2(r.left() + 19.0, r.center().y), vec2(38.0, 22.0));
    ui.painter().rect_filled(b, 11.0, mix(p.hover, p.good, t));
    ui.painter().circle_filled(pos2(b.left() + 11.0 + 16.0 * t, b.center().y), 8.0, Color32::WHITE);
    ui.painter().galley(pos2(r.left() + 48.0, r.center().y - g.size().y / 2.0), g, p.text);
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, *v, text));
    resp
}

/// Uygulama simgesi: kâğıt üzerinde kalem ucu (RGBA).
pub fn app_icon(n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n * n * 4);
    let ss = 4;
    let seg = |p: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        ((p.0 - a.0 - dx * t).hypot(p.1 - a.1 - dy * t), t)
    };
    for y in 0..n {
        for x in 0..n {
            let mut acc = [0f32; 4];
            for k in 0..ss * ss {
                let u = (x as f32 + ((k % ss) as f32 + 0.5) / ss as f32) / n as f32;
                let v = (y as f32 + ((k / ss) as f32 + 0.5) / ss as f32) / n as f32;
                let q = ((u - 0.5).abs() - 0.27, (v - 0.5).abs() - 0.27);
                if q.0.max(0.0).hypot(q.1.max(0.0)) > 0.21 {
                    continue;
                }
                let mut c = [255.0, 122.0 - 34.0 * v, 89.0 - 30.0 * v];
                let wave = 0.76 + 0.035 * (u * 26.0).sin();
                if u > 0.2 && u < 0.62 && (v - wave).abs() < 0.024 {
                    c = [255.0, 236.0, 228.0];
                }
                let (d, t) = seg((u, v), (0.36, 0.64), (0.74, 0.26));
                let w = 0.085 * (t * 4.0).min(1.0);
                if d < w {
                    c = if t < 0.13 { [40.0, 22.0, 18.0] } else if t > 0.8 { [255.0, 214.0, 200.0] } else { [255.0; 3] };
                }
                for i in 0..3 {
                    acc[i] += c[i];
                }
                acc[3] += 1.0;
            }
            let a = acc[3];
            for v in &acc[..3] {
                out.push(if a > 0.0 { (v / a) as u8 } else { 0 });
            }
            out.push((a * 255.0 / (ss * ss) as f32) as u8);
        }
    }
    out
}

pub fn dashed_rect(p: &Painter, r: Rect, c: Color32) {
    let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    p.extend(egui::Shape::dashed_line(&pts, Stroke::new(1.5, c), 6.0, 4.0));
}

#[cfg(test)]
mod tests {
    /// Simgeyi yeniden üretir: cargo test write_icon -- --ignored
    #[test]
    #[ignore]
    fn write_icon() {
        use image::ImageEncoder;
        let sizes = [16u32, 24, 32, 48, 64, 256];
        let pngs: Vec<Vec<u8>> = sizes
            .iter()
            .map(|n| {
                let mut v = vec![];
                let e = image::codecs::png::PngEncoder::new(&mut v);
                e.write_image(&super::app_icon(*n as usize), *n, *n, image::ExtendedColorType::Rgba8).unwrap();
                v
            })
            .collect();
        let mut out = vec![0, 0, 1, 0, sizes.len() as u8, 0];
        let mut off = 6 + 16 * sizes.len() as u32;
        for (n, p) in sizes.iter().zip(&pngs) {
            let b = if *n == 256 { 0 } else { *n as u8 };
            out.extend([b, b, 0, 0, 1, 0, 32, 0]);
            out.extend((p.len() as u32).to_le_bytes());
            out.extend(off.to_le_bytes());
            off += p.len() as u32;
        }
        pngs.iter().for_each(|p| out.extend(p));
        std::fs::create_dir_all("assets").unwrap();
        std::fs::write("assets/rablet.ico", out).unwrap();
    }
}
