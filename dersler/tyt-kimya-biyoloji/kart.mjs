// TYT Kimya + Biyoloji kitabının parçaları. Ortak kartlar dil bilgisi kitabından gelir.
import { ciz, C, kural } from '../ayt-matematik/lib.mjs';
import { liste } from '../tyt-dil-bilgisi/kart.mjs';
export { liste, sutun, mad, dene, cik } from '../tyt-dil-bilgisi/kart.mjs';
export const RENK = { dil: '#1f5fd0', atom: '#7a3cc8', bag: '#c9343b', hal: '#0b8f9c', kar: '#d9680a', asit: '#c7387d', hucre: '#128a4c', mol: '#8a5a2b', sinif: '#5b6b1e', bol: '#4b3fc4', kal: '#b8336a', eko: '#1d7f5f' };
const S = 'line-height:0;font-size:.74em';
/** Formülü süslü ayraçla yaz: {H2SO4}, {Mg^2+}, {_11 Na}, {^23_11 X} */
const form = (s) => s.replace(/\{([^{}]+)\}/g, (_, t) => t.replace(/\^(\d+)_(\d+) /, (_, a, b) => `\u0001${a}\u0002${b}\u0003`).replace(/^_(\d+) /, `\u0004$1\u0003`).replace(/\^(\d*[+−-])/g, (_, a) => `\u0005${a.replace('-', '−')}\u0003`).replace(/([A-Za-zığüşöç)\]])(\d+)/g, `$1<sub style="${S}">$2</sub>`)
  .replace(/\u0001(\d+)\u0002(\d+)\u0003/, `<span style="display:inline-flex;flex-direction:column;vertical-align:middle;font-size:.68em;line-height:1;text-align:right;margin-right:1px"><span>$1</span><span>$2</span></span>`).replace(/\u0004(\d+)\u0003/, `<sub style="${S}">$1</sub>`).replace(/\u0005([^\u0003]+)\u0003/g, `<sup style="${S}">$1</sup>`));
export const kim = (s) => s.replace(/\\'/g, "'").split(/(\$\$?[^$]+\$\$?)/).map((x, i) => (i % 2 ? x : form(x))).join('');
/** Etiketli şablon: ters bölü ham kalır, {..} içi formül olur */
export const Q = (s, ...v) => kim(String.raw(s, ...v));
/** Kalan çıkmış sorular tek satırda: [yıl, ne soruldu, kilit bilgi, cevap] */
export const kalan = (...r) => kural('Kalan çıkmışlar, tek satırda', 'Ortadaki sütunu elinle kapat, soruyu oku, kilidi kendin söyle.' + liste([['soru', 'ne soruldu', 'kilit bilgi', ''], ...r.map(([a, b, c, d]) => [a, b, c, `**${d}**`])], '0.62fr 1.5fr 2fr 0.16fr', { s: 16 }));
/** Soyağacı: k = [[x, y, 'e'|'d', hasta, etiket]], bağlar çizgi listesi */
export const soy = (s, kisi, bag) => { for (const [a, b, c, d] of bag) s.line(a, b, c, d, { w: 2, r: 0.3 }); for (const [x, y, t, h, e] of kisi) { const o = { f: h ? C.k : '#fff', fs: 'solid', w: 2.2, r: 0.4 }; if (t === 'e') s.rect(x - 11, y - 11, 22, 22, o); else s.circ(x, y, 12, o); if (e) s.t(x + 19, y + 18, e, { s: 15, b: 1, c: C.kir }); } };
/** Bölüm sonu hatırlama kartı: [soru, kısa cevap] */
export const kapan = (...r) => kural('Bölümü kapatmadan önce', 'Sağ sütunu elinle kapat. Hepsini söyleyebiliyorsan bu bölüm cebinde.' + liste(r.map(([a, b]) => [a, `**${b}**`]), '1.7fr 1fr', { bas: false }));
