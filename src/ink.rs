//! Mürekkep motoru: yumuşatma, basınç eğrisi, çizgi geometrisi, silgi, kement, şekiller.
use crate::model::{Kind, Pt, Stroke};
use eframe::egui::{Color32, Mesh, Pos2};
use std::f32::consts::{PI, TAU};

// ---------------------------------------------------------------- giriş filtresi

/// One-Euro filtresi: yavaş harekette titremeyi alır, hızlı harekette gecikme eklemez.
pub struct Smoother {
    level: f32,
    last: Option<(f32, f32, f64)>,
    vel: f32,
    pressure: f32,
}

impl Smoother {
    /// `level` 0 (kapalı) .. 1 (güçlü)
    pub fn new(level: f32) -> Self {
        Self { level: level.clamp(0.0, 1.0), last: None, vel: 0.0, pressure: 0.0 }
    }

    /// Ekran pikseli, basınç ve saniye alır; süzülmüş değerleri döndürür.
    pub fn push(&mut self, x: f32, y: f32, p: f32, t: f64) -> (f32, f32, f32) {
        let Some((lx, ly, lt)) = self.last else {
            self.last = Some((x, y, t));
            self.pressure = p;
            return (x, y, p);
        };
        let dt = ((t - lt) as f32).clamp(0.0005, 0.05);
        let alpha = |cut: f32| 1.0 / (1.0 + 1.0 / (TAU * cut * dt));
        self.pressure += (p - self.pressure) * alpha(14.0);
        let speed = (x - lx).hypot(y - ly) / dt;
        self.vel += (speed - self.vel) * alpha(8.0);
        let a = if self.level <= 0.01 {
            1.0
        } else {
            alpha(1.2 + 26.0 * (1.0 - self.level).powi(2) + self.vel * 0.035)
        };
        let (nx, ny) = (lx + (x - lx) * a, ly + (y - ly) * a);
        self.last = Some((nx, ny, t));
        (nx, ny, self.pressure)
    }
}

/// Basıncı kalınlığa çevirir. `sens` 0: sabit kalınlık, 1: tam basınç etkisi. `gamma` > 1: sert uç hissi.
pub fn width_for(base: f32, pressure: f32, sens: f32, gamma: f32) -> f32 {
    let p = pressure.clamp(0.0, 1.0).powf(gamma);
    let (lo, hi) = (1.0 - 0.82 * sens, 1.0 + 0.6 * sens);
    base * (lo + (hi - lo) * p)
}

// ---------------------------------------------------------------- geometri

/// Eğriyi verilen ölçekte (piksel/punto) pürüzsüz görünecek kadar böler.
pub fn flatten(s: &Stroke, scale: f32) -> Vec<Pt> {
    let p = &s.pts;
    if p.len() < 3 || !s.smooth {
        return p.clone();
    }
    let tangent = |i: usize| -> (f32, f32) {
        let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(p.len() - 1)]);
        let d = if i > 0 { p[i].dist(a) } else { 0.0 } + if i + 1 < p.len() { p[i].dist(b) } else { 0.0 };
        if d < 1e-5 { (0.0, 0.0) } else { ((b.x - a.x) / d, (b.y - a.y) / d) }
    };
    let mut out = Vec::with_capacity(p.len() * 2);
    out.push(p[0]);
    let mut m0 = tangent(0);
    for i in 0..p.len() - 1 {
        let (a, b, m1) = (p[i], p[i + 1], tangent(i + 1));
        let d = a.dist(b);
        let n = ((d * scale / 3.5).ceil() as usize).clamp(1, 24);
        for k in 1..n {
            let t = k as f32 / n as f32;
            let (t2, t3) = (t * t, t * t * t);
            let (h00, h10, h01, h11) = (2.0 * t3 - 3.0 * t2 + 1.0, t3 - 2.0 * t2 + t, -2.0 * t3 + 3.0 * t2, t3 - t2);
            out.push(Pt::new(
                h00 * a.x + h10 * d * m0.0 + h01 * b.x + h11 * d * m1.0,
                h00 * a.y + h10 * d * m0.1 + h01 * b.y + h11 * d * m1.1,
                a.w + (b.w - a.w) * t,
            ));
        }
        out.push(b);
        m0 = m1;
    }
    out
}

/// Kendi üstüne katlanmayan şerit parçası; `n` birim normaller.
struct Ribbon {
    p: Vec<Pt>,
    n: Vec<(f32, f32)>,
}

/// Keskin dönüşlerde şeridi böler; her parça yuvarlak uçla çizildiği için birleşim yerinde boşluk kalmaz.
fn ribbons(src: &[Pt]) -> Vec<Ribbon> {
    let mut p: Vec<Pt> = Vec::with_capacity(src.len());
    for q in src {
        if p.last().map_or(true, |l| l.dist(*q) > 1e-3) {
            p.push(*q);
        }
    }
    if p.len() < 2 {
        return vec![Ribbon { n: vec![(0.0, 1.0); p.len()], p }];
    }
    let nrm = |a: Pt, b: Pt| {
        let d = a.dist(b);
        (-(b.y - a.y) / d, (b.x - a.x) / d)
    };
    let mut out = vec![];
    let n0 = nrm(p[0], p[1]);
    let mut cur = Ribbon { p: vec![p[0]], n: vec![n0] };
    for i in 1..p.len() {
        let nin = nrm(p[i - 1], p[i]);
        let last = i + 1 == p.len();
        let nout = if last { nin } else { nrm(p[i], p[i + 1]) };
        let cos = nin.0 * nout.0 + nin.1 * nout.1;
        let seg = p[i].dist(p[i - 1]).min(if last { f32::MAX } else { p[i].dist(p[i + 1]) });
        // Dönüş açısı * yarı kalınlık parça boyunu aşarsa iç kenar ters döner.
        let fold = (1.0 - cos).max(0.0).sqrt() * 1.42 * p[i].w * 0.5 > seg * 0.9;
        if !last && (cos < 0.7 || fold) {
            cur.p.push(p[i]);
            cur.n.push(nin);
            out.push(std::mem::replace(&mut cur, Ribbon { p: vec![p[i]], n: vec![nout] }));
        } else {
            let (x, y) = (nin.0 + nout.0, nin.1 + nout.1);
            let l = x.hypot(y).max(1e-6);
            cur.p.push(p[i]);
            cur.n.push((x / l, y / l));
        }
    }
    out.push(cur);
    out
}

fn cap_steps(r_px: f32) -> usize {
    ((r_px.max(0.5).sqrt() * 4.0) as usize).clamp(4, 24)
}

/// Kalem çizgisini kenar yumuşatmalı üçgenlere çevirir. Konumlar sayfa orijinine göre ekran birimidir.
pub fn pen_mesh(m: &mut Mesh, s: &Stroke, scale: f32, ppp: f32, color: Color32) {
    let f = 0.5 / ppp; // yarım fiziksel piksel
    let px = scale * ppp;
    for r in ribbons(&flatten(s, px)) {
        let base = m.vertices.len() as u32;
        for (p, n) in r.p.iter().zip(&r.n) {
            let (h, c) = thin(p.w * scale * 0.5, f, color);
            let (x, y) = (p.x * scale, p.y * scale);
            for (o, c) in [(h + f, Color32::TRANSPARENT), (h - f, c), (-(h - f), c), (-(h + f), Color32::TRANSPARENT)] {
                m.colored_vertex(Pos2::new(x + n.0 * o, y + n.1 * o), c);
            }
        }
        for i in 0..r.p.len().saturating_sub(1) as u32 {
            let (a, b) = (base + i * 4, base + i * 4 + 4);
            for k in 0..3 {
                m.add_triangle(a + k, a + k + 1, b + k);
                m.add_triangle(a + k + 1, b + k + 1, b + k);
            }
        }
        if r.p.is_empty() {
            continue;
        }
        let dot = r.p.len() == 1;
        let mut cap = |i: usize, dir: f32, sweep: f32| {
            let (p, n) = (r.p[i], r.n[i]);
            let (h, c) = thin(p.w * scale * 0.5, f, color);
            let steps = cap_steps(h * ppp) * if dot { 2 } else { 1 };
            let a0 = n.1.atan2(n.0);
            let ctr = m.vertices.len() as u32;
            let (x, y) = (p.x * scale, p.y * scale);
            m.colored_vertex(Pos2::new(x, y), c);
            for k in 0..=steps {
                let (sn, cs) = (a0 + dir * sweep * k as f32 / steps as f32).sin_cos();
                m.colored_vertex(Pos2::new(x + cs * (h - f), y + sn * (h - f)), c);
                m.colored_vertex(Pos2::new(x + cs * (h + f), y + sn * (h + f)), Color32::TRANSPARENT);
                if k > 0 {
                    let j = ctr + 1 + (k as u32 - 1) * 2;
                    m.add_triangle(ctr, j, j + 2);
                    m.add_triangle(j, j + 1, j + 2);
                    m.add_triangle(j + 1, j + 3, j + 2);
                }
            }
        };
        if dot {
            cap(0, 1.0, TAU);
        } else {
            cap(0, 1.0, PI);
            cap(r.p.len() - 1, -1.0, PI);
        }
    }
}

/// Bir pikselden ince çizgiyi inceltmek yerine saydamlaştırır; aksi halde kesik kesik görünür.
fn thin(h: f32, f: f32, c: Color32) -> (f32, Color32) {
    if h >= f { (h, c) } else { (f, c.gamma_multiply((h / f).max(0.25))) }
}

/// Aynı yönde sarımlı kapalı çokgenler; nonzero dolguyla birleşimleri çizginin tam alanını verir.
pub fn outline(s: &Stroke, scale: f32) -> Vec<Vec<(f32, f32)>> {
    ribbons(&flatten(s, scale))
        .into_iter()
        .filter(|r| !r.p.is_empty())
        .map(|r| {
            let mut v = vec![];
            let arc = |v: &mut Vec<(f32, f32)>, p: Pt, a0: f32, sweep: f32, steps: usize| {
                for k in 1..steps {
                    let (sn, cs) = (a0 + sweep * k as f32 / steps as f32).sin_cos();
                    v.push((p.x + cs * p.w * 0.5, p.y + sn * p.w * 0.5));
                }
            };
            let (first, last) = (r.p[0], *r.p.last().unwrap());
            if r.p.len() == 1 {
                arc(&mut v, first, 0.0, -TAU, cap_steps(first.w * 0.5 * scale) * 2 + 1);
                return v;
            }
            let side = |p: &Pt, n: &(f32, f32), k: f32| (p.x + n.0 * p.w * 0.5 * k, p.y + n.1 * p.w * 0.5 * k);
            v.extend(r.p.iter().zip(&r.n).map(|(p, n)| side(p, n, 1.0)));
            let n = r.n.last().unwrap();
            arc(&mut v, last, n.1.atan2(n.0), -PI, cap_steps(last.w * 0.5 * scale));
            v.extend(r.p.iter().zip(&r.n).rev().map(|(p, n)| side(p, n, -1.0)));
            let n = r.n[0];
            arc(&mut v, first, (-n.1).atan2(-n.0), -PI, cap_steps(first.w * 0.5 * scale));
            v
        })
        .collect()
}

/// Fosforlu kalem için üçgen köşeleri. Üst üste binme MIN/MAX karışımında görünmez (bkz. canvas.rs).
pub fn highlighter_tris(out: &mut Vec<[f32; 2]>, s: &Stroke, scale: f32, ppp: f32) {
    let at = |p: Pt, n: (f32, f32), k: f32| {
        let h = p.w * 0.5 * k;
        [(p.x + n.0 * h) * scale, (p.y + n.1 * h) * scale]
    };
    for r in ribbons(&flatten(s, scale * ppp)) {
        for i in 1..r.p.len() {
            let (a, b, na, nb) = (r.p[i - 1], r.p[i], r.n[i - 1], r.n[i]);
            let q = [at(a, na, 1.0), at(a, na, -1.0), at(b, nb, 1.0), at(b, nb, -1.0)];
            out.extend([q[0], q[1], q[2], q[1], q[3], q[2]]);
        }
        for p in [r.p.first(), r.p.last()].into_iter().flatten() {
            let n = cap_steps(p.w * 0.5 * scale * ppp) * 2;
            let c = [p.x * scale, p.y * scale];
            let e = |k: usize| {
                let (s, c) = (TAU * k as f32 / n as f32).sin_cos();
                at(*p, (c, s), 1.0)
            };
            for k in 0..n {
                out.extend([c, e(k), e(k + 1)]);
            }
        }
    }
}

// ---------------------------------------------------------------- isabet, silgi, kement

fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx * dx + dy * dy;
    let t = if l < 1e-9 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l).clamp(0.0, 1.0) };
    (p.0 - a.0 - dx * t).hypot(p.1 - a.1 - dy * t)
}

fn segs_dist(a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> f32 {
    let cross = |o: (f32, f32), p: (f32, f32), q: (f32, f32)| (p.0 - o.0) * (q.1 - o.1) - (p.1 - o.1) * (q.0 - o.0);
    let (d1, d2, d3, d4) = (cross(c, d, a), cross(c, d, b), cross(a, b, c), cross(a, b, d));
    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        return 0.0;
    }
    seg_dist(a, c, d).min(seg_dist(b, c, d)).min(seg_dist(c, a, b)).min(seg_dist(d, a, b))
}

/// `a`-`b` yolunda `r` yarıçaplı daire çizgiye değiyor mu?
pub fn hits(s: &Stroke, a: (f32, f32), b: (f32, f32), r: f32) -> bool {
    let k = s.bbox;
    if a.0.max(b.0) + r < k[0] || a.0.min(b.0) - r > k[2] || a.1.max(b.1) + r < k[1] || a.1.min(b.1) - r > k[3] {
        return false;
    }
    if s.kind == Kind::Image {
        return true;
    }
    let p = &s.pts;
    if p.len() == 1 {
        return seg_dist((p[0].x, p[0].y), a, b) <= r + p[0].w * 0.5;
    }
    p.windows(2).any(|w| segs_dist(a, b, (w[0].x, w[0].y), (w[1].x, w[1].y)) <= r + (w[0].w + w[1].w) * 0.25)
}

/// Çizginin silgi altında kalan kısmını keser. `None`: dokunmadı. Boş liste: tamamen silindi.
pub fn erase_part(s: &Stroke, a: (f32, f32), b: (f32, f32), r: f32) -> Option<Vec<Stroke>> {
    if !hits(s, a, b, r) {
        return None;
    }
    let step = (r * 0.25).clamp(0.3, 2.0);
    let mut dense: Vec<Pt> = vec![];
    for q in flatten(s, 1.0) {
        if let Some(l) = dense.last().copied() {
            // Yalnızca silgiye yakın parçaları sıklaştır, uzak noktaları çoğaltma.
            let near = segs_dist(a, b, (l.x, l.y), (q.x, q.y)) <= r + q.w + step;
            let n = if near { (l.dist(q) / step).ceil().max(1.0) as usize } else { 1 };
            for k in 1..n {
                let t = k as f32 / n as f32;
                dense.push(Pt::new(l.x + (q.x - l.x) * t, l.y + (q.y - l.y) * t, l.w + (q.w - l.w) * t));
            }
        }
        dense.push(q);
    }
    let mut parts = vec![];
    let mut cur = vec![];
    let mut cut = false;
    for q in dense {
        if seg_dist((q.x, q.y), a, b) <= r + q.w * 0.35 {
            cut = true;
            if !cur.is_empty() {
                parts.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(q);
        }
    }
    if !cut {
        return None;
    }
    parts.push(cur);
    Some(
        parts
            .into_iter()
            .filter(|p| p.len() >= 2 && p.windows(2).map(|w| w[0].dist(w[1])).sum::<f32>() > 0.8)
            .map(|p| Stroke::new(s.kind, s.color, s.smooth, p))
            .collect(),
    )
}

fn inside(poly: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut c = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[j]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            c = !c;
        }
        j = i;
    }
    c
}

/// Noktalarının en az %60'ı kementin içindeyse çizgi seçilir.
pub fn lassoed(s: &Stroke, poly: &[(f32, f32)]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    if s.kind == Kind::Image {
        let b = s.bbox;
        return inside(poly, (b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
    }
    // Uzun düz parçalar az noktayla tutulur; uzunluğa göre örnekle.
    let mut total = 0;
    let mut inn = 0;
    let mut test = |x: f32, y: f32| {
        total += 1;
        inn += inside(poly, x, y) as usize;
    };
    test(s.pts[0].x, s.pts[0].y);
    for w in s.pts.windows(2) {
        let n = (w[0].dist(w[1]) / 4.0).ceil().max(1.0) as usize;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            test(w[0].x + (w[1].x - w[0].x) * t, w[0].y + (w[1].y - w[0].y) * t);
        }
    }
    inn * 10 >= total * 6
}

/// Gereksiz noktaları atar (Ramer–Douglas–Peucker, kalınlık farkını da gözetir).
pub fn simplify(p: &[Pt], eps: f32) -> Vec<Pt> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let mut keep = vec![false; p.len()];
    keep[0] = true;
    keep[p.len() - 1] = true;
    let mut st = vec![(0, p.len() - 1)];
    while let Some((i, j)) = st.pop() {
        let (mut best, mut at) = (0.0, 0);
        for k in i + 1..j {
            let t = (k - i) as f32 / (j - i) as f32;
            let dw = (p[k].w - (p[i].w + (p[j].w - p[i].w) * t)).abs() * 0.5;
            let d = seg_dist((p[k].x, p[k].y), (p[i].x, p[i].y), (p[j].x, p[j].y)).max(dw);
            if d > best {
                (best, at) = (d, k);
            }
        }
        if best > eps {
            keep[at] = true;
            st.push((i, at));
            st.push((at, j));
        }
    }
    p.iter().zip(keep).filter(|(_, k)| *k).map(|(p, _)| *p).collect()
}

// ---------------------------------------------------------------- şekiller

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Shape {
    Line,
    Arrow,
    Rect,
    Ellipse,
}

/// `lock`: kare/daire ya da 15 derecelik açı.
pub fn shape_pts(k: Shape, a: (f32, f32), mut b: (f32, f32), w: f32, lock: bool) -> Vec<Pt> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy);
    match k {
        Shape::Line | Shape::Arrow => {
            let ang = dy.atan2(dx);
            let near = (ang / (PI / 2.0)).round() * (PI / 2.0);
            let snap = if lock {
                Some((ang / (PI / 12.0)).round() * (PI / 12.0))
            } else {
                // Neredeyse yatay ya da dikeyse düzelt.
                ((ang - near).abs() < 0.035).then_some(near)
            };
            if let Some(s) = snap {
                b = (a.0 + s.cos() * len, a.1 + s.sin() * len);
            }
        }
        _ if lock => {
            let m = dx.abs().max(dy.abs());
            b = (a.0 + m.copysign(dx), a.1 + m.copysign(dy));
        }
        _ => {}
    }
    let p = |x: f32, y: f32| Pt::new(x, y, w);
    match k {
        Shape::Line => vec![p(a.0, a.1), p(b.0, b.1)],
        Shape::Arrow => {
            let ang = (b.1 - a.1).atan2(b.0 - a.0);
            let h = (w * 4.5 + 5.0).min(len * 0.5);
            let q = |d: f32| p(b.0 - h * (ang + d).cos(), b.1 - h * (ang + d).sin());
            vec![p(a.0, a.1), p(b.0, b.1), q(0.45), p(b.0, b.1), q(-0.45)]
        }
        Shape::Rect => vec![p(a.0, a.1), p(b.0, a.1), p(b.0, b.1), p(a.0, b.1), p(a.0, a.1)],
        Shape::Ellipse => {
            let (cx, cy, rx, ry) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, (b.0 - a.0).abs() / 2.0, (b.1 - a.1).abs() / 2.0);
            (0..=64).map(|i| (TAU * i as f32 / 64.0).sin_cos()).map(|(s, c)| p(cx + rx * c, cy + ry * s)).collect()
        }
    }
}

/// Serbest çizimi şekle benzetir ("çiz ve bekle"). Emin değilse `None`.
pub fn recognize(p: &[Pt]) -> Option<(Shape, (f32, f32), (f32, f32))> {
    if p.len() < 4 {
        return None;
    }
    let (a, b) = (p[0], p[p.len() - 1]);
    let len: f32 = p.windows(2).map(|w| w[0].dist(w[1])).sum();
    let chord = a.dist(b);
    let dev = p.iter().map(|q| seg_dist((q.x, q.y), (a.x, a.y), (b.x, b.y))).fold(0.0, f32::max);
    if chord > len * 0.85 && dev < chord * 0.09 {
        return Some((Shape::Line, (a.x, a.y), (b.x, b.y)));
    }
    if chord > len * 0.18 {
        return None;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for q in p {
        (x0, y0, x1, y1) = (x0.min(q.x), y0.min(q.y), x1.max(q.x), y1.max(q.y));
    }
    let (rx, ry) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    if rx.min(ry) < rx.max(ry) * 0.12 {
        return None;
    }
    let (cx, cy) = (x0 + rx, y0 + ry);
    let (mut ee, mut er) = (0.0, 0.0);
    for q in p {
        let (u, v) = ((q.x - cx) / rx, (q.y - cy) / ry);
        ee += (u.hypot(v) - 1.0).abs();
        er += (u.abs().max(v.abs()) - 1.0).abs();
    }
    let n = p.len() as f32;
    let (ee, er) = (ee / n, er / n);
    if ee.min(er) > 0.14 {
        return None;
    }
    Some((if ee < er { Shape::Ellipse } else { Shape::Rect }, (x0, y0), (x1, y1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(w: f32) -> Stroke {
        Stroke::new(Kind::Pen, [0; 3], true, vec![Pt::new(0.0, 0.0, w), Pt::new(100.0, 0.0, w)])
    }

    #[test]
    fn partial_erase_splits_line() {
        let parts = erase_part(&line(2.0), (50.0, -20.0), (50.0, 20.0), 5.0).unwrap();
        assert_eq!(parts.len(), 2);
        let end = parts[0].pts.last().unwrap().x;
        assert!(end > 41.0 && end < 45.5, "{end}");
        assert!(erase_part(&line(2.0), (50.0, 20.0), (60.0, 20.0), 5.0).is_none());
        assert!(erase_part(&line(2.0), (-10.0, 0.0), (110.0, 0.0), 5.0).unwrap().is_empty());
    }

    #[test]
    fn fast_eraser_does_not_skip() {
        // Tek örnekte çizginin üstünden atlayan hızlı hareket de silmeli.
        assert!(hits(&line(1.0), (30.0, -300.0), (35.0, 300.0), 1.0));
    }

    #[test]
    fn recognizes_shapes() {
        let wob = |i: usize| ((i * 7919) % 13) as f32 / 13.0 - 0.5;
        let l: Vec<Pt> = (0..40).map(|i| Pt::new(i as f32 * 5.0, i as f32 * 2.0 + wob(i) * 3.0, 2.0)).collect();
        assert_eq!(recognize(&l).unwrap().0, Shape::Line);
        let c: Vec<Pt> = (0..60)
            .map(|i| i as f32 / 60.0 * TAU)
            .enumerate()
            .map(|(i, a)| Pt::new(a.cos() * (50.0 + wob(i) * 4.0), a.sin() * 40.0, 2.0))
            .collect();
        assert_eq!(recognize(&c).unwrap().0, Shape::Ellipse);
        let mut r = vec![];
        for (a, b) in [((0., 0.), (80., 0.)), ((80., 0.), (80., 50.)), ((80., 50.), (0., 50.)), ((0., 50.), (0., 2.))] {
            r.extend((0..20).map(|k| k as f32 / 20.0).map(|t| Pt::new(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + 0.6, 2.0)));
        }
        assert_eq!(recognize(&r).unwrap().0, Shape::Rect);
        // El yazısı benzeri zikzak şekle çevrilmemeli.
        let z: Vec<Pt> = (0..50).map(|i| Pt::new(i as f32 * 2.0, if i % 10 < 5 { 0.0 } else { 25.0 }, 2.0)).collect();
        assert!(recognize(&z).is_none());
    }

    #[test]
    fn lasso_selects_by_majority() {
        let sq = [(-5.0, -5.0), (70.0, -5.0), (70.0, 5.0), (-5.0, 5.0)];
        assert!(lassoed(&line(1.0), &sq));
        let small = [(-5.0, -5.0), (40.0, -5.0), (40.0, 5.0), (-5.0, 5.0)];
        assert!(!lassoed(&line(1.0), &small));
    }

    #[test]
    fn pressure_and_smoothing() {
        assert!(width_for(2.0, 0.1, 1.0, 1.0) < width_for(2.0, 0.9, 1.0, 1.0));
        assert_eq!(width_for(2.0, 0.1, 0.0, 1.0), 2.0);
        // Titreme azalmalı, hızlı çizgide gecikme küçük kalmalı.
        let mut s = Smoother::new(0.6);
        let mut worst: f32 = 0.0;
        for i in 0..200 {
            let j = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (_, y, _) = s.push(i as f32 * 0.05, j, 0.5, i as f64 / 200.0);
            if i > 20 {
                worst = worst.max(y.abs());
            }
        }
        assert!(worst < 0.6, "{worst}");
        let mut s = Smoother::new(0.6);
        let mut lag = 0.0;
        for i in 0..200 {
            let x = i as f32 * 10.0; // 2000 px/sn
            lag = x - s.push(x, 0.0, 0.5, i as f64 / 200.0).0;
        }
        assert!(lag < 12.0, "{lag}");
    }

    #[test]
    fn mesh_is_finite_and_simplify_keeps_ends() {
        let pts: Vec<Pt> = (0..400).map(|i| (i as f32 * 0.1).sin_cos()).enumerate()
            .map(|(i, (s, c))| Pt::new(c * 3.0 + i as f32 * 0.02, s * 3.0, 4.0)).collect();
        let s = Stroke::new(Kind::Pen, [0; 3], true, pts.clone());
        let mut m = Mesh::default();
        pen_mesh(&mut m, &s, 2.0, 1.0, Color32::BLACK);
        assert!(m.is_valid() && m.vertices.iter().all(|v| v.pos.x.is_finite() && v.pos.y.is_finite()));
        let z = simplify(&pts, 0.05);
        assert!(z.len() < pts.len() && z[0] == pts[0] && z.last() == pts.last());
    }

    #[test]
    fn outline_winding_is_consistent() {
        // Tüm parçaların sarım yönü aynı olmalı, yoksa PDF'te delik oluşur.
        let s = Stroke::new(Kind::Pen, [0; 3], false,
            vec![Pt::new(0., 0., 6.), Pt::new(50., 0., 6.), Pt::new(50., 40., 6.), Pt::new(3., 2., 6.), Pt::new(3., 2., 6.)]);
        for s in [s, Stroke::new(Kind::Pen, [0; 3], true, vec![Pt::new(5., 5., 4.)])] {
            for poly in outline(&s, 3.0) {
                let area: f32 = (0..poly.len()).map(|i| {
                    let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                    a.0 * b.1 - b.0 * a.1
                }).sum();
                assert!(area < 0.0, "{area}");
            }
        }
    }
}
