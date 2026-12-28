//! Video modunun arayüzü: oynatıcı bandı, liste ve başlangıç ekranındaki dersler.
use super::{browse, Place, Side, SIZES};
use crate::app::App;
use crate::icons as ic;
use crate::theme::{self, bold, btn, icon_btn, medium, mix, segmented, toggle, Look, Pal};
use crate::ui::{big_card, label};
use eframe::egui::*;
use std::time::Duration;

const BAR: f32 = 48.0;
const GRIP: f32 = 12.0;
const LIST_W: f32 = 330.0;
/// Notlara her zaman kalan yer
const KEEP: Vec2 = vec2(640.0, 300.0);
/// Yüzen pencerenin kenarı, üst tutamağı, en küçük genişliği ve listesinin boyu
const EDGE: f32 = 9.0;
const HEAD: f32 = 20.0;
const MIN_W: f32 = 400.0;
const FREE_LIST: f32 = 210.0;
/// Yüzerken hazır genişlikler (alana oranı)
const FREE_K: f32 = 0.85;

fn clock(s: f32) -> String {
    let s = s.max(0.0) as u32;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

fn tint(id: &str, title: &str) -> Color32 {
    let c = Color32::from_rgb;
    match (id, title) {
        (super::TEKLER, _) => c(110, 110, 120),
        (_, t) if t.starts_with("TYT-AYT") => c(11, 143, 156),
        (_, t) if t.starts_with("AYT") => c(88, 86, 214),
        (_, t) if t.starts_with("TYT") => c(31, 95, 208),
        _ => c(214, 50, 58),
    }
}

impl App {
    // ------------------------------------------------------------ başlangıç

    pub fn video_home(&mut self, ui: &mut Ui, p: &Pal, cw: f32) {
        ui.add_space(10.0);
        ui.label(RichText::new("Video dersler").font(bold(20.0)));
        ui.label(RichText::new("Video üstte açılır, not defterin altında durur. Videoyu tutup taşıyabilir, kenarından boyutlandırabilirsin.").size(14.0).color(p.dim));
        ui.add_space(4.0);
        self.video_input(ui, p);
        ui.add_space(6.0);
        let mut open = None;
        for row in self.video.st.lists.chunks(3) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                for l in row {
                    let done = l.videos.iter().filter(|v| self.video.st.seen.get(&v.id).is_some_and(|s| s.done)).count();
                    let sub = if done > 0 { format!("{} video, {done} izlendi", l.videos.len()) } else { format!("{} video · {}", l.videos.len(), l.channel) };
                    // Uzun adlar karttan taşmasın.
                    let r = ui.scope(|ui| {
                        let mut j = text::LayoutJob::simple_singleline(l.title.clone(), bold(16.0), p.text);
                        j.wrap = text::TextWrapping::truncate_at_width(cw - 96.0);
                        let g = ui.fonts_mut(|f| f.layout_job(j));
                        let name: String = if g.elided { g.rows.iter().flat_map(|r| r.glyphs.iter().map(|g| g.chr)).collect() } else { l.title.clone() };
                        big_card(ui, p, cw, ic::VIDEO_CAMERA, &name, &sub, tint(&l.id, &l.title))
                    });
                    if r.inner.on_hover_text(&l.title).clicked() {
                        open = Some(l.id.clone());
                    }
                }
            });
            ui.add_space(6.0);
        }
        if let Some(l) = open {
            let ctx = ui.ctx().clone();
            self.video_open(&ctx, &l);
        }
    }

    /// Bağlantı yapıştırma satırı
    fn video_input(&mut self, ui: &mut Ui, p: &Pal) {
        ui.horizontal(|ui| {
            let busy = self.video.reading();
            let w = (ui.available_width() - 92.0).min(560.0);
            let r = ui.add_enabled(!busy, TextEdit::singleline(&mut self.video.input).hint_text("YouTube playlist ya da video bağlantısı yapıştır").desired_width(w - 20.0).margin(vec2(10.0, 9.0)));
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if busy {
                ui.add(Spinner::new().size(20.0).color(p.accent));
            } else if btn(ui, p, Some(ic::PLUS), "Ekle", Look::Main, 36.0).clicked() || enter {
                let (ctx, link) = (ui.ctx().clone(), self.video.input.clone());
                self.video_add(&ctx, &link);
            }
        });
    }

    // ------------------------------------------------------------ band

    /// Belgeyle birlikte görünen video alanı. Notların tuvali kalan yere kurulur, kendi başına kayar.
    pub fn video_band(&mut self, ctx: &Context, p: &Pal) {
        self.video.rect = None;
        if !self.video.open || self.active.is_none() {
            // Başlangıç ekranında arkada ses kalmasın.
            if matches!(std::mem::take(&mut self.video.live.s).as_str(), "oynuyor" | "reklam") {
                self.video.tell("dur()");
            }
            return;
        }
        let before = self.video.st.view;
        let av = ctx.available_rect();
        let frame = Frame::new().fill(p.bar);
        let size = before.size;
        match before.place {
            Place::Top => {
                let h = (av.height() * size).clamp(200.0, (av.height() - KEEP.y).max(200.0));
                TopBottomPanel::top("video").exact_height(h).resizable(false).show_separator_line(false).frame(frame).show(ctx, |ui| self.band_top(ui, p, av));
            }
            Place::Free => self.floating(ctx, p, av),
            side => {
                let w = (av.width() * size).clamp(340.0, (av.width() - KEEP.x).max(340.0));
                let s = if side == Place::Left { SidePanel::left("video-sol") } else { SidePanel::right("video-sag") };
                s.exact_width(w).resizable(false).show_separator_line(false).frame(frame).show(ctx, |ui| self.band_side(ui, p, av, side));
            }
        }
        self.snap_hint(ctx, p, av);
        if self.video.st.view != before {
            self.video.touch();
        }
    }

    fn band_top(&mut self, ui: &mut Ui, p: &Pal, av: Rect) {
        let all = ui.max_rect();
        let grip = all.with_min_y(all.max.y - GRIP);
        self.grip(ui, p, grip, av, Place::Top);
        let bar = Rect::from_min_max(pos2(all.min.x, grip.min.y - BAR), pos2(all.max.x, grip.min.y));
        let mut stage = all.with_max_y(bar.min.y);
        let v = self.video.st.view;
        if v.list {
            // Video sağdaysa liste solda durur.
            let list = if v.side == Side::End { stage.with_max_x(stage.min.x + LIST_W) } else { stage.with_min_x(stage.max.x - LIST_W) };
            if v.side == Side::End {
                stage.min.x = list.max.x;
            } else {
                stage.max.x = list.min.x;
            }
            self.list_at(ui, p, list);
        }
        let w = stage.width().min(stage.height() * 16.0 / 9.0);
        let size = vec2(w, w * 9.0 / 16.0);
        let free = stage.width() - w;
        // "Orta" ekranın ortasıdır; liste yer kaplıyorsa sığdığı kadar ortaya yaklaşır.
        let x = match v.side {
            Side::Start => stage.min.x,
            Side::Mid => (all.center().x - w / 2.0).clamp(stage.min.x, stage.min.x + free),
            Side::End => stage.max.x - w,
        };
        self.screen(ui, p, stage, Rect::from_min_size(pos2(x, stage.center().y - size.y / 2.0), size));
        self.controls(ui, p, bar);
    }

    fn band_side(&mut self, ui: &mut Ui, p: &Pal, av: Rect, place: Place) {
        let mut all = ui.max_rect();
        let grip = if place == Place::Left { all.with_min_x(all.max.x - GRIP) } else { all.with_max_x(all.min.x + GRIP) };
        self.grip(ui, p, grip, av, place);
        if place == Place::Left {
            all.max.x = grip.min.x;
        } else {
            all.min.x = grip.max.x;
        }
        let stage = all.with_max_y(all.min.y + (all.width() * 9.0 / 16.0).min(all.height() - BAR));
        self.screen(ui, p, stage, stage);
        let bar = Rect::from_min_size(stage.left_bottom(), vec2(all.width(), BAR));
        self.controls(ui, p, bar);
        if self.video.st.view.list && all.max.y - bar.max.y > 120.0 {
            self.list_at(ui, p, all.with_min_y(bar.max.y));
        }
    }

    /// Videoyla notlar arasındaki tutamak: sürükleyince boy değişir, çift tıklayınca ortaya döner.
    fn grip(&mut self, ui: &mut Ui, p: &Pal, r: Rect, av: Rect, place: Place) {
        let top = place == Place::Top;
        let resp = ui.interact(r, Id::new("video-tutamak"), Sense::click_and_drag()).on_hover_cursor(if top { CursorIcon::ResizeVertical } else { CursorIcon::ResizeHorizontal });
        let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() || resp.dragged(), 0.12);
        let c = mix(p.hover, p.accent, h);
        let pill = Rect::from_center_size(r.center(), if top { vec2(64.0, 5.0) } else { vec2(5.0, 64.0) });
        ui.painter().rect_filled(pill, 2.5, c);
        if resp.dragged() {
            if let Some(q) = resp.interact_pointer_pos() {
                let k = match place {
                    Place::Top => (q.y + GRIP / 2.0 - av.min.y) / av.height(),
                    Place::Left => (q.x + GRIP / 2.0 - av.min.x) / av.width(),
                    _ => (av.max.x - q.x + GRIP / 2.0) / av.width(),
                };
                self.video.st.view.size = k.clamp(0.2, 0.8);
            }
        }
        if resp.double_clicked() {
            self.video.st.view.size = SIZES[1].0;
        }
    }

    /// Videonun oturacağı yer. Görünüm hazır olana dek burada yazı durur.
    fn screen(&mut self, ui: &mut Ui, p: &Pal, stage: Rect, r: Rect) {
        ui.painter().rect_filled(stage, 0.0, if p.light { p.desk } else { Color32::from_rgb(10, 10, 11) });
        ui.painter().rect_filled(r, 0.0, Color32::BLACK);
        let some = self.video.web.is_some();
        let t = if !self.video.live.s.is_empty() { "" } else if some { "Video açılıyor…" } else { "Listeden bir video seç" };
        ui.painter().text(r.center(), Align2::CENTER_CENTER, t, medium(15.0), Color32::from_gray(150));
        // Kesme sürerken videonun yerinde donmuş kare durur.
        let snip = self.snip_view(ui, p, r);
        self.video.rect = (some && !snip).then_some(r);
    }

    /// Notların üstünde yüzen pencere: üstünden ya da adından tutup taşınır, kenarlarından boyutlanır.
    fn floating(&mut self, ctx: &Context, p: &Pal, av: Rect) {
        let list = if self.video.st.view.list { FREE_LIST } else { 0.0 };
        let extra = HEAD + BAR + EDGE + list;
        let f = &mut self.video.st.view.free;
        // Pencere hep görünür alanda kalır; alan daralınca küçülür.
        let most = (av.width() - 2.0 * EDGE).min((av.height() - extra) * 16.0 / 9.0 + 2.0 * EDGE).max(MIN_W);
        f[2] = f[2].clamp(MIN_W, most);
        let size = vec2(f[2], (f[2] - 2.0 * EDGE) * 9.0 / 16.0 + extra);
        f[0] = f[0].clamp(0.0, (av.width() - size.x).max(0.0));
        f[1] = f[1].clamp(0.0, (av.height() - size.y).max(0.0));
        let all = Rect::from_min_size(av.min + vec2(f[0], f[1]), size);
        Area::new(Id::new("video-pencere")).order(Order::Foreground).fixed_pos(all.min).constrain(false).show(ctx, |ui| {
            // Alttaki kâğıda dokunuş geçmesin.
            ui.allocate_rect(all, Sense::click_and_drag());
            ui.painter().add(theme::shadow(p).as_shape(all, 16.0));
            ui.painter().rect(all, 16.0, p.bar, theme::hairline(p), StrokeKind::Inside);
            let head = all.with_max_y(all.min.y + HEAD);
            self.mover(ui, p, head, true);
            let inner = all.shrink2(vec2(EDGE, 0.0));
            let stage = Rect::from_min_size(pos2(inner.min.x, head.max.y), vec2(inner.width(), inner.width() * 9.0 / 16.0));
            self.screen(ui, p, stage, stage);
            let bar = Rect::from_min_size(stage.left_bottom(), vec2(inner.width(), BAR));
            self.controls(ui, p, bar);
            if list > 0.0 {
                self.list_at(ui, p, Rect::from_min_size(bar.left_bottom(), vec2(inner.width(), list)));
            }
            self.resizers(ui, p, all);
        });
    }

    /// Sol, sağ, alt kenar ve alt köşeler: çekince oran bozulmadan büyür, karşı kenar yerinde kalır.
    fn resizers(&mut self, ui: &mut Ui, p: &Pal, all: Rect) {
        let c = 20.0;
        let zones = [
            ("sol", all.with_max_x(all.min.x + EDGE).with_max_y(all.max.y - c), -1.0, 0.0, CursorIcon::ResizeHorizontal),
            ("sag", all.with_min_x(all.max.x - EDGE).with_max_y(all.max.y - c), 1.0, 0.0, CursorIcon::ResizeHorizontal),
            ("alt", all.with_min_y(all.max.y - EDGE).shrink2(vec2(c, 0.0)), 0.0, 1.0, CursorIcon::ResizeVertical),
            ("sol-alt", Rect::from_min_max(all.left_bottom() - vec2(0.0, c), all.left_bottom() + vec2(c, 0.0)), -1.0, 1.0, CursorIcon::ResizeNeSw),
            ("sag-alt", Rect::from_min_max(all.right_bottom() - vec2(c, c), all.right_bottom()), 1.0, 1.0, CursorIcon::ResizeNwSe),
        ];
        for (name, r, x, y, cur) in zones {
            let resp = ui.interact(r, Id::new(("video-kenar", name)), Sense::drag()).on_hover_cursor(cur);
            let hot = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() || resp.dragged(), 0.12);
            if x != 0.0 && y != 0.0 {
                // Köşedeki iki çentik tutulacak yeri gösterir.
                let k = if x > 0.0 { all.right_bottom() } else { all.left_bottom() };
                for d in [7.0, 12.0] {
                    ui.painter().line_segment([k + vec2(-x * d, -3.5), k + vec2(-x * 3.5, -d)], Stroke::new(1.6, mix(p.dim, p.accent, hot)));
                }
            }
            if !resp.dragged() {
                continue;
            }
            let d = resp.drag_delta();
            let dw = if x != 0.0 { d.x * x } else { d.y * 16.0 / 9.0 };
            let f = &mut self.video.st.view.free;
            let w = (f[2] + dw).max(MIN_W);
            if x < 0.0 {
                f[0] -= w - f[2];
            }
            f[2] = w;
        }
    }

    /// Videoyu tutup taşıma yeri. Ekrana oturmuş video sürüklenince yerinden kopar; kenara bırakılınca oraya oturur.
    fn mover(&mut self, ui: &mut Ui, p: &Pal, r: Rect, pill: bool) {
        let resp = ui.interact(r, Id::new("video-tasi").with(pill), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
        if pill {
            let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() || resp.dragged(), 0.12);
            ui.painter().rect_filled(Rect::from_center_size(r.center(), vec2(54.0, 5.0)), 2.5, mix(p.hover, p.accent, h));
        }
        if resp.drag_started() {
            self.video.moving = true;
        }
        let resp = if self.video.moving { resp } else { resp.on_hover_text("Sürükleyip istediğin yere taşı") };
        if resp.double_clicked() {
            self.video.st.view.place = if self.video.st.view.place == Place::Free { Place::Top } else { Place::Free };
        }
    }

    /// Taşıma sürerken pencereyi imlece götürür, oturacağı kenarı gösterir.
    fn snap_hint(&mut self, ctx: &Context, p: &Pal, av: Rect) {
        if !self.video.moving {
            return;
        }
        let (down, at, delta) = ctx.input(|i| (i.pointer.primary_down(), i.pointer.latest_pos(), i.pointer.delta()));
        let Some(q) = at else { return };
        let v = &mut self.video.st.view;
        if v.place != Place::Free {
            // Yerinden koparken imlecin altına gelsin; liste yer kaplamasın.
            (v.place, v.list) = (Place::Free, false);
            v.free[0] = q.x - av.min.x - v.free[2] / 2.0;
            v.free[1] = q.y - av.min.y - HEAD / 2.0;
        } else {
            v.free[0] += delta.x;
            v.free[1] += delta.y;
        }
        let near = 26.0;
        let to = if q.y < av.min.y + near {
            Some((Place::Top, av.with_max_y(av.min.y + av.height() * v.size)))
        } else if q.x < av.min.x + near {
            Some((Place::Left, av.with_max_x(av.min.x + av.width() * v.size)))
        } else if q.x > av.max.x - near {
            Some((Place::Right, av.with_min_x(av.max.x - av.width() * v.size)))
        } else {
            None
        };
        if let Some((place, r)) = to {
            let g = ctx.layer_painter(LayerId::new(Order::Middle, Id::new("video-otur")));
            g.rect(r.shrink(6.0), 14.0, p.accent.gamma_multiply(0.22), Stroke::new(2.0, p.accent), StrokeKind::Inside);
            if !down {
                v.place = place;
            }
        }
        if !down {
            self.video.moving = false;
        }
        ctx.request_repaint();
    }

    fn controls(&mut self, ui: &mut Ui, p: &Pal, r: Rect) {
        let ctx = ui.ctx().clone();
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r.shrink2(vec2(10.0, 4.0))).layout(Layout::left_to_right(Align::Center)));
        let ui = &mut ui;
        ui.spacing_mut().item_spacing.x = 3.0;
        let wide = r.width() > 900.0;
        let (at, n) = self.video.video().map_or((0, 0), |(l, i)| (i, l.videos.len()));
        let on = n > 0;
        let play = self.video.playing();
        if icon_btn(ui, p, ic::SKIP_BACK, "Önceki video", false, on && at > 0, 36.0).clicked() && at > 0 {
            self.video_step(&ctx, -1);
        }
        if icon_btn(ui, p, if play { ic::PAUSE } else { ic::PLAY }, "Oynat / duraklat (K)", play, on, 38.0).clicked() {
            self.video.tell("oynat()");
        }
        if icon_btn(ui, p, ic::SKIP_FORWARD, "Sonraki video", false, on && at + 1 < n, 36.0).clicked() && at + 1 < n {
            self.video_step(&ctx, 1);
        }
        if btn(ui, p, None, "−10", Look::Ghost, 34.0).on_hover_text("10 saniye geri ( , )").clicked() {
            self.video.tell("atla(-10)");
        }
        if btn(ui, p, None, "+10", Look::Ghost, 34.0).on_hover_text("10 saniye ileri ( . )").clicked() {
            self.video.tell("atla(10)");
        }
        if icon_btn(ui, p, ic::SCISSORS, "Videodan kes, notuna yapıştır (X)", self.video.snip.is_some(), on, 36.0).clicked() && on {
            self.snip_start();
        }
        let left = ui.cursor().min.x + 6.0;
        let right = ui
            .with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                if icon_btn(ui, p, ic::X, "Videoyu kapat (V)", false, true, 36.0).clicked() {
                    self.video_close();
                }
                if icon_btn(ui, p, ic::LIST_BULLETS, "Listeyi göster / gizle", self.video.st.view.list, true, 36.0).clicked() {
                    self.video.st.view.list ^= true;
                    self.video.jump = true;
                }
                let more = icon_btn(ui, p, ic::LAYOUT, "Videonun yeri", false, true, 36.0);
                Popup::menu(&more).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| self.layout_menu(ui, p));
                if wide {
                    self.sizes(ui, p);
                }
                let rate = self.video.st.view.rate;
                let b = btn(ui, p, None, &format!("{rate}x").replace('.', ","), Look::Ghost, 34.0).on_hover_text("Oynatma hızı");
                let mut to = None;
                Popup::menu(&b).show(|ui| {
                    ui.set_width(90.0);
                    for r in [0.75, 1.0, 1.25, 1.5, 1.75, 2.0] {
                        if ui.selectable_label(rate == r, format!("{r}x").replace('.', ",")).clicked() {
                            to = Some(r);
                        }
                    }
                });
                if let Some(r) = to {
                    self.video_rate(r);
                }
                ui.min_rect().min.x
            })
            .inner;
        let w = right - left - 10.0;
        if w > 24.0 {
            self.mover(ui, p, Rect::from_min_max(pos2(left, r.min.y), pos2(right - 8.0, r.max.y)), false);
        }
        if let Some((l, i)) = self.video.video().filter(|_| w > 90.0) {
            let v = &l.videos[i];
            let live = &self.video.live;
            let sub = match live.s.as_str() {
                "reklam" => "Reklam".to_string(),
                _ if live.d > 0.0 => format!("{} / {} · {}. video", clock(live.t), clock(live.d), i + 1),
                _ => format!("{} · {}. video", clock(v.secs as f32), i + 1),
            };
            label(ui, &v.title, medium(13.5), p.text, pos2(left, r.min.y + 6.0), w);
            label(ui, &sub, FontId::proportional(12.0), p.dim, pos2(left, r.min.y + 25.0), w);
        }
    }

    fn sizes(&mut self, ui: &mut Ui, p: &Pal) {
        let v = &mut self.video.st.view;
        // Elle ayarlanan boyda hiçbiri seçili görünmez.
        let free = v.place == Place::Free;
        let full = ui.ctx().content_rect().width() * FREE_K;
        let mut k = SIZES.iter().position(|s| if free { (s.0 * full - v.free[2]).abs() < 2.0 } else { (s.0 - v.size).abs() < 0.005 }).unwrap_or(9);
        let items: Vec<(usize, &str)> = SIZES.iter().enumerate().map(|(i, s)| (i, s.1)).collect();
        ui.scope(|ui| {
            ui.set_max_width(210.0);
            if segmented(ui, p, &mut k, &items) {
                if free {
                    v.free[2] = SIZES[k].0 * full;
                } else {
                    v.size = SIZES[k].0;
                }
            }
        });
    }

    fn layout_menu(&mut self, ui: &mut Ui, p: &Pal) {
        ui.set_width(300.0);
        ui.label(RichText::new("Videonun yeri").font(bold(14.0)));
        if segmented(ui, p, &mut self.video.st.view.place, &[(Place::Left, "Solda"), (Place::Top, "Üstte"), (Place::Right, "Sağda"), (Place::Free, "Serbest")]) && self.video.st.view.place == Place::Free {
            self.video.st.view.list = false;
        }
        if self.video.st.view.place == Place::Top {
            ui.label(RichText::new("Hizası").font(bold(14.0)));
            segmented(ui, p, &mut self.video.st.view.side, &[(Side::Start, "Sol"), (Side::Mid, "Orta"), (Side::End, "Sağ")]);
        }
        ui.label(RichText::new("Boyu").font(bold(14.0)));
        self.sizes(ui, p);
        ui.label(RichText::new("Videoyu adından tutup sürükle, istediğin yere bırak; ekranın kenarına götürürsen oraya oturur. Boyu için kenarını ya da notlarla arasındaki çubuğu çek.").size(12.5).color(p.dim));
        ui.separator();
        toggle(ui, p, &mut self.video.st.view.auto, "Bitince sonrakine geç");
        if let Some((_, v)) = self.video.cur.clone() {
            if btn(ui, p, Some(ic::YOUTUBE_LOGO), "Tarayıcıda aç", Look::Soft, 36.0).clicked() {
                self.video.tell("dur()");
                browse(&format!("https://www.youtube.com/watch?v={v}&t={}s", self.video.live.t as u32));
                ui.close();
            }
        }
    }

    // ------------------------------------------------------------ liste

    fn list_at(&mut self, ui: &mut Ui, p: &Pal, r: Rect) {
        let mut ui = ui.new_child(UiBuilder::new().id_salt("video-liste").max_rect(r.shrink2(vec2(10.0, 8.0))).layout(Layout::top_down(Align::Min)));
        ui.set_clip_rect(r);
        let ui = &mut ui;
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        match self.video.shown.clone().filter(|l| self.video.list(l).is_some()) {
            None => self.lists(ui, p),
            Some(l) => self.videos(ui, p, &l),
        }
    }

    fn lists(&mut self, ui: &mut Ui, p: &Pal) {
        self.video_input(ui, p);
        let w = ui.available_width();
        let mut go = None;
        ScrollArea::vertical().id_salt("video-listeler").auto_shrink(false).show_rows(ui, 46.0, self.video.st.lists.len(), |ui, rows| {
            for l in &self.video.st.lists[rows] {
                let (r, resp) = ui.allocate_exact_size(vec2(w, 46.0), Sense::click());
                let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
                ui.painter().rect_filled(r, 11.0, p.raised.gamma_multiply(h));
                ic::draw(ui.painter(), r.left_center() + vec2(19.0, 0.0), 19.0, ic::VIDEO_CAMERA, tint(&l.id, &l.title), 1.0);
                label(ui, &l.title, medium(13.5), p.text, r.min + vec2(38.0, 6.0), w - 48.0);
                label(ui, &format!("{} video · {}", l.videos.len(), l.channel), FontId::proportional(12.0), p.dim, r.min + vec2(38.0, 25.0), w - 48.0);
                if resp.on_hover_text(&l.title).clicked() {
                    go = Some(l.id.clone());
                }
            }
        });
        if go.is_some() {
            (self.video.shown, self.video.jump) = (go, true);
        }
    }

    fn videos(&mut self, ui: &mut Ui, p: &Pal, id: &str) {
        let ctx = ui.ctx().clone();
        let (mut back, mut renew, mut remove, mut play, mut flip) = (false, false, false, None, None);
        let jump = std::mem::take(&mut self.video.jump);
        let w = ui.available_width();
        let l = self.video.list(id).unwrap();
        ui.horizontal(|ui| {
            back = icon_btn(ui, p, ic::CARET_LEFT, "Bütün listeler, playlist ekle", false, true, 32.0).clicked();
            let at = ui.cursor().min + vec2(2.0, 7.0);
            label(ui, &l.title, bold(14.0), p.text, at, w - 112.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                remove = icon_btn(ui, p, ic::TRASH, "Listeyi kaldırmak için çift tıkla", false, true, 32.0).double_clicked();
                if self.video.reading() {
                    ui.add_sized([32.0, 20.0], Spinner::new());
                } else if id != super::TEKLER {
                    renew = icon_btn(ui, p, ic::ARROWS_CLOCKWISE, "Yeni eklenen videoları getir", false, true, 32.0).clicked();
                }
            });
        });
        let cur = self.video.cur.as_ref().map(|c| c.1.as_str());
        let mut area = ScrollArea::vertical().id_salt(("video-sira", id)).auto_shrink(false);
        if let Some(i) = l.videos.iter().position(|v| Some(v.id.as_str()) == cur.or(l.at.as_deref())).filter(|_| jump) {
            area = area.vertical_scroll_offset((i as f32 * 50.0 - 50.0).max(0.0));
        }
        area.show_rows(ui, 46.0, l.videos.len(), |ui, rows| {
            for i in rows {
                let v = &l.videos[i];
                let on = cur == Some(v.id.as_str());
                let seen = self.video.st.seen.get(&v.id).copied().unwrap_or_default();
                let (r, resp) = ui.allocate_exact_size(vec2(w - 6.0, 46.0), Sense::click());
                let h = ctx.animate_bool_with_time(resp.id, resp.hovered(), 0.12);
                ui.painter().rect_filled(r, 11.0, if on { theme::soft(p) } else { p.raised.gamma_multiply(h) });
                let c = if on { p.accent } else { p.dim };
                ui.painter().text(r.left_center() + vec2(17.0, 0.0), Align2::CENTER_CENTER, i + 1, medium(12.0), c);
                label(ui, &v.title, medium(13.0), if on || !seen.done { p.text } else { p.dim }, r.min + vec2(34.0, 6.0), r.width() - 70.0);
                let sub = if !seen.done && seen.t > 5.0 { format!("{} / {}", clock(seen.t), clock(v.secs as f32)) } else if v.secs > 0 { clock(v.secs as f32) } else { String::new() };
                label(ui, &sub, FontId::proportional(12.0), p.dim, r.min + vec2(34.0, 25.0), r.width() - 70.0);
                let cr = Rect::from_center_size(r.right_center() - vec2(18.0, 0.0), Vec2::splat(30.0));
                let x = ui.interact(cr, resp.id.with("izlendi"), Sense::click()).on_hover_text("İzledim olarak işaretle / kaldır");
                if seen.done {
                    ui.painter().circle_filled(cr.center(), 9.0, p.good);
                    ic::draw(ui.painter(), cr.center(), 11.0, ic::CHECK, Color32::WHITE, 0.0);
                } else {
                    ui.painter().circle_stroke(cr.center(), 8.5, Stroke::new(1.5, if x.hovered() { p.good } else { p.line }));
                }
                if x.clicked() {
                    flip = Some(v.id.clone());
                } else if resp.on_hover_text(&v.title).clicked() {
                    play = Some(v.id.clone());
                }
            }
        });
        if let Some(v) = flip {
            let s = self.video.st.seen.entry(v).or_default();
            (s.done, s.t) = (!s.done, 0.0);
            self.video.touch();
        }
        if back {
            self.video.shown = None;
        }
        if renew {
            self.video_read(&ctx, id, false, true);
        }
        if let Some(v) = play {
            self.video_play(&ctx, id, &v);
        }
        if remove {
            self.video_remove(id);
        }
    }

    /// Karenin sonunda görünümü yerine oturtur. Üstüne açılan menüler ve hızlı menü için delik açar.
    pub fn video_place(&mut self, ctx: &Context, modal: bool) {
        let r = self.video.rect.filter(|_| !modal);
        let mut holes: Vec<Rect> = vec![];
        if let Some(r) = r {
            // Yüzen video rıhtımın ve düğmelerin üstündedir; yalnızca menülere yer açar.
            let free = self.video.st.view.place == Place::Free;
            let me = Id::new("video-pencere");
            holes = ctx.memory(|m| m.areas().visible_layer_ids().into_iter().filter(|l| l.id != me && if free { l.order > Order::Middle } else { l.order != Order::Background }).filter_map(|l| m.area_rect(l.id)).collect());
            holes.extend(self.canvas.menu_rect());
            holes = holes.into_iter().map(|h| h.expand(2.0).intersect(r)).filter(|h| h.is_positive()).collect();
            holes.sort_by(|a, b| (a.min.x, a.min.y).partial_cmp(&(b.min.x, b.min.y)).unwrap());
            if !holes.is_empty() {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
        }
        let k = ctx.pixels_per_point();
        if let Some(w) = &mut self.video.web {
            w.place(r, &holes, k);
        }
    }
}
