// Kullanım: node build.mjs <çıktı.pdf> [yalnız bölüm no,no]   KAYNAK=<klasör> başka kitabı dizer (ayt-cikmis).   DERS_CHROME ile tarayıcı seçilebilir.
import fs from 'fs'; import path from 'path'; import os from 'os'; import { createRequire } from 'module'; import { fileURLToPath, pathToFileURL } from 'url';
import { MOD, bolumler, cevaplar, siraHtml, m } from './lib.mjs';
const kok = path.dirname(fileURLToPath(import.meta.url)), here = process.env.KAYNAK ? path.resolve(process.env.KAYNAK) : kok, req = createRequire(MOD);
const out = process.argv[2] ?? 'cikti.pdf', only = process.argv[3]?.split(',').map(Number);
for (const f of fs.readdirSync(here).filter((f) => /^b\d\d.*\.mjs$/.test(f)).sort()) await import(pathToFileURL(path.join(here, f)));
const eski = fs.existsSync(path.join(here, 'cozumler.mjs')) ? (await import(pathToFileURL(path.join(here, 'cozumler.mjs')))).default : {}; for (const b of bolumler) b.coz ??= eski[b.ad];
const on = fs.existsSync(path.join(here, 'on.mjs')) ? await import(pathToFileURL(path.join(here, 'on.mjs'))) : null, KITAP = on?.kitap ?? 'AYT Matematik';
const font = (n, f, u) => ['latin', 'latin-ext'].map((s) => `@font-face{font-family:'${n}';src:url(data:font/woff2;base64,${fs.readFileSync(`${MOD}node_modules/@fontsource/${f}/files/${f}-${s}-400-normal.woff2`).toString('base64')});${s === 'latin' ? 'unicode-range:U+0000-00FF,U+0131,U+2000-206F,U+2190-2193,U+2212,U+2215' : 'unicode-range:U+0100-0130,U+0132-02AF,U+1E00-1EFF'}}`).join('');
const sayfa = (ic, b, alt = '', id = '') => `<div class="s ${alt}" id="${id}" style="--b:${b.renk}">${ic}<footer><span>${KITAP} · ${b.ad}</span><span class="pn"></span></footer></div>`;
const tab = (b) => `<div class="tab" style="top:${12 + ((b.no - 1) % 12) * 22.5}mm">${b.etiket ?? b.no}</div>`;
const html = [], icerik = [], mavi = (ad) => ({ renk: '#1f5fd0', ad });
if (on && !only) for (const s of on.bas()) html.push(sayfa(s, mavi('Giriş')));
const tocAt = html.length;
for (const b of bolumler) {
  const ks = b.sayfalar.map((s, i) => [s.kod, s.ad, `s${b.no}-${i}`]), max = Math.max(1, ...b.tipler.map((t) => t[1]));
  icerik.push([b, `b${b.no}`, ks]);
  if (only && !only.includes(b.no)) { for (const s of b.sayfalar) s.ic.flat().forEach((x) => typeof x !== 'string' && siraHtml(x, b)); continue; }
  const bas = (t) => `<h4 style="font:400 24px 'Caveat Brush';margin:6px 0 0;color:${b.renk}">${t}</h4>`;
  const baslik = `${tab(b)}<div style="display:flex;gap:16px;align-items:center"><div style="flex:1"><div class="no">${b.ust ?? `Bölüm ${b.no}`}</div><h1>${b.ad}</h1><p style="font-size:20px;margin-top:8px">${m(b.giris)}</p></div>${b.resim}</div>`;
  const altin = `${bas('Önce bunları cebine koy')}<div class="altin">${b.altin.map((a) => `<div><span>${m(a)}</span></div>`).join('')}</div>`, yol = `${bas(ks.length > 16 ? 'Sorular ve sayfaları' : 'Yol haritası')}<div class="yh${ks.length > 16 ? " yhd" : ""}">${ks.map(([k, a, p]) => `<div><span>${k.split(' ')[0]}</span>${a}<i data-ref="${p}"></i></div>`).join('')}</div>`;
  const kutu = (ad, ic) => `<section class="kt" style="--r:${b.renk};background:#fff"><h4 style="font-size:23px">${ad}</h4>${ic}</section>`, bas1 = b.baslik ?? `9 yılın analizi: ${b.toplam} soru`;
  // Yıl kitapları 40 sorudur: kapak iki sayfaya bölünür, konu dağılımı iki sütunlu listedir.
  if (ks.length > 16) {
    html.push(sayfa(`${baslik}${kutu('Yılın analizi', `<p style="font-size:18.4px">${m(b.analiz)}</p>`)}${altin}`, b, 'kapakb', `b${b.no}`));
    html.push(sayfa(`${tab(b)}${kutu(bas1, `<div class="kd">${b.tipler.map(([a, n, y]) => `<div><b>${n}</b><span>${m(a)}</span><i>${y}</i></div>`).join('')}</div>`)}${yol}`, b, 'kapakb'));
  } else html.push(sayfa(`${baslik}
  ${kutu(bas1, `<div class="barlar">${b.tipler.map(([a, n, y]) => `<div>${m(a)}</div><div class="bar" style="width:${Math.max(3, (100 * n) / max)}%"></div><div><b>${n}</b> <i class="not">${y}</i></div>`).join('')}</div><p style="margin-top:7px">${m(b.analiz)}</p>`)}
  ${altin}
  ${yol}`, b, 'kapakb', `b${b.no}`));
  b.sayfalar.forEach((s, i) => html.push(sayfa(`${tab(b)}<header><span class="kod">${s.kod}</span><div><h2>${s.ad}</h2><div class="kz">${m(s.kz)}</div></div>${s.radar ? `<div class="radar"><b>${s.radar[0]}</b>${s.radar[1]}</div>` : ''}</header>${s.ic.flat().map((x) => (typeof x === 'string' ? x : siraHtml(x, b))).join('')}`, b, 'kon', `s${b.no}-${i}`)));
}
if (on && !only) { for (const s of on.son(cevaplar)) html.push(sayfa(s, mavi('Cep kartları'), 'akar')); html.splice(tocAt, 0, sayfa(on.icindekiler(icerik), mavi('İçindekiler'))); }
const css = fs.readFileSync(`${MOD}node_modules/katex/dist/katex.min.css`, 'utf8').replace(/url\(fonts\/([\w-]+\.woff2)\)/g, (_, f) => `url(data:font/woff2;base64,${fs.readFileSync(`${MOD}node_modules/katex/dist/fonts/${f}`).toString('base64')})`).replace(/,url\(fonts\/[^)]+\) format\("(woff|truetype)"\)/g, '');
const doc = `<!DOCTYPE html><html lang="tr"><meta charset="utf-8"><title>${KITAP}</title><style>${css}${font('Patrick Hand', 'patrick-hand')}${font('Caveat Brush', 'caveat-brush')}${fs.readFileSync(path.join(kok, 'stil.css'), 'utf8')}</style><body>${html.join('')}</body></html>`;
const { chromium } = req('playwright-core');
const pw = os.homedir() + '/.cache/ms-playwright/', dir = fs.readdirSync(pw).filter((d) => /^chromium-\d+$/.test(d)).sort().pop();
const br = await chromium.launch({ executablePath: process.env.DERS_CHROME ?? `${pw}${dir}/chrome-linux64/chrome` });
const pg = await br.newPage({ viewport: { width: 794, height: 1123 } }); await pg.setContent(doc); 
// Eklerin başındaki tire satır sonunda kopmasın ("-ları" bölünmez). Yalnız isteyen kitapta çalışır.
if (on?.ekleriBagla) await pg.evaluate(() => { const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); for (let n; (n = w.nextNode());) if (!n.parentElement.closest('svg,style')) n.data = n.data.replace(/(^|[\s("“/])-(?=\p{L})/gu, '$1-\u2060'); });
await pg.evaluate(() => document.fonts.ready);
// Kutuları sayfalara akıt: konu, yeterli yer varsa öncekinin altından başlar.
await pg.evaluate(() => {
  const ust = (s) => s.querySelector('footer').getBoundingClientRect().top - 6, G = 13;
  const say = new Map(); for (const s of document.querySelectorAll('.kon')) { const b = s.id.split('-')[0]; say.set(b, [...(say.get(b) ?? []), s]); }
  for (const sl of say.values()) {
    const ilk = sl[0], T = ust(ilk) - ilk.querySelector('header').getBoundingClientRect().top, tab = ilk.querySelector('.tab'), ft = ilk.querySelector('footer'), stil = ilk.style.cssText;
    const bl = sl.flatMap((s) => { const e = [...s.querySelectorAll(':scope>*:not(footer):not(.tab)')]; e[0].id = s.id; return e; }).map((e) => ({ e, h: e.getBoundingClientRect().height, bas: e.tagName === 'HEADER' }));
    const pages = []; let cur = [], y = 0, ad = '';
    const kapat = () => { if (cur.length) pages.push([cur, T - y + G]); cur = []; y = 0; };
    bl.forEach((x, i) => { const ek = x.bas && cur.length ? 16 : 0; let gerek = x.h + ek; if (x.bas) gerek += [1, 2].reduce((a, k) => a + (bl[i + k]?.h ?? 0) + G, 0); if (cur.length && y + gerek > T) kapat(); if (x.bas && cur.length) { x.e.style.marginTop = '16px'; y += 16; } if (!cur.length && !x.bas) { cur.dv = ad; y += 26; } if (x.bas) ad = x.e.querySelector('h2').textContent; cur.push(x); y += x.h + G; }); kapat();
    let son = ilk.previousElementSibling; sl.forEach((s) => s.remove());
    for (const [c, bos0] of pages) {
      const s = document.createElement('div'); s.className = 's kon'; s.style.cssText = stil; s.append(tab.cloneNode(true));
      if (!c[0].bas) { const d = document.createElement('div'); d.className = 'dv'; d.textContent = c.dv + ', devamı'; s.append(d); }
      s.append(...c.map((x) => x.e), ft.cloneNode(true)); son.after(s); son = s;
      let bos = bos0; const kr = [...s.querySelectorAll('.sira')]; if (kr.length) { const e = Math.max(0, Math.min(90, bos / kr.length)); for (const k of kr) k.querySelectorAll('.kare').forEach((q) => (q.style.height = 150 + e + 'px')); bos -= e * kr.length; }
      s.style.gap = G + Math.max(0, Math.min(26, bos / c.length)) + 'px';
    }
  }
  // Uzun listeler (cevaplar) sayfalara akar.
  for (let s of document.querySelectorAll('.akar')) for (;;) { const c = s.querySelector('.cv'); if (!c) break; const T = ust(s); let y = null; const kids = [...c.children]; c.style.height = T - c.getBoundingClientRect().top + 'px'; const R = s.getBoundingClientRect().right - 20; const tas = kids.filter((x) => x.getBoundingClientRect().left > R); if (!tas.length) break; y = s.cloneNode(true); const c2 = y.querySelector('.cv'); c2.replaceChildren(...tas); c2.style.height = ''; s.after(y); s = y; }
  const all = [...document.querySelectorAll('.s')]; all.forEach((s, i) => { s.dataset.no = i + 1; s.querySelectorAll('[id]').forEach((e) => (e.dataset.no = i + 1)); s.querySelector('.pn').textContent = i + 1; });
  for (const r of document.querySelectorAll('[data-ref]')) { const e = document.getElementById(r.dataset.ref); if (e) r.textContent = e.dataset.no; }
});
const rap = await pg.evaluate(() => [...document.querySelectorAll('.s')].map((s) => {
  const ft = s.querySelector('footer').getBoundingClientRect().top, k = [...s.querySelectorAll('.sq .kare')].map((x) => Math.round(x.getBoundingClientRect().height)); let bot = 0; const yan = [];
  for (const e of s.querySelectorAll(':scope>*:not(footer):not(.tab)')) bot = Math.max(bot, e.getBoundingClientRect().bottom);
  for (const e of s.querySelectorAll('.katex-html,table')) if (!e.closest('svg')) { const p = (e.closest('td,.ic>div,.sq>div,.fikir>div,.iki>div') ?? s).getBoundingClientRect(), r = document.createRange(); r.selectNodeContents(e); const q = r.getBoundingClientRect(); if (q.right > p.right + 3 || q.left < p.left - 3) yan.push(e.textContent.slice(0, 40)); }
  for (const g of s.querySelectorAll('svg.ciz')) { const G = g.getBoundingClientRect(); for (const e of g.querySelectorAll('text,.katex-html')) { const q = e.getBoundingClientRect(); if (q.right > G.right + 7 || q.left < G.left - 7 || q.top < G.top - 7 || q.bottom > G.bottom + 7) yan.push('ÇİZİM: ' + e.textContent.slice(0, 30)); } }
  return { no: +s.dataset.no, ad: s.querySelector('h2,h1,.dv b')?.textContent, bos: Math.round(ft - bot), k, yan };
}));
for (const r of rap) if (r.bos < 0 || r.bos > 330 || r.yan.length || r.k.some((x) => x < 90)) console.log('SORUN', JSON.stringify(r));
// İçerik ağacına yalnız bölüm ve konu adları girsin; iki satıra bölünen başlıkta boşluk kaybolmasın.
await pg.evaluate(() => {
  document.querySelectorAll('h4').forEach((e) => e.setAttribute('role', 'presentation'));
  for (const h of document.querySelectorAll('h1,h2')) if (h.offsetHeight > 1.7 * parseFloat(getComputedStyle(h).fontSize)) for (const n of [...h.childNodes]) if (n.nodeType === 3 && n.data.trim().includes(' ')) { const p = n.data.split(' '); n.replaceWith(...p.flatMap((w, i) => (i < p.length - 1 ? [w + '\u00a0', document.createElement('wbr')] : [w]))); }
});
await pg.pdf({ path: out, preferCSSPageSize: true, printBackground: true, outline: true, tagged: true });
await br.close(); console.log(rap.length, 'sayfa', (fs.statSync(out).size / 1e6).toFixed(1), 'MB', 'en dar yazı alanı', Math.min(...rap.flatMap((r) => r.k)));
