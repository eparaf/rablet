//! Paneller ve pencereler.
use crate::app::{App, SideTab};
use crate::canvas::{thumb_key, Do, PAD, SHAPES, THUMB_WANT};
use crate::doc::{Fit, State};
use crate::driver;
use crate::ink;
use crate::model::{Paper, Source};
use crate::pdfium::paper_rects;
use crate::store::{PenAct, PenInput, Recent, Tool};
use crate::theme::{self, bold, btn, icon_btn, medium, mix, pal, segmented, slider, swatch, title, toggle, Look, Pal};
use eframe::egui::{self, *};
use crate::icons as ic;
use std::time::Duration;

/// Küçük resim genişliği (piksel). Asıl sayfa görüntülerinden bu değerle ayırt edilir.
pub const THUMB_PX: u32 = 181;

/// Başlangıç ekranının büyük eylem kartı.
pub fn big_card(ui: &mut Ui, p: &Pal, w: f32, icon: &'static str, name: &str, sub: &str, tint: Color32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(w, 84.0), Sense::click());
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.14);
    let r2 = if resp.is_pointer_button_down_on() { r.shrink(1.5) } else { r };
    ui.painter().rect_filled(r2, 20.0, mix(p.panel, p.hover, 0.6 * h));
    badge(ui.painter(), Rect::from_center_size(r.left_center() + vec2(42.0, 0.0), Vec2::splat(48.0)), icon, tint);
    ui.painter().text(r.left_center() + vec2(80.0, -10.0), Align2::LEFT_CENTER, name, bold(16.0), p.text);
    ui.painter().text(r.left_center() + vec2(80.0, 12.0), Align2::LEFT_CENTER, sub, FontId::proportional(13.0), p.dim);
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    resp
}

/// Yukarıdan aşağı hafif koyulaşan renkli kare içinde beyaz dolu ikon.
fn badge(q: &Painter, r: Rect, icon: &'static str, c: Color32) {
    let cr = r.width() * 0.26;
    q.rect_filled(r, cr, mix(c, Color32::BLACK, 0.10));
    q.with_clip_rect(r.with_max_y(r.center().y + r.height() * 0.1).intersect(q.clip_rect())).rect_filled(r, cr, mix(c, Color32::WHITE, 0.08));
    let mut m = Mesh::default();
    let (a, b) = (r.top() + r.height() * 0.1 + r.height() / 2.0 - r.height() * 0.3, r.top() + r.height() * 0.6);
    let (hi, lo) = (mix(c, Color32::WHITE, 0.08), mix(c, Color32::BLACK, 0.10));
    for (y, k) in [(a, hi), (b, lo)] {
        m.colored_vertex(pos2(r.left(), y), k);
        m.colored_vertex(pos2(r.right(), y), k);
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 2, 3);
    q.add(m);
    ic::draw(q, r.center(), r.width() * 0.56, icon, Color32::WHITE, if icon == ic::PLUS { 0.0 } else { 1.0 });
}

/// Belgenin ilk sayfası, verilen kutunun üstünden kırpılarak.
fn cover(q: &Painter, paper: Rect, t: Option<TextureHandle>, notebook: bool, p: &Pal) {
    q.add(theme::shadow(p).as_shape(paper, 5.0));
    match t {
        Some(t) => {
            let [tw, th] = t.size();
            let full = paper.width() * th as f32 / tw as f32;
            let sh = Rect::from_min_size(paper.min, vec2(paper.width(), full.min(paper.height())));
            q.rect_filled(paper, 5.0, Color32::WHITE);
            let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, (paper.height() / full).min(1.0)));
            q.add(epaint::RectShape::filled(sh, 5.0, Color32::WHITE).with_texture(t.id(), uv));
        }
        None => {
            q.rect_filled(paper, 5.0, Color32::WHITE);
            let c = Color32::from_rgb(214, 222, 236);
            if notebook {
                let step = paper.width() / 8.0;
                for k in 1..8 {
                    q.vline(paper.min.x + k as f32 * step, paper.y_range(), Stroke::new(1.0, c));
                }
                for k in 1..(paper.height() / step) as i32 + 1 {
                    let y = paper.min.y + k as f32 * step;
                    if y < paper.max.y {
                        q.hline(paper.x_range(), y, Stroke::new(1.0, c));
                    }
                }
            } else {
                ic::draw(q, paper.center(), paper.width() * 0.4, ic::FILE_PDF, Color32::from_rgb(174, 174, 182), 0.0);
            }
        }
    }
    q.rect_stroke(paper, 5.0, Stroke::new(1.0, Color32::from_black_alpha(26)), StrokeKind::Outside);
}

fn progress(r: &Recent) -> String {
    match (r.pages, r.path.is_some()) {
        (0, true) => "Henüz açılmadı".into(),
        (0, false) => "Defter".into(),
        (n, _) => format!("Sayfa {} / {n}", (r.page + 1).min(n)),
    }
}

fn row_label(ui: &mut Ui, p: &Pal, s: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(104.0, 32.0), Sense::hover());
    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, s, FontId::proportional(14.5), p.dim);
}

pub fn label(ui: &Ui, s: &str, f: FontId, c: Color32, at: Pos2, w: f32) {
    let mut j = text::LayoutJob::simple_singleline(s.into(), f, c);
    j.wrap = text::TextWrapping::truncate_at_width(w);
    let g = ui.fonts_mut(|f| f.layout_job(j));
    ui.painter().galley(at, g, c);
}

/// Seçilebilen satır: ikon, ad, alt yazı ve sağda işaret.
fn pick_row(ui: &mut Ui, p: &Pal, icon: &'static str, name: &str, sub: &str, on: bool) -> Response {
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(w, 48.0), Sense::click());
    let h = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let bg = if on { theme::soft(p) } else { mix(p.panel, p.hover, 0.6 * h) };
    ui.painter().rect_filled(r, 12.0, bg);
    ic::draw(ui.painter(), r.left_center() + vec2(22.0, 0.0), 20.0, icon, if on { p.accent } else { p.dim }, on as u8 as f32);
    label(ui, name, medium(14.0), p.text, r.min + vec2(42.0, 7.0), w - 84.0);
    label(ui, sub, FontId::proportional(12.0), p.dim, r.min + vec2(42.0, 26.0), w - 84.0);
    let c = r.right_center() - vec2(22.0, 0.0);
    if on {
        ui.painter().circle_filled(c, 10.0, p.accent);
        ic::draw(ui.painter(), c, 12.0, ic::CHECK, p.on_accent, 0.0);
    } else {
        ui.painter().circle_stroke(c, 9.5, Stroke::new(1.5, p.line));
    }
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, on, name));
    resp
}

/// Sayfalar panelinde yapılan iş. Sayılar sayfa sırasıdır.
#[derive(Clone, Copy)]
pub enum PageOp {
    Before(usize),
    After(usize),
    Twin(usize),
    Delete(usize),
    /// `None`: bütün boş sayfalar
    Paper(Option<usize>, Paper),
    /// Sayfa, önüne konacağı sıra
    Move(usize, usize),
}

impl App {
    pub fn ui(&mut self, ctx: &Context) {
        let p = pal(self.st.light_ui);
        if let Some(e) = &self.fatal {
            CentralPanel::default().show(ctx, |ui| ui.centered_and_justified(|ui| ui.label(format!("Rablet başlatılamadı: {e}"))));
            return;
        }
        self.top_bar(ctx, &p);
        let modal = self.settings_open || self.help_open || self.sync.open || self.sync.ask.is_some();
        let ready = self.active.is_some_and(|i| self.docs[i].state == State::Ready);
        if ready && self.st.panel {
            self.sidebar(ctx, &p);
        }
        self.video_band(ctx, &p);
        let input = self.pen.as_ref().map(|q| q.drain()).unwrap_or_default();
        if self.video.open && (!input.0.is_empty() || ctx.input(|i| i.pointer.any_pressed())) {
            if let Some(q) = &self.pen {
                q.refocus();
            }
        }
        CentralPanel::default().frame(Frame::new().fill(p.desk)).show(ctx, |ui| match self.active {
            None => self.home(ui, &p),
            Some(i) if ready => {
                let d = &mut self.docs[i];
                let acts = self.canvas.show(ui, d, &self.st, &p, &input, &self.worker, modal);
                d.trim(&self.st);
                acts.into_iter().for_each(|a| self.act(a));
            }
            Some(i) => self.waiting(ui, &p, i),
        });
        if self.active.is_none() || self.settings_open {
            // Tuval yokken de basınç sınaması canlı kalsın.
            for s in &input.0 {
                self.canvas.last_sample = Some((*s, std::time::Instant::now()));
                if s.contact && self.active.is_none() {
                    self.canvas.pressure_log.push_back(s.pressure);
                }
            }
            while self.canvas.pressure_log.len() > 240 {
                self.canvas.pressure_log.pop_front();
            }
        }
        if ready && self.active.is_some_and(|i| i < self.docs.len()) {
            self.dock(ctx, &p);
            self.options(ctx, &p);
            self.pager(ctx, &p);
            self.find_bar(ctx, &p);
            self.selection_bar(ctx, &p);
            self.mode_pill(ctx, &p);
            self.feed_tutorial();
            self.tutorial_card(ctx, &p);
        }
        self.settings(ctx, &p);
        self.help(ctx, &p);
        self.sync_window(ctx, &p);
        self.sync_ask(ctx, &p);
        self.show_toasts(ctx, &p);
        self.video_place(ctx, modal);
    }

    // ------------------------------------------------------------ üst çubuk

    fn top_bar(&mut self, ctx: &Context, p: &Pal) {
        TopBottomPanel::top("ust").exact_height(52.0).show_separator_line(false).frame(Frame::new().fill(p.bar).inner_margin(Margin::symmetric(12, 6))).show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if icon_btn(ui, p, ic::HOUSE, "Başlangıç", self.active.is_none(), true, 38.0).clicked() {
                    self.switch(None);
                }
                if self.active.is_some() && icon_btn(ui, p, ic::SIDEBAR_SIMPLE, "Yan panel", self.st.panel, true, 38.0).clicked() {
                    self.st.panel ^= true;
                    self.scroll_thumb = true;
                }
                ui.add_space(4.0);
                let right = if self.active.is_some() { 582.0 } else { 420.0 };
                let w = (ui.available_width() - right).max(120.0);
                let (mut go, mut close) = (None, None);
                ui.allocate_ui_with_layout(vec2(w, 38.0), Layout::left_to_right(Align::Center), |ui| {
                    ScrollArea::horizontal().id_salt("sekmeler").scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (i, d) in self.docs.iter().enumerate() {
                                let on = self.active == Some(i);
                                let tw = (w / self.docs.len() as f32 - 6.0).clamp(110.0, 210.0);
                                let (r, resp) = ui.allocate_exact_size(vec2(tw, 34.0), Sense::click());
                                let h = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered() || on, 0.12);
                                ui.painter().rect_filled(r, 11.0, if on { mix(p.raised, p.hover, 0.4) } else { p.raised.gamma_multiply(0.7 * h) });
                                let ico = if d.bytes.is_some() { ic::FILE_PDF } else { ic::NOTEBOOK };
                                let c = if on { p.accent } else { p.dim };
                                ic::draw(ui.painter(), r.left_center() + vec2(20.0, 0.0), 18.0, ico, c, on as u8 as f32);
                                let mut job = text::LayoutJob::simple_singleline(d.title.clone(), medium(13.0), if on { p.text } else { p.dim });
                                job.wrap = text::TextWrapping::truncate_at_width(tw - 66.0);
                                let g = ui.fonts_mut(|f| f.layout_job(job));
                                ui.painter().galley(pos2(r.left() + 34.0, r.center().y - g.size().y / 2.0), g, p.text);
                                let xr = Rect::from_center_size(r.right_center() - vec2(17.0, 0.0), Vec2::splat(24.0));
                                let x = ui.interact(xr, resp.id.with("x"), Sense::click()).on_hover_text("Sekmeyi kapat (Ctrl+W)");
                                if x.hovered() {
                                    ui.painter().rect_filled(xr, 8.0, p.hover);
                                }
                                ic::draw(ui.painter(), xr.center(), 13.0, ic::X, p.dim, 0.0);
                                if x.clicked() {
                                    close = Some(i);
                                } else if resp.clicked() {
                                    go = Some(i);
                                } else if resp.middle_clicked() {
                                    close = Some(i);
                                }
                            }
                            if icon_btn(ui, p, ic::PLUS, "PDF aç (Ctrl+O)", false, true, 34.0).clicked() {
                                self.pick(ctx);
                            }
                        });
                    });
                });
                if let Some(i) = go {
                    self.switch(Some(i));
                }
                if let Some(i) = close {
                    self.close_doc(i);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    if icon_btn(ui, p, ic::GEAR_SIX, "Tablet ve kalem ayarları", self.settings_open, true, 38.0).clicked() {
                        self.settings_open ^= true;
                        driver::refresh(&self.driver, ctx);
                    }
                    if icon_btn(ui, p, ic::CORNERS_OUT, "Tam ekran (F11)", self.fullscreen, true, 38.0).clicked() {
                        self.fullscreen ^= true;
                        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
                    }
                    if icon_btn(ui, p, if self.st.night { ic::SUN } else { ic::MOON }, "Sayfayı karart (N)", self.st.night, true, 38.0).clicked() {
                        self.st.night ^= true;
                    }
                    if self.active.is_some() {
                        if self.exporting {
                            ui.add_sized([38.0, 24.0], Spinner::new());
                        } else if icon_btn(ui, p, ic::EXPORT, "Çözümlü PDF olarak kaydet (Ctrl+E)", false, true, 38.0).clicked() {
                            self.export_dialog(ctx);
                        }
                        let i = self.active.unwrap();
                        let f = &mut self.docs[i].find;
                        if icon_btn(ui, p, ic::MAGNIFYING_GLASS, "Metin ara (Ctrl+F)", f.open, true, 38.0).clicked() {
                            f.open ^= true;
                            f.focus = f.open;
                        }
                    }
                    if self.active.is_some() && icon_btn(ui, p, ic::VIDEO_CAMERA, "Video dersler (V)", self.video.open, true, 38.0).clicked() {
                        self.video_toggle(ctx);
                    }
                    self.timer_pill(ui, p);
                    // Ana ekranda kendi düğmesi var.
                    if self.active.is_some() && btn(ui, p, Some(ic::ARROWS_HORIZONTAL), "PDF eşitle", Look::Soft, 36.0).on_hover_text("Seçtiğin PDF'leri aynı ağdaki öbür bilgisayarlarına kaydet").clicked() {
                        self.open_sync();
                    }
                });
            });
        });
    }

    fn timer_pill(&mut self, ui: &mut Ui, p: &Pal) {
        let total = Duration::from_secs(self.st.timer_min as u64 * 60);
        let el = self.timer.elapsed();
        let over = self.timer.down && el >= total;
        let shown = if self.timer.down { if over { el - total } else { total - el } } else { el };
        let s = shown.as_secs();
        let t = format!("{}{:02}:{:02}", if over { "+" } else { "" }, s / 60, s % 60);
        let run = self.timer.since.is_some();
        if over && run && !std::mem::replace(&mut self.timer.rang, true) {
            self.toast("Süre doldu.", true);
        }
        if run {
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        }
        let col = if over { p.bad } else if run { p.text } else { p.dim };
        let m = icon_btn(ui, p, ic::CARET_DOWN, "Süre ayarı", false, true, 26.0);
        let (q, r) = ui.allocate_exact_size(vec2(96.0, 36.0), Sense::click());
        let h = ui.ctx().animate_bool_with_time(r.id.with("h"), r.hovered(), 0.12);
        ui.painter().rect_filled(q, 11.0, mix(p.raised, p.hover, h));
        ic::draw(ui.painter(), q.left_center() + vec2(20.0, 0.0), 18.0, if run { ic::PAUSE } else { ic::TIMER }, col, run as u8 as f32);
        ui.painter().text(q.left_center() + vec2(36.0, 0.0), Align2::LEFT_CENTER, t, bold(14.0), col);
        let r = r.on_hover_text("Başlat / duraklat. Ayar için yandaki ok.");
        if r.clicked() {
            self.timer.toggle();
        }
        Popup::menu(&m).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_width(230.0);
            let mut down = self.timer.down;
            if segmented(ui, p, &mut down, &[(false, "Kronometre"), (true, "Geri sayım")]) {
                self.timer = crate::app::Timer { down, ..Default::default() };
            }
            if down {
                ui.horizontal(|ui| {
                    ui.label("Süre");
                    ui.add(DragValue::new(&mut self.st.timer_min).range(1..=300).suffix(" dk"));
                    for m in [10, 40, 60, 120] {
                        if ui.small_button(m.to_string()).clicked() {
                            self.st.timer_min = m;
                        }
                    }
                });
            }
            if btn(ui, p, Some(ic::ARROW_COUNTER_CLOCKWISE), "Sıfırla", Look::Soft, 34.0).clicked() {
                self.timer = crate::app::Timer { down, ..Default::default() };
            }
        });
    }

    // ------------------------------------------------------------ başlangıç

    fn home(&mut self, ui: &mut Ui, p: &Pal) {
        let ctx = ui.ctx().clone();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let w = 1080.0f32.min(ui.available_width() - 56.0);
            ui.add_space(34.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - w) / 2.0);
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Kitaplık").font(title(36.0)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if btn(ui, p, Some(ic::ARROWS_HORIZONTAL), "PDF eşitle", Look::Main, 40.0).on_hover_text("Seçtiğin PDF'leri aynı ağdaki öbür bilgisayarlarına kaydet").clicked() {
                                self.open_sync();
                            }
                        });
                    });
                    ui.label(RichText::new("Eklediğin PDF'ler ve üstündeki çözümlerin burada kalır.").size(15.0).color(p.dim));
                    ui.add_space(14.0);
                    let cw = (w - 2.0 * 14.0) / 3.0;
                    let c = Color32::from_rgb;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 14.0;
                        if big_card(ui, p, cw, ic::PLUS, "PDF ekle", "Seç ya da buraya sürükle", c(10, 122, 255)).clicked() {
                            self.pick(&ctx);
                        }
                        if big_card(ui, p, cw, ic::NOTEBOOK, "Boş defter", "Karalama ve not için", c(255, 149, 0)).clicked() {
                            self.new_notebook();
                        }
                        if big_card(ui, p, cw, ic::GRADUATION_CAP, "Kalem eğitimi", "Tuşları ve modları dene", c(48, 176, 82)).clicked() {
                            self.start_tutorial();
                        }
                    });
                    ui.add_space(8.0);
                    // Kitaplar üçerli satırda
                    for sira in crate::dersler::DERSLER.chunks(3) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            for d in sira {
                                let [r, g, b] = d.tint;
                                if big_card(ui, p, cw, ic::BOOKS, d.name, d.sub, c(r, g, b)).clicked() {
                                    self.open_ders(&ctx, d);
                                }
                            }
                        });
                        ui.add_space(6.0);
                    }
                    self.video_home(ui, p, cw);
                    ui.add_space(8.0);
                    self.tablet_card(ui, p);
                    ui.add_space(16.0);
                    if !self.st.recents.is_empty() {
                        self.shelf(ui, p, w);
                    }
                    ui.add_space(30.0);
                });
            });
        });
    }

    /// Kitaplık rafı: ilk sayfaların önizlemeleri.
    fn shelf(&mut self, ui: &mut Ui, p: &Pal, w: f32) {
        let ctx = ui.ctx().clone();
        let n = ((w + 18.0) / 190.0).floor().max(2.0);
        let cw = (w - 18.0 * (n - 1.0)) / n;
        let (mut open, mut forget) = (None, None);
        ui.spacing_mut().item_spacing = vec2(18.0, 18.0);
        let list = self.st.recents.clone();
        for row in list.chunks(n as usize) {
            ui.horizontal(|ui| {
                for r in row {
                    let (q, resp) = ui.allocate_exact_size(vec2(cw, cw * 1.25 + 50.0), Sense::click());
                    if !ui.is_rect_visible(q) {
                        continue;
                    }
                    let h = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.14);
                    let pic = Rect::from_min_size(q.min, vec2(cw, cw * 1.25)).translate(vec2(0.0, -3.0 * h));
                    cover(ui.painter(), pic, self.previews.get(&ctx, &r.key), r.path.is_none(), p);
                    label(ui, &r.title, medium(14.0), p.text, pos2(q.min.x + 2.0, q.max.y - 38.0), cw - 4.0);
                    label(ui, &progress(r), FontId::proportional(12.5), p.dim, pos2(q.min.x + 2.0, q.max.y - 17.0), cw - 4.0);
                    let xr = Rect::from_center_size(pic.right_top() + vec2(-18.0, 18.0), Vec2::splat(28.0));
                    let x = ui.interact(xr, resp.id.with("x"), Sense::click()).on_hover_text("Listeden çıkar (notlar silinmez)");
                    if resp.hovered() || x.hovered() {
                        theme::plate(ui.painter(), xr, 14.0, p, 1.0);
                        ic::draw(ui.painter(), xr.center(), 13.0, ic::X, p.text, 0.0);
                    }
                    if x.clicked() {
                        forget = Some(r.key.clone());
                    } else if resp.on_hover_text(&r.title).clicked() {
                        open = Some(r.clone());
                    }
                }
            });
        }
        if let Some(k) = forget {
            self.forget(&k);
        }
        if let Some(r) = open {
            self.open_recent(&ctx, &r);
        }
    }

    /// Yan panelde kitaplık: önizleme, ad ve kalınan sayfa.
    fn library(&mut self, ui: &mut Ui, p: &Pal) {
        let ctx = ui.ctx().clone();
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
        let h = ctx.animate_bool_with_time(resp.id, resp.hovered(), 0.12);
        ui.painter().rect_filled(r, 12.0, mix(theme::soft(p), p.accent, 0.10 * h));
        let g = ui.painter().layout_no_wrap("PDF ekle".into(), medium(14.0), p.accent);
        let x = r.center().x - (g.size().x + 24.0) / 2.0;
        ic::draw(ui.painter(), pos2(x + 8.0, r.center().y), 17.0, ic::PLUS, p.accent, 0.0);
        ui.painter().galley(pos2(x + 24.0, r.center().y - g.size().y / 2.0), g, p.accent);
        if resp.on_hover_text("Birden çok dosya seçebilirsin; pencereye de sürükleyebilirsin").clicked() {
            self.pick(&ctx);
        }
        ui.add_space(2.0);
        let front = self.active.map(|i| self.docs[i].key.clone());
        let list = self.st.recents.clone();
        let (mut open, mut forget) = (None, None);
        ui.spacing_mut().item_spacing.y = 4.0;
        ScrollArea::vertical().id_salt("kitaplik").auto_shrink(false).show_rows(ui, 104.0, list.len(), |ui, rows| {
            for it in &list[rows] {
                let (r, resp) = ui.allocate_exact_size(vec2(w, 104.0), Sense::click());
                let on = front.as_ref() == Some(&it.key);
                let h = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
                ui.painter().rect_filled(r, 14.0, if on { theme::soft(p) } else { p.raised.gamma_multiply(h) });
                let pic = Rect::from_min_size(r.min + vec2(10.0, 9.0), vec2(64.0, 86.0));
                cover(ui.painter(), pic, self.previews.get(&ctx, &it.key), it.path.is_none(), p);
                let (x, tw) = (pic.max.x + 13.0, r.max.x - pic.max.x - 26.0);
                let mut j = text::LayoutJob::simple(it.title.clone(), medium(13.5), p.text, tw);
                j.wrap.max_rows = 2;
                j.wrap.break_anywhere = !it.title.contains(' ');
                let g = ui.fonts_mut(|f| f.layout_job(j));
                let y = r.min.y + 13.0;
                ui.painter().galley(pos2(x, y), g.clone(), p.text);
                label(ui, &progress(it), FontId::proportional(12.0), p.dim, pos2(x, y + g.size().y + 5.0), tw);
                if it.pages > 1 {
                    let bar = Rect::from_min_size(pos2(x, r.max.y - 17.0), vec2(tw, 4.0));
                    ui.painter().rect_filled(bar, 2.0, p.hover);
                    let f = (it.page + 1) as f32 / it.pages as f32;
                    ui.painter().rect_filled(bar.with_max_x(bar.min.x + (tw * f).max(4.0)), 2.0, p.accent);
                }
                let xr = Rect::from_center_size(r.right_top() + vec2(-15.0, 15.0), Vec2::splat(24.0));
                let xb = ui.interact(xr, resp.id.with("x"), Sense::click()).on_hover_text("Listeden çıkar (notlar silinmez)");
                if resp.hovered() || xb.hovered() {
                    theme::plate(ui.painter(), xr, 12.0, p, 1.0);
                    ic::draw(ui.painter(), xr.center(), 12.0, ic::X, p.text, 0.0);
                }
                if xb.clicked() {
                    forget = Some(it.key.clone());
                } else if resp.on_hover_text(&it.title).clicked() {
                    open = Some(it.clone());
                }
            }
        });
        if let Some(k) = forget {
            self.forget(&k);
        } else if let Some(r) = open {
            self.open_recent(&ctx, &r);
        }
    }

    fn tablet_card(&mut self, ui: &mut Ui, p: &Pal) {
        let s = self.driver.lock().unwrap().clone();
        theme::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let ok = s.running;
                let c = if ok { p.good } else { p.dim };
                let (r, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
                badge(ui.painter(), r, ic::PEN_NIB, c);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let name = s.model.as_deref().map_or("Tablet".into(), |m| format!("XP-Pen {m}"));
                    ui.label(RichText::new(name).font(bold(15.0)));
                    let t = match (s.checked, &s.exe, s.running) {
                        (false, ..) => "Denetleniyor…".into(),
                        (_, None, _) => "XP-Pen sürücüsü kurulu değil.".into(),
                        (_, _, false) => "Sürücü kurulu ama çalışmıyor.".into(),
                        _ => format!("Sürücü çalışıyor · {}", self.pen_source()),
                    };
                    ui.label(RichText::new(t).color(p.dim).size(13.0));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !self.settings_open && btn(ui, p, Some(ic::SLIDERS_HORIZONTAL), "Kalemi ayarla", Look::Soft, 36.0).clicked() {
                        self.settings_open = true;
                    }
                    if let (false, Some(e)) = (s.running, &s.exe) {
                        if btn(ui, p, None, "Sürücüyü başlat", Look::Main, 36.0).clicked() {
                            if let Err(e) = driver::open_panel(e) {
                                self.toast(format!("Sürücü açılamadı: {e}"), true);
                            }
                            driver::refresh(&self.driver, ui.ctx());
                        }
                    }
                });
            });
        });
    }

    // ------------------------------------------------------------ eşitleme

    fn sync_window(&mut self, ctx: &Context, p: &Pal) {
        if !self.sync.open {
            return;
        }
        let peers = self.sync.finder.as_ref().map(|f| f.peers()).unwrap_or_default();
        let known = self.st.sync_known.clone();
        let to: Vec<_> = peers.iter().filter(|q| *self.sync.targets.get(&q.id).unwrap_or(&known.contains(&q.id))).cloned().collect();
        let busy = self.sync.jobs.iter().any(|j| j.busy());
        let mut open = true;
        let sz = ctx.content_rect();
        let h = (sz.height() - 250.0).clamp(180.0, 420.0);
        ctx.layer_painter(LayerId::new(Order::Middle, Id::new("esit-perde"))).rect_filled(sz, 0.0, Color32::from_black_alpha(90));
        Window::new("esitle").title_bar(false).resizable(false).order(Order::Foreground).frame(theme::float(p).fill(p.group).inner_margin(20).corner_radius(26)).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            ui.set_width(700.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("PDF eşitle").font(title(24.0)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    open = !icon_btn(ui, p, ic::X, "Kapat (Esc)", false, true, 36.0).clicked();
                });
            });
            ui.label(RichText::new("Seçtiklerin, üstündeki notlarla birlikte bu bilgisayardan öbürlerine kaydedilir.").size(13.5).color(p.dim));
            ui.add_space(8.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                ui.vertical(|ui| {
                    ui.set_width(390.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("PDF seç").font(bold(15.0)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let all = self.st.recents.iter().all(|r| self.sync.picked.contains(&r.key));
                            if btn(ui, p, None, if all { "Seçimi kaldır" } else { "Tümünü seç" }, Look::Ghost, 30.0).clicked() {
                                self.sync.picked = if all { Default::default() } else { self.st.recents.iter().map(|r| r.key.clone()).collect() };
                            }
                        });
                    });
                    if self.st.recents.is_empty() {
                        ui.label(RichText::new("Kitaplığın boş. Önce PDF ekle.").color(p.dim));
                    }
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ScrollArea::vertical().id_salt("esit-pdf").auto_shrink(false).max_height(h).show_rows(ui, 48.0, self.st.recents.len(), |ui, rows| {
                        for r in &self.st.recents[rows] {
                            let on = self.sync.picked.contains(&r.key);
                            let ico = if r.path.is_some() { ic::FILE_PDF } else { ic::NOTEBOOK };
                            if pick_row(ui, p, ico, &r.title, &progress(r), on).clicked() && !self.sync.picked.remove(&r.key) {
                                self.sync.picked.insert(r.key.clone());
                            }
                        }
                    });
                });
                ui.vertical(|ui| {
                    ui.set_width(296.0);
                    ui.horizontal(|ui| {
                        ui.set_min_height(30.0);
                        ui.label(RichText::new("Nereye").font(bold(15.0)));
                        ui.add(Spinner::new().size(14.0).color(p.dim));
                    });
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for q in &peers {
                        let on = to.iter().any(|t| t.id == q.id);
                        let sub = if known.contains(&q.id) { "Daha önce gönderdin" } else { "Aynı ağda" };
                        if pick_row(ui, p, ic::HOUSE, &q.name, sub, on).clicked() {
                            self.sync.targets.insert(q.id.clone(), !on);
                        }
                    }
                    if peers.is_empty() {
                        ui.label(RichText::new("Bilgisayar aranıyor. Öbür bilgisayarda da Rablet'i aç ve bir kez “PDF eşitle”ye bas; ikisi aynı ağda olsun.").size(13.0).color(p.dim));
                    }
                    ui.add_space(6.0);
                    for j in &self.sync.jobs {
                        use crate::sync::Stage;
                        let (t, c) = match j.now() {
                            Stage::Connecting => ("bağlanıyor…".into(), p.dim),
                            Stage::Code(c) => (format!("orada “Kabul et”e bas. Kod: {c}"), p.accent),
                            Stage::Sending(f) => (format!("gönderiliyor %{:.0}", f * 100.0), p.accent),
                            Stage::Done(n) => (format!("{n} belge kaydedildi"), p.good),
                            Stage::Failed(e) => (e, p.bad),
                        };
                        ui.label(RichText::new(format!("{}: {t}", j.peer)).font(medium(13.5)).color(c));
                    }
                    ui.add_space(6.0);
                    toggle(ui, p, &mut self.st.sync_on, "Bu bilgisayar da PDF alsın");
                    ui.label(RichText::new("Windows izin sorarsa “Özel ağlar” için izin ver.").size(12.5).color(p.dim));
                });
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let n = self.st.recents.iter().filter(|r| self.sync.picked.contains(&r.key)).count();
                let t = match (n, to.len()) {
                    (0, _) => "Önce PDF seç.".to_string(),
                    (_, 0) => format!("{n} belge seçili. Şimdi bilgisayar seç."),
                    (_, k) => format!("{n} belge, {k} bilgisayar. Oradaki eski notların yedeği alınır."),
                };
                ui.label(RichText::new(t).size(13.0).color(p.dim));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_enabled_ui(n > 0 && !to.is_empty() && !busy, |ui| {
                        if btn(ui, p, Some(ic::EXPORT), "Eşitle", Look::Main, 40.0).clicked() {
                            self.sync_send(ctx, &to);
                        }
                    });
                });
            });
        });
        self.sync.open = open && !ctx.input(|i| i.key_pressed(Key::Escape));
    }

    /// Başka bir bilgisayar ilk kez PDF göndermek istiyor.
    fn sync_ask(&mut self, ctx: &Context, p: &Pal) {
        let Some(a) = &self.sync.ask else { return };
        let (name, code, n) = (a.from.name.clone(), a.code.clone(), a.count);
        let mut yes = None;
        ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("izin-perde"))).rect_filled(ctx.content_rect(), 0.0, Color32::from_black_alpha(90));
        Window::new("esit-izin").title_bar(false).resizable(false).order(Order::Tooltip).frame(theme::float(p).fill(p.group).inner_margin(22).corner_radius(26)).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(RichText::new(format!("{name} PDF göndermek istiyor")).font(bold(18.0)));
            ui.label(RichText::new(format!("{n} belge ve notları bu bilgisayara kaydedilecek. Kod öbür ekrandakiyle aynıysa kabul et; sonraki seferlerde sorulmaz.")).color(p.dim));
            ui.vertical_centered(|ui| ui.label(RichText::new(code).font(title(34.0)).color(p.accent)));
            ui.horizontal(|ui| {
                if btn(ui, p, Some(ic::CHECK), "Kabul et", Look::Main, 40.0).clicked() {
                    yes = Some(true);
                }
                if btn(ui, p, None, "Reddet", Look::Soft, 40.0).clicked() {
                    yes = Some(false);
                }
            });
        });
        if let Some(y) = yes {
            self.sync_answer(y);
        }
    }

    fn waiting(&mut self, ui: &mut Ui, p: &Pal, i: usize) {
        let State::Password { wrong } = self.docs[i].state else {
            ui.centered_and_justified(|ui| ui.add(Spinner::new().size(34.0).color(p.accent)));
            return;
        };
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.3);
            ui.label(RichText::new("Bu PDF parolalı").font(bold(22.0)));
            ui.label(RichText::new(if wrong { "Parola yanlış, yeniden dene." } else { "Açmak için parolayı yaz." }).color(if wrong { p.bad } else { p.dim }));
            let r = ui.add(TextEdit::singleline(&mut self.docs[i].pw_input).password(true).desired_width(240.0).margin(vec2(10.0, 8.0)));
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if btn(ui, p, None, "Aç", Look::Main, 38.0).clicked() || enter {
                self.unlock(i);
            }
        });
    }

    // ------------------------------------------------------------ yan panel

    fn sidebar(&mut self, ctx: &Context, p: &Pal) {
        let i = self.active.unwrap();
        let frame = Frame::new().fill(p.bar).inner_margin(10);
        SidePanel::left("yan").show_separator_line(false).exact_width(272.0).resizable(false).frame(frame).show(ctx, |ui| {
            let mut tab = self.side;
            segmented(ui, p, &mut tab, &[(SideTab::Library, "PDF'ler"), (SideTab::Pages, "Sayfalar"), (SideTab::Outline, "İçerik"), (SideTab::Flags, "İşaretli")]);
            self.side = tab;
            ui.add_space(4.0);
            let mut go = None;
            match self.side {
                SideTab::Library => self.library(ui, p),
                SideTab::Pages => {
                    self.page_bar(ui, p, i);
                    go = self.thumbs(ui, p, i);
                }
                SideTab::Outline => {
                    let d = &self.docs[i];
                    if d.outline.is_empty() {
                        ui.label(RichText::new("Bu PDF'te içindekiler listesi yok.").color(p.dim));
                    }
                    ScrollArea::vertical().auto_shrink(false).show_rows(ui, 30.0, d.outline.len(), |ui, rows| {
                        for o in &d.outline[rows] {
                            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                            if resp.hovered() {
                                ui.painter().rect_filled(r, 7.0, p.hover);
                            }
                            let x = 8.0 + o.depth as f32 * 12.0;
                            let mut j = text::LayoutJob::simple_singleline(o.title.clone(), FontId::proportional(13.5), if o.depth == 0 { p.text } else { p.dim });
                            j.wrap = text::TextWrapping::truncate_at_width(r.width() - x - 6.0);
                            let g = ui.fonts_mut(|f| f.layout_job(j));
                            ui.painter().galley(pos2(r.left() + x, r.center().y - g.size().y / 2.0), g, p.text);
                            if resp.on_hover_text(&o.title).clicked() {
                                go = d.pages.iter().position(|q| q.src == Source::Pdf(o.page));
                            }
                        }
                    });
                }
                SideTab::Flags => {
                    let d = &self.docs[i];
                    let v: Vec<usize> = (0..d.pages.len()).filter(|k| d.pages[*k].flag).collect();
                    if v.is_empty() {
                        ui.label(RichText::new("Sonra döneceğin sayfaları sağ alttaki bayrakla ya da F tuşuyla işaretle.").color(p.dim));
                    }
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                        for k in v {
                            if btn(ui, p, Some(ic::FLAG), &format!("{}. sayfa", k + 1), Look::Soft, 38.0).clicked() {
                                go = Some(k);
                            }
                        }
                    });
                }
            }
            if let Some(k) = go {
                self.act(Do::Goto(k));
            }
        });
    }

    /// Sayfalar listesinin üstü: seçili sayfaya ekleme, çoğaltma, silme ve kâğıt türü.
    fn page_bar(&mut self, ui: &mut Ui, p: &Pal, i: usize) {
        let mut op = None;
        let (c, n) = (self.docs[i].cur, self.docs[i].pages.len());
        let paper = if let Source::Blank(k) = self.docs[i].pages[c].src { Some(k) } else { None };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if btn(ui, p, Some(ic::FILE_PLUS), "Sayfa ekle", Look::Main, 36.0).on_hover_text("Seçili sayfanın arkasına ekler").clicked() {
                op = Some(PageOp::After(c));
            }
            if icon_btn(ui, p, ic::COPY_SIMPLE, "Seçili sayfayı çoğalt", false, paper.is_some(), 36.0).clicked() && paper.is_some() {
                op = Some(PageOp::Twin(c));
            }
            let del = paper.is_some() && n > 1;
            if icon_btn(ui, p, ic::TRASH, "Seçili sayfayı sil", false, del, 36.0).clicked() && del {
                op = Some(PageOp::Delete(c));
            }
        });
        if let Some(mut k) = paper {
            if segmented(ui, p, &mut k, &Paper::ALL) {
                op = Some(PageOp::Paper(Some(c), k));
            }
            let mixed = self.docs[i].pages.iter().any(|q| matches!(q.src, Source::Blank(x) if x != k));
            if mixed && btn(ui, p, None, "Bu kâğıdı bütün sayfalara uygula", Look::Ghost, 30.0).clicked() {
                op = Some(PageOp::Paper(None, k));
            }
        } else {
            ui.label(RichText::new("PDF'in kendi sayfaları yerinde kalır; eklediğin sayfaları sürükleyebilirsin.").size(12.0).color(p.dim));
        }
        ui.add_space(4.0);
        if let Some(op) = op {
            self.page_op(i, op);
        }
    }

    pub fn page_op(&mut self, i: usize, op: PageOp) {
        let single = self.st.single_page;
        let d = &mut self.docs[i];
        let was = d.pages[d.cur].id;
        let mut to = None;
        match op {
            PageOp::Before(k) => {
                d.insert_before(k, self.st.paper);
                to = Some(k);
            }
            PageOp::After(k) => {
                d.insert_blank(k, self.st.paper);
                to = Some(k + 1);
            }
            PageOp::Twin(k) => {
                d.duplicate_blank(k);
                to = Some(k + 1);
            }
            PageOp::Delete(k) => {
                d.delete_blank(k);
                self.toast("Sayfa silindi. Geri almak için Ctrl+Z.", false);
            }
            PageOp::Paper(k, paper) => {
                d.set_paper(k, paper);
                self.st.paper = paper;
            }
            PageOp::Move(a, b) => {
                to = Some(d.move_page(a, b));
            }
        }
        let d = &mut self.docs[i];
        d.cur = d.cur.min(d.pages.len() - 1);
        d.relayout(single);
        // Başka bir sayfa değiştiyse okunan sayfa ekranda kalsın.
        let to = to.or_else(|| d.page_index(was).filter(|k| *k != d.cur));
        if let Some(k) = to {
            self.act(Do::Goto(k));
            self.scroll_thumb = true;
        }
    }

    fn thumbs(&mut self, ui: &mut Ui, p: &Pal, i: usize) -> Option<usize> {
        let mut op = None;
        let d = &mut self.docs[i];
        let (w, night) = (168.0, self.st.night);
        let ppp = ui.ctx().pixels_per_point();
        let hs: Vec<f32> = (0..d.pages.len()).map(|k| (w * d.pages[k].h / d.page_w(k)).min(300.0) + 30.0).collect();
        let total: f32 = hs.iter().sum();
        let mut go = None;
        let mut want = vec![];
        let jump = std::mem::take(&mut self.scroll_thumb);
        ScrollArea::vertical().auto_shrink(false).show_viewport(ui, |ui, view| {
            let (all, _) = ui.allocate_exact_size(vec2(ui.available_width(), total), Sense::hover());
            // Sürüklenen sayfa ve bırakılacağı aralık
            let held = ui.ctx().dragged_id().and_then(|id| (0..d.pages.len()).find(|k| d.loose(*k) && ui.id().with(("su", d.pages[*k].id)) == id));
            let ptr = ui.input(|i| i.pointer.interact_pos());
            let mut slot = 0;
            let mut line = all.min.y + 1.0;
            let mut y = 0.0;
            for (k, h) in hs.iter().enumerate() {
                if ptr.is_some_and(|q| q.y > all.min.y + y + h / 2.0) {
                    slot = k + 1;
                    line = all.min.y + y + h;
                }
                let cell = Rect::from_min_size(all.min + vec2(0.0, y), vec2(all.width(), *h));
                let vis = y + h >= view.min.y && y <= view.max.y;
                y += h;
                let cur = k == d.cur;
                if cur && jump {
                    ui.scroll_to_rect(cell, Some(Align::Center));
                }
                if !vis {
                    continue;
                }
                let r = Rect::from_min_size(pos2(cell.center().x - w / 2.0, cell.min.y + 4.0), vec2(w, h - 30.0));
                let mut resp = ui.interact(cell, ui.id().with(("kr", d.pages[k].id)), Sense::click());
                let loose = d.loose(k);
                if loose {
                    // Yalnız resmin üstü sürükler; yanındaki boşluk listeyi kaydırmaya kalır.
                    let g = ui.interact(r, ui.id().with(("su", d.pages[k].id)), Sense::click_and_drag());
                    if g.drag_stopped() && slot != k && slot != k + 1 {
                        op = Some(PageOp::Move(k, slot));
                    }
                    resp = resp | g;
                }
                resp.context_menu(|ui| {
                    ui.set_width(210.0);
                    for (icon, t, o, on) in [
                        (ic::FILE_PLUS, "Önüne sayfa ekle", PageOp::Before(k), true),
                        (ic::FILE_PLUS, "Arkasına sayfa ekle", PageOp::After(k), true),
                        (ic::COPY_SIMPLE, "Çoğalt", PageOp::Twin(k), loose),
                        (ic::TRASH, "Sil", PageOp::Delete(k), loose && hs.len() > 1),
                    ] {
                        if on && btn(ui, p, Some(icon), t, Look::Ghost, 36.0).clicked() {
                            op = Some(o);
                            ui.close();
                        }
                    }
                });
                let paint = ui.painter().with_clip_rect(ui.clip_rect());
                paint.add(theme::shadow(p).as_shape(r, 3.0));
                paint.rect_filled(r, 3.0, if night { crate::worker::night([255; 3]) } else { Color32::WHITE });
                if let Source::Pdf(n) = d.pages[k].src {
                    let key = thumb_key(d.id, &d.pages[k], n, THUMB_PX as f32, night);
                    let have = d.thumbs.get(&n);
                    if have.map(|t| t.0) != Some(key) {
                        want.push(key);
                    }
                    if let Some((_, t)) = have {
                        let pr = Rect::from_min_size(r.min, vec2(r.width() / (1.0 + d.margin), r.height()));
                        paint.image(t.id(), pr, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
                    }
                }
                let z = r.width() / d.page_w(k);
                let inner = paint.with_clip_rect(r.intersect(ui.clip_rect()));
                if let Source::Blank(kind) = d.pages[k].src {
                    let col = if night { Color32::from_rgb(52, 58, 68) } else { Color32::from_rgb(214, 222, 232) };
                    let mut m = Mesh::default();
                    for (n, q) in paper_rects(kind, d.page_w(k), d.pages[k].h).into_iter().enumerate() {
                        // Küçük boyda noktaların yarısı yeter.
                        if kind == Paper::Dots && n % 2 == 1 {
                            continue;
                        }
                        let c = r.min + vec2(q[0] + q[2], q[1] + q[3]) * z / 2.0;
                        m.add_colored_rect(Rect::from_center_size(c, (vec2(q[2] - q[0], q[3] - q[1]) * z).max(Vec2::splat(0.8))), col);
                    }
                    inner.add(egui::Shape::mesh(m));
                }
                d.paint_pics(&inner, k, r.min, z);
                let c = d.thumb_ink.entry(d.pages[k].id).or_default();
                c.update(&d.pages[k], z, ppp, night, true);
                for (col, tris) in &c.hl {
                    // Küçük boyda gerçek karışım gerekmez; saydam dolgu yeter.
                    let col = Color32::from_rgba_unmultiplied(col[0], col[1], col[2], 130);
                    let mut m = Mesh::default();
                    for (n, v) in tris.iter().enumerate() {
                        m.colored_vertex(r.min + vec2(v[0], v[1]), col);
                        m.indices.push(n as u32);
                    }
                    paint.with_clip_rect(r.intersect(ui.clip_rect())).add(egui::Shape::mesh(m));
                }
                if let Some(m) = c.mesh_at(r.min, z) {
                    paint.with_clip_rect(r.intersect(ui.clip_rect())).add(egui::Shape::Mesh(m));
                }
                let st = if cur { Stroke::new(3.0, p.accent) } else { Stroke::new(1.0, if resp.hovered() { p.dim } else { p.line }) };
                paint.rect_stroke(r, 3.0, st, StrokeKind::Outside);
                let col = if cur { p.accent } else { p.dim };
                if d.pages[k].flag {
                    ic::draw(&paint, pos2(cell.center().x + 20.0, cell.max.y - 13.0), 14.0, ic::FLAG, p.flag, 1.0);
                }
                let lbl = (k + 1).to_string();
                paint.text(pos2(cell.center().x, cell.max.y - 13.0), Align2::CENTER_CENTER, lbl, FontId::proportional(12.0), col);
                if resp.clicked() {
                    go = Some(k);
                }
                if held == Some(k) {
                    paint.rect_filled(r, 3.0, p.bar.gamma_multiply(0.6));
                }
            }
            if let (Some(k), Some(q)) = (held, ptr) {
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                let clip = ui.clip_rect();
                let paint = ui.painter().with_clip_rect(clip);
                if slot != k && slot != k + 1 {
                    let x = Rangef::new(all.center().x - w / 2.0, all.center().x + w / 2.0);
                    paint.hline(x, line, Stroke::new(4.0, p.accent));
                }
                let g = Rect::from_center_size(q, vec2(118.0, 38.0));
                theme::plate(&paint, g, 14.0, p, 1.0);
                paint.text(g.center(), Align2::CENTER_CENTER, format!("{}. sayfa", k + 1), bold(14.0), p.text);
                // Kenara gelince liste kendiliğinden kayar.
                let near = (clip.min.y + 50.0 - q.y).max(0.0) - (q.y - clip.max.y + 50.0).max(0.0);
                if near != 0.0 {
                    ui.scroll_with_delta(vec2(0.0, near.clamp(-50.0, 50.0) * 0.3));
                    ui.ctx().request_repaint();
                }
            }
        });
        if d.thumb_ink.len() > 80 {
            d.thumb_ink.clear();
        }
        *THUMB_WANT.lock().unwrap() = want;
        if let Some(op) = op {
            self.page_op(i, op);
        }
        go
    }

    // ------------------------------------------------------------ yüzen araçlar

    /// Sol rıhtım: kalemler yatık durur, seçilen öne çıkar; uçları seçili mürekkebin rengindedir.
    fn dock(&mut self, ctx: &Context, p: &Pal) {
        let s = self.canvas.safe;
        let i = self.active.unwrap();
        let (cu, cr) = (self.docs[i].hist.can_undo(), self.docs[i].hist.can_redo());
        let mut act = None;
        let low = s.height() < 620.0;
        let (th, sz) = if low { (38.0, 36.0) } else { (48.0, 44.0) };
        const W: f32 = 78.0;
        Area::new("rihtim".into()).pivot(Align2::LEFT_CENTER).fixed_pos(pos2(s.min.x - PAD.0.x + 12.0, s.center().y - if low { 26.0 } else { 0.0 })).show(ctx, |ui| {
            theme::float(p).corner_radius(24).inner_margin(Margin::symmetric(0, 8)).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
                ui.set_width(W);
                let ink = self.st.pen_color;
                for (t, tip, c) in [
                    (Tool::Pen, "Kalem (P)", ink),
                    (Tool::Highlighter, "Fosforlu kalem (H)", self.st.hl_color),
                    (Tool::Eraser, "Silgi (E)", ink),
                    (Tool::Shape, "Şekil: çizgi, ok, dikdörtgen, elips (S)", ink),
                    (Tool::Lasso, "Kement: seç, taşı, boyutlandır (L)", ink),
                ] {
                    let on = self.st.tool == t;
                    let (r, resp) = ui.allocate_exact_size(vec2(W, th), Sense::click());
                    let k = ctx.animate_bool_with_time(resp.id.with("s"), on, 0.18);
                    let h = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered() && !on, 0.12);
                    let e = 1.0 - (1.0 - k).powi(3);
                    // Zemin çubuğu seçileni bir bakışta belli eder.
                    if e > 0.0 {
                        ui.painter().rect_filled(Rect::from_min_max(r.min + vec2(6.0, 1.0), r.max - vec2(6.0, 1.0)), 14.0, theme::soft(p).gamma_multiply(e));
                    }
                    let q = ui.painter().with_clip_rect(r.expand2(vec2(0.0, 4.0)));
                    let x = r.left() + 47.0 + 21.0 * e + 5.0 * h;
                    ic::tool_art(&q, t, c, pos2(x, r.center().y), th * 0.74);
                    resp.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, on, tip));
                    if resp.on_hover_text(tip).clicked() {
                        act = Some(Do::Tool(t));
                    }
                }
                let (r, _) = ui.allocate_exact_size(vec2(W, 9.0), Sense::hover());
                ui.painter().hline(r.x_range().shrink(16.0), r.center().y, Stroke::new(1.0, p.line));
                ui.vertical_centered(|ui| {
                    if icon_btn(ui, p, ic::HAND, "Gezinme: kaydır, yakınlaştır (M)", self.st.tool == Tool::Hand, true, sz).clicked() {
                        act = Some(Do::Tool(Tool::Hand));
                    }
                    if icon_btn(ui, p, ic::ARROW_U_UP_LEFT, "Geri al (Ctrl+Z)", false, cu, sz).clicked() && cu {
                        act = Some(Do::Undo);
                    }
                    if icon_btn(ui, p, ic::ARROW_U_UP_RIGHT, "Yinele (Ctrl+Y)", false, cr, sz).clicked() && cr {
                        act = Some(Do::Redo);
                    }
                });
            });
        });
        if let Some(a) = act {
            self.act(a);
        }
    }

    /// Hazır kalınlıklar gerçek kalınlıklarını gösteren kıvrımlarla seçilir.
    fn widths(ui: &mut Ui, p: &Pal, v: &mut f32, presets: [f32; 4], range: std::ops::RangeInclusive<f32>, dots: bool) {
        for (k, w) in presets.into_iter().enumerate() {
            let on = (*v - w).abs() < 0.05;
            let (r, resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
            let h = ui.ctx().animate_bool_with_time(resp.id, on || resp.hovered(), 0.12);
            ui.painter().rect_filled(r, 11.0, if on { theme::soft(p) } else { p.hover.gamma_multiply(h) });
            let c = if on { p.accent } else { p.text };
            let t = 1.4 + k as f32 * 1.5;
            if dots {
                ui.painter().circle_stroke(r.center(), 3.5 + k as f32 * 2.6, Stroke::new(1.8, c));
            } else {
                let q = r.center();
                let pts = [q + vec2(-9.0, 4.0), q + vec2(-3.0, -12.0), q + vec2(3.0, 12.0), q + vec2(9.0, -4.0)];
                ui.painter().add(epaint::CubicBezierShape::from_points_stroke(pts, false, Color32::TRANSPARENT, Stroke::new(t, c)));
                ui.painter().circle_filled(pts[0], t / 2.0, c);
                ui.painter().circle_filled(pts[3], t / 2.0, c);
            }
            if resp.on_hover_text(format!("{w} pt")).clicked() {
                *v = w;
            }
        }
        slider(ui, p, v, range, true, 112.0).on_hover_text("Kalınlık ( [ ve ] )");
    }

    /// Renk düğmeleri; palet seçili rengi değiştirir.
    fn colors(ui: &mut Ui, p: &Pal, list: &mut [[u8; 3]], cur: &mut [u8; 3]) {
        for c in list.iter() {
            if swatch(ui, p, *c, c == cur, 34.0).clicked() {
                *cur = *c;
            }
        }
        let b = icon_btn(ui, p, ic::PALETTE, "Seçili rengi değiştir", false, true, 36.0);
        Popup::menu(&b).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.spacing_mut().slider_width = 220.0;
            let old = *cur;
            let mut c = Color32::from_rgb(old[0], old[1], old[2]);
            if color_picker::color_picker_color32(ui, &mut c, color_picker::Alpha::Opaque) {
                *cur = [c.r(), c.g(), c.b()];
                if let Some(x) = list.iter_mut().find(|x| **x == old) {
                    *x = *cur;
                }
            }
        });
    }

    fn options(&mut self, ctx: &Context, p: &Pal) {
        let s = self.canvas.safe;
        let i = self.active.unwrap();
        let has_clip = !self.canvas.clipboard.is_empty();
        Area::new("secenek".into()).pivot(Align2::CENTER_TOP).fixed_pos(pos2(s.center().x, s.min.y - PAD.0.y + 11.0)).show(ctx, |ui| {
            theme::float(p).corner_radius(26).inner_margin(Margin::symmetric(14, 5)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(40.0);
                    ui.spacing_mut().item_spacing.x = 3.0;
                    let st = &mut self.st;
                    match st.tool {
                        Tool::Pen => {
                            Self::colors(ui, p, &mut st.pen_colors, &mut st.pen_color);
                            ui.separator();
                            Self::widths(ui, p, &mut st.pen_w, [0.8, 1.6, 2.8, 4.5], 0.4..=12.0, false);
                        }
                        Tool::Highlighter => {
                            Self::colors(ui, p, &mut st.hl_colors, &mut st.hl_color);
                            ui.separator();
                            Self::widths(ui, p, &mut st.hl_w, [8.0, 13.0, 20.0, 30.0], 4.0..=50.0, false);
                        }
                        Tool::Eraser => {
                            segmented(ui, p, &mut st.erase_whole, &[(false, "Değdiği yeri"), (true, "Tüm çizgiyi")]);
                            ui.separator();
                            Self::widths(ui, p, &mut st.eraser_w, [9.0, 16.0, 30.0, 54.0], 5.0..=80.0, true);
                            ui.separator();
                            let d = &mut self.docs[i];
                            let any = !d.pages[d.cur].strokes.is_empty();
                            if any && btn(ui, p, Some(ic::TRASH), "Sayfayı temizle", Look::Ghost, 36.0).clicked() {
                                let c = d.cur;
                                d.hist.before_strokes(&d.pages[c]);
                                d.pages[c].strokes.clear();
                                d.sel = None;
                                d.changed(c);
                                self.toast("Sayfa temizlendi. Geri almak için Ctrl+Z.", false);
                            }
                        }
                        Tool::Shape => {
                            for (k, icon, t) in SHAPES {
                                if icon_btn(ui, p, icon, t, st.shape == k, true, 36.0).clicked() {
                                    st.shape = k;
                                }
                            }
                            ui.separator();
                            Self::colors(ui, p, &mut st.pen_colors, &mut st.pen_color);
                            ui.separator();
                            Self::widths(ui, p, &mut st.pen_w, [0.8, 1.6, 2.8, 4.5], 0.4..=12.0, false);
                        }
                        Tool::Lasso => {
                            ui.label(RichText::new("Çevresini çiz ya da çizgiye dokun").color(p.dim));
                            if has_clip && btn(ui, p, Some(ic::COPY), "Yapıştır", Look::Soft, 34.0).clicked() {
                                let c = self.canvas.clipboard.clone();
                                let d = &mut self.docs[i];
                                let (cur, at) = (d.cur, d.to_content(s, s.center()));
                                let o = d.layout[cur].min.to_vec2();
                                d.paste(cur, &c, Some(at - o));
                            }
                        }
                        Tool::Hand => {
                            ui.label(RichText::new("Kalemle sürükle · basılı tut: 1. tuş yakınlaştırır, 2. tuş uzaklaştırır · çıkmak için 2. tuşa kısa bas").color(p.dim));
                        }
                    }
                });
            });
        });
    }

    fn pager(&mut self, ctx: &Context, p: &Pal) {
        let s = self.canvas.safe;
        let i = self.active.unwrap();
        let mut acts = vec![];
        Area::new("sayfa".into()).pivot(Align2::RIGHT_BOTTOM).fixed_pos(pos2(s.max.x + PAD.1.x - 12.0, s.max.y)).show(ctx, |ui| {
            theme::float(p).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
                let d = &mut self.docs[i];
                let n = d.pages.len();
                ui.vertical_centered(|ui| {
                    ui.set_width(50.0);
                    if icon_btn(ui, p, ic::CARET_UP, "Önceki sayfa (←)", false, d.cur > 0 || d.to_screen(s, d.layout[d.cur].min).y < s.min.y - 2.0, 48.0).clicked() {
                        acts.push(Do::Prev);
                    }
                    let mut v = d.cur + 1;
                    ui.spacing_mut().interact_size = vec2(46.0, 28.0);
                    ui.spacing_mut().button_padding = vec2(2.0, 2.0);
                    if ui.add(DragValue::new(&mut v).range(1..=n).speed(0.08).update_while_editing(false)).on_hover_text("Sayfaya git: dokunup numara yaz").changed() {
                        acts.push(Do::Goto(v - 1));
                    }
                    ui.label(RichText::new(format!("/ {n}")).size(12.0).color(p.dim));
                    if icon_btn(ui, p, ic::CARET_DOWN, "Sonraki sayfa (→)", false, d.cur + 1 < n, 48.0).clicked() {
                        acts.push(Do::Next);
                    }
                    let (r, _) = ui.allocate_exact_size(vec2(44.0, 5.0), Sense::hover());
                    ui.painter().hline(r.x_range().shrink(6.0), r.center().y, Stroke::new(1.0, p.line));
                    if icon_btn(ui, p, ic::FLAG, "Sonra dön diye işaretle (F)", d.pages[d.cur].flag, true, 42.0).clicked() {
                        acts.push(Do::Flag);
                    }
                    let more = icon_btn(ui, p, ic::FILE_PLUS, "Boş sayfa ve yazı alanı", false, true, 42.0);
                    Popup::menu(&more).align(RectAlign::LEFT_END).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                        ui.set_width(290.0);
                        ui.label(RichText::new("Araya boş sayfa").font(bold(14.0)));
                        segmented(ui, p, &mut self.st.paper, &Paper::ALL);
                        ui.horizontal(|ui| {
                            if btn(ui, p, Some(ic::FILE_PLUS), "Sonrasına ekle", Look::Main, 36.0).clicked() {
                                acts.push(Do::AddBlank);
                                ui.close();
                            }
                            let blank = matches!(d.pages[d.cur].src, Source::Blank(_)) && n > 1;
                            if blank && btn(ui, p, Some(ic::TRASH), "Bu sayfayı sil", Look::Soft, 36.0).clicked() {
                                d.delete_blank(d.cur);
                                ui.close();
                            }
                        });
                        ui.separator();
                        ui.label(RichText::new("Sayfa yanında yazı alanı").font(bold(14.0)));
                        let mut m = (d.margin * 100.0).round() as i32;
                        if segmented(ui, p, &mut m, &[(0, "Yok"), (35, "Dar"), (60, "Orta"), (100, "Geniş")]) {
                            // Alan daralınca dışarıda kalan çizimler silinmez, alan açılınca geri görünür.
                            d.margin = m as f32 / 100.0;
                            d.fit = if d.fit == Fit::Free { Fit::Width } else { d.fit };
                            d.touch();
                        }
                    });
                    let mid = d.centered();
                    let r = icon_btn(ui, p, ic::ARROWS_IN_LINE_HORIZONTAL, "Sayfayı ortala ve sığdır (C)", !mid, true, 42.0);
                    if r.clicked() {
                        acts.push(Do::Center);
                    }
                    let z = Button::new(RichText::new(format!("%{:.0}", d.tzoom * 100.0)).size(12.5)).min_size(vec2(46.0, 32.0)).frame(false);
                    let zr = ui.add(z).on_hover_text("Yakınlaştırma ve görünüm");
                    Popup::menu(&zr).align(RectAlign::LEFT_END).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                        ui.set_width(240.0);
                        ui.horizontal(|ui| {
                            if icon_btn(ui, p, ic::MINUS, "Uzaklaştır", false, true, 38.0).clicked() {
                                d.zoom_at(s, s.center(), 1.0 / 1.2);
                            }
                            if icon_btn(ui, p, ic::PLUS, "Yakınlaştır", false, true, 38.0).clicked() {
                                d.zoom_at(s, s.center(), 1.2);
                            }
                            segmented(ui, p, &mut d.fit, &[(Fit::Width, "Genişlik"), (Fit::Page, "Sayfa")]);
                        });
                        toggle(ui, p, &mut self.st.lock_center, "Sayfayı ortaya sabitle").on_hover_text("Açıkken sayfa yanlara kaymaz");
                        if segmented(ui, p, &mut self.st.single_page, &[(false, "Sürekli"), (true, "Tek sayfa")]) {
                            acts.push(Do::Goto(d.cur));
                        }
                    });
                });
            });
        });
        acts.into_iter().for_each(|a| self.act(a));
    }

    fn find_bar(&mut self, ctx: &Context, p: &Pal) {
        let i = self.active.unwrap();
        if !self.docs[i].find.open {
            return;
        }
        let s = self.canvas.safe;
        let (mut step, mut start, mut close) = (0, false, false);
        Area::new("ara".into()).order(Order::Foreground).pivot(Align2::RIGHT_TOP).fixed_pos(pos2(s.max.x + PAD.1.x - 12.0, s.min.y - PAD.0.y + 11.0)).show(ctx, |ui| {
            theme::float(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let f = &mut self.docs[i].find;
                    let r = ui.add(TextEdit::singleline(&mut f.query).hint_text("PDF'te ara").desired_width(190.0).margin(vec2(8.0, 7.0)));
                    if std::mem::take(&mut f.focus) {
                        r.request_focus();
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        if f.query == f.sent {
                            step = if ui.input(|i| i.modifiers.shift) { -1 } else { 1 };
                        } else {
                            start = true;
                        }
                        r.request_focus();
                    }
                    close = ui.input(|i| i.key_pressed(Key::Escape));
                    let t = match (f.hits.len(), f.busy) {
                        _ if f.sent.is_empty() || f.sent != f.query => "Enter ile ara".into(),
                        (0, true) => "aranıyor…".into(),
                        (0, false) => "bulunamadı".into(),
                        (n, b) => format!("{} / {n}{}", f.at + 1, if b { "+" } else { "" }),
                    };
                    ui.label(RichText::new(t).color(p.dim).size(12.5));
                    if icon_btn(ui, p, ic::CARET_UP, "Önceki", false, !f.hits.is_empty(), 34.0).clicked() {
                        step = -1;
                    }
                    if icon_btn(ui, p, ic::CARET_DOWN, "Sonraki", false, !f.hits.is_empty(), 34.0).clicked() {
                        step = 1;
                    }
                    close |= icon_btn(ui, p, ic::X, "Kapat", false, true, 34.0).clicked();
                });
            });
        });
        if start {
            self.start_search();
        }
        if step != 0 {
            self.step_hit(step);
        }
        if close {
            let f = &mut self.docs[i].find;
            f.query.clear();
            self.start_search();
            self.docs[i].find.open = false;
        }
    }

    fn selection_bar(&mut self, ctx: &Context, p: &Pal) {
        let i = self.active.unwrap();
        let Some(r) = self.canvas.selection_rect(&self.docs[i]) else { return };
        let s = self.canvas.safe;
        let y = if r.min.y - 62.0 > s.min.y { r.min.y - 62.0 } else { (r.max.y + 18.0).min(s.max.y - 56.0) };
        let x = r.center().x.clamp(s.min.x + 170.0, (s.max.x - 230.0).max(s.min.x + 170.0));
        Area::new("secim".into()).pivot(Align2::CENTER_TOP).fixed_pos(pos2(x, y)).show(ctx, |ui| {
            theme::float(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let d = &mut self.docs[i];
                    for c in self.st.pen_colors.clone() {
                        if swatch(ui, p, c, false, 32.0).clicked() {
                            d.sel_recolor(c);
                        }
                    }
                    ui.separator();
                    if icon_btn(ui, p, ic::COPY, "Kopyala (Ctrl+C)", false, true, 38.0).clicked() {
                        self.canvas.clipboard = d.sel_strokes();
                    }
                    if icon_btn(ui, p, ic::COPY_SIMPLE, "Çoğalt", false, true, 38.0).clicked() {
                        let (v, pg) = (d.sel_strokes(), d.sel.as_ref().and_then(|s| d.page_index(s.page)));
                        if let Some(pg) = pg {
                            let b = d.sel_bbox().unwrap().1;
                            d.paste(pg, &v, Some(b.center() + vec2(14.0, 14.0)));
                        }
                    }
                    if icon_btn(ui, p, ic::TRASH, "Sil (Delete)", false, true, 38.0).clicked() {
                        d.sel_delete();
                    }
                });
            });
        });
    }

    // ------------------------------------------------------------ ayarlar

    fn settings(&mut self, ctx: &Context, p: &Pal) {
        if !self.settings_open {
            return;
        }
        let mut open = true;
        let sz = ctx.content_rect();
        ctx.layer_painter(LayerId::new(Order::Middle, Id::new("perde"))).rect_filled(sz, 0.0, Color32::from_black_alpha(90));
        Window::new("ayarlar")
            .title_bar(false)
            .resizable(false)
            .order(Order::Foreground)
            .frame(theme::float(p).fill(p.group).inner_margin(20).corner_radius(26))
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(820.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Tablet ve kalem").font(title(24.0)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        open = !icon_btn(ui, p, ic::X, "Kapat (Esc)", false, true, 36.0).clicked();
                    });
                });
                ScrollArea::vertical().max_height(sz.height() - 130.0).min_scrolled_height((sz.height() - 130.0).min(660.0)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                    self.tablet_card(ui, p);
                    ui.horizontal_top(|ui| {
                        theme::card(p).show(ui, |ui| {
                            ui.set_width(280.0);
                            ui.vertical(|ui| self.pen_feel(ui, p));
                        });
                        theme::card(p).show(ui, |ui| {
                            ui.set_width(464.0);
                            ui.vertical(|ui| self.pen_buttons(ui, p));
                        });
                    });
                    theme::card(p).show(ui, |ui| {
                        ui.set_width(788.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Arayüz").color(p.dim));
                            segmented(ui, p, &mut self.st.light_ui, &[(false, "Koyu"), (true, "Açık")]);
                            ui.add_space(12.0);
                            ui.label(RichText::new("Kalem girişi").color(p.dim));
                            let mut v = self.st.input;
                            if segmented(ui, p, &mut v, &[(PenInput::Auto, "Windows Ink"), (PenInput::Wintab, "Wintab")]) {
                                self.st.input = v;
                                self.apply_input();
                            }
                        });
                    });
                    self.area_card(ui, p);
                    ui.horizontal(|ui| {
                        let exe = self.driver.lock().unwrap().exe.clone();
                        if btn(ui, p, Some(ic::GRADUATION_CAP), "Eğitimi başlat", Look::Soft, 38.0).clicked() {
                            self.start_tutorial();
                        }
                        if btn(ui, p, Some(ic::KEYBOARD), "Klavye kısayolları", Look::Soft, 38.0).clicked() {
                            self.help_open = true;
                            open = false;
                        }
                        if btn(ui, p, Some(ic::PEN), "Tuş testi", Look::Soft, 38.0).clicked() {
                            let run = std::env::current_exe().and_then(|e| std::process::Command::new(e).arg("--tus-testi").spawn());
                            if let Err(e) = run {
                                self.toast(format!("Tuş testi açılamadı: {e}"), true);
                            }
                        }
                        if let Some(e) = exe {
                            if btn(ui, p, Some(ic::PEN_NIB), "XPPen ayarlarını aç", Look::Soft, 38.0).clicked() {
                                if let Err(e) = driver::open_panel(&e) {
                                    self.toast(format!("Sürücü açılamadı: {e}"), true);
                                }
                            }
                        }
                    });
                });
            });
        self.settings_open &= open && !ctx.input(|i| i.key_pressed(Key::Escape));
    }

    fn pen_feel(&mut self, ui: &mut Ui, p: &Pal) {
        ui.label(RichText::new("Basınç").font(bold(15.0)));
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 118.0), Sense::click_and_drag());
        let q = ui.painter_at(r);
        q.rect_filled(r, 12.0, p.group);
        let log = &self.canvas.pressure_log;
        if log.is_empty() {
            q.text(r.center(), Align2::CENTER_CENTER, "Kalemle buraya çiz", FontId::proportional(14.0), p.dim);
        } else {
            // Son basınçların bu ayarlarla vereceği çizgi kalınlığı.
            let n = log.len() as f32;
            let mut m = Mesh::default();
            for (k, v) in log.iter().enumerate() {
                let x = r.left() + 12.0 + (r.width() - 24.0) * k as f32 / n.max(60.0);
                let h = ink::width_for(18.0, *v, self.st.sensitivity, self.st.gamma);
                for s in [-1.0, 1.0] {
                    m.colored_vertex(pos2(x, r.center().y - 6.0 + s * h), p.accent);
                }
                if k > 0 {
                    let b = k as u32 * 2;
                    m.add_triangle(b - 2, b - 1, b);
                    m.add_triangle(b - 1, b, b + 1);
                }
            }
            q.add(m);
            let v = log.back().copied().unwrap_or(0.0);
            let t = format!("Anlık %{:.0} · {}", v * 100.0, self.pen_source());
            q.text(r.left_bottom() + vec2(12.0, -7.0), Align2::LEFT_BOTTOM, t, FontId::proportional(12.0), p.dim);
        }
        ui.add_space(4.0);
        let st = &mut self.st;
        ui.spacing_mut().item_spacing.y = 4.0;
        for (t, v, r) in [
            ("Basınç etkisi", &mut st.sensitivity, 0.0..=1.0),
            ("Uç sertliği", &mut st.gamma, 0.4..=2.5),
            ("Titreme giderme", &mut st.smoothing, 0.0..=1.0),
        ] {
            ui.horizontal(|ui| {
                row_label(ui, p, t);
                slider(ui, p, v, r, false, ui.available_width());
            });
        }
        toggle(ui, p, &mut st.hold_shape, "Çizip bekleyince düzelt");
    }

    fn area_card(&mut self, ui: &mut Ui, p: &Pal) {
        use driver::Area;
        let (now, ready) = {
            let s = self.driver.lock().unwrap();
            (s.area, s.ready)
        };
        theme::card(p).show(ui, |ui| {
            ui.set_width(788.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Tablet alanı").color(p.dim));
                let mut v = now;
                let picked = ui
                    .add_enabled_ui(ready && !self.area_busy, |ui| segmented(ui, p, &mut v, &[(Some(Area::Full), "Tam"), (Some(Area::Ratio), "Ekranla orantılı"), (Some(Area::Small), "Küçük")]))
                    .inner;
                if let (true, Some(a)) = (picked && v != now, v) {
                    self.set_area(a, ui.ctx());
                }
                let t = match now {
                    _ if self.area_busy => "Sürücü yeniden başlıyor, kalem birkaç saniye durur…",
                    _ if !ready => "Tableti takınca seçebilirsin.",
                    Some(Area::Full) => "Bütün yüzey. Daireler hafif yassı çıkabilir.",
                    Some(Area::Ratio) => "Daire yuvarlak çıkar. Önerilen.",
                    Some(Area::Small) => "Elin daha az hareket eder, çizgi büyür.",
                    None => "XPPen panelinden özel ayarlanmış.",
                };
                ui.label(RichText::new(t).size(12.5).color(p.dim));
            });
        });
    }

    fn pen_buttons(&mut self, ui: &mut Ui, p: &Pal) {
        ui.label(RichText::new("Kalem tuşları").font(bold(15.0)));
        ui.label(RichText::new("Yazarken hangi tuşu basılı tutarsan tut hızlı menü açılır. Kısa basışın ne yapacağını buradan seç.").size(12.5).color(p.dim));
        ui.spacing_mut().item_spacing = vec2(10.0, 8.0);
        for (b, v) in self.st.press.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                row_label(ui, p, ["1. tuş", "2. tuş"][b]);
                ComboBox::from_id_salt(("tus", b)).width(210.0).height(420.0).selected_text(v.name()).show_ui(ui, |ui| {
                    for (a, n) in PenAct::ALL {
                        ui.selectable_value(v, a, n);
                    }
                });
            });
        }
        if self.st.press[0] == PenAct::None {
            ui.horizontal(|ui| {
                row_label(ui, p, "1. tuş, çift");
                ComboBox::from_id_salt("tus-cift").width(210.0).selected_text(self.st.twice.name()).show_ui(ui, |ui| {
                    for a in PenAct::TWICE {
                        ui.selectable_value(&mut self.st.twice, a, a.name());
                    }
                });
            });
        }
        ui.label(RichText::new("Gezinme: kalemle kaydır. Tuşu basılı tuttukça 1. tuş yakınlaştırır, 2. tuş uzaklaştırır. 2. tuşa kısa basınca kaleme döner. Bu modda hızlı menü açılmaz.").size(12.5).color(p.dim));
    }

    fn help(&mut self, ctx: &Context, p: &Pal) {
        if !self.help_open {
            return;
        }
        let mut open = true;
        Window::new(RichText::new("Klavye kısayolları").font(bold(18.0))).open(&mut open).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            Grid::new("kisayol").num_columns(4).spacing(vec2(18.0, 8.0)).show(ui, |ui| {
                let k = [
                    ("P / H / E", "Kalem, fosforlu, silgi"), ("S / L / M", "Şekil, kement, kaydırma"),
                    ("1 … 6", "Kalem rengi"), ("[  ve  ]", "Kalınlık"),
                    ("← / →", "Önceki, sonraki sayfa"), ("PgUp / PgDn", "Bir ekran kaydır"),
                    ("Boşluk + sürükle", "Kaydır"), ("Ctrl + tekerlek", "Yakınlaştır"),
                    ("Ctrl+Z / Ctrl+Y", "Geri al, yinele"), ("Ctrl+C / Ctrl+V", "Seçimi kopyala, yapıştır"),
                    ("B", "Araya boş sayfa"), ("F", "Sayfayı işaretle"),
                    ("Ctrl+F", "Metin ara"), ("Ctrl+E", "Çözümlü PDF kaydet"),
                    ("Ctrl+0 / Ctrl+9", "Genişliğe, sayfaya sığdır"), ("N / F11", "Gece modu, tam ekran"),
                    ("Ctrl+Tab", "Sekme değiştir"), ("C", "Sayfayı ortala"), ("M", "Gezinme modu"), ("V / K", "Video dersler, oynat-duraklat"), ("X", "Videodan kes, notuna yapıştır"), (",  ve  .", "Videoda 10 sn geri, ileri"), ("Shift (şekilde)", "Kare, daire, 15° açı"),
                ];
                for (i, (a, b)) in k.iter().enumerate() {
                    ui.label(RichText::new(*a).font(bold(14.0)));
                    ui.label(RichText::new(*b).color(p.dim));
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
        });
        self.help_open &= open && !ctx.input(|i| i.key_pressed(Key::Escape));
    }

    fn show_toasts(&mut self, ctx: &Context, p: &Pal) {
        self.toasts.retain(|t| t.at.elapsed().as_secs_f32() < if t.bad || t.reveal.is_some() { 8.0 } else { 3.0 });
        if self.toasts.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(300));
        let mut drop = None;
        Area::new("bildirim".into()).order(Order::Foreground).anchor(Align2::CENTER_BOTTOM, vec2(0.0, -24.0)).show(ctx, |ui| {
            for (i, t) in self.toasts.iter().enumerate() {
                theme::float(p).inner_margin(Margin::symmetric(14, 9)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ic::show(ui, if t.bad { ic::WARNING } else { ic::CHECK }, 20.0, if t.bad { p.bad } else { p.good });
                        ui.label(&t.text);
                        if let Some(f) = &t.reveal {
                            if btn(ui, p, Some(ic::FOLDER_OPEN), "Klasörde göster", Look::Soft, 34.0).clicked() {
                                let _ = std::process::Command::new("explorer.exe").arg("/select,").arg(f).spawn();
                                drop = Some(i);
                            }
                        }
                    });
                });
            }
        });
        if let Some(i) = drop {
            self.toasts.remove(i);
        }
    }
}
