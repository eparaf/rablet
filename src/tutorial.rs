//! Etkileşimli eğitim ve mod göstergesi. Adımlar kullanıcının tuş atamalarından üretilir ve
//! düğmeye basınca değil, hareket gerçekten yapılınca tamamlanır.
use crate::app::{tool_name, App};
use crate::canvas::Gest;
use crate::doc::Doc;
use crate::model::{Page, Paper, Source};
use crate::store::{PenAct, Settings, Tool};
use crate::theme::{self, bold, btn, icon_btn, Look, Pal};
use eframe::egui::{self, *};
use crate::icons as ic;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Goal {
    Draw(u32),
    /// Tuşa kısa bas
    Press(usize),
    /// Hızlı menüden bu aracı seç
    Take(Tool),
    /// 1. tuşa art arda iki kez bas, yazmaya dön
    Twice,
    /// Tek basışla yazmaya dön
    Back(usize),
    Erase,
    /// Basılı tut: hızlı menü
    Hold,
    Pick,
    Pan,
    /// İki tuşlu modda iki tuşu da dene
    Both,
    /// Kâğıda dokunup moddan çık
    Leave,
    End,
}

struct Step {
    goal: Goal,
    title: String,
    text: String,
}

pub struct Tutorial {
    steps: Vec<Step>,
    at: usize,
    count: u32,
    /// Tamamlanan adımın kısa kutlama anı
    done: Option<Instant>,
    pub doc: u64,
}

fn build(st: &Settings) -> Vec<Step> {
    let mut v = vec![];
    let mut add = |goal, title: &str, text: String| v.push(Step { goal, title: title.into(), text });
    add(Goal::Draw(3), "Yaz", "Sayfaya birkaç çizgi çiz. Hafif bastırınca ince, sert bastırınca kalın yazar.".into());
    add(Goal::Hold, "Hızlı menüyü aç", "Kalem havadayken bir yan tuşu basılı tut. Menü kalemin ucunda açılır.".into());
    add(Goal::Take(Tool::Eraser), "Silgiyi seç", "Kalemi menüdeki Silgi'ye götürüp tuşu bırak. Menü kapandıysa yine basılı tut.".into());
    add(Goal::Erase, "Sil", "Çizdiklerinin üstünden geçerek bir kısmını sil.".into());
    if st.press[0] == PenAct::None && st.twice == PenAct::Eraser {
        add(Goal::Twice, "Kaleme dön", "1. tuşa art arda iki kez bas. Aynı hareket kalemden silgiye de geçirir.".into());
    } else {
        add(Goal::Take(Tool::Pen), "Kaleme dön", "Tuşu basılı tut, kalemi yukarıdaki Kalem'e götür ve bırak. Daha dışarı gidersen rengini de seçersin.".into());
    }
    let mut left = false;
    for (b, a) in st.press.into_iter().enumerate() {
        let press = format!("Kalem tabletin biraz üstündeyken {}. yan tuşa bir kez bas ve bırak.", b + 1);
        match a {
            PenAct::None => {}
            PenAct::Zoom | PenAct::Hand => {
                add(Goal::Press(b), "Gezinmeye geç", press);
                add(Goal::Pan, "Sayfayı kaydır", "Kâğıdı kalemle tutup sürükle. Hızlı bırakırsan kaymaya devam eder.".into());
                add(Goal::Both, "Yakınlaş, uzaklaş", "1. tuşu basılı tuttukça yakınlaşır, 2. tuşu basılı tuttukça uzaklaşır. İkisini de dene.".into());
                add(Goal::Back(1), "Gezinmeden çık", "2. tuşa kısaca bir kez bas. Kaldığın kaleme dönersin.".into());
            }
            PenAct::Menu => {
                add(Goal::Press(b), "Hızlı menüyü aç", press);
                add(Goal::Pick, "Seç", "Menüden bir araca ya da renge dokun.".into());
            }
            a if target(a).is_some() => {
                add(Goal::Press(b), a.name(), press);
                add(Goal::Back(b), "Kaleme dön", format!("{}. tuşa bir kez daha bas.", b + 1));
            }
            _ => {
                add(Goal::Press(b), a.name(), press);
                if let Some((x, y)) = a.pair_keys() {
                    add(Goal::Both, a.name(), format!("Şimdi iki tuşu da dene. 1. tuş: {}. 2. tuş: {}.", x.to_lowercase(), y.to_lowercase()));
                    if !std::mem::replace(&mut left, true) {
                        add(Goal::Leave, "Yazmaya dön", "Kâğıda yazmaya başla: mod kendiliğinden kapanır, kaldığın kalemle devam edersin.".into());
                    }
                }
            }
        }
    }
    add(Goal::End, "Hazırsın", "Hangi modda olduğunu sol alttaki göstergeden görürsün. Tuşların görevini Tablet ve kalem ayarlarından değiştirebilirsin.".into());
    v
}

impl Tutorial {
    /// Yapılan hareketi işler; adım tamamlandıysa true.
    fn feed(&mut self, g: Gest, tool: Tool) -> bool {
        let writing = matches!(tool, Tool::Pen | Tool::Highlighter | Tool::Shape);
        if self.done.is_some() {
            return false;
        }
        let ok = match (self.steps[self.at].goal, g) {
            (Goal::Draw(n), Gest::Drew) => {
                self.count += 1;
                self.count >= n
            }
            (Goal::Press(b), Gest::Press(c)) => b == c,
            (Goal::Back(b), Gest::Press(c)) => b == c && writing,
            (Goal::Twice, Gest::Twice) | (Goal::Take(Tool::Pen), Gest::Picked) => writing,
            (Goal::Take(t), Gest::Picked) => t == tool,
            (Goal::Both, Gest::Step(b)) => {
                self.count |= 1 << b;
                self.count == 3
            }
            (Goal::Erase, Gest::Erased) | (Goal::Pan, Gest::Panned) | (Goal::Pick, Gest::Picked) | (Goal::Hold, Gest::Menu) | (Goal::Leave, Gest::Left) => true,
            _ => false,
        };
        if ok {
            self.done = Some(Instant::now());
        }
        ok
    }
    fn go(&mut self, i: usize) {
        self.at = i.min(self.steps.len() - 1);
        self.count = 0;
        self.done = None;
    }
}

impl App {
    pub fn start_tutorial(&mut self) {
        self.settings_open = false;
        self.end_tutorial();
        self.st.tutorial_seen = true;
        let mut d = Doc::new("Eğitim".into(), None, "egitim".into(), None);
        d.temp = true;
        d.pages = (0..3).map(|_| Page::new(Source::Blank(Paper::Dots), 700.0, 620.0)).collect();
        d.ready(&[], None);
        let doc = d.id;
        self.add_doc(d);
        self.act(crate::canvas::Do::Tool(Tool::Pen));
        self.tutorial = Some(Tutorial { steps: build(&self.st), at: 0, count: 0, done: None, doc });
    }

    pub fn end_tutorial(&mut self) {
        if let Some(t) = self.tutorial.take() {
            if let Some(i) = self.docs.iter().position(|d| d.id == t.doc) {
                self.close_doc(i);
            }
        }
    }

    /// Tuvalden gelen hareketleri eğitime iletir.
    pub fn feed_tutorial(&mut self) {
        let log = std::mem::take(&mut self.canvas.log);
        let tool = self.st.tool;
        let here = self.active.and_then(|i| self.docs.get(i)).map(|d| d.id);
        let Some(t) = &mut self.tutorial else { return };
        if here == Some(t.doc) {
            for g in log {
                t.feed(g, tool);
            }
        }
    }

    pub fn tutorial_card(&mut self, ctx: &Context, p: &Pal) {
        let here = self.active.and_then(|i| self.docs.get(i)).map(|d| d.id);
        let Some(t) = &mut self.tutorial else { return };
        if !self.docs.iter().any(|d| d.id == t.doc) {
            self.tutorial = None;
            return;
        }
        if here != Some(t.doc) {
            return;
        }
        if t.done.is_some_and(|d| d.elapsed().as_millis() > 850) {
            t.go(t.at + 1);
            // Sıradaki basış alıştırması, açık kalan iki tuşlu modda adım sayılmasın.
            if matches!(t.steps[t.at].goal, Goal::Press(..)) {
                self.canvas.pair = None;
                self.canvas.close_menu();
            }
        }
        let s = self.canvas.safe;
        let (at, n, done) = (t.at, t.steps.len(), t.done.is_some());
        let step = &t.steps[at];
        let last = step.goal == Goal::End;
        let mut nav = None;
        let mut close = false;
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
        let w = 560.0f32.min(s.width() - 40.0);
        Area::new("egitim".into()).order(Order::Foreground).pivot(Align2::CENTER_BOTTOM).fixed_pos(pos2(s.center().x, s.max.y)).show(ctx, |ui| {
            theme::float(p).inner_margin(18).corner_radius(26).show(ui, |ui| {
                ui.set_width(w);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(112.0, 118.0), Sense::hover());
                    pen_figure(ui.painter(), r, p, step.goal, ui.input(|i| i.time) as f32);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.set_width(w - 128.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&step.title).font(theme::title(21.0)));
                            if done {
                                ic::show(ui, ic::CHECK, 18.0, p.good);
                                ui.label(RichText::new("Oldu").color(p.good).font(bold(15.0)));
                            }
                        });
                        ui.label(RichText::new(&step.text).size(15.0));
                        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                            ui.horizontal(|ui| {
                                for k in 0..n {
                                    let (r, _) = ui.allocate_exact_size(vec2(6.0, 6.0), Sense::hover());
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    ui.painter().circle_filled(r.center(), 3.0, if k <= at { p.accent } else { p.line });
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if last {
                                        close |= btn(ui, p, Some(ic::CHECK), "Bitir", Look::Main, 36.0).clicked();
                                    } else {
                                        if btn(ui, p, None, "Bu adımı geç", Look::Soft, 34.0).clicked() {
                                            nav = Some(at + 1);
                                        }
                                        close |= btn(ui, p, None, "Eğitimi kapat", Look::Ghost, 34.0).clicked();
                                    }
                                    if at > 0 && icon_btn(ui, p, ic::CARET_LEFT, "Önceki adım", false, true, 32.0).clicked() {
                                        nav = Some(at - 1);
                                    }
                                });
                            });
                        });
                    });
                });
            });
        });
        if let Some(i) = nav {
            t.go(i);
        }
        // Adım atlandıysa sıradaki alıştırma doğru araçla başlasın.
        if nav.is_some() {
            let zooms = t.at > 0 && t.steps[t.at - 1].goal == Goal::Pan;
            let tool = match t.steps[t.at].goal {
                Goal::Draw(_) | Goal::Press(_) => Some(Tool::Pen),
                Goal::Erase => Some(Tool::Eraser),
                Goal::Pan => Some(Tool::Hand),
                Goal::Both if zooms => Some(Tool::Hand),
                _ => None,
            };
            if let Some(x) = tool {
                self.canvas.pair = None;
                self.act(crate::canvas::Do::Tool(x));
            }
        }
        if close {
            self.end_tutorial();
        }
    }

    /// Sol alttaki gösterge: şu anki mod ve yan tuşlarla nereye geçileceği.
    pub fn mode_pill(&mut self, ctx: &Context, p: &Pal) {
        let s = self.canvas.safe;
        let tool = self.canvas.shown_tool(&self.st);
        let pair = self.canvas.mode(&self.st);
        // Sayfanın ya da rıhtımın üstüne binecekse yalnızca modu göster; geçiş anında ya da üstüne gelince açılır.
        let covers = s.height() < 760.0 || self.active.and_then(|i| self.docs.get(i)).is_some_and(|d| d.layout.get(d.cur).is_some_and(|r| r.is_positive() && d.to_screen(s, r.min).x < s.min.x + 210.0));
        let hover = ctx.data(|d| d.get_temp::<bool>(Id::new("mod-ustunde"))).unwrap_or(false);
        // Alçak pencerede rıhtımın üstünü örtmesin: orada kalemin yanındaki gösterge yeter.
        let compact = covers && !hover && pair.is_none() && (s.height() < 760.0 || self.canvas.since_switch() > 2.5);
        // Video açıkken tuval alçalır; rozet rıhtımın düğmelerini örtmesin, seçili araç orada zaten belli.
        if compact && s.height() < 430.0 {
            return;
        }
        if covers && !compact {
            ctx.request_repaint_after(std::time::Duration::from_millis(300));
        }
        let writing = matches!(tool, Tool::Pen | Tool::Highlighter | Tool::Shape) && pair.is_none();
        let (icon, name) = pair.map_or((tool_icon(tool), tool_name(tool)), |m| (act_icon(m), m.name()));
        let mut open = false;
        let left = s.min.x - crate::canvas::PAD.0.x + 12.0;
        Area::new("mod".into()).pivot(Align2::LEFT_BOTTOM).fixed_pos(pos2(left, s.max.y)).show(ctx, |ui| {
            theme::float(p).inner_margin(Margin::symmetric(14, 11)).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                ui.spacing_mut().interact_size.y = 18.0;
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let c = if writing { p.text } else { p.accent };
                        ic::show(ui, icon, 20.0, c);
                        ui.label(RichText::new(name).font(bold(14.5)).color(c));
                    });
                    if compact {
                        return;
                    }
                    for (keys, text) in key_rows(&self.st, pair) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            let hot = if keys.len() == 1 { self.canvas.glow(keys[0]) } else { 0.0 };
                            for k in keys {
                                let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                                theme::keycap(ui.painter(), r.center(), ["1", "2"][*k], p, hot);
                            }
                            ui.add_space(3.0);
                            ui.add(Label::new(RichText::new(text).size(12.5).color(theme::mix(p.dim, p.accent, hot))).extend());
                        });
                    }
                });
            });
            let r = ui.min_rect();
            let resp = ui.interact(r, ui.id().with("mod"), Sense::click()).on_hover_text("Kalem tuşu ayarları");
            open = resp.clicked();
            ctx.data_mut(|d| d.insert_temp(Id::new("mod-ustunde"), resp.contains_pointer()));
        });
        self.settings_open |= open;
    }
}

/// Eylemin geçirdiği araç; aynı tuşa tek basış geri döndürür.
pub fn target(a: PenAct) -> Option<Tool> {
    match a {
        PenAct::Eraser => Some(Tool::Eraser),
        PenAct::Lasso => Some(Tool::Lasso),
        PenAct::Highlighter => Some(Tool::Highlighter),
        _ => None,
    }
}

/// Şu an hangi tuş ne yapar: (tuşlar, açıklama). Kalemin yanındaki kart ve sol alttaki gösterge aynı listeyi kullanır.
pub fn key_rows(st: &Settings, mode: Option<PenAct>) -> Vec<(&'static [usize], String)> {
    if mode == Some(PenAct::Zoom) {
        return vec![(&[0], "Basılı tut: yakınlaştır".into()), (&[1], "Basılı tut: uzaklaştır".into()), (&[1], "Kısa bas: yazmaya dön".into())];
    }
    let mut v: Vec<(&'static [usize], String)> = vec![];
    if let Some((a, b)) = mode.and_then(|m| m.pair_keys()) {
        v.extend([(&[0][..], format!("Bas: {}", a.to_lowercase())), (&[1][..], format!("Bas: {}", b.to_lowercase())), (&[][..], "Yazınca kapanır".into())]);
    } else {
        v.extend(twice(st).map(|t| (&[0][..], t)));
        for (b, k) in [&[0][..], &[1][..]].into_iter().enumerate() {
            let a = st.press[b];
            if a != PenAct::None {
                v.push((k, format!("Bas: {}", if target(a) == Some(st.tool) { "Kalem" } else { a.name() })));
            }
        }
    }
    v.push((&[0, 1], "Basılı tut: hızlı menü".into()));
    v
}

/// 1. tuşa çift basışın şu anki sonucu
pub fn twice(st: &Settings) -> Option<String> {
    let to = target(st.twice).filter(|_| st.press[0] == PenAct::None)?;
    Some(format!("Çift bas: {}", if to == st.tool { "Kalem" } else { st.twice.name() }))
}

pub fn act_icon(a: PenAct) -> &'static str {
    match a {
        PenAct::None => ic::X,
        PenAct::Eraser => ic::ERASER,
        PenAct::Menu => ic::DOTS_THREE_CIRCLE,
        PenAct::Hand => ic::HAND,
        PenAct::Lasso => ic::LASSO,
        PenAct::Highlighter => ic::HIGHLIGHTER,
        PenAct::Undo => ic::ARROW_U_UP_LEFT,
        PenAct::Redo => ic::ARROW_U_UP_RIGHT,
        PenAct::Next => ic::CARET_DOWN,
        PenAct::Prev => ic::CARET_UP,
        PenAct::Zoom => ic::MAGNIFYING_GLASS_PLUS,
        PenAct::Pages => ic::FILES,
        PenAct::Colors => ic::PALETTE,
        PenAct::Widths => ic::WAVE_SINE,
        PenAct::History => ic::CLOCK_COUNTER_CLOCKWISE,
    }
}

pub fn tool_icon(t: Tool) -> &'static str {
    match t {
        Tool::Pen => ic::PEN,
        Tool::Highlighter => ic::HIGHLIGHTER,
        Tool::Eraser => ic::ERASER,
        Tool::Shape => ic::SHAPES,
        Tool::Lasso => ic::LASSO,
        Tool::Hand => ic::HAND,
    }
}

/// Eğik duran kalem çizimi; hangi tuşa nasıl basılacağını canlandırır.
fn pen_figure(q: &Painter, r: Rect, p: &Pal, goal: Goal, t: f32) {
    let cyc = t.rem_euclid(2.6);
    // (tuş, basış)
    let (which, n) = match goal {
        Goal::Press(b) | Goal::Back(b) => (b + 1, 1),
        Goal::Both => (1 + (t / 2.6) as usize % 2, 1),
        Goal::Hold | Goal::Take(_) => (1, 1),
        Goal::Twice => (1, 2),
        _ => (0, 0),
    };
    let moves = matches!(goal, Goal::Draw(_) | Goal::Erase | Goal::Pan | Goal::Leave);
    let sway = if moves { (t * 2.6).sin() * 9.0 } else { 0.0 };
    let lift = if which > 0 { 9.0 } else { 0.0 };
    let tip = pos2(r.left() + 26.0 + sway, r.bottom() - 14.0 - lift);
    let dir = vec2(0.62, -0.785);
    let nn = vec2(-dir.y, dir.x);
    let quad = |a: f32, b: f32, wa: f32, wb: f32| vec![tip + dir * a + nn * wa, tip + dir * b + nn * wb, tip + dir * b - nn * wb, tip + dir * a - nn * wa];
    q.hline((r.left() + 4.0)..=(r.right() - 4.0), r.bottom() - 12.0, Stroke::new(2.0, p.line));
    if moves {
        let c = if goal == Goal::Pan { p.dim } else { p.accent };
        q.line_segment([pos2(r.left() + 17.0, r.bottom() - 12.0), pos2(tip.x, r.bottom() - 12.0)], Stroke::new(3.0, c));
    }
    q.add(egui::Shape::convex_polygon(quad(0.0, 16.0, 0.8, 7.0), p.dim, Stroke::NONE));
    q.add(egui::Shape::convex_polygon(quad(16.0, 122.0, 7.0, 7.5), p.hover, Stroke::new(1.0, p.dim)));
    for (k, a) in [(1, 36.0), (2, 58.0)] {
        let down = which == k && if matches!(goal, Goal::Hold | Goal::Take(_)) { cyc > 0.4 } else { (0..n).any(|i| (0.4 + i as f32 * 0.32..0.58 + i as f32 * 0.32).contains(&cyc)) };
        let c = if down { p.accent } else if which == k { p.accent.gamma_multiply(0.45) } else { p.dim };
        q.add(egui::Shape::convex_polygon(quad(a, a + 17.0, 3.6, 3.6), c, Stroke::NONE));
        if down {
            q.circle_stroke(tip + dir * (a + 8.5), 15.0, Stroke::new(2.0, p.accent));
        }
    }
    if which > 0 {
        let c = r.left_top() + vec2(18.0, 16.0);
        q.rect_filled(Rect::from_center_size(c, Vec2::splat(28.0)), 9.0, p.accent);
        q.text(c, Align2::CENTER_CENTER, which.to_string(), bold(16.0), p.on_accent);
        // Her basışta bir nokta yanar.
        for i in 0..n {
            let on = cyc > 0.4 + i as f32 * 0.32;
            q.circle_filled(c + vec2(24.0 + i as f32 * 11.0, 0.0), 3.5, if on { p.accent } else { p.line });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(st: &Settings) -> Tutorial {
        Tutorial { steps: build(st), at: 0, count: 0, done: None, doc: 0 }
    }

    #[test]
    fn every_step_completes_with_its_gesture() {
        for press in [Settings::default().press, [PenAct::Eraser, PenAct::Pages], [PenAct::Menu, PenAct::Undo]] {
            let mut t = run(&Settings { press, ..Default::default() });
            while t.steps[t.at].goal != Goal::End {
                let mut tool = Tool::Pen;
                let (g, times) = match t.steps[t.at].goal {
                    Goal::Draw(n) => (Gest::Drew, n),
                    Goal::Press(b) | Goal::Back(b) => (Gest::Press(b), 1),
                    Goal::Take(x) => {
                        tool = x;
                        (Gest::Picked, 1)
                    }
                    Goal::Both => {
                        assert!(!t.feed(Gest::Step(0), tool));
                        (Gest::Step(1), 1)
                    }
                    Goal::Twice => (Gest::Twice, 1),
                    Goal::Leave => (Gest::Left, 1),
                    Goal::Hold => (Gest::Menu, 1),
                    Goal::Erase => (Gest::Erased, 1),
                    Goal::Pick => (Gest::Picked, 1),
                    Goal::Pan => (Gest::Panned, 1),
                    Goal::End => unreachable!(),
                };
                for k in 0..times {
                    assert_eq!(t.feed(g, tool), k + 1 == times, "{:?}", t.steps[t.at].goal);
                }
                t.go(t.at + 1);
            }
            assert!(t.at >= 6);
        }
    }

    #[test]
    fn wrong_gesture_does_not_advance_and_steps_follow_bindings() {
        let mut t = run(&Settings::default());
        t.go(2);
        assert_eq!(t.steps[2].goal, Goal::Take(Tool::Eraser));
        assert!(!t.feed(Gest::Picked, Tool::Lasso) && !t.feed(Gest::Press(0), Tool::Eraser));
        assert!(t.steps.iter().any(|s| s.goal == Goal::Press(1)) && !t.steps.iter().any(|s| s.goal == Goal::Press(0)));
        let t = run(&Settings { press: [PenAct::Hand, PenAct::None], ..Default::default() });
        assert_eq!((t.steps[5].goal, t.steps[6].goal), (Goal::Press(0), Goal::Pan));
    }
}
