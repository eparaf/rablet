// 2018 AYT Matematik: 40 soru, soru soru çözüm ve analiz.
import { R, C, ciz } from '../ayt-matematik/lib.mjs';

// ------------------------------------------------------------ çizimler
const yildiz = ciz(200, 192, (s) => {
  const P = ['Ali', 'Büşra', 'Cem', 'Deniz', 'Ekin'].map((ad, i) => { const t = (90 - 72 * i) * Math.PI / 180; return [ad, 100 + 62 * Math.cos(t), 98 - 62 * Math.sin(t), 100 + 88 * Math.cos(t), 103 - 82 * Math.sin(t)]; });
  s.circ(100, 98, 62, { c: '#b9c4d6', w: 1.4 });
  [[0, 3], [3, 1], [1, 4], [4, 2], [2, 0]].forEach(([a, b], i) => { const [, x1, y1] = P[a], [, x2, y2] = P[b], q = 0.1; s.ok(x1 + (x2 - x1) * q, y1 + (y2 - y1) * q, x2 - (x2 - x1) * q, y2 - (y2 - y1) * q, { c: i === 3 ? C.kir : C.mavi, w: i === 3 ? 2.8 : 1.8 }); });
  P.forEach(([ad, x, y, u, v], i) => { s.nokta(x, y, { c: i === 2 ? C.kir : C.k }); s.t(u, v, ad, { s: 15, c: i === 2 ? C.kir : C.k }); });
});
const isaret = ciz(262, 176, (s) => {
  const X = [78, 122, 166, 210], Y = [44, 68, 92, 122, 146];
  s.rect(188, 24, 44, 134, { f: '#fff3b8', fs: 'solid', sil: true });
  [['-2', 56], ['-1', 100], ['0', 144], ['1', 188], ['2', 232]].forEach(([t, x]) => { s.f(x, 12, t, { s: 13 }); s.line(x, 24, x, 158, { kes: '3 4', c: '#c3cad9', w: 1.2 }); });
  s.line(8, 107, 236, 107, { w: 1.2, c: '#9aa3b5' });
  [['f', '----'], ['g', '-++-'], ['h', '--++'], ['f\\cdot g', '+--+'], ['g\\cdot h', '+-+-']].forEach(([ad, d], i) => { s.f(28, Y[i], ad, { s: 14 }); [...d].forEach((k, j) => s.f(X[j], Y[i], k === '+' ? '+' : '-', { s: 17, c: k === '+' ? C.yes : C.kir })); });
  s.t(210, 173, 'ikisi de tamam', { s: 14, c: C.tur });
});
const cetvel = ciz(262, 150, (s) => {
  s.rect(10, 40, 200, 32, { f: '#e4ecfb', fs: 'solid', w: 1.8 }); s.rect(48, 76, 204, 32, { f: '#fdeedd', fs: 'solid', w: 1.8 });
  [[126, '33', 'x'], [184, '42', '28']].forEach(([x, a, b]) => { s.line(x, 32, x, 116, { kes: true, c: C.kir }); s.f(x + 14, 56, a, { s: 16, c: C.mavi }); s.f(x + 14, 92, b, { s: 16, c: C.tur }); });
  s.f(20, 56, '1', { s: 14 }); s.f(58, 92, '1', { s: 14 });
  s.t(90, 134, 'kayma her yerde aynı:', { s: 15 }); s.f(200, 130, R`\div\,\tfrac32`, { s: 17, c: C.kir });
  s.ok(10, 20, 48, 20, { c: C.kir, w: 2 }); s.t(56, 25, 'kayma', { a: 'start', s: 14, c: C.kir });
});
const tepeler = ciz(210, 210, (s) => {
  const d = s.duz([-1.6, 5.6], [-10, 2.4], [6, 8, 196, 192]);
  s.poly([[d.X(0), d.Y(0)], [d.X(0), d.Y(-8)], [d.X(4), d.Y(-8)]], { f: C.mavi, c: C.mavi, w: 2.4, gap: 7 });
  d.n(0, 0, { c: C.kir }); d.n(0, -8, { c: C.kir }); d.n(4, -8, { c: C.kir });
  d.f(1.15, 0.9, '(0,0)', { s: 13 }); d.f(0.2, -9.2, '(0,-2b)', { s: 13, a: 'start' }); d.f(4.2, -9.2, '(2a,-2b)', { s: 13 });
  d.f(-0.75, -4, '2b', { s: 14, c: C.kir }); d.f(2.1, -7.2, '2a', { s: 14, c: C.kir, z: 1 });
});
const karinca = ciz(216, 184, (s) => {
  const K = [24, 156], L = [192, 156], M = [108, 16], N = [108, 104], g = { c: '#aab3c5', w: 1.4 };
  for (const [a, b] of [[K, L], [K, M], [L, M], [K, N], [L, N], [M, N]]) s.line(...a, ...b, g);
  const o = (a, b, c, t = 0.42) => s.ok(a[0] + (b[0] - a[0]) * 0.07, a[1] + (b[1] - a[1]) * 0.07, a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, { c, w: 2.8 });
  o(K, L, C.kir); o(L, K, C.kir); o(K, M, C.mavi, 0.6); o(L, M, C.mavi, 0.6); o(K, N, C.yes, 0.7); o(L, N, C.yes, 0.7);
  [[K, 'K', -13, 8], [L, 'L', 13, 8], [M, 'M', 14, 4], [N, 'N', 12, -6]].forEach(([p, t, a, b]) => { s.nokta(...p); s.t(p[0] + a, p[1] + b, t, { s: 17 }); });
  s.t(108, 178, 'üç renk, üç buluşma', { s: 14, c: C.gri });
});
const surekli = ciz(214, 196, (s) => {
  const d = s.duz([-1.6, 4.6], [-1.6, 13], [6, 8, 200, 180]);
  d.fn((x) => 10 - x * x, -1.5, 0, { c: C.mavi }); d.fn((x) => (1 - x) ** 2, 3, 4.4, { c: C.yes }); d.fn((x) => 10 - 2 * x, 0, 3, { c: C.kir, w: 3 });
  d.dik(1, 8); d.n(0, 10, { c: C.kir }); d.n(3, 4, { c: C.kir }); d.n(1, 8, { c: C.tur });
  d.f(0.62, 11.1, '10', { s: 13 }); d.f(1.2, 8.8, R`f(1)=a+b`, { s: 13, a: 'start', c: C.tur }); d.f(3.2, 3.2, '(3,4)', { s: 13, a: 'start' }); d.cx(1); d.cx(3);
});
const birikim = ciz(208, 176, (s) => {
  const d = s.duz([-0.4, 2.7], [-0.45, 2.6], [6, 8, 194, 160], { ey: `f'` });
  d.alan((x) => 2 - 2 * x, 0, 1, { c: C.mavi }); d.alan((x) => x - 1, 1, 2, { c: C.yes });
  d.fn((x) => (x < 1 ? 2 - 2 * x : x - 1), -0.15, 2.35, { w: 2.6, n: 100 });
  d.f(0.34, 0.5, '+1', { s: 16, c: C.mavi, z: 1 }); d.f(1.7, 0.27, R`+\tfrac12`, { s: 14, c: C.yes, z: 1 }); d.cx(1); d.cx(2); d.t(1.55, 1.9, 'hiç eksi yok', { s: 15, c: C.kir });
});
const gelir = ciz(214, 164, (s) => {
  const d = s.duz([-14, 160], [-9, 60], [6, 8, 202, 146], { ex: R`\text{fiyat}`, ey: ' ' });
  d.fn((p) => p * (1400 - 10 * p) / 1000, 0, 40, { c: '#b9c4d6', kes: 1 }); d.fn((p) => p * (1400 - 10 * p) / 1000, 40, 140, { c: C.mavi });
  s.line(d.X(70), d.Y(0), d.X(70), d.Y(49), { kes: true, c: C.kir }); d.n(70, 49, { c: C.kir }); d.n(0, 0); d.n(140, 0);
  d.cx(70, '70', { c: C.kir }); d.cx(140); d.cx(40); d.f(70, 55, R`\text{tepe tam ortada}`, { s: 14, c: C.kir });
});
const basamak = ciz(216, 184, (s) => {
  const d = s.duz([-0.45, 2.6], [-0.7, 4.9], [6, 8, 202, 168]), f = (x) => x + 2 + 0.16 * Math.sin(2 * Math.PI * x);
  const kut = (a, y0, y1, q) => s.rect(d.X(a), d.Y(y1), d.X(1) - d.X(0), d.Y(y0) - d.Y(y1), q);
  kut(0, 0, 2, { f: C.mavi, c: C.mavi, w: 1.4, gap: 7 }); kut(1, 0, 3, { f: C.mavi, c: C.mavi, w: 1.4, gap: 7 }); kut(0, 2, 3, { c: C.tur, w: 1.6 }); kut(1, 3, 4, { c: C.tur, w: 1.6 });
  d.fn(f, 0, 2, { w: 3 }); d.n(0, 2); d.n(1, 3); d.n(2, 4); d.cx(1); d.cx(2);
  d.f(0.5, 1, '2', { s: 17, c: C.mavi, z: 1 }); d.f(1.5, 1.4, '3', { s: 17, c: C.mavi, z: 1 }); d.f(0.24, 2.72, '+1', { s: 13, c: C.tur }); d.f(1.24, 3.72, '+1', { s: 13, c: C.tur });
});
const serit = ciz(262, 158, (s) => {
  const X = { a: 26, b: 82, c: 176, d: 236 };
  s.line(12, 136, 252, 136, { w: 1.6 }); for (const k in X) { s.line(X[k], 14, X[k], 136, { kes: '4 5', c: '#b9c4d6' }); s.f(X[k], 149, k, { s: 15 }); }
  s.rect(X.a, 26, X.c - X.a, 34, { c: C.kir, f: '#fde3e4', fs: 'solid', w: 2 }); s.f(101, 43, R`-(A_1+A_2)`, { s: 16, c: C.kir });
  s.rect(X.b, 82, X.d - X.b, 34, { c: C.yes, f: '#dff3e7', fs: 'solid', w: 2 }); s.f(159, 99, R`+(A_2+A_3)`, { s: 16, c: C.yes });
  s.f(218, 43, R`h-g`, { s: 14, c: C.kir }); s.f(48, 99, R`f-h`, { s: 14, c: C.yes });
});
const bolge = ciz(196, 200, (s) => {
  const d = s.duz([-0.45, 2.7], [-0.6, 4.7], [6, 8, 182, 184]), f = (x) => 0.75 * x * x + 1, g = (x) => 1 - x / 2;
  d.alan(f, 0, 2, { alt: g, c: C.tur }); d.alan(g, 0, 2, { c: C.mavi }); d.fn(f, 0, 2.2, { w: 2.8 }); s.line(d.X(0), d.Y(1), d.X(2), d.Y(0), { c: C.kir, w: 2.4 }); s.line(d.X(2), d.Y(0), d.X(2), d.Y(4), { w: 2 });
  d.cx(2); d.cy(1, 'b'); d.f(0.55, 0.33, 'S', { s: 16, c: C.mavi, z: 1 }); d.f(1.45, 1.35, '3S', { s: 16, c: C.tur, z: 1 });
});
const ikikat = ciz(176, 176, (s) => {
  const x = 84, y = 90, r = 60, q = r * Math.SQRT1_2; s.circ(x, y, r, { c: '#b9c4d6', w: 1.6 }); s.ok(10, y, 166, y, { c: '#4a5162', w: 1.4 }); s.ok(x, 168, x, 10, { c: '#4a5162', w: 1.4 });
  s.line(x - q, y - q, x + q, y + q, { c: C.kir, w: 2.4 }); s.nokta(x - q, y - q, { c: C.kir }); s.nokta(x + q, y + q, { c: C.kir }); s.yay(x, y, 20, 0, 135, { c: C.mor, ok: 1 });
  s.f(x - q - 14, y - q - 14, R`135\d`, { s: 14, c: C.kir }); s.f(x + q + 16, y + q + 14, R`315\d`, { s: 14, c: C.kir }); s.f(x + 25, y - 22, '2x', { s: 15, c: C.mor });
});
const ceyrek = ciz(214, 226, (s) => {
  const O = [22, 196], r = 130, t = 50 * Math.PI / 180, D = [O[0] + r * Math.cos(t), O[1]], Q = [D[0], O[1] - r * Math.sin(t)], A = [O[0] + r, O[1]], B = [A[0], O[1] - r * Math.tan(t)];
  s.yay(...O, r, 0, 90, { c: '#b9c4d6', w: 2 }); s.line(...O, ...A, { w: 2 }); s.line(...O, ...Q, { w: 2 }); s.line(...Q, ...B, { c: C.tur, w: 3 }); s.line(...A, ...B, { c: C.tur, w: 3 }); s.line(...Q, ...D, { c: C.mavi, w: 3 }); s.line(...D, ...A, { c: C.mavi, w: 3 });
  s.yay(...O, 26, 0, 50, { c: C.mor }); s.f(56, 180, 'x', { c: C.mor, s: 16 });
  [['O', 12, 206], ['D', D[0], 214], ['A', A[0] + 4, 214], ['C', Q[0] - 10, Q[1] - 8], ['B', B[0] + 12, B[1] + 2]].forEach(([k, x, y]) => s.t(x, y, k, { s: 16 }));
  s.f(A[0] + 8, 130, R`\tan x`, { a: 'start', c: C.tur }); s.f(D[0] - 6, 152, R`\sin x`, { a: 'end', c: C.mavi, s: 13 }); s.f(58, 138, '1', { s: 15 });
});
const pusula = ciz(286, 212, (s) => {
  const A = [34, 60], B = [262, 60], Q = [48, 138], g = C.kir;
  s.poly([A, B, Q], { w: 2.4 }); s.ok(B[0], B[1], B[0], 14, { c: g, w: 2.2 }); s.t(B[0] - 14, 22, 'K', { c: g, s: 16 });
  s.ok(A[0], A[1], A[0], 14, { c: g, w: 2.2 }); s.t(A[0] - 13, 22, 'K', { c: g, s: 16 });
  s.t(18, 66, 'A', { s: 17 }); s.t(276, 66, 'B', { s: 17 }); s.t(38, 154, 'C', { s: 17 });
  s.f(214, 68, R`20\d`, { c: C.mor, s: 14 }); s.f(57, 76, R`80\d`, { c: C.mor, s: 14 }); s.f(68, 116, R`80\d`, { c: C.mor, s: 14 });
  s.ok(196, 204, 196, 118, { c: g, w: 2.4 }); s.ok(196, 204, 181, 120, { w: 2.4 }); s.t(208, 126, 'K', { c: g, s: 16 }); s.t(170, 128, 'A', { s: 16 }); s.t(206, 206, 'C', { s: 16, a: 'start' }); s.f(214, 158, R`10\d`, { c: C.mor, s: 15 }); s.t(120, 186, 'C’ye yakından bak', { s: 14, c: C.gri });
});
const agirlik = ciz(214, 204, (s) => {
  const d = s.duz([-5, 11.5], [-4.4, 11], [6, 8, 200, 188]);
  s.line(d.X(-4), d.Y(-4), d.X(10.5), d.Y(10.5), { kes: true }); s.line(d.X(3.6), d.Y(-3.6), d.X(-4.8), d.Y(4.8), { kes: true });
  s.poly([[d.X(0), d.Y(0)], [d.X(9), d.Y(9)], [d.X(-3), d.Y(3)]], { f: C.mavi, c: C.mavi, w: 2.4, gap: 8 });
  d.n(9, 9, { c: C.kir }); d.n(-3, 3, { c: C.kir }); d.n(2, 4, { c: C.tur }); d.f(9.5, 7.6, '(p,p)', { s: 13, c: C.kir }); d.f(-3.1, 4.9, '(q,-q)', { s: 13, c: C.kir, z: 1 }); d.f(3.3, 3.2, 'G', { s: 15, c: C.tur, z: 1 });
});
const cerceve = ciz(200, 206, (s) => {
  const x = 40, y = 24, k = 11; s.rect(x, y, 10 * k, 10 * k, { c: '#b9c4d6', w: 1.6 });
  s.poly([[x, y], [x + 8 * k, y + 6 * k], [x + 8 * k, y + 16 * k], [x, y + 10 * k]].map(([a, b]) => [a, b]), { c: C.mavi, w: 2.6, f: C.mavi, gap: 9 });
  s.line(x + 8 * k, y, x + 8 * k, y + 6 * k, { c: C.kir, w: 2.6 }); s.line(x, y, x + 8 * k, y, { c: C.yes, w: 2.6 });
  s.f(x + 4 * k, y - 11, '8', { s: 16, c: C.yes }); s.f(x + 8 * k + 9, y + 3 * k, '6', { s: 16, c: C.kir }); s.f(x + 3.4 * k, y + 3.7 * k, '10', { s: 15, c: C.mavi, z: 1 }); s.f(x - 14, y + 5 * k, '10', { s: 15 });
});
const kare = ciz(220, 128, (s) => {
  const d = s.duz([-2, 22.5], [-2.6, 10], [6, 6, 208, 112]);
  s.rect(d.X(0), d.Y(8), d.X(8) - d.X(0), d.Y(0) - d.Y(8), { w: 2.2 }); s.line(d.X(-1), d.Y(5.25), d.X(20.5), d.Y(-0.12), { c: C.kir, w: 2.4 });
  d.n(4, 4, { c: C.tur }); d.f(4.3, 5.9, '(4,4)', { s: 13, c: C.tur }); d.n(20, 0, { c: C.kir }); d.cx(20, '20', { c: C.kir }); d.cx(8);
});
const teget = ciz(250, 206, (s) => {
  const d = s.duz([-6, 23.5], [-10.6, 15], [6, 6, 238, 194]);
  const cem = (a, b, r, c) => s.yol(Array.from({ length: 61 }, (_, i) => [d.X(a + r * Math.cos(i * Math.PI / 30)), d.Y(b + r * Math.sin(i * Math.PI / 30))]), { c, w: 2.2 });
  cem(12, 0, 10, C.mavi); cem(0, 9, 5, C.yes); s.line(d.X(12), d.Y(0), d.X(0), d.Y(9), { kes: true }); d.n(12, 0, { c: C.mavi }); d.n(0, 9, { c: C.yes }); d.n(4, 6);
  s.line(d.X(2), d.Y(0), d.X(0), d.Y(4), { c: C.kir, w: 3 }); d.n(2, 0, { c: C.kir }); d.n(0, 4, { c: C.kir });
  d.f(9, 4.2, '10', { s: 14, c: C.mavi }); d.f(2.6, 8.7, '5', { s: 14, c: C.yes }); d.f(3.6, -1.6, '2', { s: 14, c: C.kir }); d.f(-1.5, 3, '4', { s: 14, c: C.kir }); d.f(5.6, 7.2, '(4,6)', { s: 12, a: 'start' });
});
const eksen = ciz(180, 176, (s) => {
  const d = s.duz([-2, 2], [-2, 2], [6, 6, 168, 164]);
  s.rect(d.X(-1), d.Y(1), d.X(1) - d.X(-1), d.Y(-1) - d.Y(1), { w: 2.2 }); s.line(d.X(-1.7), d.Y(-1.7), d.X(1.75), d.Y(1.75), { c: C.kir, w: 2.4 });
  s.kok(d.X(-0.88), d.Y(0.9), d.X(0.9), d.Y(-0.88), 0, { c: C.mor, w: 1.6 }); s.uc(d.X(0.9), d.Y(-0.88), d.X(-0.88), d.Y(0.9), { c: C.mor, w: 1.6 });
  d.n(-1, -1, { c: C.kir }); d.n(1, 1, { c: C.kir }); d.n(1, -1); d.n(-1, 1); d.t(-1.22, -1.1, 'A', { c: C.kir }); d.t(1.22, -1.25, 'B'); d.t(1.3, 0.88, 'C', { c: C.kir }); d.t(-1.22, 1.06, 'D'); d.f(1.32, 1.85, 'y=x', { s: 13, c: C.kir, a: 'end' });
});
const elips = ciz(240, 196, (s) => {
  const d = s.duz([-2.9, 3.1], [-2.5, 2.8], [6, 6, 228, 184]), a = 1 + Math.SQRT2, b = Math.sqrt(a * a - 1);
  s.yol(Array.from({ length: 61 }, (_, i) => [d.X(a * Math.cos(i * Math.PI / 30)), d.Y(b * Math.sin(i * Math.PI / 30))]), { c: '#b9c4d6', w: 2 });
  s.poly([[d.X(-1), d.Y(0)], [d.X(1), d.Y(0)], [d.X(1), d.Y(2)]], { f: C.sari, w: 2.2, gap: 7 });
  d.n(-1, 0, { c: C.mavi }); d.n(1, 0, { c: C.mavi }); d.n(1, 2, { c: C.kir }); d.f(-1, -0.4, 'E(-1,0)', { s: 13 }); d.f(1.1, -0.4, 'F(1,0)', { s: 13 }); d.f(1.2, 2.2, 'K(1,2)', { s: 13, a: 'start', c: C.kir }); d.f(1.12, 0.95, '2', { s: 15, a: 'start' }); d.f(-0.55, 1.25, R`2\sqrt2`, { s: 15 }); d.f(0.45, 0.24, '2', { s: 14, z: 1 });
});
const vektor5 = ciz(196, 190, (s) => {
  const x = 92, y = 98, r = 72; ['a', 'b', 'c', 'd', 'e'].forEach((k, i) => { const t = 72 * i * Math.PI / 180; s.ok(x, y, x + r * Math.cos(t), y - r * Math.sin(t), { c: i === 0 ? C.kir : i === 1 || i === 4 ? C.yes : C.gri, w: 2.6 }); s.f(x + (r + 13) * Math.cos(t), y - (r + 13) * Math.sin(t), R`\vec ${k}`, { s: 16 }); });
  s.yay(x, y, 24, 0, 72, { c: C.mor }); s.f(x + 38, y - 24, R`72\d`, { s: 13, c: C.mor }); s.yay(x, y, 15, 0, 144, { c: C.tur }); s.f(x - 30, y - 6, R`144\d`, { s: 13, c: C.tur, a: 'end' });
});
const izdusum = ciz(190, 160, (s) => {
  const O = [40, 122], k = 32, P = [O[0] + 1.8 * k, O[1] - 2.4 * k], Q = [O[0] + 0.8 * k, O[1] + 0.6 * k], V = [P[0] + 0.8 * k, P[1] + 0.6 * k];
  s.line(O[0], O[1], O[0] + 2.5 * k, O[1] - 3.33 * k, { kes: true }); s.line(O[0], O[1], O[0] + 1.6 * k, O[1] + 1.1 * k, { kes: true });
  s.ok(...O, ...P, { c: C.mavi, w: 2.8 }); s.ok(...O, ...Q, { c: C.yes, w: 2.8 }); s.line(...P, ...V, { kes: true }); s.line(...Q, ...V, { kes: true }); s.ok(...O, ...V, { c: C.kir, w: 3 });
  s.f(56, 76, '3', { s: 17, c: C.mavi }); s.f(42, 142, '1', { s: 17, c: C.yes }); s.f(V[0] + 12, V[1], R`\vec v`, { s: 17, c: C.kir }); s.f(136, 18, R`\vec u_1`, { s: 14 }); s.f(108, 152, R`\vec u_2`, { s: 14 });
});
const kupler = ciz(270, 150, (s) => {
  const k = 38; [[14, 68], [52, 68], [14, 30]].forEach(([x, y]) => s.rect(x, y, k, k, { f: '#e4ecfb', fs: 'solid', w: 2 })); s.line(14, 30, 90, 106, { c: C.kir, w: 2.8 }); s.nokta(14, 30, { c: C.kir }); s.nokta(90, 106, { c: C.kir });
  [0, 1, 2].forEach((i) => s.rect(140 + i * k, 68, k, k, { f: '#fdeedd', fs: 'solid', w: 2 })); s.line(140, 106, 254, 106, { c: C.kir, w: 2.8 }); s.line(140, 106, 254, 68, { c: C.mor, w: 2.6 }); s.nokta(140, 106); s.nokta(254, 106, { c: C.kir }); s.nokta(254, 68, { c: C.mor });
  s.f(76, 48, R`\sqrt{4+4}`, { s: 15, c: C.kir, a: 'start' }); s.f(197, 122, R`\sqrt9`, { s: 14, c: C.kir }); s.f(206, 50, R`\sqrt{9+1}`, { s: 14, c: C.mor }); s.t(52, 142, 'L dizilişi', { s: 15 }); s.t(197, 145, 'düz diziliş', { s: 15 });
});
const uzay = ciz(230, 190, (s) => {
  s.poly([[10, 172], [62, 104], [222, 104], [172, 172]], { c: '#9aa3b5', f: '#eef2fa', fs: 'solid', w: 1.8 }); const P = [120, 16], H = [120, 128], A = [74, 146], B = [140, 158];
  s.poly([H, A, B], { c: C.yes, w: 2.4, f: '#dff3e7', fs: 'solid' }); s.line(...P, ...H, { c: C.mavi, w: 2.6 }); s.line(...P, ...A, { c: C.kir, w: 2.4 }); s.line(...P, ...B, { c: C.kir, w: 2.4 });
  [P, H, A, B].forEach((p) => s.nokta(...p)); s.t(132, 18, 'P', { s: 17, a: 'start' }); s.t(62, 152, 'A', { s: 16 }); s.t(150, 168, 'B', { s: 16, a: 'start' }); s.t(134, 128, 'H', { s: 16, a: 'start' }); s.f(110, 86, '4', { s: 16, c: C.mavi }); s.f(94, 129, '2', { s: 13, c: C.yes }); s.f(102, 160, '2', { s: 13, c: C.yes });
});

// ------------------------------------------------------------ kartlar
const s1 = [
  { no: 1, konu: 'Karmaşık sayılar', baslik: 'Paydayı karşıya at', zorluk: 1, sure: '30-45 sn',
    ozet: R`$a$ gerçel sayı ve $\f{1-ai}{a-i}=i$. $a$ isteniyor. ~~Karmaşık sayılar bugünkü programda var ama yalnız $a+bi$ biçimi ve eşlenikle; çarpma bölme sorusu beklenmiyor, 2021'den beri de hiç sorulmadı.~~`,
    normal: R`Karmaşık kesir görünce payı ve paydayı eşlenik $a+i$ ile genişletir. Doğru yol, ama paydada $a^2+1$ çıkar ve gereksiz bir kesirle uğraşır.`,
    gor: R`Sağ taraf tek başına $i$. Kesir "bir şeye eşit" verilmişse bölme yapılmaz, ==içler dışlar çarpılır==. Şıklarda $0$ da var: denemesi bedava.`,
    fark: R`"Karmaşık kesir, o hâlde eşlenik" refleksi fazla güçlü. Kendine şunu sor: kesrin **değerini** mi arıyorum, yoksa kesir zaten **bir şeye eşit mi**? Eşitse çarp geç.`,
    coz: [R`Karşıya çarp: $1-ai=i(a-i)$`, R`Sağı aç: $ai-i^2=ai+1$, çünkü $i^2=-1$`, R`$1-ai=1+ai$, yani $2ai=0$`, R`$i\ne0$ olduğundan $a=0$`],
    cevap: 'E', deger: R`$a=0$`,
    takil: [R`**$-i^2$'yi $-1$ yazmak.** O zaman $1-ai=ai-1$, yani $ai=1$ çıkar. Gerçel bir $a$ bunu sağlayamaz. $a$ gerçel çıkmıyorsa ilk bakacağın yer $i^2$ satırı.`, R`**$2ai=0$'da duraksamak.** Çarpım sıfırsa çarpanlardan biri sıfırdır; $2$ ve $i$ sıfır olmadığına göre geriye $a$ kalır.`],
    trik: R`$a=0$ dene: $\f{1}{-i}=\f{i}{-i^2}=i$ ✓. Genel kalıp: karmaşık eşitlikte gerçel kısımlar kendi arasında, $i$'li kısımlar kendi arasında eşittir. Burada $1=1$ ve $-a=a$.` },
  { no: 2, konu: 'Sayılar ve bölünebilme', baslik: 'Asal çarpan, az aday', zorluk: 2, sure: '60-90 sn',
    ozet: R`$x,y,z$ birbirinden farklı asal sayılar; $x(z-y)=18$ ve $y(z-x)=40$. $x+y+z$ isteniyor.`,
    normal: R`Parantezleri açar, iki denklemi taraf tarafa çıkarır ve üç bilinmeyenle kalır. Yol kapanmaz ama uzar.`,
    gor: R`$x$ hem **asal** hem $18$'in böleni: ya $2$ ya $3$. $y$ hem asal hem $40$'ın böleni: ya $2$ ya $5$. ==Bilinmeyen değil, dört adaylı bir liste== var.`,
    fark: R`"Asal" sözü çoğu kez süs gibi okunup geçilir. Oysa çarpımı belli bir ifadede asal demek **bölen listesi** demektir. Alıştırma: "asal" gördüğün satırın yanına hemen çarpanlara ayrılmış sayıyı yaz ($18=2\cdot3^2$, $40=2^3\cdot5$).`,
    coz: [R`$x\in\{2,3\}$, $y\in\{2,5\}$ ve $x\ne y$. Üç durum kalır.`, R`$x=3,\ y=5$: ilk denklem $z-5=6$, $z=11$. İkinci: $5(11-3)=40$ ✓`, R`$x=2,\ y=5$: ilk denklem $z=14$, ikincisi $z=10$ der. Çelişki.`, R`$x=3,\ y=2$: ilk denklem $z=8$, ikincisi $z=23$ der. Çelişki.`, R`Toplam: $3+5+11=19$`],
    cevap: 'B', deger: R`$19$`,
    takil: [R`**Tek denklemle yetinmek.** $x=2,y=5$ alıp yalnız ilk denkleme bakan $z=14$ ve toplam $21$ (C), yalnız ikinciye bakan $z=10$ ve toplam $17$ (A) bulur. İkisinde de $z$ asal değil; bulduğun üçlüyü **iki denklemde** de dene.`, R`**Çıkarma yolunda kalmak.** $z(y-x)=22$ elde ettiysen iyi yerdesin: $z$ asal, demek ki $2$ ya da $11$. $z-y$ pozitif olmalı, o yüzden $z=11$ ve $y=x+2$.`],
    trik: R`İki bilinmeyenin adayları azsa denklem çözme, **küçük tablo yap**. Koşul: çarpım sabit ve çarpanlardan biri asal (ya da tam sayı).` },
  { no: 3, konu: 'Sayılar ve bölünebilme', baslik: 'Üç duruma ayır', zorluk: 2, sure: '60-90 sn',
    ozet: R`Kutu içindeki $n_k$: $n$, $k$'ye tam bölünüyorsa $\f nk$, bölünmüyorsa $0$. $k=2$ ve $k=3$ kutularının toplamı $10$ olan bütün $n$'lerin toplamı isteniyor.`,
    normal: R`$\f n2+\f n3=10$ yazıp $n=12$ bulur ve durur. Şıklarda $12$ olmadığını görünce nereye gideceğini bilemez.`,
    gor: R`Tanım "bölünüyorsa / bölünmüyorsa" diye ikiye ayrılıyor, iki kutu var: durumlar ==ikisi de, yalnız biri, yalnız öteki==. Soru da "sayıların toplamı" diyor, yani birden çok $n$ var.`,
    fark: R`Yeni bir işaret görünce onu formül sanıyoruz; oysa bu bir **"eğer" cümlesi**. Alışkanlık: tanımda "ise" geçiyorsa önce durumları say, sonra denklem kur.`,
    coz: [R`**İkisine de bölünsün:** $\f n2+\f n3=\f{5n}6=10$, $n=12$ ✓ ($12$ gerçekten ikisine de bölünür)`, R`**Yalnız 2'ye bölünsün:** $\f n2+0=10$, $n=20$ ✓ ($20$, 3'e bölünmez)`, R`**Yalnız 3'e bölünsün:** $0+\f n3=10$, $n=30$. Ama $30$ çift, 2'ye de bölünür. Olmaz.`, R`Toplam: $12+20=32$`],
    cevap: 'C', deger: R`$32$`,
    takil: [R`**$30$'u elememek.** $30$'u yerine koy: $15+10=25$, yani $10$ değil. Her durumun sonunda bulduğun sayı o durumun **şartına** uyuyor mu diye bak. Elemeyen $62$ bulur, şıklarda yoktur.`, R`**Hiçbirine bölünmeyen $n$'yi düşünüp vakit kaybetmek.** O zaman toplam $0$ olur, $10$ olamaz; tek satırda geç.`],
    trik: R`Kalıp: $m$ tane koşullu parça varsa durum listesini yaz, her birini çöz, **geri koy**. Son adım (geri koyma) soruda puanı veren adımdır.` },
  { no: 4, konu: 'Sayılar ve bölünebilme', baslik: 'Beşte bir başa dönen top', zorluk: 1, sure: '45-60 sn',
    ozet: R`Beş kişi saat yönünde Ali, Büşra, Cem, Deniz, Ekin diye çember olmuş. Topu alan, kendinden sonraki **üçüncü** kişiye veriyor. Ali başlıyor; 1. seferde Deniz, 2. seferde Büşra alıyor. $99$. seferde kim alır?`, sv: yildiz,
    normal: R`Birkaç adım sayar, düzeni sezer, sonra $99$'u $5$'e böler. Kalan $4$'ü bulunca listeyi nereden saymaya başlayacağında tereddüt eder.`,
    gor: R`$5$ kişi, hep aynı adım: top $5$ seferde bir **başa döner**. $99$ da $100$'ün bir eksiği. ==$100$. seferde top yine Ali'de==; ona topu veren kişi aranıyor.`,
    fark: R`Göz "kalan 4" diye ileri sayıyor; tecrübeli göz **en yakın tam kata** bakıp geri sayıyor. Alıştırma: büyük sayıyı periyoda bölmeden önce "bir fazlası ya da eksiği tam kat mı?" diye sor.`,
    coz: [R`Sıra: Deniz, Büşra, Ekin, Cem, Ali. Beşincide başa döndü.`, R`$99=5\cdot19+4$: baştan dördüncü kişiyi arıyoruz.`, R`Dördüncü alan: **Cem**`],
    cevap: 'C', deger: 'Cem',
    takil: [R`**Listeyi Ali'den başlatmak.** Ali $0$. seferdedir. Ali'yi birinci sayan, dördüncü olarak **Ekin**'i (E) bulur. Kural: 1. seferde topu **alan** kişi listenin birincisi.`, R`**$4$ kalanını çemberde 4 kişi ilerlemek sanmak.** Bu da Ekin'e götürür. Her sefer $3$ kişi ilerliyor: $99\cdot3=297$, $297=5\cdot59+2$, Ali'den $2$ kişi sonra Cem.`],
    trik: R`Kişileri $0$'dan başlayarak numarala (Ali $0$, Büşra $1$, …). $n$ kişilik çemberde her sefer $k$ kişi atlanıyorsa top, $k\cdot\text{sefer}$ sayısının $n$'ye bölümünden **kalan** numaradadır.` },
  { no: 5, konu: 'Mantık', baslik: 'Yanlış koşullu tek kapı', zorluk: 1, sure: '45-60 sn',
    ozet: R`$a,b,c$ sıfırdan farklı. $p: a+b=0$, $\ q: a+c<0$, $\ r: c<0$. $(p\land q)\Rightarrow r$ önermesi **yanlış**. $a,b,c$'nin işaretleri sırasıyla isteniyor.`,
    normal: R`Doğruluk tablosu çizmeye ya da şıklardaki işaretleri tek tek denemeye başlar. İkisi de sonuca götürür ama gereğinden çok satır yazdırır.`,
    gor: R`"Koşullu önerme yanlış" ==tek bir durum== demek: sol doğru, sağ yanlış. Bir bakışta üç bilgi: $p$ doğru, $q$ doğru, $r$ yanlış.`,
    fark: R`Koşullu önerme tablo olarak ezberlenince dört satır akla geliyor. Onu **söz** gibi düşün: "yağmur yağarsa şemsiye alırım" sözü yalnız yağmur yağıp şemsiye almazsan bozulur. $1\Rightarrow0$ dışında yanlış yok.`,
    coz: [R`$r$ yanlış: $c<0$ değil. $c\ne0$ olduğundan $c>0$`, R`$q$ doğru: $a+c<0$, yani $a<-c<0$. Demek ki $a<0$`, R`$p$ doğru: $b=-a>0$`, R`İşaretler: $-,\ +,\ +$`],
    cevap: 'A', deger: R`$-,+,+$`,
    takil: [R`**$r$'yi de doğru almak.** Şıklardaki $-,+,-$ (B) tam bu hatanın karşılığı. Önermenin **yanlış** olduğu söyleniyor; ok işaretinin sağı mutlaka $0$.`, R`**$a+b=0$'dan $a$'nın işaretini çıkarmaya çalışmak.** Oradan yalnız "zıt işaretli" bilgisi gelir. $a$'yı belirleyen $q$ satırıdır; $c$'den başla, sonra $a$, en son $b$.`, R`**"$c<0$ değil" cümlesini $c\ge0$ bırakmak.** Sıfırdan farklı sözü tam burada işe yarar.`],
    trik: R`Şıktan da gidebilirsin: $c>0$ olduğu için $-$ ile biten B ve E gider. $a+b=0$ zıt işaret ister, C gider. $c>0$ iken $a+c<0$ olması için $a$ negatif olmalı, D gider.` },
  { no: 6, konu: 'Mantık', baslik: 'Aksine örnek avı', zorluk: 1, sure: '45-60 sn',
    ozet: R`$a\mid b$, "$a$, $b$'yi tam böler" demek. "$a\mid c$ ve $b\mid c$ ise $(a+b)\mid c$" iddiasını **çürüten** $(a,b,c)$ üçlüsü şıklardan seçilecek.`,
    normal: R`İddianın doğru mu yanlış mı olduğunu düşünmeye, genel bir ispat aramaya başlar; ya da şıkta iddianın **tuttuğu** satırı doğru cevap sanır.`,
    gor: R`Aksine örnek $=$ ==şartlar tutsun, sonuç bozulsun==. Bütün şıklarda $a$ ve $b$ zaten $c$'yi bölüyor; bakılacak tek şey $c$'nin $a+b$'ye bölünüp bölünmediği.`,
    fark: R`"Aksine örnek" ad olarak biliniyor ama **iş tarifi** olarak bilinmiyor. S5 ile aynı kapı: $1\Rightarrow0$. Her "her zaman doğru mudur" sorusunda kendine bir çürütücü sayı arama ödevi ver.`,
    coz: [R`Toplamlar sırayla: $4,\ 6,\ 5,\ 9,\ 6$`, R`$12\div4$, $24\div6$, $30\div5$, $30\div6$: hepsi tam. Bunlar iddiayı **çürütmez**.`, R`$60\div9$ tam değil. Oysa $4\mid60$ ve $5\mid60$ doğru.`, R`Demek ki $a=4,\ b=5,\ c=60$ aksine örnektir.`],
    cevap: 'D', deger: R`$4,\ 5,\ 60$`,
    takil: [R`**Dik çizgiyi ters okumak.** $a\mid c$, "$a$, $c$'ye bölünür" değil "$a$, $c$'yi böler" demek. Küçük olan solda; $3\mid12$ gibi bir örneği yanına yaz.`, R`**İlk uyan satırda durmak.** A'da $4\mid12$ sağlanıyor diye işaretleyen, iddiayı destekleyen örneği seçmiş olur. Soru **bozulan** satırı istiyor.`],
    trik: R`Şartlara değil önce **sonuca** bak: $c$, $a+b$'ye bölünmüyorsa aday odur. Sonra şartları doğrula. Beş kontrol yerine bir kontrol ve bir sağlama.` },
  { no: 7, konu: 'Fonksiyonlar', baslik: 'İçeriyi istediğin sayı yap', zorluk: 2, sure: '60-90 sn',
    ozet: R`$a,b$ sıfırdan farklı. $f(ax+b)=x$ ve $f(a)=\f ba$. $f(0)$ isteniyor.`,
    normal: R`$f(0)$ istendiği için $x=0$ yazar, $f(b)=0$ bulur ve bununla ne yapacağını bilemez.`,
    gor: R`$f(ax+b)=x$ cümlesi "$ax+b$ yapan makineyi geri sar" diyor, yani $f$ bir ==ters fonksiyon==. Ters işlem: $b$'yi çıkar, $a$'ya böl. $f(t)=\f{t-b}{a}$.`,
    fark: R`$x$ ile **parantezin içi** karıştırılıyor. Alışkanlık: $f(\text{karışık})=\dots$ gördüğünde karışık olana $t$ de ve $x$'i $t$ cinsinden yaz. $f$'nin girdisi artık çıplak hâlde önünde durur.`,
    coz: [R`$t=ax+b$ de. $x=\f{t-b}a$, yani $f(t)=\f{t-b}a$`, R`$f(a)=\f{a-b}a=1-\f ba$`, R`Bu $\f ba$'ya eşitmiş: $1-\f ba=\f ba$, buradan $\f ba=\f12$`, R`$f(0)=\f{0-b}a=-\f ba=-\f12$`],
    cevap: 'A', deger: R`$-\f12$`,
    takil: [R`**$f(a)$ için $x=a$ yazmak.** Bu $f(a^2+b)=a$ verir, işe yaramaz. $f(a)$ istiyorsan **içeriyi** $a$ yap: $ax+b=a$.`, R`**$\f ba=\f12$ bulup durmak.** Bu $f(a)$'nın değeri. $f(0)$ onun ters işaretlisi. $a$ ve $b$'yi ayrı ayrı bulmaya da çalışma, yalnız oranları belli.`],
    trik: R`Oranı bulduktan sonra sayı koy: $b=1,\ a=2$. $f(2x+1)=x$; içeriyi $0$ yapan $x=-\f12$. Sonuç yalnız $\f ba$'ya bağlı olduğu için bu güvenli.` },
  { no: 8, konu: 'Eşitsizlikler', baslik: 'Grafikten işaret tablosu', zorluk: 2, sure: '60-90 sn',
    ozet: R`Üç grafik var: $f$ kökleri $-2$ ve $2$ olan yukarı açık bir eğri, $g$ kökleri $-1$ ve $1$ olan aşağı açık bir eğri, $h$ orijinden geçen artan bir doğru. $[-2,2]$ içinde $f\cdot g>0$ ve $g\cdot h<0$ sisteminin çözümü isteniyor.`, svc: isaret,
    normal: R`Fonksiyonların denklemini yazmaya yeltenir ya da iki eşitsizliği ayrı ayrı çözüp birini unutur.`,
    gor: R`Çarpımın işareti için denkleme gerek yok, ==eksenin üstünde mi altında mı== yeter. Bir de kısa yol: verilen aralıkta $f$ hep altta. O hâlde ilk şart tek cümle: $g$ de altta olsun.`,
    fark: R`Grafik görünce "formülü ne?" diye soruyoruz; soru ise yalnız artı eksi istiyor. Alışkanlık: her grafiği önce $+$/$-$ şeridine çevir, **işareti hiç değişmeyen** fonksiyonu bul ve onu sabit gibi kullan.`,
    coz: [R`$(-2,2)$'de $f<0$. $f\cdot g>0$ için $g<0$ olmalı.`, R`$g<0$ olan yerler: $(-2,-1)$ ve $(1,2)$`, R`Artık $g<0$. $g\cdot h<0$ için $h>0$ olmalı.`, R`$h>0$ olan yer: $x>0$. Kesişim: $(1,2)$`],
    cevap: 'C', deger: R`$(1,2)$`,
    takil: [R`**İlk eşitsizlikte durmak.** Yalnız $f\cdot g>0$ için cevap $(-2,-1)\cup(1,2)$, yani D şıkkı. Yalnız ikincisi için $(-1,0)\cup(1,2)$, yani E. İki tuzak da "sistem" sözünü unutana kurulmuş.`, R`**$f$'nin işaretini kollardan okumak.** Eğri $[-2,2]$ dışında yukarı çıkıyor ama soru yalnız içeriyi soruyor. Orada $f$ çanağın dibinde, yani eksi.`],
    trik: R`Şıklardan **bir sayı** seç: $x=1{,}5$. $f<0,\ g<0,\ h>0$ olduğundan iki şart da tutar, A ve B elenir. $x=-1{,}5$'te $h<0$, $g<0$, çarpım artı: D elenir. $x=-0{,}5$'te $f\cdot g<0$: E elenir.` },
  { no: 9, konu: 'Polinomlar', baslik: 'Çift polinomda kökler eşli', zorluk: 1, sure: '30-45 sn',
    ozet: R`Baş katsayısı $1$, derecesi $4$ olan $P$ her $x$ için $P(x)=P(-x)$ sağlıyor; $P(2)=P(3)=0$. $P(1)$ isteniyor.`,
    normal: R`$P(x)=x^4+bx^3+cx^2+dx+e$ yazar, dört bilinmeyenli denklem sistemine girer.`,
    gor: R`$P(x)=P(-x)$: grafik $y$ eksenine göre **ayna**. $2$ kökse $-2$ de kök, $3$ kökse $-3$ de kök. ==Dört derece, dört kök: polinom bitti.==`,
    fark: R`Eşitlik bir işlem emri gibi okunuyor, oysa bir **şekil bilgisi**. Alışkanlık: $P(x)=P(-x)$ gördüğünde yanına küçük bir ayna çiz ve verilen her kökün eşini hemen yaz.`,
    coz: [R`Kökler: $2,-2,3,-3$`, R`$P(x)=(x^2-4)(x^2-9)$, baş katsayı $1$`, R`$P(1)=(1-4)(1-9)=(-3)(-8)=24$`],
    cevap: 'C', deger: R`$24$`,
    takil: [R`**Yalnız $(x-2)(x-3)$ yazmak.** Derece $2$ kalır, $P(1)=2$ çıkar ve şıklarda yoktur. Derece $4$ dendiyse dört çarpan say.`, R`**$x=0$ koymak.** $P(0)=36$ da şıklarda (E) duruyor. İstenen $P(1)$; parantezlere $1$ yazdığından emin ol.`],
    trik: R`Çift polinomda yalnız $x^2$ dolaşır: $u=x^2$ de, $P=(u-4)(u-9)$. $x=1$ için $u=1$. Tek polinomda ($P(-x)=-P(x)$) da kökler eşlidir, üstüne $0$ da köktür.` },
  { no: 10, konu: 'Logaritma', baslik: 'Kayan cetvel böler', zorluk: 2, sure: '60-90 sn',
    ozet: R`Bir cetvelde $n$ sayısı, $1$'den $\log n$ birim uzağa yazılmış. Aynı iki cetvel kaydırılıp alt alta konuyor: üstteki $42$, alttaki $28$'in; üstteki $33$, alttaki $x$'in tam üstünde. $x$ isteniyor.`, sv: cetvel,
    normal: R`Cetveli düz cetvel sanır: "$42$ ile $28$ arasında $14$ fark var, öyleyse $x=33-14=19$." B şıkkı hazır bekler.`,
    gor: R`Uzaklıklar logaritma. Kayma miktarı her yerde aynı uzunluk, yani $\log$ farkı sabit; ==log farkı sabitse oran sabittir==. $\f{42}{28}=\f{33}x$.`,
    fark: R`Göz cetveldeki **sayılara** takılıyor, sorunun ilk cümlesine (uzaklık $=\log n$) değil. Alıştırma: "uzaklığı $\log n$" cümlesini hemen "eşit adım $=$ eşit **kat**" diye çevir. Deprem, ses, pH soruları da aynı çeviriyle çözülür.`,
    coz: [R`Alttaki cetvel $k$ kadar sağa kaymış olsun.`, R`Hizalı ilk çift: $\log42=k+\log28$, yani $k=\log\f{42}{28}=\log\f32$`, R`İkinci çift: $\log33=k+\log x$, yani $k=\log\f{33}x$`, R`$\f{33}x=\f32$, buradan $x=22$`],
    cevap: 'E', deger: R`$22$`,
    takil: [R`**Farkı sayılardan almak.** $42-28=14$ işlemi $19$'a (B) götürür. Cetvelde $1$ ile $2$ arası, $3$ ile $4$ arasından geniş; eşit aralık yoksa çıkarma da yok.`, R`**$\log42-\log28$'i $\log14$ yazmak.** Çıkarma bölmeye döner: $\log\f{42}{28}$. Logaritma farkı, farkın logaritması değildir.`],
    trik: R`Kalıp: logaritmik ölçekte **hizalı çiftlerin oranı aynı**. $42\to28$ "üçte ikisi" demek; $33$'ün üçte ikisi $22$.` },
];
const s2 = [
  { no: 11, konu: 'Logaritma', baslik: 'Hepsini 2 tabanına indir', zorluk: 2, sure: '60-90 sn',
    ozet: R`$\log_4x$ ile $\log_8\f1x$ sayılarının aritmetik ortalaması $\f12$. $\log_{16}x$ isteniyor.`,
    normal: R`Tabanlar farklı olduğu için duraksar, $\log_4 x$'i $\f{\log x}{\log4}$ diye 10 tabanına çevirir; $\log4$, $\log8$ ortalıkta dolaşır.`,
    gor: R`Tabanlar $4,8,16$: üçü de ==2'nin kuvveti==. Tek bilinmeyen var: $\log_2x=t$. Taban kuvveti paydaya, argüman kuvveti paya iner.`,
    fark: R`Taban değiştirme "10'a çevir" diye ezberleniyor. Oysa en iyi taban **soruda zaten var**. Alışkanlık: önce tabanları yan yana yazıp ortak kökünü bul ($4=2^2,\ 8=2^3,\ 16=2^4$).`,
    coz: [R`$t=\log_2x$ de. $\log_4x=\f t2$, $\ \log_8\f1x=-\f t3$, $\ \log_{16}x=\f t4$`, R`Toplam, ortalamanın iki katı: $\f t2-\f t3=1$`, R`$\f t6=1$, yani $t=6$`, R`$\log_{16}x=\f64=\f32$`],
    cevap: 'B', deger: R`$\f32$`,
    takil: [R`**Ortalamayı toplam sanmak.** $\f t2-\f t3=\f12$ yazan $t=3$ ve $\f34$ bulur, şıklarda yok. İki sayının ortalaması $\f12$ ise toplamı $1$'dir.`, R`**$\f1x$'in eksisini kaybetmek.** $\f1x=x^{-1}$, eksi öne çıkar. Kaybeden $\f{5t}6=1$ bulur, $t=\f65$ gibi çirkin bir sayı çıkar. Çirkin sayı burada uyarıdır.`],
    trik: R`Sağlama saniyelik: $t=6$ ise $x=64$. $\log_4 64=3$, $\log_8\f1{64}=-2$, ortalama $\f12$ ✓. $\log_{b^n}x=\f1n\log_bx$ kuralı bütün farklı tabanlı sorularda ilk hamledir.` },
  { no: 12, konu: 'Diziler', baslik: 'Her terim r’nin katı', zorluk: 1, sure: '45-60 sn',
    ozet: R`Terimleri birbirinden farklı aritmetik dizide ortak fark $r$, $a_1=3r$ ve $a_6=a_2\cdot a_4$. $a_{10}$ isteniyor.`,
    normal: R`$a_n=a_1+(n-1)r$ formülünü üç kez yazar, $a_1$ ve $r$'yi iki bilinmeyen gibi taşır.`,
    gor: R`İlk terim $3r$, adım $r$: dizi ==$3r,4r,5r,6r,\dots$== diye sayılıyor. Terim numarası ile katsayı arasında hep $2$ fark var: $a_n=(n+2)r$.`,
    fark: R`Formül, **diziyi yazmanın** önüne geçiyor. Alışkanlık: aritmetik dizide ilk üç terimi yan yana yaz, düzeni gözünle gör; formülü sonra kullan.`,
    coz: [R`$a_2=4r$, $\ a_4=6r$, $\ a_6=8r$, $\ a_{10}=12r$`, R`$8r=4r\cdot6r=24r^2$`, R`Terimler farklı, demek ki $r\ne0$. $r$'ye böl: $r=\f13$`, R`$a_{10}=12\cdot\f13=4$`],
    cevap: 'D', deger: R`$4$`,
    takil: [R`**Terimi bir fazla saymak.** $a_{10}$ için $3r+10r=13r$ yazan $\f{13}3$ bulur. Birinci terimden onuncuya $9$ adım var: $3r+9r$.`, R`**$r$'ye bölerken sıfırı düşünmemek.** $24r^2=8r$'nin bir çözümü de $r=0$. "Terimleri birbirinden farklı" sözü tam bunu yasaklamak için yazılmış; gerekçeni bil, güvenle böl.`],
    trik: R`$a_1=kr$ biçiminde verilmişse $a_n=(n+k-1)r$. Sağlama: dizi $1,\f43,\f53,2,\f73,\f83$. $a_2a_4=\f43\cdot2=\f83=a_6$ ✓` },
  { no: 13, konu: 'Parabol', baslik: 'Parabol değil, tepe taşınıyor', zorluk: 2, sure: '90-120 sn',
    ozet: R`$a,b>0$; $p(x)=(x-a)^2-b$ parabolü orijinden geçiyor. $p(x+a)+b$, $\ p(x+a)-b$, $\ p(x-a)-b$ parabollerinin tepe noktaları alanı $16$ olan bir üçgen kuruyor. $a+b$ isteniyor.`, svc: tepeler,
    normal: R`Üç parabolün denklemini açar, her biri için $-\f{b}{2a}$ formülüyle tepe arar. Harfler de karışır, çünkü soruda $a$ ve $b$ başka işte.`,
    gor: R`Şekil değişmiyor, yalnız **öteleniyor**. O hâlde tek bir noktayı izle: tepe $(a,-b)$. Orijinden geçmesi de ayrı bir hediye: ==$a^2=b$==.`,
    fark: R`"Parabol" deyince denklem açma refleksi geliyor. Oysa $p(x\pm a)\pm b$ yazımı bir **taşıma talimatı**. Alıştırma: masada bir bardağı "sola $a$, yukarı $b$" diye kaydır; bütün bardağı değil tek noktasını takip et.`,
    coz: [R`$p(0)=0$: $a^2-b=0$, yani $b=a^2$`, R`$p$'nin tepesi $(a,-b)$. $p(x+a)$ sola, $p(x-a)$ sağa $a$ birim taşır.`, R`Yeni tepeler: $(0,0)$, $\ (0,-2b)$, $\ (2a,-2b)$`, R`Dik üçgen: $\f{2a\cdot2b}2=2ab=16$, yani $ab=8$`, R`$a\cdot a^2=8$, $a=2$, $b=4$. Toplam $6$`],
    cevap: 'A', deger: R`$6$`,
    takil: [R`**$ab=8$'de tıkanmak.** İki bilinmeyene tek denklem yetmez. Kullanmadığın cümleyi ara: altı çizili "orijinden geçen" sözü $b=a^2$'yi verir.`, R`**Tepenin kendi $-b$'sini unutmak.** $p(x+a)+b$'nin tepesi $(0,b)$ değil: $-b+b=0$. Ötelemeyi eski tepenin **üstüne** ekle.`, R`**$p(x+a)$'yı sağa kaydırmak.** İçerideki artı sola götürür: tepeyi sıfırlayan $x$ küçülür. (Burada ters yapan da $2ab$ bulur, ama başka soruda kurtarmaz.)`],
    trik: R`Tepeleri koordinata dizdiğinde iki nokta aynı $x$'te, iki nokta aynı $y$'de ise açı **diktir**; alan için formül arama, dik kenarları çarpıp ikiye böl.` },
  { no: 14, konu: 'İkinci derece denklemler', baslik: 'Kökler çarpımı kökü söylüyor', zorluk: 2, sure: '45-75 sn',
    ozet: R`$m,n$ sıfırdan ve birbirinden farklı. $x^2+(m+1)x+n-m=0$ denkleminin bir kökü $m-n$. $\f nm$ isteniyor.`,
    normal: R`$x$ yerine $m-n$ yazıp kareyi açar: $m^2-2mn+n^2+\dots$ altı yedi terimle boğuşur.`,
    gor: R`Sabit terim $n-m$, verilen kök $m-n$: ==biri ötekinin ters işaretlisi==. Kökler çarpımı $n-m$ olduğuna göre öteki kök $-1$.`,
    fark: R`Harfli kök görünce yerine yazma refleksi çalışıyor; **sabit terimle kökü yan yana** koymak akla gelmiyor. Alışkanlık: kök verilen her denklemde önce $x_1x_2$ ve $x_1+x_2$'yi kenara yaz, verilen kökle benzerlik ara.`,
    coz: [R`$x_1x_2=n-m$ ve $x_1=m-n$`, R`$m\ne n$ olduğu için bölebilirsin: $x_2=\f{n-m}{m-n}=-1$`, R`$-1$ köktür, yerine yaz: $1-(m+1)+n-m=0$`, R`$n=2m$, yani $\f nm=2$`],
    cevap: 'A', deger: R`$2$`,
    takil: [R`**Kareyi açtıysan geri dön.** $(m-n)^2+(m+1)(m-n)-(m-n)=0$ satırında $m-n$ her terimde var. Paranteze al: $(m-n)(2m-n)=0$. $m\ne n$ olduğundan $n=2m$.`, R`**$n-m$ ile $m-n$'yi farklı şeyler sanmak.** $n-m=-(m-n)$. Bu satırı yazdığın an soru çözülür.`],
    trik: R`Sayıyla sağla: $m=1,\ n=2$. Denklem $x^2+2x+1=0$, kökü $-1=m-n$ ✓. "Birbirinden farklı" gibi sözler çoğu kez **neye bölebileceğini** haber verir.` },
  { no: 15, konu: 'Sayma', baslik: 'Palindromun yarısını yaz', zorluk: 2, sure: '90-120 sn',
    ozet: R`$3$ sesli, $4$ sessiz harf var; her biri istenen sayıda kullanılabilir. $5$ harfli palindrom (tersten de aynı) yazılacak; iki sesli yan yana, iki sessiz yan yana gelmeyecek. Kaç sözcük olur?`,
    normal: R`Beş kutu çizer, beşini de doldurmaya çalışır; ya da "sesli ile mi başlasın, sessizle mi" ayrımını tek durumda bırakır.`,
    gor: R`Palindromda son iki harf ilk ikisinin kopyası: ==yalnız üç kutu dolar==. Yan yana yasağı da düzeni iki kalıba indirir: sessiz-sesli-sessiz ya da sesli-sessiz-sesli.`,
    fark: R`Palindrom "okuma özelliği" olarak görülüyor, sayma için anlamı atlanıyor: **bağımlı kutu seçim yapmaz**. Alışkanlık: kutuları çizince önce "hangileri zaten belli?" diye sorup üstlerini tara.`,
    coz: [R`4. harf $=$ 2. harf, 5. harf $=$ 1. harf. Yalnız ilk üçü seçilir.`, R`Sessiz, sesli, sessiz diye başlasın: $4\cdot3\cdot4=48$`, R`Sesli, sessiz, sesli diye başlasın: $3\cdot4\cdot3=36$`, R`Toplam: $48+36=84$`],
    cevap: 'B', deger: R`$84$`,
    takil: [R`**İki durumu eşit sanmak.** $48$'i bulup ikiyle çarpan $96$ (C), $36$'yı bulup ikiyle çarpan $72$ (A) işaretler. Sesli ve sessiz sayıları farklı; durumları ayrı hesapla.`, R`**"İstediği sayıda" sözünü atlamak.** Harf tekrarını yasaklayan $4\cdot3\cdot3+3\cdot4\cdot2=60$ bulur. Altı çizili ifade tekrar serbest demek: üçüncü kutu yine $4$ (ya da $3$) seçenekli.`],
    trik: R`$n$ harfli palindromda seçilen kutu sayısı $n$'nin yarısı (tekse yukarı yuvarla). Formül: burada $s$ sessiz, $v$ sesli için $s\cdot v\cdot(s+v)=4\cdot3\cdot7=84$.` },
  { no: 16, konu: 'Olasılık', baslik: 'Nerede buluşabilirler?', zorluk: 2, sure: '60-90 sn',
    ozet: R`Düzgün dörtyüzlünün $K$ ve $L$ köşelerinde birer karınca var. Her biri bulunduğu köşeden çıkan ayrıtlardan birini rastgele seçip öteki uca kadar yürüyor ve orada duruyor. Karşılaşma olasılığı isteniyor.`, svc: karinca,
    normal: R`"Karşılaşma" sözünü yolda burun buruna gelmek diye okur, yalnız $KL$ ayrıtını düşünür ve $\f19$ bulur.`,
    gor: R`Her karıncanın $3$ yolu var: toplam $9$ eşit durum. Sorunun kilidi "ulaşınca **duruyor**": ==aynı köşeye giden ikisi de orada buluşur==. Buluşma yerlerini say.`,
    fark: R`Göz ayrıta bakıyor, **varış noktasını** atlıyor. Alışkanlık: hareketli olasılık sorusunda olayı "nerede gerçekleşir?" diye listele (yolda, köşede); her yer ayrı bir satır olsun.`,
    coz: [R`Bütün durumlar: $3\cdot3=9$`, R`Yolda: ikisi de $KL$ ayrıtını seçer. $1$ durum.`, R`Köşede: ikisi de öteki iki köşeden aynısına gider. $2$ durum.`, R`Olasılık: $\f{1+2}9=\f13$`],
    cevap: 'A', deger: R`$\f13$`,
    takil: [R`**Yalnız ortak ayrıtı saymak.** $\f19$ (E) çıkar. Köşede bekleyen karıncayı da say.`, R`**"$K$'deki $L$'ye gider, $L$'deki kaçar" durumunu da saymak.** Karınca $L$'ye vardığında öteki yola çıkmış olur; orada kimse yoktur, buluşma olmaz.`, R`**Tersini işaretlemek.** Karşılaşmama olasılığı $\f69=\f23$ ve B şıkkında duruyor.`],
    trik: R`Birinci karınca hangi yolu seçerse seçsin, ikincinin $3$ yolundan **tam biri** onunla buluşturur. O yüzden cevap doğrudan $\f13$. Bu kısayol, her seçime aynı sayıda "iyi" karşılık düştüğünde geçerlidir.` },
  { no: 17, konu: 'Limit ve süreklilik', baslik: 'Her zaman mı? L sıfırsa?', zorluk: 1, sure: '45-60 sn',
    ozet: R`$f$ ve $g$'nin $x\to2$ limitleri aynı $L$ sayısı. Her zaman doğru olan isteniyor: I. $f(2)=g(2)$ $\;$ II. $\lim(f-g)=0$ $\;$ III. $\lim\f fg=1$.`,
    normal: R`$L$'yi içinden $5$ gibi bir sayı sayar: farkı $0$, oranı $1$. II ve III doğru der, D'yi işaretler.`,
    gor: R`"Her zaman" sözü ==bozan örnek ara== demek. Orandan söz ediliyorsa ilk şüpheli paydadır: $L=0$ olabilir mi? Yasaklanmamış, olabilir.`,
    fark: R`Harf görünce aklımıza "normal" bir sayı geliyor. Alışkanlık: "her zaman" sorularında harflere önce $0$, sonra $1$, sonra negatif koy. Burada ilk deneme ($0$) işi bitirir.`,
    coz: [R`I: limit, noktanın **çevresini** anlatır, noktadaki değeri değil. $f(2)$ ve $g(2)$ istediği gibi olabilir. Yanlış.`, R`II: iki limit de var ve sonlu, fark kuralı çalışır: $L-L=0$. Doğru.`, R`III: $L\ne0$ ise $1$ olur. $L=0$ ise $\f00$ belirsizliği var. Her zaman doğru değil.`, R`Bozan örnek: $f(x)=x-2$, $g(x)=2(x-2)$. İkisinin de limiti $0$, oran $\f12$.`],
    cevap: 'B', deger: 'Yalnız II',
    takil: [R`**III'e hemen evet demek.** Bölme kuralının şartı var: paydanın limiti sıfır olmayacak. Şart soruda verilmemişse kural kullanılamaz; bu dikkatsizlik D'ye götürür.`, R`**I'i süreklilikle karıştırmak.** "Limitler eşitse değerler de eşittir" ancak ikisi de $2$'de sürekliyse doğru. Soruda süreklilik sözü yok.`],
    trik: R`Limiti bir yolun vardığı kapı gibi düşün: iki yol aynı kapıya geliyor (II), ama kapının arkasında ne olduğu (I) bilinmiyor. Oran sorusunda refleks tek kelime: **payda sıfır mı?**` },
  { no: 18, konu: 'Limit ve süreklilik', baslik: 'İki ucu bağlayan doğru', zorluk: 1, sure: '45-60 sn',
    ozet: R`$f(x)$: $x<0$ iken $10-x^2$, $\ 0\le x\le3$ iken $ax+b$, $\ x>3$ iken $(1-x)^2$. $f$ her yerde sürekli. $a+b$ isteniyor.`, svc: surekli,
    normal: R`Sağdan ve soldan limitleri ayrı ayrı yazar, $a$ ve $b$'yi bulur, toplar. Doğru yol; yalnız ne aradığını ($f(1)$) hiç fark etmez.`,
    gor: R`Ortadaki parça bir **doğru** ve iki ucu belli olmak zorunda: ==$(0,10)$ ile $(3,4)$ noktalarını birleştiren ip==. $a+b$ ise bu doğrunun $x=1$'deki değeri.`,
    fark: R`Süreklilik "limit eşitliği" formülü olarak öğreniliyor, **kalemi kaldırmadan çizmek** olarak değil. Alışkanlık: parçalı fonksiyonda ek yerlerini nokta olarak işaretle, sonra harfli parçaya bu noktalardan geçmek kalır.`,
    coz: [R`$x=0$: soldan $10$, sağdan $b$. $b=10$`, R`$x=3$: soldan $3a+b$, sağdan $(1-3)^2=4$`, R`$3a+10=4$, $a=-2$`, R`$a+b=-2+10=8$`],
    cevap: 'E', deger: R`$8$`,
    takil: [R`**$3a=4-10$'da işaret kaybetmek.** $a=2$ yazan $12$ (C) bulur. Şekle bak: $10$'dan $4$'e iniliyor, eğim eksi olmak zorunda.`, R`**$(1-3)^2$'yi $-4$ almak.** $-2$'nin karesi $4$'tür. $-4$ alan $a=-\f{14}3$ gibi bir kesir bulur; şıklar tam sayıyken bu bir alarmdır.`],
    trik: R`$ax+b$ parçasında $a+b$ her zaman $x=1$'deki değerdir. $3$ birimde $6$ iniyor, $1$ birimde $2$ iner: $10-2=8$. $a$ ile $b$'yi ayrı bulmana gerek yok.` },
  { no: 19, konu: 'Türev', baslik: 'Grafik f değil, f’nin hızı', zorluk: 2, sure: '30-60 sn',
    ozet: R`Verilen grafik $f'$ türevine ait: $(0,2)$'den $(1,0)$'a iniyor, eksene değip $(2,1)$'e çıkıyor. $f(0),f(1),f(2)$ sıralanacak.`, svc: birikim,
    normal: R`Grafiği $f$'nin kendisi gibi okur: "$0$'da $2$, $1$'de $0$, $2$'de $1$." Buradan $f(1)<f(2)<f(0)$ çıkar, C.`,
    gor: R`Tek soru: ==türev eksiye düşüyor mu?== Düşmüyor, $x=1$'de yalnız eksene değiyor. O hâlde $f$ hep artıyor, sıralama hazır.`,
    fark: R`Göz, eğriyi görünce kesme işaretini ($'$) atlıyor. Alışkanlık: türev grafiğinin üstüne kocaman "HIZ" yaz ve **yüksekliği değil, eksenin hangi tarafında olduğunu** oku.`,
    coz: [R`$x=1$ dışında $f'(x)>0$, $x=1$'de $f'(x)=0$`, R`Türev işaret değiştirmiyor; $f$ hiç geri dönmüyor, hep artıyor.`, R`$0<1<2$ olduğundan $f(0)<f(1)<f(2)$`],
    cevap: 'A', deger: R`$f(0)<f(1)<f(2)$`,
    takil: [R`**Grafiğin inmesini $f$'nin inmesi sanmak.** $0$ ile $1$ arasında $f'$ azalıyor ama hâlâ artı: araba yavaşlıyor, geri gitmiyor.`, R`**$f'(1)=0$ görünce "tepe ya da çukur" demek.** Ekstremum için türevin **işaret değiştirmesi** gerekir. Burada $+,0,+$; dur, bir nefes al, aynı yöne devam et.`],
    trik: R`Alanla sağla: $f$'nin artışı $=$ $f'$ altında kalan alan. $0$'dan $1$'e $+1$, $1$'den $2$'ye $+\f12$. Alan eksenin altına geçseydi çıkaracaktın.` },
  { no: 20, konu: 'Türev', baslik: 'Dört türevde bir −4', zorluk: 3, sure: '2-3 dk',
    ozet: R`$f(x)=e^x\cos x$. On altıncı türevin $x=0$'daki değeri isteniyor. ~~Bugünkü programda yok: $e^x$ ile $\cos x$'in türevi 2018 programında yer almıyor. "Düzen ara" fikri için oku.~~`,
    normal: R`"On altı kez türev mi alacağım?" deyip soruyu atlar; ya da türevleri toplamadan büyütür, üçüncü adımda dört terimle kalır.`,
    gor: R`$16$ gibi büyük bir sıra, ==düzen var== demektir. Şıklar da $2$'nin kuvveti: $32,64,\dots,512$. Birkaç türev alıp $f$'nin kendisine ne zaman döndüğüne bakılır.`,
    fark: R`Büyük sayı **işin büyüklüğü** gibi okunuyor, oysa tekrarın habercisi. S4'teki $99.$ sefer de böyleydi. Alıştırma: büyük sıra gördüğün her soruda ilk $3$-$4$ adımı düzgünce yaz ve başa dönen satırı ara.`,
    coz: [R`$f'=e^x(\cos x-\sin x)$`, R`$f''=e^x(\cos x-\sin x-\sin x-\cos x)=-2e^x\sin x$`, R`$f'''=-2e^x(\sin x+\cos x)$`, R`$f^{(4)}=-2e^x\cdot2\cos x=-4\,e^x\cos x=-4f$`, R`Her dört türevde bir $-4$ çarpanı gelir. $16=4\cdot4$: $f^{(16)}=(-4)^4f=256f$`, R`$f(0)=1$, sonuç $256$`],
    cevap: 'D', deger: R`$256$`,
    takil: [R`**Terimleri toplamadan devam etmek.** İkinci türevde $\cos x$'ler birbirini götürür; götürmezsen üçüncü türev sekiz parçaya çıkar. Her adımda $e^x$ parantezine al, içeriyi topla.`, R`**Kaç tane $-4$ olduğunu şaşırmak.** $16\div4=4$ tane. Üç tane sayan $64$ (B) ile karşılaşır.`, R`**$f''$'de $\cos x$ kalmayınca umudu kesmek.** İki adım daha git; $f^{(4)}$ yeniden $\cos x$'e döner.`],
    trik: R`$f''=-2e^x\sin x$ olduğundan her iki türevde bir $2$ kat, her dörtte bir işaret döner. Boy hesabı: $2^{16/2}=2^8=256$, işaret $(-1)^4=+$. Kalıp $e^x\sin x$ için de aynı: $f^{(4)}=-4f$.` },
];
const s3 = [
  { no: 21, konu: 'Türev', baslik: 'Teğetten iki bilgi çıkar', zorluk: 2, sure: '90-120 sn',
    ozet: R`$y=\f a{x+a}$ eğrisine $P(a,b)$ noktasında çizilen teğet $y=-\f x8+c$. $a+b+c$ isteniyor.`,
    normal: R`Üç bilinmeyen görüp eğri ile doğrunun ortak çözümünü yapar, $\Delta=0$ kurar. Olur, ama harfli ikinci derece denklemle uğraşır.`,
    gor: R`Teğet demek ==iki eşitlik== demek: aynı noktadan geçerler ve o noktada eğimleri aynı. Eğim zaten açıkta: $-\f18$. Üstelik $x=a$ koyunca $b=\f a{2a}$, yani $a$'yı bilmeden $b=\f12$.`,
    fark: R`"Teğet" kelimesi tek bilgi sanılıyor. Alışkanlık: teğet sorusunda kenara iki satır aç, **"nokta:"** ve **"eğim:"**; ikisini de doldurmadan işleme başlama.`,
    coz: [R`Nokta eğri üstünde: $b=\f a{a+a}=\f12$`, R`Türev: $y'=-\f a{(x+a)^2}$`, R`$x=a$'da eğim: $-\f a{4a^2}=-\f1{4a}$`, R`$-\f1{4a}=-\f18$, yani $a=2$`, R`Nokta teğetin de üstünde: $\f12=-\f28+c$, $c=\f34$`, R`$2+\f12+\f34=\f{13}4$`],
    cevap: 'C', deger: R`$\f{13}4$`,
    takil: [R`**$c$'yi bulurken işareti kaybetmek.** $\f12=-\f14+c$'de $\f14$ karşıya artı geçer. Çıkaran $c=\f14$ ve toplam $\f{11}4$ (B) bulur.`, R`**$(x+a)^2$'de $x=a$ yazmayı unutmak.** $\f a{(x+a)^2}$ olarak kalırsa denklem kapanmaz. Teğet eğimi tek bir noktanın eğimidir, değme noktasının $x$'ini koy.`, R`**$\f a{4a^2}$'yi sadeleştirmemek.** Bir $a$ gider ($a\ne0$, yoksa eğri $y=0$ olurdu).`],
    trik: R`$\f{k}{x+m}$ türevini bölüm kuralıyla uzatma: $k(x+m)^{-1}$ diye yaz, üs öne iner: $-k(x+m)^{-2}$. Koşul: payda birinci dereceden ve $x$'in katsayısı $1$ (değilse zincirden o katsayı da çarpılır).` },
  { no: 22, konu: 'Türev', baslik: 'Gelir parabolünün tam ortası', zorluk: 2, sure: '60-90 sn',
    ozet: R`Aylık ücret $40$ TL iken $1000$ müşteri var (sınır da bu). Her $5$ TL'lik zam $50$ müşteri kaybettiriyor. Toplam geliri en büyük yapan ücret isteniyor.`, svc: gelir,
    normal: R`Bilinmeyene "yeni fiyat" der, müşteri sayısını ona bağlarken zorlanır; ya da şıkları tek tek çarpar.`,
    gor: R`Gelir $=$ fiyat $\times$ müşteri: biri artarken öteki **düzgün** azalıyor. Bu hep aşağı açık bir parabol. ==Tepesi iki kökün tam ortasında==.`,
    fark: R`Hikâye uzun olunca "zam sayısı" gibi **ara bilinmeyen** akla gelmiyor. Alışkanlık: "her … artışta … azalma" cümlesinde bilinmeyen hep **kaç kez** olsun; iki çarpan da kendiliğinden yazılır.`,
    coz: [R`$x$ tane $5$ TL'lik zam yapılsın: ücret $40+5x$, müşteri $1000-50x$`, R`$G(x)=(40+5x)(1000-50x)=250(8+x)(20-x)$`, R`Kökler $-8$ ve $20$, tepe ortada: $x=\f{-8+20}2=6$`, R`Türevle: $G'(x)=250(12-2x)=0$, yine $x=6$`, R`Ücret: $40+5\cdot6=70$ TL`],
    cevap: 'D', deger: R`$70$ TL`,
    takil: [R`**$x=6$'yı cevap sanmak ya da $40+6$ yazmak.** $x$ zam **sayısı**; her biri $5$ TL. Bilinmeyenin ne olduğunu en başta yaz, sonunda geri dön.`, R`**Ücret $40$'ın altına inerse ne olur diye takılmak.** Müşteri $1000$'i aşamıyor, o yüzden ucuzlatmak yalnız geliri düşürür. $x\ge0$ bölgesi yeter ve $6$ oraya düşüyor.`],
    trik: R`Doğrudan fiyatla düşün: $5$ TL'ye $50$ kişi, yani $1$ TL'ye $10$ kişi. $1000$ kişi $100$ TL'de biter, demek ki $140$ TL'de müşteri $0$. Gelir $0$ ve $140$'ta sıfır, ortası **$70$**. Bağıntılar doğrusal oldukça çalışır.` },
  { no: 23, konu: 'İntegral', baslik: 'Alanı alttan üstten sıkıştır', zorluk: 2, sure: '60-90 sn',
    ozet: R`$f$ artan ve sürekli; $f(0)=2,\ f(1)=3,\ f(2)=4$. $\displaystyle\int_0^2f(x)\,dx$'in alabileceği değer şıklardan seçilecek.`, svc: basamak,
    normal: R`Fonksiyonun formülünü arar, $f(x)=x+2$ uydurur, $6$ bulur. Şans eseri doğru; ama "neden $7{,}5$ olmasın?" sorusuna cevabı yoktur.`,
    gor: R`Formül yok, "olabilir" var: ==kesin değer değil, aralık== aranıyor. Artan fonksiyonda her dilimin alanı sol yükseklik ile sağ yükseklik arasına sıkışır.`,
    fark: R`İntegral deyince "ters türev al" refleksi geliyor; formül olmayınca eli boş kalıyor. İntegrali **alan** diye oku. Alıştırma: eğrinin altına ve üstüne dikdörtgen çizip iki sınır yaz.`,
    coz: [R`$[0,1]$'de $2\le f\le3$: alan $2$ ile $3$ arasında`, R`$[1,2]$'de $3\le f\le4$: alan $3$ ile $4$ arasında`, R`Topla: integral $5$ ile $7$ arasında`, R`Şıklarda bu aralığa düşen tek sayı $6$`],
    cevap: 'C', deger: R`$6$`,
    takil: [R`**$f(1)=3$'ü kullanmamak.** Yalnız uçlara bakan $2\cdot2=4$ ile $2\cdot4=8$ arasını bulur; $4{,}5$, $6$ ve $7{,}5$ üçü de içeride kalır. Verilen her değer aralığı daraltır.`, R`**Uçtaki $4$ ve $8$'i olası sanmak.** $4$ için fonksiyonun hep $2$ kalması gerekir, oysa $f(1)=3$.`],
    trik: R`Şıklar bir sayı aralığına yayılmış, soruda "olabilir" geçiyorsa **alt ve üst toplam** yap. Azalan fonksiyonda sol yükseklik üst sınır, sağ yükseklik alt sınır olur; gerisi aynı.` },
  { no: 24, konu: 'İntegral', baslik: 'Kuralla satırı eşleştir', zorluk: 2, sure: '90-120 sn',
    ozet: R`$\displaystyle\int u\,dv=uv-\int v\,du$ kuralında $u=f(x)$, $v=g(x)$ alınmış ve $\displaystyle\int f\,g'dx=\f{f(x)}x-\int\f2{x^2}dx$ bulunmuş. $f(1)=2$ iken $f(e)$ isteniyor. ~~Bugünkü programda yok: ne kısmi integral ne de $\f1x$'in integrali 2018 programında var.~~`,
    normal: R`"Kısmi integral" adını görünce bir integral hesaplamaya girişir; oysa hesaplanacak integral verilmemiştir bile.`,
    gor: R`İki satır aynı şeyin iki yazımı: ==parça parça eşle==. $uv\leftrightarrow\f{f(x)}x$, demek ki $g(x)=\f1x$. $v\,du\leftrightarrow\f2{x^2}dx$.`,
    fark: R`Konu adı korkutunca verilen kuralın **şablon** olduğu görülmüyor. Alışkanlık: soruda kural yazılıysa, sorunun satırını kuralın tam altına yaz ve üst üste gelen parçaları okla bağla.`,
    coz: [R`$uv$ parçası: $f(x)g(x)=\f{f(x)}x$, yani $g(x)=\f1x$`, R`$v\,du$ parçası: $g(x)f'(x)=\f2{x^2}$`, R`$\f1x f'(x)=\f2{x^2}$, yani $f'(x)=\f2x$`, R`$f(x)=2\ln x+c$. $f(1)=0+c=2$, yani $c=2$`, R`$f(e)=2\cdot1+2=4$`],
    cevap: 'B', deger: R`$4$`,
    takil: [R`**İntegral sabitini unutmak.** $f(x)=2\ln x$ bırakan $f(e)=2$ (A) der. $f(1)=2$ bilgisi tam bu sabit için verilmiş; kullanmadığın veri varsa bitmedi demektir.`, R`**$du$'yu $f(x)$ sanmak.** $u=f(x)$ ise $du=f'(x)\,dx$. Türev işaretini koymazsan $f(x)=\f2x$ gibi, $f(1)=2$'ye de uyan ama yanlış bir fonksiyon bulursun.`],
    trik: R`Bugüne taşınan kısım: tanımı ya da kuralı soruda verilen her "yabancı" soru **yerleştirme** sorusudur. Kuralı bilmen gerekmez, hangi harfin nereye oturduğunu görmen gerekir.` },
  { no: 25, konu: 'İntegral', baslik: 'Üstteki eksi alttaki', zorluk: 2, sure: '60-90 sn',
    ozet: R`Üç eğri birbirini kesiyor. $a$'dan $c$'ye kadar $g$, $h$'nin üstünde; aradaki bölge $A_1$ ve $A_2$'den oluşuyor. $b$'den $d$'ye kadar $f$, $h$'nin üstünde; aradaki bölge $A_2$ ve $A_3$. Alanlar $1,3,9$. $\displaystyle\int_a^c(h-g)\,dx+\int_b^d(f-h)\,dx$ isteniyor.`, svc: serit,
    normal: R`Boyalı bölgeleri görünce hepsini toplar: $1+3+9=13$. D şıkkı bunu bekler.`,
    gor: R`İki şeye bak: ==kim üstte== ve ==sınırlar hangi bölgeleri kapsıyor==. İlk integralde alttaki eğriden üstteki çıkarılıyor ($h-g$), sonuç eksi. $A_2$ ise iki integralde birden var.`,
    fark: R`Boya göze "alan topla" diyor, integralin içindeki **sıra** okunmuyor. Alışkanlık: her integralin üstüne önce $+$ ya da $-$ koy, sonra sınırların arasındaki bölgeleri parmağınla gez.`,
    coz: [R`$a$ ile $c$ arası: $h$ altta, $g$ üstte. İntegral $-(A_1+A_2)=-(1+3)=-4$`, R`$b$ ile $d$ arası: $f$ üstte, $h$ altta. İntegral $+(A_2+A_3)=3+9=12$`, R`Toplam: $-4+12=8$`],
    cevap: 'B', deger: R`$8$`,
    takil: [R`**İkinci integralde $A_2$'yi unutmak.** $-4+9=5$ (A) çıkar. $b$'den başladığı için $A_2$ de içeride.`, R`**Üçüncü eğrinin bölgeyi bölmesine takılmak.** $f$, $g$ ile $h$ arasındaki bölgeyi $A_1$ ve $A_2$ diye ikiye ayırıyor. $\int(g-h)$ için $f$ hiç yokmuş gibi davran: iki parçayı birleştir.`],
    trik: R`Harfle topla: $-(A_1+A_2)+(A_2+A_3)=A_3-A_1=9-1=8$. $A_2$ kendini götürür. Çok bölgeli sorularda sayıları en son koy, çoğu kez biri sadeleşir.` },
  { no: 26, konu: 'İntegral', baslik: 'Tüm alan dört üçgen eder', zorluk: 2, sure: '90-120 sn',
    ozet: R`$a,b>0$. $y=ax^2+b$ eğrisi, $x=0$, $x=2$ ve $y=0$ arasında kalan bölge, $(2,0)$ ile $(0,b)$'den geçen doğruyla alanları oranı $3$ olan iki parçaya bölünüyor. $\f ab$ isteniyor.`, svc: bolge,
    normal: R`Üstte kalan parça için eğri eksi doğru integralini kurar: $\displaystyle\int_0^2\left(ax^2+b-\left(b-\f{bx}2\right)\right)dx$. Doğru ama fazladan iş.`,
    gor: R`Alttaki parça bir **dik üçgen**, dik kenarları $2$ ve $b$: alanı hemen $b$. ==Biri $S$, öteki $3S$ ise bütünü $4S$==. Zor parçayı hiç hesaplama.`,
    fark: R`İntegral sorusunda her alanın integralle bulunması gerektiği sanılıyor. Alışkanlık: önce "bu parçalardan hangisi üçgen ya da dikdörtgen?" diye bak, zor parçayı **bütünden** çıkar.`,
    coz: [R`Üçgenin alanı: $S=\f{2\cdot b}2=b$`, R`Bütün alan: $\displaystyle\int_0^2(ax^2+b)\,dx=\f{8a}3+2b$`, R`Üst parça üçgenden büyük, o hâlde $3S$. Bütün $=4S=4b$`, R`$\f{8a}3+2b=4b$, $\ \f{8a}3=2b$`, R`$\f ab=\f68=\f34$`],
    cevap: 'C', deger: R`$\f34$`,
    takil: [R`**Bütünü $3S$ almak.** Oran iki **parça** arasında. Bütünü $3b$ yazan $\f ab=\f38$ bulur, şıklarda yok.`, R`**Hangi parça büyük diye takılmak.** Eğri $[0,2]$'de hep $b$'nin üstünde, yani bölge en az $2\times b$'lik dikdörtgen kadar: $2b$. Üçgen $b$ ise üst parça $b$'den büyük.`, R`**$\f{8a}3=2b$'yi ters çevirmek.** $a$'yı yalnız bırak: $a=\f{6b}8$. Sorulan $\f ab$, $\f ba$ değil.`],
    trik: R`$b=1$ koy (yalnız oran soruluyor, bu serbest). Üçgen $1$, bütün $4$, dikdörtgen kısmı $2$, geriye $\f{8a}3=2$ kalır. $a=\f34$.` },
  { no: 27, konu: 'Trigonometri', baslik: 'Açılar 22, 44, 34, 56: akrabalar', zorluk: 2, sure: '60-90 sn',
    ozet: R`$\f{\cot34\d\cdot\sin44\d}{\sin22\d\cdot\sin56\d}$ ifadesinin eşiti isteniyor. Şıklar $k\cdot(\text{tek oran})$ biçiminde: $2\cot22\d,\ 2\cos56\d,\ 4\sin44\d,\ 4\cos34\d,\ 4\tan56\d$.`,
    normal: R`$44=2\cdot22$'yi görür, $2\cos22\d$'ye iner, sonra "$22\d$ ile $34\d$ alakasız" deyip durur.`,
    gor: R`Açıları tanıştır: $34+56=90$ ve $44=2\cdot22$. Bir akrabalık daha saklı: ==$22+68=90$ ve $68=2\cdot34$==. Şıkların önündeki $4$ de iki kez iki kat açı açılacağını fısıldıyor.`,
    fark: R`İki kat bağlantı görülüyor ama $90\d$'ye tamamlayıp **sonra** iki kat bakma alışkanlığı yok. Alıştırma: soruda geçen her açının yanına tümlerini ve iki katını yaz ($22\to68,44$; $34\to56,68$). Ortak sayı köprüdür: $68$.`,
    coz: [R`$\sin56\d=\cos34\d$ ve $\cot34\d=\f{\cos34\d}{\sin34\d}$. $\cos34\d$ gider: $\f{\sin44\d}{\sin22\d\cdot\sin34\d}$`, R`$\sin44\d=2\sin22\d\cos22\d$. $\sin22\d$ gider: $\f{2\cos22\d}{\sin34\d}$`, R`$\cos22\d=\sin68\d=2\sin34\d\cos34\d$`, R`$\f{2\cdot2\sin34\d\cos34\d}{\sin34\d}=4\cos34\d$`],
    cevap: 'D', deger: R`$4\cos34\d$`,
    takil: [R`**$\f{2\cos22\d}{\sin34\d}$'te kalmak.** Şıklarda kesir yok, demek ki $\sin34\d$ da sadeleşecek. Paydaki $22\d$'yi $34\d$'nin diline çevir: tümleri $68\d$, o da $34\d$'nin iki katı.`, R`**$\sin44\d$'yi $2\sin22\d$ sanmak.** Yanındaki $\cos22\d$'yi düşürürsen $\f2{\sin34\d}$ kalır ve hiçbir şıkka varmaz.`],
    trik: R`Kabaca ölç: $\cot34\d\approx1{,}5$, $\sin44\d\approx0{,}7$, $\sin22\d\approx0{,}37$, $\sin56\d\approx0{,}83$; ifade $3{,}4$ dolayında. $2\cos56\d\approx1{,}1$, $2\cot22\d\approx5$, $4\tan56\d\approx5{,}9$ elenir. $4\sin44\d\approx2{,}8$ ile $4\cos34\d\approx3{,}3$ arasında da ikincisi yakın.` },
  { no: 28, konu: 'Trigonometri', baslik: 'İçler dışlar iki kat açı verir', zorluk: 2, sure: '90-120 sn',
    ozet: R`$0<x<\pi$ ve $\f{\sin x\cos x}{\sin x+\cos x}=\f{\sin x-\cos x}2$. Sağlayan $x$ değerlerinin toplamı isteniyor.`, svc: ikikat,
    normal: R`Her iki tarafı $\cos x$'e böler ya da kare almaya girişir; $\tan x$'li ikinci derece bir denklemle açısı tanıdık olmayan kökler bulur.`,
    gor: R`İki paydada $\sin x+\cos x$ ve karşısında $\sin x-\cos x$: çarpınca ==iki kare farkı==. Öteki tarafta $2\sin x\cos x$. İkisi de $2x$'in kılığı.`,
    fark: R`İfadeler tek tek okunuyor, **çarpınca ne olacakları** önceden görülmüyor. Alıştırma: şu iki satırı refleks yap: $2\sin x\cos x=\sin2x$, $\ \sin^2x-\cos^2x=-\cos2x$. Biri toplam, biri fark görünce içler dışlar çarp.`,
    coz: [R`İçler dışlar: $2\sin x\cos x=\sin^2x-\cos^2x$`, R`$\sin2x=-\cos2x$, yani $\tan2x=-1$`, R`$0<x<\pi$ ise $0<2x<2\pi$. $2x=\f{3\pi}4$ ya da $2x=\f{7\pi}4$`, R`$x=\f{3\pi}8$ ya da $x=\f{7\pi}8$; ikisinde de payda sıfır değil`, R`Toplam: $\f{10\pi}8=\f{5\pi}4$`],
    cevap: 'B', deger: R`$\f{5\pi}4$`,
    takil: [R`**$2x$'in aralığını genişletmemek.** $2x$'i de $\pi$'ye kadar arayan yalnız $\f{3\pi}8$'i bulur. Soru "değerlerin toplamı" diyor; tek kök bulduysan aralığa geri dön.`, R`**$\sin^2x-\cos^2x$'i $\cos2x$ yazmak.** Eksi kaybolur, $\tan2x=1$ olur ve toplam $\f{3\pi}4$ çıkar; şıklarda yok.`, R`**$\sin2x=-\cos2x$'te durmak.** İki tarafı $\cos2x$'e böl. $\cos2x=0$ olsaydı $\sin2x$ de $0$ olurdu, ikisi birden olamaz; bölmek güvenli.`],
    trik: R`Kökleri tek tek bulmadan: $2x$ kökleri $\f{3\pi}4$ ve $\pi$ fazlası. $x$ kökleri arasında $\f\pi2$ var. Toplam $=2\cdot\f{3\pi}8+\f\pi2=\f{5\pi}4$.` },
  { no: 29, konu: 'Trigonometri', baslik: 'Birim çemberde dört uzunluk', zorluk: 2, sure: '60-90 sn',
    ozet: R`$O$ merkezli, yarıçapı $1$ olan yarım çember; $OAB$ dik üçgeninde dik açı $A$'da, $C$ çemberle $[OB]$'nin kesişimi, $CD\perp OA$, $\ \angle AOB=x$. $\f{|AB|+|BC|}{|CD|+|DA|}$ isteniyor.`, svc: ceyrek,
    normal: R`Dört uzunluğu $x$ cinsinden yazar, $\f{\tan x+\sec x-1}{\sin x+1-\cos x}$'e varır ve bu yığını nasıl sadeleştireceğini bilemez.`,
    gor: R`$CD\parallel BA$: iki dik üçgen ==benzer==. Oran $\f{|OA|}{|OD|}=\f1{\cos x}$. $AB$'nin karşılığı $CD$, $BC$'nin karşılığı $AD$; hepsi aynı oranda. Cevap daha yazmadan belli.`,
    fark: R`Şekilde "birim çember" görülünce tanımlara gidiliyor, **paralellik** gözden kaçıyor. Alışkanlık: iki dikme aynı doğruya iniyorsa yanına hemen "paralel, o hâlde benzer" yaz.`,
    coz: [R`$|AB|=\tan x$, $\ |OB|=\sec x$, $\ |BC|=\sec x-1$`, R`$|CD|=\sin x$, $\ |OD|=\cos x$, $\ |DA|=1-\cos x$`, R`Payda $\cos x$ eşitle: $\tan x+\sec x-1=\f{\sin x+1-\cos x}{\cos x}$`, R`Payın içi paydanın aynısı: oran $\f1{\cos x}=\sec x$`],
    cevap: 'E', deger: R`$\sec x$`,
    takil: [R`**Uzunlukları yazıp orada kalmak.** Paydaki $\tan$ ve $\sec$'i $\cos x$ paydasında birleştir; paydadaki ifade karşına aynen çıkar.`, R`**$|BC|$'yi $\sec x$ almak.** $\sec x$ bütün $|OB|$'dir. Çemberin içindeki $|OC|=1$'i çıkar.`],
    trik: R`$x=60\d$ koy: $|AB|=\sqrt3$, $|BC|=1$, $|CD|=\f{\sqrt3}2$, $|DA|=\f12$. Oran $2=\sec60\d$. **$45\d$ koyma**: orada $\sec$ ile $\cosec$ eşit ($\sqrt2$), D ile E ayrılmaz.` },
  { no: 30, konu: 'Üçgenler', baslik: 'Kuzey okları birbirine paralel', zorluk: 3, sure: '2-3 dk',
    ozet: R`$|AB|=|BC|$ olan $ABC$ üçgeninin köşeleri üç iskele. $A$'dan $B$'ye giderken kuzey, gidiş yönünün **soluna** $90\d$; $B$'den $C$'ye giderken **sağına** $110\d$. $C$'den $A$'ya giderken pusula ibresinin gidiş yönüyle yapacağı açı isteniyor. ~~Şıklarda ibre hep sağda: $10\d$'den $50\d$'ye.~~`, svc: pusula,
    normal: R`Pusula resimlerini haritanın üstüne koyup açıları gözle eşleştirmeye çalışır; kuzeyi kâğıdın yukarısı sanıp sanmama arasında kalır.`,
    gor: R`Kaptan dönse de kuzey dönmez: her köşede çizilen kuzey okları ==birbirine paralel==. Resmin işi bu kadar; gerisi $|AB|=|BC|$ verilen **ikizkenar** bir üçgen.`,
    fark: R`Pusula "dönen ibre" gibi görülüyor, oysa dönen teknedir. Alışkanlık: yön sorusunda resimleri bırak, her köşeye **aynı yönde** bir kuzey oku çiz; soru paralel doğrularda açıya döner.`,
    coz: [R`$A\to B$ giderken kuzey $90\d$ solda: $AB$ kuzeye dik, $B$'den $A$'ya bakış kuzeyin $90\d$ solunda.`, R`$B\to C$ giderken kuzey $110\d$ sağda: $C$'ye bakış kuzeyin $110\d$ solunda.`, R`İkisi arasındaki açı: $\angle ABC=110\d-90\d=20\d$`, R`İkizkenar: $\angle A=\angle C=\f{180\d-20\d}2=80\d$`, R`$A$'da kuzey oku $AB$'ye dik. $AC$, $AB$ ile $80\d$ yapıyor, yani kuzey doğrultusundan $10\d$ ayrılıyor.`, R`$C$ biraz sağda, $A$ biraz solda: $C\to A$ kuzeyin $10\d$ solu, ibre gidiş yönünün **$10\d$ sağında**.`],
    cevap: 'A', deger: R`$10\d$`,
    takil: [R`**$20\d$'yi cevap sanmak.** Bu $B$ açısı ve B şıkkında duruyor. Sorulan, $CA$ ile kuzey arasındaki açı; ikizkenar adımı daha var.`, R`**Eşit açıları yanlış köşeye koymak.** $|AB|=|BC|$ ise tepe $B$, eşit açılar $A$ ve $C$. Eşit kenarların **ortak** köşesi tepedir.`, R`**Çizilen haritanın ölçüsüne güvenmek.** Resimde $B$ açısı $20\d$'den büyük görünür. Kendi üçgenini kabaca ama açılarına uygun çiz.`],
    trik: R`Dönüşle hesapla: kuzeyden saat yönünde ölç. $A\to B$: $90\d$. $B\to C$: $360-110=250\d$. $C\to B$ bunun tersi: $70\d$. $C$ açısı $80\d$ olduğundan $C\to A$: $70-80=-10\d$. Kuzeyin $10\d$ solu, ibre $10\d$ sağda.` },
];
const s4 = [
  { no: 31, konu: 'Analitik geometri', baslik: 'Ağırlık merkezi iki denklem', zorluk: 2, sure: '60-90 sn',
    ozet: R`Bir köşesi orijinde, öteki ikisi $y=x$ ve $y=-x$ üzerinde olan üçgenin kenarortayları $(2,4)$'te kesişiyor. Alan isteniyor.`, svc: agirlik,
    normal: R`Kenarortayların denklemini yazmaya kalkar: orta noktalar, eğimler, kesişim. Harfler çoğalır.`,
    gor: R`"Kenarortayların kesişimi" $=$ **ağırlık merkezi** $=$ ==köşe koordinatlarının ortalaması==. Bir de $y=x\perp y=-x$: üçgen orijinde **dik**.`,
    fark: R`Tanım (kenarortay) ile **işe yarayan sonuç** (ortalama) arasında köprü kurulmuyor. Alışkanlık: analitikte "kenarortay" geçtiği an $G=\f{\text{köşeler toplamı}}3$ yaz, doğru denklemi en son çaren olsun.`,
    coz: [R`Köşeler: $(0,0)$, $\ (p,p)$, $\ (q,-q)$`, R`Ortalama: $\f{p+q}3=2$ ve $\f{p-q}3=4$`, R`$p+q=6$, $\ p-q=12$, buradan $p=9$, $\ q=-3$`, R`Köşeler $(9,9)$ ve $(-3,3)$. Dik kenarlar $9\sqrt2$ ve $3\sqrt2$`, R`Alan: $\f{9\sqrt2\cdot3\sqrt2}2=27$`],
    cevap: 'C', deger: R`$27$`,
    takil: [R`**İki köşeye de aynı harfi vermek.** $(p,p)$ ve $(p,-p)$ yazarsan üçgen $x$ eksenine göre simetrik olur ve $G$'nin $y$'si $0$ çıkar. Bağımsız iki nokta, iki ayrı harf.`, R`**$q=-3$'ü görünce hata yaptım sanmak.** $(q,-q)=(-3,3)$ gerçekten $y=-x$ üstünde, ikinci bölgede. Ağırlık merkezi $(2,4)$ yukarıda olduğuna göre öteki köşenin de yukarıda olması beklenir.`, R`**$3$'e bölmeyi unutmak.** $p+q=2,\ p-q=4$ alan, köşeleri üç kat küçük bulur ve alanı dokuz kat küçültür: $3$.`],
    trik: R`Bu iki doğru üzerindeki üçgende alan kısaca $|p\cdot q|$: $\f{p\sqrt2\cdot|q|\sqrt2}2$. Burada $9\cdot3=27$. Dik kesişen doğrular $y=\pm x$ olduğunda geçerli.` },
  { no: 32, konu: 'Dörtgenler ve çokgenler', baslik: 'Kenar aynı, genişlik değişti', zorluk: 2, sure: '60-90 sn',
    ozet: R`Alanı $100$ olan kare çerçevenin sağ kenarı aşağı kayıyor, çerçeve eşkenar dörtgene dönüyor. Sağdaki iki köşe yerden $6$'şar birim alçalıyor, soldakiler sabit. Alan ne kadar azalır?`, svc: cerceve,
    normal: R`"Kenarlar $10$ kaldı, alan değişmez" diye düşünür; ya da $6$ birimlik kaymayı alandan $6\cdot10$ diye çıkarır.`,
    gor: R`Teller sert, yani kenar hep $10$. Üst tel artık eğik: ==hipotenüsü $10$, düşeyi $6$== olan bir üçgen. $6$-$8$-$10$! Çerçevenin genişliği $10$'dan $8$'e inmiş.`,
    fark: R`Dikkat aşağı kaymaya gidiyor, sağ kenarın aynı anda **içeri** çekildiği kaçıyor. Alıştırma: bir kitabı sırtından tutup kapağını aşağı kaydır, kapağın sana yaklaştığını gör. $10$ ve $6$ yan yana geldiyse $8$'i ara.`,
    coz: [R`Kare: kenar $10$`, R`Eğik üst kenar $10$, düşey fark $6$: yatay $\sqrt{100-36}=8$`, R`Taban olarak düşey kenarı al: $10$. Yükseklik yatay uzaklık: $8$`, R`Yeni alan $80$, azalma $100-80=20$`],
    cevap: 'B', deger: R`$20$`,
    takil: [R`**Tabanı eğik kenar seçmek.** O zaman yükseklik belli değil. Paralelkenarda taban, **düşey** kalan kenar olsun; yükseklik iki düşey çizginin arası, $8$.`, R`**Dik üçgenin alanını azalma sanmak.** Dik kenarları $6$ ve $10$ alan $30$ (D) bulur. $10$ eğik kenardır, dik kenar değil; üstelik azalma üçgenin alanı değil iki alanın farkıdır.`, R`**$80$'i bulup şıklarda aramak.** Soru kalan alanı değil **azalmayı** istiyor.`],
    trik: R`Kenarları sabit eğilen kare için alan $=k^2\cos\theta$ ($\theta$: eğilme açısı). $\sin\theta=\f6{10}$, $\cos\theta=\f8{10}$; alanın $\f2{10}$'u gider, $20$.` },
  { no: 33, konu: 'Analitik geometri', baslik: 'Merkezden geçen keser', zorluk: 1, sure: '45-60 sn',
    ozet: R`Köşesi orijinde, kenarı $8$ olan kare (birinci bölgede). Eğimi $-\f14$ olan bir doğru onu eşit alanlı iki parçaya bölüyor. Doğrunun $x$ eksenini kestiği nokta $(a,0)$; $a$ isteniyor.`, svc: kare,
    normal: R`Doğruyu $y=-\f x4+n$ yazar, oluşan yamukların alanını $32$'ye eşitler. Sonuç çıkar ama uzun sürer.`,
    gor: R`Kareyi eşit bölmek için tek şart: ==doğru karenin merkezinden geçsin==. Merkez $(4,4)$, eğim belli. Soru bir "nokta ve eğim" sorusuna indi.`,
    fark: R`"Eşit alan" sözü alan formülü çağrıştırıyor, **simetri merkezi** akla gelmiyor. Alıştırma: bir dikdörtgen kâğıdı ortasından geçen eğik bir çizgiyle kes, parçaları üst üste koy; hep çakışır.`,
    coz: [R`Merkez: $(4,4)$`, R`Doğru: $y-4=-\f14(x-4)$`, R`$y=0$: $-4=-\f14(x-4)$, yani $x-4=16$`, R`$a=20$`],
    cevap: 'E', deger: R`$20$`,
    takil: [R`**Doğruyu $(0,4)$'ten geçirmek.** Sol kenarın ortası karenin merkezi değildir. Bunu yapan $4\cdot4=16$ (C) bulur.`, R`**$20$'yi büyük bulup şüphelenmek.** Eğim küçük: $4$ birim inmek için $16$ birim sağa gitmek gerekir. $4+16=20$, karenin dışında olması normal.`],
    trik: R`Kare, dikdörtgen, paralelkenar, eşkenar dörtgen, düzgün altıgen, daire: hepsinde **merkezden geçen her doğru** alanı ikiye böler. Üçgen ve yamukta bu geçerli değildir; onlarda simetri merkezi yok.` },
  { no: 34, konu: 'Çember ve daire', baslik: 'Orijine yakın iki uç', zorluk: 2, sure: '60-90 sn',
    ozet: R`Merkezleri $(12,0)$ ve $(0,9)$ olan iki çemberin tek ortak noktası $(4,6)$. Her çemberin orijine en yakın noktası alınıyor; bu iki nokta arasındaki uzaklık isteniyor.`, svc: teget,
    normal: R`İki çemberin denklemini yazar, ortak çözüme girer. Gereken şey yarıçaplar olduğu hâlde kareler içinde kaybolur.`,
    gor: R`Merkezler **eksenlerin üstünde**. Orijine en yakın nokta merkezle orijini birleştiren doğru üstündedir, yani ==o noktalar da eksenlerde==. Yalnız iki yarıçap lazım; ortak nokta $(4,6)$ ikisini de veriyor.`,
    fark: R`"En yakın nokta" bir en küçük değer hesabı gibi görünüyor. Aslında hep aynı resim: **merkeze doğru yürü, çembere gelince dur**. Uzaklık $=|\text{merkeze uzaklık}-r|$. Bunu iki üç örnekte çizerek yerleştir.`,
    coz: [R`$r_1$: $(12,0)$ ile $(4,6)$ arası $\sqrt{64+36}=10$`, R`$r_2$: $(0,9)$ ile $(4,6)$ arası $\sqrt{16+9}=5$`, R`Birincinin orijine en yakın noktası: $12-10=2$, yani $(2,0)$`, R`İkincinin: $9-5=4$, yani $(0,4)$`, R`Uzaklık: $\sqrt{2^2+4^2}=\sqrt{20}=2\sqrt5$`],
    cevap: 'D', deger: R`$2\sqrt5$`,
    takil: [R`**En yakın yerine en uzağı almak.** $12+10=22$ ve $9+5=14$ öteki uçlar. Şekli kabaca çiz: orijine bakan taraf iç taraftır.`, R`**"Sadece bir noktada kesişme"yi kullanmaya çalışmak.** Bu, çemberlerin teğet olduğunu söyler (merkezler arası $15=10+5$ ✓). Çözüme gerek yok, yalnız sağlama.`, R`**$2$ ile $4$'ü bulup çıkarmak.** Noktalar farklı eksenlerde; aralarındaki uzaklık Pisagor'la bulunur.`],
    trik: R`$6$-$8$-$10$ ve $3$-$4$-$5$ üçgenlerini koordinat farklarında tanı: farklar $(8,6)$ ve $(4,3)$. Yarıçaplar karekök almadan $10$ ve $5$.` },
  { no: 35, konu: 'Dönüşüm geometrisi', baslik: 'Üç hamle tek yansıma', zorluk: 2, sure: '90-120 sn',
    ozet: R`Köşeleri $A(-1,-1)$, $B(1,-1)$, $C(1,1)$, $D(-1,1)$ olan kareye sırayla: saat yönünün tersine $45\d$ dönme, $y$ eksenine göre yansıma, saat yönünde $45\d$ dönme (dönmeler orijin çevresinde). Hangi köşeler başladığı yere döner?`, svc: eksen,
    normal: R`Dönme formülüyle $\sqrt2$'li koordinatlar hesaplar; dört köşe, üç adım, on iki hesap.`,
    gor: R`Döndür, yansıt, **geri döndür**. Bu, eksenin kendisini döndürmekle aynı şey: yapılan iş ==tek bir yansıma==. Yerinde kalanlar o eksenin üstündekilerdir; $45\d$ dönünce $y$ eksenine oturan köşeler.`,
    fark: R`Adımlar tek tek yapılıyor, birinci ile üçüncünün **birbirinin tersi** olduğu görülmüyor. Alışkanlık: bir işlem listesinde önce baş ile sona bak; biri ötekini geri alıyorsa ortadaki işlem kılık değiştirmiş demektir.`,
    coz: [R`Orta adım $y$ eksenine göre yansıma. Yalnız **$y$ ekseni üstündeki** noktalar yerinde kalır.`, R`$45\d$ dönünce $C(1,1)$ yukarı, $(0,\sqrt2)$'ye; $A(-1,-1)$ aşağı, $(0,-\sqrt2)$'ye gelir. İkisi de $y$ ekseninde.`, R`Yansıma onlara dokunmaz. Son dönme de ikisini eski yerine götürür.`, R`$B$ ve $D$ ise $x$ eksenine gelir, yansımada yer değiştirir: sonunda $B$ ile $D$ takas olur.`, R`Yerinde kalanlar: $A$ ve $C$`],
    cevap: 'B', deger: R`$A$ ve $C$`,
    takil: [R`**Dönme yönünü karıştırmak.** Saat yönünün tersine $45\d$ dönen $C$ (açısı $45\d$) $90\d$'ye, yani tam yukarı çıkar. Ters yöne döndüren $B$ ve $D$'yi bulur; şıklarda yok, bu bir uyarıdır.`, R`**"Kare aynı kare oldu, hepsi yerinde" demek.** Şekil olarak kare aynı yerde ama köşelerin **adı** değişti. Soru koordinatı değişmeyen köşeyi istiyor.`],
    trik: R`Üç hamlenin toplamı: $y=x$ doğrusuna göre yansıma, yani $(x,y)\to(y,x)$. $x=y$ olan köşeler sabit. Kalıp: "döndür, yansıt, geri döndür" $=$ ekseni ters yönde aynı açıyla döndürülmüş yansıma.` },
  { no: 36, konu: 'Analitik geometri', baslik: 'Odaklara uzaklık toplamı 2a', zorluk: 2, sure: '90-120 sn',
    ozet: R`Merkezi orijin, odakları $E$ ve $F$ olan elips. $F$'den çıkan düşey doğru elipsi yukarıda $K$'de kesiyor; $KE$ doğrusu $y=x+1$. Elipsin sağ ucu $(a,0)$; $a$ isteniyor. ~~Bugünkü programda yok: elips (konikler) 2018 programında yer almıyor. İçindeki dik üçgen yine de iyi antrenman.~~`, svc: elips,
    normal: R`$\f{x^2}{a^2}+\f{y^2}{b^2}=1$ denklemini yazar, $K$'yi yerine koyar, $a^4$'lü bir denkleme düşer.`,
    gor: R`$E$ hem $x$ ekseninde hem $y=x+1$ üstünde: $E(-1,0)$. Eğim $1$ olduğundan $KEF$ ==ikizkenar dik üçgen==. Elipsin tanımı da hazır: $|KE|+|KF|=2a$.`,
    fark: R`Konu denklemle özdeşleşmiş, **tanımı** unutulmuş. Elips, iki çiviye bağlı ipi gergin tutan kalemin çizdiği eğridir; ipin boyu $2a$. Alışkanlık: odak görünce denklemden önce odaklara uzaklıkları yaz.`,
    coz: [R`$y=0$: $x=-1$, yani $E(-1,0)$ ve simetriden $F(1,0)$`, R`$K$'nin $x$'i $1$: $y=1+1=2$, $K(1,2)$`, R`$|KF|=2$, $\ |EF|=2$, $\ |KE|=2\sqrt2$`, R`$2a=2+2\sqrt2$, yani $a=1+\sqrt2$`],
    cevap: 'A', deger: R`$\sqrt2+1$`,
    takil: [R`**$|KE|+|KF|$'yi $a$ sanmak.** Toplam $2a$'dır; ipi sağ uca götür: uzaklıklar $a+c$ ve $a-c$, toplamı $2a$. İkiye bölmeyi unutma.`, R`**$F$'yi bulamamak.** Merkez orijin olduğundan odaklar simetrik. $E(-1,0)$ ise $F(1,0)$.`],
    trik: R`Bugüne kalan: eğimi $1$ olan doğru eksenlerle $45\d$ yapar, yatay fark $=$ düşey fark. Böyle bir üçgende uzunluklar hep $t,\ t,\ t\sqrt2$.` },
  { no: 37, konu: 'Analitik geometri', baslik: 'Vektörleri aynı noktadan çıkar', zorluk: 2, sure: '60-90 sn',
    ozet: R`Düzgün beşgenin kenarları uç uca eklenen beş vektör. Rastgele seçilen iki tanesinin iç çarpımının pozitif olma olasılığı isteniyor. ~~Bugünkü programda yok: vektörler 2018 programında yer almıyor.~~`, svc: vektor5,
    normal: R`Beşgenin iç açısı $108\d$ diye başlar, komşu iki vektörün açısını $108\d$ sanır.`,
    gor: R`İç çarpımın işareti yalnız açıya bağlı: ==dar açı artı, geniş açı eksi==. Uç uca giden vektörlerde açı iç açı değil, **dönüş açısı**, yani dış açı: $72\d$.`,
    fark: R`Şekildeki köşe açısı ile **yön farkı** karışıyor. Beşgenin çevresinde yürüdüğünü düşün: her köşede $72\d$ dönersin. Alışkanlık: vektör açısı sorulunca iki oku aynı noktadan yeniden çiz.`,
    coz: [R`Dış açı: $\f{360\d}5=72\d$. Yönler $0\d,72\d,144\d,216\d,288\d$`, R`Komşu iki vektör: açı $72\d$, dar. İç çarpım pozitif.`, R`Komşu olmayanlar: açı $144\d$, geniş. Negatif.`, R`Bütün ikililer $\binom52=10$, komşu ikililer $5$`, R`Olasılık: $\f5{10}=\f12$`],
    cevap: 'A', deger: R`$\f12$`,
    takil: [R`**Komşu açıyı $108\d$ almak.** Komşuların işareti ters döner. Ok uçlarına bak: biri bitince öteki başlıyor; açı, başlangıçları birleştirilince ölçülür.`, R`**İkilileri iki kez saymak.** Her vektörün iki komşusu var, ama $5\cdot2=10$ her ikiliyi iki kez sayar; komşu ikili $5$ tane. Payda da sırasız olmalı: $\binom52=10$.`],
    trik: R`Bir vektörü sabitle: kalan $4$'ün $2$'si komşu. Olasılık $\f24=\f12$. Simetrik şekillerde "birini sabitle" ikili saymayı bitirir.` },
  { no: 38, konu: 'Analitik geometri', baslik: 'Dik iki yön, bir Pisagor', zorluk: 2, sure: '60-90 sn',
    ozet: R`$\vec u_1=(3,4)$, $\ \vec u_2=(8,-6)$. Bir $\vec v$'nin $\vec u_1$ üzerine dik izdüşümü $3$ birim, $\vec u_2$ üzerine dik izdüşümü $1$ birim. $|\vec v|$ isteniyor. ~~Bugünkü programda yok: vektörler ve izdüşüm vektörü 2018 programında yer almıyor.~~`, svc: izdusum,
    normal: R`$\vec v=(x,y)$ deyip iki izdüşüm formülü yazar; mutlak değerli iki denklemden dört ayrı sistem çıkar.`,
    gor: R`Önce iki yönü sına: $3\cdot8+4\cdot(-6)=0$. ==Dikler!== O hâlde $\vec v$, kenarları $3$ ve $1$ olan bir dikdörtgenin köşegeni.`,
    fark: R`Sayılar formüle konmak için alınıyor, **aralarındaki ilişkiye** bakılmıyor. Alışkanlık: iki vektör ya da iki doğru verildiyse ilk iş diklik testi; $(3,4)$ ile $(8,-6)$ gibi yer değiştirmiş ve işareti dönmüş çiftler dikliğin imzasıdır.`,
    coz: [R`$\vec u_1\cdot\vec u_2=24-24=0$, yani $\vec u_1\perp\vec u_2$`, R`Dik iki yöndeki izdüşümler, $\vec v$'nin dik bileşenleridir.`, R`$|\vec v|^2=3^2+1^2=10$`, R`$|\vec v|=\sqrt{10}$`],
    cevap: 'B', deger: R`$\sqrt{10}$`,
    takil: [R`**$|\vec u_1|=5$ ve $|\vec u_2|=10$'u hesaba katmak.** İzdüşümün **uzunluğu** doğrudan verilmiş; $\vec u$'lar yalnız yön gösterir, boyları işe karışmaz.`, R`**$10$'da durmak.** Bu $|\vec v|^2$; $10$ şıklarda (E) bekliyor. Karekökü al.`],
    trik: R`Dik iki yöne gölge düşüren her şey Pisagor'dur: bir çubuğun yere gölgesi ve duvara gölgesi gibi. Yönler dik **değilse** bu kısayol çalışmaz, önce diklik testini yap.` },
  { no: 39, konu: 'Katı cisimler', baslik: 'Üç kareyle yazılamayan sayı', zorluk: 3, sure: '90-150 sn',
    ozet: R`Ayrıtı $1$ olan üç küp, yüzleri tam örtüşecek şekilde yapıştırılıyor. Oluşan cismin iki köşesi arasındaki uzaklık hangisi **olamaz**: $\sqrt7,\sqrt8,\sqrt9,\sqrt{10},\sqrt{11}$?`, svc: kupler,
    normal: R`Yalnız düz dizilişi düşünür, $\sqrt9,\sqrt{10},\sqrt{11}$'i bulur, $\sqrt7$ ile $\sqrt8$ arasında kalıp tahmin yapar.`,
    gor: R`Köşeler tam sayı koordinatlı. O hâlde uzaklığın karesi ==üç tam karenin toplamı==. $8=4+4+0$, $9=9$, $10=9+1$, $11=9+1+1$. $7$ ise $0,1,4$ ile yazılamıyor.`,
    fark: R`Üç boyutlu cismi kafada döndürmeye çalışmak yorucu; tecrübeli göz şekli **sayıya** çeviriyor. Alıştırma: birim küplü her soruda bir köşeyi $(0,0,0)$ yap, uzaklığın karesini $a^2+b^2+c^2$ diye yaz.`,
    coz: [R`İki diziliş var: **düz** ($1\times1\times3$) ve **L**.`, R`Düz: farklar en çok $1,1,3$. En uzunları $\sqrt9$, $\sqrt{9+1}=\sqrt{10}$, $\sqrt{9+1+1}=\sqrt{11}$`, R`L: iki kolun uçları arası farklar $2,2,0$. Uzaklık $\sqrt{4+4}=\sqrt8$`, R`$7$: en büyük kare $4$ alınsa kalan $3$ iki kareyle yazılamaz; $4$ alınmazsa en çok $1+1+1=3$. Olamaz.`],
    cevap: 'A', deger: R`$\sqrt7$`,
    takil: [R`**L dizilişini unutmak.** O zaman $\sqrt8$ de olanaksız görünür ve iki şık kalır. "Üç küp kaç farklı biçimde yapışır?" sorusunu ilk sıraya koy: ikiden fazla yok, düz ya da L.`, R`**L'de $\sqrt{4+4+1}=3$'ü bulup $\sqrt8$'i kaçırmak.** Aynı yüzdeki iki uç da köşedir; yükseklik farkı $0$ olabilir.`, R`**$\sqrt9=3$'ü köşegen sanıp aramak.** Düz dizilişin bir uzun ayrıtı zaten $3$.`],
    trik: R`$7$ üç tam karenin toplamı olarak **hiçbir zaman** yazılamaz ($15,23,28$ de öyle). O yüzden küp sayısı kaç olursa olsun birim küplerin köşeleri arasında $\sqrt7$ uzaklık çıkmaz.` },
  { no: 40, konu: 'Katı cisimler', baslik: 'Dikmeyi indir, yandan bak', zorluk: 2, sure: '45-75 sn',
    ozet: R`$P$ noktası bir düzleme $4$ birim uzakta, $A$ ve $B$ düzlemde. $[PA]$ ile $[PB]$'nin düzleme dik izdüşümleri ve $[AB]$, kenarı $2$ olan bir eşkenar üçgen kuruyor. $|PA|\cdot|PB|$ isteniyor.`, svc: uzay,
    normal: R`$PAB$ üçgenini eşkenar sanır ya da "izdüşüm" sözcüğünü çözemeyip çizime takılır.`,
    gor: R`İzdüşüm $=$ tepeden bakınca görünen gölge. $P$'nin ayağı $H$ olsun: ==$|HA|=|HB|=2$ ve $|PH|=4$==. Geriye düzlemde sıradan bir dik üçgen kalır. "Çarpım" istenmesi de iyi haber: karekök yok olacak.`,
    fark: R`Uzay sorusunda hep **eğik çizime** bakılıyor; oradaki uzunluklar yanıltıcı. Alışkanlık: bir "yandan" bir "üstten" görünüş çiz. Yandan $4$-$2$ dik üçgeni, üstten eşkenar üçgen.`,
    coz: [R`$P$'den düzleme dikme: ayağı $H$, $|PH|=4$`, R`$[PA]$'nın izdüşümü $[HA]$, $[PB]$'ninki $[HB]$. $HAB$ eşkenar: $|HA|=|HB|=2$`, R`$|PA|^2=4^2+2^2=20$, $\ |PB|^2=20$`, R`$|PA|=|PB|=\sqrt{20}$, çarpım $20$`],
    cevap: 'E', deger: R`$20$`,
    takil: [R`**$4$'ü $|PA|$ sanmak.** Düzleme uzaklık **dik** ölçülür; $|PA|$ eğik olandır. $4\cdot4=16$ (C) bu hatadan çıkar.`, R`**Eşkenar olan üçgeni karıştırmak.** Eşkenar olan $PAB$ değil, yerdeki $HAB$. $|PA|=2$ olamaz, çünkü $P$ zaten $4$ birim yukarıda.`, R`**$\sqrt{20}$'yi $2\sqrt5$ yapıp uğraşmak.** İkisi eşit olduğu için çarpım doğrudan $|PA|^2$.`],
    trik: R`Kalıp: $\text{eğik}^2=\text{yükseklik}^2+\text{gölge}^2$. İki gölge eşitse eğikler de eşittir ve çarpım $=h^2+g^2$. Programda ayrı bir "izdüşüm" konusu aramana gerek yok, Pisagor yetiyor.` },
];

export default { yil: 2018,
  giris: R`AYT'nin **ilk sınavı**. Kısa metinli, tek fikirli sorular; eski sınavdan kalma birkaç konu hâlâ içinde.`,
  analiz: R`Bugünkü programda karşılığı olmayan beş soru var: **S20, S24, S36, S37, S38**. Bunları süreye katma, fikri için oku. Puanın hızlı toplandığı yer başlardaki kısa sorular ve S17, S18, S33; zaman isteyenler S15, S16, S30 ve S39. Bir tur kısa soruları bitir, bu dördünü ikinci tura bırak.
**Derece yapanı ayıran dört soru:** S10 (cetvelde fark değil oran), S30 (pusula değil paralel oklar), S35 (üç hamle değil tek yansıma), S39 (şekil değil tam kareler). Ortak beceri: ==hikâyeyi işleme başlamadan başka bir dile çevirmek==. Formül bilgisi dördünde de az, çeviri belirleyici.`,
  altin: [R`**Yarım iş şıkta bekliyor.** S8'de tek eşitsizlik, S15'te tek durum, S30'da ara açı, S38'de karekökü alınmamış sonuç hep birer şık. Bitirince soruyu bir kez daha oku.`, R`**Küçük sözler anahtar.** "Birbirinden farklı", "sıfırdan farklı", "orijinden geçen", "her zaman": S2, S5, S12, S13, S14, S17 bu sözlerle açılıyor.`, R`**Simetri gör, hesabı sil.** S9'da kökler eşli, S22'de tepe köklerin ortasında, S33'te doğru merkezden geçiyor. Önce ortayı ara.`],
  sorular: [...s1, ...s2, ...s3, ...s4] };
