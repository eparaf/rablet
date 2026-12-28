//! Videodan alan kesip sayfaya yapıştırma. Görüntü videonun kendi çözünürlüğündedir; oynatıcının
//! düğmeleri ve altyazısı içine girmez.
use crate::app::App;
use crate::model::{next_id, Pic, Pt, Stroke};
use crate::store::Tool;
use crate::theme::{medium, Pal};
use base64::{engine::general_purpose::STANDARD, Engine};
use eframe::egui::{Stroke as Line, *};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct Snip {
    at: Instant,
    /// Kesince video kaldığı yerden sürsün
    resume: bool,
    shot: Option<(image::RgbImage, TextureHandle)>,
    from: Option<Pos2>,
}

/// Ekrandaki seçimi görüntünün piksellerine çevirir: x, y, genişlik, yükseklik. Çok küçük seçim bütün karedir.
fn crop(sel: Rect, view: Rect, (w, h): (u32, u32)) -> [u32; 4] {
    let s = sel.intersect(view);
    if s.width() < 8.0 || s.height() < 8.0 {
        return [0, 0, w, h];
    }
    let f = |v: f32, o: f32, len: f32, n: u32| (((v - o) / len * n as f32).round().max(0.0) as u32).min(n);
    let (x0, x1) = (f(s.min.x, view.min.x, view.width(), w), f(s.max.x, view.min.x, view.width(), w));
    let (y0, y1) = (f(s.min.y, view.min.y, view.height(), h), f(s.max.y, view.min.y, view.height(), h));
    [x0, y0, (x1 - x0).max(1), (y1 - y0).max(1)]
}

impl App {
    /// Videoyu durdurur, o anki kareyi ister.
    pub fn snip_start(&mut self) {
        if self.video.snip.take().is_some() {
            return;
        }
        match self.video.live.s.as_str() {
            "oynuyor" | "durdu" | "bitti" if self.video.live.d > 0.0 => {
                self.video.snip = Some(Snip { at: Instant::now(), resume: self.video.live.s == "oynuyor", shot: None, from: None });
                self.video.tell("dur()");
                self.video.tell("kare()");
            }
            _ => self.toast("Önce video açılsın, sonra kes.", true),
        }
    }

    pub fn snip_got(&mut self, ctx: &Context, b64: &str) {
        let Some(s) = &mut self.video.snip else { return };
        match STANDARD.decode(b64).ok().and_then(|b| image::load_from_memory(&b).ok()) {
            Some(i) => {
                let i = i.into_rgb8();
                let c = ColorImage::from_rgb([i.width() as usize, i.height() as usize], i.as_raw());
                s.shot = Some((i, ctx.load_texture("kare", c, TextureOptions::LINEAR)));
            }
            None => self.snip_end("Bu videodan görüntü alınamadı."),
        }
    }

    fn snip_end(&mut self, err: &str) {
        if self.video.snip.take().is_some_and(|s| s.resume) {
            self.video.tell("oynat()");
        }
        if !err.is_empty() {
            self.toast(err, true);
        }
    }

    /// Videonun yerinde duran kare; üstünde alan çizilir. Açıkken `true` verir.
    pub fn snip_view(&mut self, ui: &mut Ui, p: &Pal, r: Rect) -> bool {
        let Some(s) = &mut self.video.snip else { return false };
        let Some((img, tex)) = &s.shot else {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
            if s.at.elapsed() > Duration::from_secs(5) {
                self.snip_end("Bu videodan görüntü alınamadı.");
            }
            return false;
        };
        // Kare 16:9 değilse oynatıcıdaki gibi ortalanır.
        let k = (r.width() / img.width() as f32).min(r.height() / img.height() as f32);
        let view = Rect::from_center_size(r.center(), vec2(img.width() as f32, img.height() as f32) * k);
        let q = ui.painter().with_clip_rect(r);
        q.rect_filled(r, 0.0, Color32::BLACK);
        q.image(tex.id(), view, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
        let resp = ui.interact(r, Id::new("video-kes"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Crosshair);
        let (esc, press) = ui.input(|i| (i.key_pressed(Key::Escape), i.pointer.press_origin()));
        if resp.drag_started() {
            s.from = press;
        }
        let shade = Color32::from_black_alpha(120);
        let sel = s.from.zip(resp.interact_pointer_pos()).map(|(a, b)| Rect::from_two_pos(a, b).intersect(view));
        match sel {
            Some(c) => {
                for d in [view.with_max_y(c.min.y), view.with_min_y(c.max.y), Rect::from_min_max(pos2(view.min.x, c.min.y), pos2(c.min.x, c.max.y)), Rect::from_min_max(pos2(c.max.x, c.min.y), pos2(view.max.x, c.max.y))] {
                    q.rect_filled(d, 0.0, shade);
                }
                q.rect_stroke(c, 0.0, Line::new(2.0, p.accent), StrokeKind::Outside);
            }
            None => {
                let g = q.layout_no_wrap("Alanı çiz, notuna yapışsın. Dokunursan karenin tamamı. Vazgeç: Esc".into(), medium(13.0), Color32::WHITE);
                let b = Rect::from_center_size(pos2(r.center().x, r.min.y + 24.0), g.size() + vec2(24.0, 12.0));
                q.rect_filled(b, 12.0, Color32::from_black_alpha(190));
                q.galley(b.min + vec2(12.0, 6.0), g, Color32::WHITE);
            }
        }
        if esc {
            self.snip_end("");
        } else if resp.drag_stopped() || resp.clicked() {
            let c = crop(sel.filter(|_| resp.drag_stopped()).unwrap_or(Rect::NOTHING), view, img.dimensions());
            let cut = image::imageops::crop_imm(img, c[0], c[1], c[2], c[3]).to_image();
            let part = c[2] as f32 / img.width() as f32;
            // Başka programlara da yapıştırılabilsin.
            ui.ctx().copy_image(ColorImage::from_rgb([cut.width() as usize, cut.height() as usize], cut.as_raw()));
            self.snip_paste(cut, part);
            self.snip_end("");
        }
        true
    }

    /// Kesilen resmi görünen sayfanın ortasına koyar; seçili bırakır ki hemen taşınıp boyutlanabilsin.
    fn snip_paste(&mut self, img: image::RgbImage, part: f32) {
        let mut jpg = vec![];
        if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 90).encode_image(&img).is_err() {
            return self.toast("Resim hazırlanamadı.", true);
        }
        let safe = self.canvas.safe;
        let Some(d) = self.active.and_then(|i| self.docs.get_mut(i)).filter(|d| d.state == crate::doc::State::Ready) else { return };
        let cur = d.cur;
        let (pw, ph) = (d.pages[cur].w, d.pages[cur].h);
        let ratio = img.height() as f32 / img.width() as f32;
        let mut w = pw * (0.75 * part).clamp(0.3, 0.75);
        w = w.min(ph * 0.6 / ratio);
        let s = Stroke::image(Arc::new(Pic { id: next_id(), jpg }), vec![Pt::new(0.0, 0.0, 0.0), Pt::new(w, w * ratio, 0.0)]);
        let at = d.to_content(safe, safe.center()) - d.layout[cur].min.to_vec2();
        d.paste(cur, &[Arc::new(s)], Some(at));
        self.canvas.clipboard = d.sel_strokes();
        self.st.tool = Tool::Lasso;
        self.toast("Notuna yapıştı. Tutup taşı, köşesinden boyutlandır. Başka sayfaya da koymak için Ctrl+V.", false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_maps_to_pixels() {
        let v = Rect::from_min_size(pos2(100.0, 50.0), vec2(640.0, 360.0));
        let sel = Rect::from_min_max(pos2(260.0, 140.0), pos2(420.0, 230.0));
        assert_eq!(crop(sel, v, (1920, 1080)), [480, 270, 480, 270]);
        assert_eq!(crop(Rect::from_min_max(pos2(0.0, 0.0), pos2(420.0, 230.0)), v, (1920, 1080)), [0, 0, 960, 540]);
        assert_eq!(crop(Rect::NOTHING, v, (1920, 1080)), [0, 0, 1920, 1080]);
    }
}
