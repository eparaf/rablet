// Dizgi ve çizim araçları: KaTeX formül, rough.js el çizimi, kutular.
import { createRequire } from 'module';
import os from 'os';
export const MOD = process.env.DERS_MODULES || os.homedir() + '/.cache/rablet-ders/';
const req = createRequire(MOD);
const katex = req('katex'), rough = req('roughjs/bundled/rough.cjs.js');
export const R = String.raw;

export const C = { k: '#23262f', kir: '#d6323a', mavi: '#1f5fd0', yes: '#128a4c', mor: '#7a3cc8', tur: '#e0700a', gri: '#7d8596', acik: '#dfe4ee', sari: '#ffd84d', pem: '#e0458f', cam: '#0b8f9c' };
const macros = {
  '\\R': '\\mathbb{R}', '\\Z': '\\mathbb{Z}', '\\f': '\\dfrac{#1}{#2}', '\\d': '^{\\circ}',
  '\\kir': `\\textcolor{${C.kir.slice(1)}}{#1}`, '\\mavi': `\\textcolor{${C.mavi.slice(1)}}{#1}`, '\\yes': `\\textcolor{${C.yes.slice(1)}}{#1}`,
  '\\mor': `\\textcolor{${C.mor.slice(1)}}{#1}`, '\\tur': `\\textcolor{${C.tur.slice(1)}}{#1}`, '\\gri': `\\textcolor{${C.gri.slice(1)}}{#1}`,
};
export const K = (t, d = false) => katex.renderToString(t.replace(/Ç/g, '{\\text{Ç}}'), { displayMode: d, throwOnError: true, macros: { ...macros }, strict: false, output: 'html' });

/** $satır içi$, $$ayrı satır$$, **kalın**, ==fosforlu==, ~~kısa not~~ */
export function m(s) {
  const keep = [];
  const put = (h) => `\u0001${keep.push(h) - 1}\u0002`;
  s = String(s).replace(/\$\$([\s\S]+?)\$\$/g, (_, t) => put(K(t, true))).replace(/([(“"]*)\$([^$]+?)\$([^\s<$*=~]*)/g, (_, o, t, p) => put(p || o ? `<span class="nb">${o}${K(t)}${p}</span>` : K(t)));
  s = s.replace(/\*\*([\s\S]+?)\*\*/g, '<b>$1</b>').replace(/==([\s\S]+?)==/g, '<mark>$1</mark>').replace(/~~([\s\S]+?)~~/g, '<i class="not">$1</i>');
  return s.replace(/\u0001(\d+)\u0002/g, (_, i) => keep[i]);
}

// ------------------------------------------------------------ el çizimi
let seed = 1;
export class Ciz {
  constructor(w, h, o = {}) { this.w = w; this.h = h; this.o = []; this.g = rough.generator(); this.r = o.r ?? 0.9; }
  _(d) { for (const p of this.g.toPaths(d)) this.o.push(`<path d="${p.d.replace(/(\d+\.\d\d)\d+/g, '$1')}" stroke="${p.stroke}" stroke-width="${p.strokeWidth}" fill="${p.fill || 'none'}" stroke-linecap="round"${this.dash ? ` stroke-dasharray="${this.dash}"` : ''}/>`); return this; }
  opt(o) { return { roughness: o.r ?? this.r, bowing: 0.8, seed: ++seed, stroke: o.c ?? C.k, strokeWidth: o.w ?? 1.8, disableMultiStroke: o.tek ?? true, preserveVertices: true, ...(o.f ? { fill: o.f, fillStyle: o.fs ?? 'hachure', hachureGap: o.gap ?? 5, fillWeight: o.fw ?? 1.2, hachureAngle: o.ang ?? -41 } : {}), ...(o.sil ? { stroke: 'none' } : {}) }; }
  line(x1, y1, x2, y2, o = {}) { if (o.kes) { this.o.push(`<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${o.c ?? C.gri}" stroke-width="${o.w ?? 1.4}" stroke-dasharray="${o.kes === true ? '5 5' : o.kes}" stroke-linecap="round"/>`); return this; } return this._(this.g.line(x1, y1, x2, y2, this.opt(o))); }
  rect(x, y, w, h, o = {}) { return this._(this.g.rectangle(x, y, w, h, this.opt(o))); }
  circ(x, y, r, o = {}) { return this._(this.g.circle(x, y, 2 * r, this.opt({ r: 0.6, ...o }))); }
  elip(x, y, w, h, o = {}) { return this._(this.g.ellipse(x, y, w, h, this.opt(o))); }
  poly(pts, o = {}) { return this._(this.g.polygon(pts, this.opt(o))); }
  /** Ölçüsü önemli eğriler pürüzsüz çizilir. */
  yol(pts, o = {}) { this.o.push(`<path d="M${pts.map((p) => p.map((v) => +v.toFixed(1)).join(' ')).join('L')}" fill="none" stroke="${o.c ?? C.k}" stroke-width="${o.w ?? 2.6}" stroke-linecap="round" stroke-linejoin="round"${o.kes ? ' stroke-dasharray="6 6"' : ''}/>`); return this; }
  yay(x, y, r, a, b, o = {}) { const n = Math.max(8, Math.abs(b - a) / 4), p = []; for (let i = 0; i <= n; i++) { const t = ((a + (b - a) * i / n) * Math.PI) / 180; const q = (o.sar ? r + o.sar * i / n : r); p.push([x + q * Math.cos(t), y - q * Math.sin(t)]); } this.yol(p, { w: 2, ...o }); if (o.ok) { const e = p[p.length - 1], f = p[p.length - 3]; this.uc(f[0], f[1], e[0], e[1], o); } return this; }
  uc(x1, y1, x2, y2, o = {}) { const a = Math.atan2(y2 - y1, x2 - x1), L = o.L ?? 8; for (const s of [-0.45, 0.45]) this.o.push(`<line x1="${x2}" y1="${y2}" x2="${(x2 - L * Math.cos(a + s)).toFixed(1)}" y2="${(y2 - L * Math.sin(a + s)).toFixed(1)}" stroke="${o.c ?? C.k}" stroke-width="${o.w ?? 1.8}" stroke-linecap="round"/>`); return this; }
  ok(x1, y1, x2, y2, o = {}) { this.line(x1, y1, x2, y2, o); return this.uc(x1, y1, x2, y2, o); }
  /** Kıvrımlı ok */
  kok(x1, y1, x2, y2, b, o = {}) { const mx = (x1 + x2) / 2 + b * (y2 - y1) / 100, my = (y1 + y2) / 2 - b * (x2 - x1) / 100, p = []; for (let i = 0; i <= 16; i++) { const t = i / 16; p.push([(1 - t) ** 2 * x1 + 2 * t * (1 - t) * mx + t * t * x2, (1 - t) ** 2 * y1 + 2 * t * (1 - t) * my + t * t * y2]); } this.yol(p, { w: 2, ...o }); return this.uc(p[14][0], p[14][1], x2, y2, { w: 2, ...o }); }
  nokta(x, y, o = {}) { this.o.push(`<circle cx="${x}" cy="${y}" r="${o.r ?? 4.2}" fill="${o.bos ? '#fff' : o.c ?? C.k}" stroke="${o.c ?? C.k}" stroke-width="2"/>`); return this; }
  t(x, y, s, o = {}) { this.o.push(`<text x="${x}" y="${y}" font-size="${o.s ?? 15}" fill="${o.c ?? C.k}" text-anchor="${o.a ?? 'middle'}" font-family="${o.b ? 'Caveat Brush' : 'Patrick Hand'}"${o.d ? ` transform="rotate(${o.d} ${x} ${y})"` : ''}>${s}</text>`); return this; }
  /** Formül etiketi; (x,y) merkez */
  f(x, y, s, o = {}) { const W = 260, H = 60, a = o.a ?? 'middle', L = a === 'middle' ? x - W / 2 : a === 'start' ? x : x - W; this.o.push(`<foreignObject x="${L}" y="${y - H / 2}" width="${W}" height="${H}"><div class="fl" style="color:${o.c ?? C.k};font-size:${o.s ?? 14}px;justify-content:${a === 'middle' ? 'center' : a === 'start' ? 'flex-start' : 'flex-end'}">${o.z ? `<span style="background:#fff;padding:0 3px">${K(s)}</span>` : K(s)}</div></foreignObject>`); return this; }
  kisi(x, y, k = 1, o = {}) { const c = o.c ?? C.k, w = { c, w: 2 }; this.circ(x, y - 34 * k, 8 * k, { ...w, f: o.f, fs: 'solid' }); this.line(x, y - 26 * k, x, y - 9 * k, w); this.line(x, y - 9 * k, x - 7 * k, y + 5 * k, w); this.line(x, y - 9 * k, x + 7 * k, y + 5 * k, w); const [a, b] = o.kol ?? [[-10, -14], [10, -14]]; this.line(x, y - 21 * k, x + a[0] * k, y + a[1] * k, w); this.line(x, y - 21 * k, x + b[0] * k, y + b[1] * k, w); return this; }
  yuz(x, y, r, mutlu = true, o = {}) { this.circ(x, y, r, { f: o.f ?? '#ffe27a', fs: 'solid', w: 2 }); this.nokta(x - r * 0.35, y - r * 0.2, { r: r * 0.09 }); this.nokta(x + r * 0.35, y - r * 0.2, { r: r * 0.09 }); return mutlu ? this.yay(x, y + r * 0.05, r * 0.5, 200, 340) : this.yay(x, y + r * 0.7, r * 0.45, 35, 145); }
  /** Koordinat düzlemi. b: [sol,üst,gen,yük] */
  duz(x, y, b, o = {}) {
    const [L, T, W, H] = b ?? [6, 6, this.w - 12, this.h - 12], X = (v) => L + ((v - x[0]) / (x[1] - x[0])) * W, Y = (v) => T + H - ((v - y[0]) / (y[1] - y[0])) * H, S = this;
    const gx = o.x0 ?? 0, gy = o.y0 ?? 0;
    if (o.izgara) { for (let i = Math.ceil(x[0]); i <= x[1]; i++) S.line(X(i), T, X(i), T + H, { kes: '1 0', c: '#e9edf5', w: 1 }); for (let i = Math.ceil(y[0]); i <= y[1]; i++) S.line(L, Y(i), L + W, Y(i), { kes: '1 0', c: '#e9edf5', w: 1 }); }
    if (!o.eksensiz) { S.ok(L, Y(gy), L + W, Y(gy), { w: 1.6, c: '#4a5162' }); S.ok(X(gx), T + H, X(gx), T, { w: 1.6, c: '#4a5162' }); S.f(L + W - 1, Y(gy) - 11, o.ex ?? 'x', { c: '#4a5162' }); S.f(X(gx) - 11, T + 5, o.ey ?? 'y', { c: '#4a5162' }); }
    const P = {
      X, Y,
      fn(g, a, z, q = {}) { const n = q.n ?? 90, p = []; const flush = () => { if (p.length > 1) S.yol([...p], q); p.length = 0; }; for (let i = 0; i <= n; i++) { const u = a + ((z - a) * i) / n, v = g(u); if (!isFinite(v) || v > y[1] + 0.02 || v < y[0] - 0.02) flush(); else p.push([X(u), Y(v)]); } flush(); return P; },
      alan(g, a, z, q = {}) { const h = q.alt ?? (() => 0), p = []; for (let i = 0; i <= 30; i++) { const u = a + ((z - a) * i) / 30; p.push([X(u), Y(g(u))]); } for (let i = 30; i >= 0; i--) { const u = a + ((z - a) * i) / 30; p.push([X(u), Y(h(u))]); } S.poly(p, { sil: true, f: q.c ?? C.mavi, fw: 1.4, gap: 6, r: 0.5, ...q }); return P; },
      n(u, v, q = {}) { S.nokta(X(u), Y(v), q); return P; },
      dik(u, v, q = {}) { S.line(X(u), Y(gy), X(u), Y(v), { kes: true, ...q }); S.line(X(gx), Y(v), X(u), Y(v), { kes: true, ...q }); return P; },
      cx(u, s, q = {}) { S.line(X(u), Y(gy) - 3, X(u), Y(gy) + 3, { kes: '1 0', c: '#4a5162' }); S.f(X(u), Y(gy) + (q.dy ?? 13), s ?? String(u), { s: 13, ...q }); return P; },
      cy(v, s, q = {}) { S.line(X(gx) - 3, Y(v), X(gx) + 3, Y(v), { kes: '1 0', c: '#4a5162' }); S.f(X(gx) + (q.dx ?? -7), Y(v), s ?? String(v), { s: 13, a: (q.dx ?? -7) > 0 ? 'start' : 'end', ...q }); return P; },
      f(u, v, s, q = {}) { S.f(X(u), Y(v), s, q); return P; }, t(u, v, s, q = {}) { S.t(X(u), Y(v), s, q); return P; },
    };
    return P;
  }
  svg(o = {}) { return `<svg class="ciz" viewBox="0 0 ${this.w} ${this.h}" style="width:${o.w ?? this.w}px;${o.st ?? ''}">${this.o.join('')}</svg>`; }
}
/** Kısa yazım: ciz(w,h, c=>{...}) */
export const ciz = (w, h, fn, o) => { const c = new Ciz(w, h, o); fn(c); return c.svg(o); };

// ------------------------------------------------------------ kutular
const ik = {
  kural: (c) => ciz(26, 26, (s) => { s.rect(5, 3, 16, 20, { c, w: 2 }); s.line(9, 9, 17, 9, { c }); s.line(9, 13, 17, 13, { c }); s.line(9, 17, 14, 17, { c }); }),
  somut: (c) => ciz(26, 26, (s) => { s.poly([[4, 9], [13, 4], [22, 9], [22, 19], [13, 24], [4, 19]], { c, w: 2 }); s.line(4, 9, 13, 14, { c }); s.line(22, 9, 13, 14, { c }); s.line(13, 14, 13, 24, { c }); }),
  taktik: (c) => ciz(26, 26, (s) => s.poly([[15, 2], [5, 15], [12, 15], [10, 24], [21, 10], [14, 10]], { c, w: 2, f: c, fs: 'solid', r: 0.4 })),
  tuzak: (c) => ciz(26, 26, (s) => { s.poly([[13, 3], [24, 23], [2, 23]], { c, w: 2 }); s.line(13, 10, 13, 16, { c, w: 2.4 }); s.nokta(13, 19.6, { c, r: 0.8 }); }),
  sinav: (c) => ciz(26, 26, (s) => { s.circ(13, 13, 10, { c, w: 2 }); s.circ(13, 13, 5, { c, w: 2 }); s.nokta(13, 13, { c, r: 1.4 }); }),
  ornek: (c) => ciz(26, 26, (s) => { s.circ(12, 11, 7, { c, w: 2 }); s.line(17, 16, 23, 23, { c, w: 2.6 }); }),
  sira: (c) => ciz(26, 26, (s) => { s.poly([[5, 21], [7, 15], [18, 4], [22, 8], [11, 19]], { c, w: 2 }); s.line(3, 24, 14, 24, { c }); }),
  disi: (c) => ciz(26, 26, (s) => { s.circ(13, 13, 10, { c, w: 2 }); s.line(6, 20, 20, 6, { c, w: 2.4 }); }),
};
const AD = { kural: 'Kural', somut: 'Somut düşün', taktik: 'Kolay yol', tuzak: 'Tuzak', sinav: 'Sınavda nereden çıkıyor', ornek: 'Örnek', disi: 'Kapsam dışı' };
const RENK = { kural: C.mavi, somut: C.tur, taktik: C.yes, tuzak: C.kir, sinav: C.mor, ornek: '#3b4254', sira: '#3b4254', disi: C.gri };
const kutu = (tur) => (a, b, r) => { const [bas, ic, sv] = b === undefined || (typeof b === 'string' && b.startsWith('<svg')) ? [AD[tur], a, b] : [a, b, r]; return `<section class="kt ${tur}" style="--r:${RENK[tur]}"><h4>${ik[tur](RENK[tur])}${m(bas)}</h4><div class="ic${sv ? ' yan' : ''}"><div>${m(ic)}</div>${sv ?? ''}</div></section>`; };
export const kural = kutu('kural'), somut = kutu('somut'), taktik = kutu('taktik'), tuzak = kutu('tuzak'), sinav = kutu('sinav'), disi = kutu('disi');
/** Çözümlü örnek: soru, adımlar */
export const ornek = (s, ad, sv) => `<section class="kt ornek" style="--r:${RENK.ornek}"><h4>${ik.ornek(RENK.ornek)}Örnek</h4><div class="ic${sv ? ' yan' : ''}"><div><p class="so">${m(s)}</p><ol>${ad.map((a) => `<li>${m(a)}</li>`).join('')}</ol></div>${sv ?? ''}</div></section>`;
export const fikir = (s, sv, o = {}) => `<div class="fikir${sv ? ' yan' : ''}${o.ters ? ' ters' : ''}"><div>${m(s)}</div>${sv ?? ''}</div>`;
export const orta = (sv, alt) => `<figure>${sv}${alt ? `<figcaption>${m(alt)}</figcaption>` : ''}</figure>`;
export const iki = (a, b, o = '1fr 1fr') => `<div class="iki" style="grid-template-columns:${o}"><div>${[].concat(a).join('')}</div><div>${[].concat(b).join('')}</div></div>`;
export const tablo = (r, o = {}) => `<table class="${o.s ?? ''}">${r.map((x, i) => `<tr>${x.map((y) => (i === 0 && !o.bassiz ? `<th>${m(y)}</th>` : `<td>${m(y)}</td>`)).join('')}</tr>`).join('')}</table>`;

/** İki bakış yan yana: çoğu öğrencinin ilk gördüğü, derece gözünün ilk gördüğü, farkın nedeni. */
export const goz = (soru, normal, gor, fark) => `<section class="kt" style="--r:#7a3cc8;background:#fff"><h4>İlk 5 saniye: kim ne görür?</h4>${soru ? `<p style="margin-bottom:6px">${m(soru)}</p>` : ''}<div class="iki" style="grid-template-columns:1fr 1.15fr"><div style="background:#f1f3f7;border-radius:12px 5px 11px 6px;padding:7px 11px"><span style="font:18px 'Caveat Brush';color:#7d8596">Çoğu öğrenci</span><div>${m(normal)}</div></div><div style="background:#fff3c9;border-radius:12px 5px 11px 6px;padding:7px 11px"><span style="font:18px 'Caveat Brush';color:#b35a00">Derece gözü</span><div>${m(gor)}</div></div></div>${fark ? `<p style="margin-top:7px"><b>Farkı kapat:</b> ${m(fark)}</p>` : ''}</section>`;
export const cevaplar = [];
/** Sıra sende: [soru, cevap, kısa yol] listesi; kalan boşluk kareli yazı alanı olur. */
export const sira = (...q) => ({ q });

export const bolumler = [];
export function bolum(b) { b.no = bolumler.length + 1; b.sayfalar = []; bolumler.push(b); return (s) => b.sayfalar.push(s); }

let sno = 0;
/** Sorular ve hemen ardından çözümleri: iki ayrı kutu, sayfa bölünürse çözüm sonraki sayfaya geçebilir. */
export function siraHtml({ q }, b) {
  const kol = `style="grid-template-columns:repeat(${q.length},1fr)"`; b.sira ??= 0;
  const L = q.map(([s, c, y, ad]) => { const n = ++sno, adim = ad ?? b.coz?.[b.sira]; b.sira++; if (!adim) throw new Error(`${b.ad}: ${n}. sorunun çözümü yok`); cevaplar.push([n, c, b]); return { n, s, c, y, ad: adim.split(/\|(?=(?:[^$]*\$[^$]*\$)*[^$]*$)/) }; });
  return `<section class="kt sira" style="--r:${b.renk}"><h4>${ik.sira(b.renk)}Sıra sende <em>önce sen dene, çözümü aşağıda</em></h4><div class="sq" ${kol}>${L.map((x) => `<div><p><span class="sn">${x.n}</span>${m(x.s)}</p><div class="kare"></div></div>`).join('')}</div></section>
  <section class="kt cozum" style="--r:${C.yes}"><h4>${ik.ornek(C.yes)}Çözümler</h4><div class="sq" ${kol}>${L.map((x) => `<div><ol>${x.ad.map((a) => `<li>${m(a)}</li>`).join('')}</ol><p class="cvp"><span class="sn">${x.n}</span>Cevap: ${m(x.c)}</p><p class="inc"><b>İnce nokta:</b> ${m(x.y)}</p></div>`).join('')}</div></section>`;
}
