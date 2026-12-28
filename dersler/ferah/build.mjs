// Kullanım: node build.mjs <kimya|biyoloji> <çıktı.pdf> [bölüm no,no]
import fs from 'fs'; import path from 'path'; import os from 'os'; import { createRequire } from 'module'; import { pathToFileURL } from 'url';
import { kok, bolumler, m, img, kaynak, kullanilan } from './kit.mjs';
import { MOD } from '../ayt-matematik/lib.mjs';
const [, , ad, out, sec] = process.argv, only = sec?.split(',').map(Number), req = createRequire(MOD), dir = path.join(kok, ad);
for (const f of fs.readdirSync(dir).filter((f) => /^b\d\d.*\.mjs$/.test(f)).sort()) await import(pathToFileURL(path.join(dir, f)));
const on = await import(pathToFileURL(path.join(dir, 'on.mjs'))), KITAP = on.kitap;
const S = (ic, r, alt, k = '', id = '') => `<div class="s ${k}" id="${id}" style="--b:${r}">${ic}<footer><span>${KITAP}${alt ? ` · ${alt}` : ''}</span><span class="pn"></span></footer></div>`;
const html = []; if (!only) for (const s of on.bas(bolumler)) html.push(S(s.ic, s.r ?? on.renk, s.ad, s.k));
for (const b of bolumler) {
  if (only && !only.includes(b.no)) continue;
  const yol = b.s.map((s, i) => [s, i]).filter(([s]) => s.ad && !['Sıra sende', 'Diğer çıkmış sorular', 'Bölümü kapat'].includes(s.ad)); yol.push([{ ad: 'Çıkmış sorular' }, b.s.findIndex((s) => s.soru)]);
  html.push(S(`${img(b.resim, `object-position:${b.at ?? '50% 50%'};height:${132 - Math.max(0, Math.ceil(yol.length / 2) - 6) * 9.8}mm`).replace('<img', '<img class="res"')}<div class="ic"><div class="no">Bölüm ${b.no}</div><h1>${b.ad}</h1><p class="lead">${m(b.giris)}</p><p style="margin-top:18px"><span class="et">${b.sinav}</span><span class="et" style="background:#fff;color:var(--b);box-shadow:inset 0 0 0 2px var(--b)">${b.kolay}</span></p><div class="yol">${yol.map(([s, i]) => `<div><span>${s.ad}</span><i data-ref="s${b.no}-${i}"></i></div>`).join('')}</div></div>`, b.renk, b.ad, 'kapak', `b${b.no}`));
  let c = 0; const n = b.s.filter((s) => s.soru).length;
  b.s.forEach((s, i) => html.push(S(`<div><p class="ust">${b.no}. ${b.ad}</p><h2>${s.soru ? `Çıkmış soru ${++c} / ${n}` : s.ad}</h2></div>${s.ic}`, b.renk, b.ad, s.soru ? 'soru' : '', `s${b.no}-${i}`)));
}
if (!only) for (const s of on.son(bolumler, kaynak, kullanilan)) html.push(S(s.ic, s.r ?? on.renk, s.ad, s.k));
const F = (n, f, w) => ['latin', 'latin-ext'].map((s) => `@font-face{font-family:'${n}';font-weight:${w};src:url(data:font/woff2;base64,${fs.readFileSync(`${MOD}node_modules/@fontsource/${f}/files/${f}-${s}-${w}-normal.woff2`).toString('base64')});${s === 'latin' ? 'unicode-range:U+0000-00FF,U+0131,U+2000-206F,U+2190-2193,U+2212,U+2215' : 'unicode-range:U+0100-0130,U+0132-02AF,U+1E00-1EFF'}}`).join('');
const css = fs.readFileSync(`${MOD}node_modules/katex/dist/katex.min.css`, 'utf8').replace(/@font-face\{[^}]*\}/g, '');
const doc = `<!DOCTYPE html><html lang="tr"><meta charset="utf-8"><title>${KITAP}</title><style>${css}${F('Nunito', 'nunito', 400)}${F('Nunito', 'nunito', 700)}${F('Nunito', 'nunito', 800)}${F('Caveat Brush', 'caveat-brush', 400)}${fs.readFileSync(path.join(kok, 'stil.css'), 'utf8')}</style><body>${html.join('')}</body></html>`;
const { chromium } = req('playwright-core'), pw = os.homedir() + '/.cache/ms-playwright/', d = fs.readdirSync(pw).filter((x) => /^chromium-\d+$/.test(x)).sort().pop();
const br = await chromium.launch({ executablePath: process.env.DERS_CHROME ?? `${pw}${d}/chrome-linux64/chrome` }), pg = await br.newPage({ viewport: { width: 794, height: 1123 } });
await pg.setContent(doc, { waitUntil: 'load' }); await pg.evaluate(async () => { await document.fonts.ready; await Promise.all([...document.images].map((i) => i.decode().catch(() => {}))); });
const rap = await pg.evaluate(() => { const all = [...document.querySelectorAll('.s')]; all.forEach((s, i) => { s.dataset.no = i + 1; s.querySelector('.pn').textContent = i + 1; });
  for (const r of document.querySelectorAll('[data-ref]')) { const e = document.getElementById(r.dataset.ref); if (e) r.textContent = e.dataset.no; }
  return all.map((s) => { const alt = () => s.querySelector('footer').getBoundingClientRect().top - 12 - Math.max(...[...s.querySelectorAll(':scope>*:not(footer)')].map((e) => e.getBoundingClientRect().bottom)); if (!s.classList.contains('kapak') && alt() < 0) s.classList.add('sik'); const T = s.querySelector('footer').getBoundingClientRect().top - 12, R = s.getBoundingClientRect(), k = [...s.querySelectorAll(':scope>*:not(footer)')]; let b = 0; for (const e of k) b = Math.max(b, e.getBoundingClientRect().bottom); let bos = T - b; const yan = [], res = s.querySelector('.res');
    if (res && bos < 8) { res.style.height = res.getBoundingClientRect().height + bos - 8 + 'px'; bos = 8; }
    // Kalan boşluğun bir bölümünü aralara dağıt: sayfa nefes alır, içerik üstte sıkışmaz.
    if (!s.classList.contains('kapak') && k.length > 1 && bos > 0) { const e = Math.min(26, bos / (k.length + 1)); s.style.gap = 30 + e + 'px'; bos -= e * (k.length - 1); }
    for (const e of s.querySelectorAll('p,h1,h2,h3,span,div,svg text')) { const q = e.getBoundingClientRect(); if (q.width && (q.right > R.right - 30 || q.left < R.left + (e.closest('.kapak') ? -1 : 40)) && !e.matches('.kapak>.ic') && !e.closest('footer') && e.textContent.trim()) { yan.push(e.textContent.slice(0, 30)); } }
    const kirik = [...s.querySelectorAll('img')].filter((i) => !i.naturalWidth).length, ham = /\*\*|\{[A-Z]|\\/.test(s.textContent) ? s.textContent.match(/.{0,15}(\*\*|\{[A-Z]|\\).{0,15}/)[0] : '';
    return { no: +s.dataset.no, ad: s.querySelector('h2,h1')?.textContent, bos: Math.round(bos), yan: [...new Set(yan)].slice(0, 3), kirik, ham }; }); });
for (const r of rap) if (r.bos < 0 || r.yan.length || r.kirik || r.ham) console.log('SORUN', JSON.stringify(r));
const seyrek = rap.filter((r) => r.bos > 420).map((r) => `${r.no}:${r.bos}`); if (seyrek.length) console.log('SEYREK', seyrek.join(' '));
await pg.pdf({ path: out, preferCSSPageSize: true, printBackground: true, outline: true, tagged: true }); await br.close();
console.log(rap.length, 'sayfa', (fs.statSync(out).size / 1e6).toFixed(1), 'MB');
