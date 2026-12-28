// Ferah kitapların parçaları: sayfada tek fikir, büyük yazı, gerçek fotoğraf.
import fs from 'fs'; import path from 'path'; import { fileURLToPath } from 'url';
import { kim } from '../tyt-kimya-biyoloji/kart.mjs';
export const kok = path.dirname(fileURLToPath(import.meta.url)), GOR = path.join(kok, 'gorsel');
export const kaynak = JSON.parse(fs.readFileSync(path.join(GOR, 'kaynak.json'), 'utf8')), kullanilan = new Set();
/** **kalın**, {H2O} formül */
export const m = (s) => kim(String(s)).replace(/\*\*([\s\S]+?)\*\*/g, '<b>$1</b>');
const ham = (ad) => { for (const u of ['jpg', 'png', 'svg']) if (fs.existsSync(path.join(GOR, `${ad}.${u}`))) { kullanilan.add(ad); return `${ad}.${u}`; } throw new Error('Görsel yok: ' + ad); };
const veri = new Map(), uri = (ad) => { if (!veri.has(ad)) { const f = ham(ad); veri.set(ad, `data:image/${{ jpg: 'jpeg', png: 'png', svg: 'svg+xml' }[f.slice(-3)]};base64,${fs.readFileSync(path.join(GOR, f)).toString('base64')}`); } return veri.get(ad); };
export const img = (ad, st = '') => `<img src="${uri(ad)}" style="${st}">`;
const duz = (ad) => (/\.(png|svg)$/.test(ham(ad)) ? 'duz' : '');
/** Tek büyük görsel. h: px, o.w: genişlik, o.at: odak noktası */
export const foto = (ad, alt = '', h = 340, o = {}) => `<figure class="f ${o.duz ?? duz(ad)}" style="${o.w ? `width:${o.w}px;margin:0 auto` : ''}">${img(ad, `height:${h}px;object-position:${o.at ?? '50% 50%'}`)}${alt ? `<figcaption>${m(alt)}</figcaption>` : ''}</figure>`;
export const lead = (s) => `<p class="lead">${m(s)}</p>`;
export const not = (s) => `<p class="not">${m(s)}</p>`;
export const yan = (a, b, k = '1fr 1fr') => `<div class="yan" style="grid-template-columns:${k}"><div>${m(a)}</div><div>${m(b)}</div></div>`;
/** Görselli kartlar: [görsel, başlık, alt yazı] */
export const gal = (n, h, ...k) => `<div class="gal" style="grid-template-columns:repeat(${n},1fr)">${k.map(([g, a, t, at]) => `<div class="${g && !g.startsWith('<') ? duz(g) : ''}">${g ? (g.startsWith('<') ? g : img(g, `height:${h}px;object-position:${at ?? '50% 50%'}`)) : ''}<h3>${m(a)}</h3>${t ? `<p>${m(t)}</p>` : ''}</div>`).join('')}</div>`;
export const mad = (...a) => `<div class="mad">${a.map((x, i) => `<div><i>${i + 1}</i><span>${m(x)}</span></div>`).join('')}</div>`;
export const akl = (s, ad = 'Aklında kalsın') => `<div class="akl"><h3>${ad}</h3><p>${m(s)}</p></div>`;
export const dik = (s, ad = 'Dikkat') => `<div class="dik"><h3>${ad}</h3><p>${m(s)}</p></div>`;
export const tab = (k, ...r) => `<div class="tab" style="grid-template-columns:${k}">${r.map((x, i) => x.map((y, j) => `<div class="${i === 0 ? 'h' : j === 0 ? 'k' : ''}">${m(y)}</div>`).join('')).join('')}</div>`;
/** Sıra sende: [soru, cevap, neden] */
export const dene = (...q) => `<div class="dn">${q.map(([s, c, n]) => `<div><p class="q">${m(s)}</p><div class="yer"></div><div class="c"><span>Cevap</span><p><b>${m(c)}</b>. ${m(n)}</p></div></div>`).join('')}</div>`;
export const bolumler = [];
export function bolum(b) {
  b.no = bolumler.length + 1; b.s = []; bolumler.push(b);
  const p = (ad, ...ic) => b.s.push({ ad, ic: ic.join('') });
  /** Çıkmış soru: {y, s, sk?, coz[], c, t, g?} */
  p.soru = (q) => b.s.push({ ad: null, soru: true, ic: `<div><span class="yil">${q.y}</span></div><p class="sor">${m(q.s)}</p>${q.g ?? ''}${q.sk ? `<div class="sk">${q.sk.map((x, i) => `<div><i>${'ABCDE'[i]}</i><span>${m(x)}</span></div>`).join('')}</div>` : ''}<div class="coz"><h3>Çözelim</h3>${mad(...q.coz)}<p class="cev">Cevap ${q.c}</p></div>${akl(q.t, 'Buradan öğren')}` });
  p.dene = (...q) => p('Sıra sende', not('Önce kalemle yaz, sonra cevaba bak.'), dene(...q));
  p.hizli = (...r) => p('Diğer çıkmış sorular', not('Soruyu oku, kalın cevabı elinle kapat, kendin söyle.'), `<div class="hiz">${r.map(([y, s, k, c]) => `<div><span class="y">${y}</span><div><p class="n">${m(s)}</p><p class="k">${m(k)} <span style="color:#9aa1b0;font-weight:400">(${c})</span></p></div></div>`).join('')}</div>`);
  p.kapan = (g, ...r) => p('Bölümü kapat', g ?? '', not('Sağ tarafı kapat. Hepsini bildiysen bu bölüm tamam.'), `<div class="kp">${r.map(([a, c]) => `<div><span>${m(a)}</span><b>${m(c)}</b></div>`).join('')}</div>`);
  return p;
}
