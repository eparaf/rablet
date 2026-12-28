//! Yalnızca geliştirme: `RABLET_DEV` klasöründeki `do.txt` satırlarını yürütür (ekran görüntüsü, durum dökümü).
use crate::app::App;
use crate::canvas::Do;
use crate::store::Tool;
use eframe::egui::{Context, Event, UserData, ViewportCommand};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Default)]
pub struct Dev {
    frames: u64,
    times: Vec<f32>,
    /// Oynatılacak ham kalem akışı: (durum baytı, x, y, basınç), 5 ms arayla
    play: std::collections::VecDeque<(u8, f32, f32, f32)>,
    clock: Option<std::time::Instant>,
    /// Bir sonraki karede verilecek fare olayları
    pub mouse: Vec<Event>,
}

impl Dev {
    pub fn cpu(&mut self, t: Option<f32>) {
        self.times.extend(t);
    }
}

pub fn tick(a: &mut App, ctx: &Context) {
    let Some(dir) = std::env::var_os("RABLET_DEV").map(PathBuf::from) else { return };
    a.dev.frames += 1;
    // Kalem akışı: "bas x y p sayı" satırları gerçek zamanlı verilir; imleç ve öbür pencereler etkilenmez.
    if !a.dev.play.is_empty() {
        let t = *a.dev.clock.get_or_insert_with(std::time::Instant::now);
        let mut n = (t.elapsed().as_millis() / 5) as usize;
        a.dev.clock = Some(t + Duration::from_millis(n as u64 * 5));
        let k = ctx.pixels_per_point();
        while n > 0 {
            let Some((f, x, y, p)) = a.dev.play.pop_front() else { break };
            n -= 1;
            let s = crate::pen::Sample {
                x: x * k,
                y: y * k,
                pressure: p,
                contact: f & 1 != 0,
                eraser: false,
                barrel: false,
                raw: false,
                gone: f & 0xE0 != 0xA0,
                t: 0.0,
                src: crate::pen::Source::Ink,
            };
            if let Some(q) = &a.pen {
                q.inject(Some(f), s);
            }
        }
        ctx.request_repaint();
    } else {
        a.dev.clock = None;
    }
    ctx.request_repaint_after(Duration::from_millis(60));
    for e in ctx.input(|i| i.events.clone()) {
        if let Event::Screenshot { user_data, image, .. } = e {
            let name = user_data.data.and_then(|d| d.downcast_ref::<String>().cloned()).unwrap_or_default();
            let raw: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
            let _ = image::save_buffer(dir.join(&name), &raw, image.size[0] as u32, image.size[1] as u32, image::ColorType::Rgba8);
        }
    }
    let f = dir.join("do.txt");
    let Ok(s) = std::fs::read_to_string(&f) else { return };
    let _ = std::fs::remove_file(&f);
    for l in s.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        match w.as_slice() {
            // Simge durumundaki pencerenin boyutu 0'dır; egui 0 boyutlu görüntüde çöker.
            ["shot", _] if ctx.input(|i| i.viewport().minimized == Some(true) || i.viewport_rect().area() < 1.0) => eprintln!("shot: pencere simge durumunda"),
            ["shot", n] => ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::new(n.to_string()))),
            ["tool", t] => a.act(Do::Tool(match *t {
                "h" => Tool::Highlighter,
                "e" => Tool::Eraser,
                "s" => Tool::Shape,
                "l" => Tool::Lasso,
                "m" => Tool::Hand,
                _ => Tool::Pen,
            })),
            ["page", n] => a.act(Do::Goto(n.parse().unwrap_or(1) - 1)),
            ["play", n] => {
                let t = std::fs::read_to_string(dir.join(n)).unwrap_or_default();
                for l in t.lines() {
                    let v: Vec<&str> = l.split_whitespace().collect();
                    let g = |i: usize| v[i].parse::<f32>().unwrap();
                    for _ in 0..g(4) as usize {
                        a.dev.play.push_back((u8::from_str_radix(v[0], 16).unwrap(), g(1), g(2), g(3)));
                    }
                }
            }
            ["open", p] => a.open_path(ctx, dir.join(p)),
            ["ders", i] => a.open_ders(ctx, &crate::dersler::DERSLER[i.parse::<usize>().unwrap_or(0) % crate::dersler::DERSLER.len()]),
            ["import", l @ ..] => a.add_files(ctx, l.iter().map(|p| dir.join(p)).collect()),
            ["tab", n] => a.side = [crate::app::SideTab::Library, crate::app::SideTab::Pages, crate::app::SideTab::Outline, crate::app::SideTab::Flags][n.parse::<usize>().unwrap()],
            ["tutorial"] => a.start_tutorial(),
            ["blank"] => a.act(Do::AddBlank),
            ["flag"] => a.act(Do::Flag),
            ["undo"] => a.act(Do::Undo),
            ["night"] => a.st.night ^= true,
            ["light"] => a.st.light_ui ^= true,
            ["single"] => a.st.single_page ^= true,
            ["side"] => a.st.panel ^= true,
            ["settings"] => a.settings_open ^= true,
            ["sync"] => a.open_sync(),
            ["syncall"] => a.sync.picked = a.st.recents.iter().map(|r| r.key.clone()).collect(),
            ["syncgo"] => {
                let v = a.sync.finder.as_ref().map(|f| f.peers()).unwrap_or_default();
                a.sync_send(ctx, &v);
            }
            ["syncyes"] => a.sync_answer(true),
            ["min", v] => ctx.send_viewport_cmd(ViewportCommand::Minimized(*v == "1")),
            ["home"] => a.switch(None),
            ["notebook"] => a.new_notebook(),
            ["margin", m] => {
                if let Some(i) = a.active {
                    a.docs[i].margin = m.parse().unwrap_or(0.0);
                }
            }
            ["zoom", z] => {
                if let Some(i) = a.active {
                    let s = a.canvas.safe;
                    a.docs[i].zoom_at(s, s.center(), z.parse().unwrap_or(1.0));
                }
            }
            ["find", q] => {
                if let Some(i) = a.active {
                    a.docs[i].find.open = true;
                    a.docs[i].find.query = q.to_string();
                    a.start_search();
                }
            }
            ["export", p] => {
                if let Some(i) = a.active {
                    let id = a.docs[i].id;
                    a.export_to(id, dir.join(p));
                }
            }
            ["heavy", n] => {
                use crate::model::*;
                if let Some(d) = a.active.and_then(|i| a.docs.get_mut(i)) {
                    let c = d.cur;
                    for k in 0..n.parse::<usize>().unwrap() {
                        let (x, y) = (20.0 + (k % 40) as f32 * 13.5, 20.0 + (k / 40) as f32 * 14.0);
                        let pts = (0..30).map(|i| i as f32 * 0.35).map(|t| Pt::new(x + t + 3.0 * t.sin(), y + 4.0 * (t * 1.7).cos(), 1.2)).collect();
                        d.pages[c].strokes.push(std::sync::Arc::new(Stroke::new(Kind::Pen, [27, 73, 196], true, pts)));
                    }
                    d.changed(c);
                }
            }
            ["perf", n] => {
                let mut t = std::mem::take(&mut a.dev.times);
                t.sort_by(f32::total_cmp);
                let q = |k: f32| t.get(((t.len() as f32 - 1.0) * k) as usize).copied().unwrap_or(0.0) * 1000.0;
                let _ = std::fs::write(dir.join(n), format!("kare={} ortanca={:.2}ms p95={:.2}ms en={:.2}ms\n", t.len(), q(0.5), q(0.95), q(1.0)));
            }
            ["video", i] => {
                let id = a.video.st.lists[i.parse::<usize>().unwrap_or(0)].id.clone();
                a.video_open(ctx, &id);
            }
            ["vplay", l, i] => {
                let l = a.video.st.lists[l.parse::<usize>().unwrap_or(0)].clone();
                a.video_play(ctx, &l.id, &l.videos[i.parse::<usize>().unwrap_or(0)].id);
            }
            ["vadd", s] => a.video_add(ctx, s),
            ["vtoggle"] => a.video_toggle(ctx),
            ["vlists"] => a.video.shown = None,
            ["vtell", s] => a.video.tell(s),
            ["vrate", r] => a.video_rate(r.parse().unwrap_or(1.0)),
            ["vsize", s] => a.video.st.view.size = s.parse().unwrap_or(0.5),
            ["vplace", s, t] => {
                use crate::video::{Place, Side};
                a.video.st.view.place = [Place::Top, Place::Left, Place::Right, Place::Free][s.parse::<usize>().unwrap_or(0)];
                a.video.st.view.side = [Side::Start, Side::Mid, Side::End][t.parse::<usize>().unwrap_or(1)];
            }
            ["vfree", x, y, w] => a.video.st.view.free = [x, y, w].map(|v| v.parse().unwrap_or(400.0)),
            ["fare", x, y, b] => {
                // Fareyi taklit eder: b=1 basar, 0 bırakır, - yalnızca taşır
                let q = eframe::egui::pos2(x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0));
                a.dev.mouse.push(Event::PointerMoved(q));
                if *b != "-" {
                    a.dev.mouse.push(Event::PointerButton { pos: q, button: eframe::egui::PointerButton::Primary, pressed: *b == "1", modifiers: Default::default() });
                }
            }
            // Panoda resim varken Ctrl+V: yalnız tuşun bırakılışı görünür
            ["vbirak"] => a.dev.mouse.push(Event::Key { key: eframe::egui::Key::V, physical_key: None, pressed: false, repeat: false, modifiers: Default::default() }),
            ["vkes"] => a.snip_start(),
            ["vshot", n] => a.video.shot(dir.join(n)),
            ["vdump", n] => {
                let v = &a.video;
                let l = &v.live;
                let ls: Vec<_> = v.st.lists.iter().map(|l| (l.id.as_str(), l.title.as_str(), l.videos.len())).collect();
                let _ = std::fs::write(dir.join(n), format!("cur={:?} s={} t={:.1} d={:.1} h={} m={} rect={:?} okuma={} seen={:?}\nlists={ls:?}\n", v.cur, l.s, l.t, l.d, l.h, l.m, v.rect, v.reading(), v.st.seen.iter().map(|(k, s)| (k, s.t, s.done)).collect::<Vec<_>>()));
            }
            ["quit"] => ctx.send_viewport_cmd(ViewportCommand::Close),
            ["dump", n] => {
                let mut o = format!("frames={} tool={:?} src={} docs={}\n", a.dev.frames, a.st.tool, a.pen_source(), a.docs.len());
                if let Some(d) = a.active.and_then(|i| a.docs.get(i)) {
                    o += &format!("page={}/{} zoom={:.3} camy={:.1} safe={:?} hits={}\n", d.cur + 1, d.pages.len(), d.zoom, d.cam.y, a.canvas.safe, d.find.hits.len());
                    for (i, p) in d.pages.iter().enumerate().filter(|p| !p.1.strokes.is_empty()) {
                        for s in &p.strokes {
                            let (lo, hi) = s.pts.iter().fold((f32::MAX, 0f32), |a, p| (a.0.min(p.w), a.1.max(p.w)));
                            o += &format!("p{} {:?} n={} w={lo:.2}..{hi:.2} bbox={:.1?}\n", i + 1, s.kind, s.pts.len(), s.bbox);
                        }
                    }
                }
                o += &format!("ink={:?} hl={:?} shape={:?}\n", a.st.pen_color, a.st.hl_color, a.st.shape);
                o += &format!("pair={:?} play={} open={:?} lib={:?}\n", a.canvas.pair, a.dev.play.len(), a.docs.iter().map(|d| &d.title).collect::<Vec<_>>(), a.st.recents.iter().map(|r| (&r.title, r.page, r.pages)).collect::<Vec<_>>());
                if let Some(d) = a.active.and_then(|i| a.docs.get(i)) {
                    o += &format!("camx={:.1} tcamx={:.1} fit={:?}\n", d.cam.x, d.tcam.x, d.centered());
                }
                let _ = std::fs::write(dir.join(n), o);
            }
            _ => eprintln!("bilinmeyen: {l}"),
        }
    }
}
