// Çıkmış soru kartı: üstte künye + özet + iki bakış, altta çözüm | takılma + trik.
import { m, iki, tuzak, taktik } from '../ayt-matematik/lib.mjs';
import { goz } from '../ayt-cikmis/kart.mjs';
export const RENK = { sayi: '#1f5fd0', asal: '#7a3cc8', bol: '#d9680a', ebob: '#128a4c', us: '#c7387d', esit: '#c9343b', kume: '#0b8f9c', mantik: '#4b3fc4' };
const Z = ['', 'kolay', 'orta', 'zor'];
/** q: {y:'2021 S4', ad, z, sure, ozet, sv, normal, gor, fark, coz[], svc, c, d, takil[], trik} */
export const soru = (q) => [
  `<div class="cs" style="display:flex;flex-direction:column;gap:10px"><div><div style="display:flex;align-items:center;gap:10px;border-top:2.5px dashed var(--b);padding-top:9px;margin-bottom:5px"><span style="background:var(--b);color:#fff;font:19px/27px 'Caveat Brush';border-radius:11px 5px 12px 6px;padding:0 11px;white-space:nowrap">${q.y}</span><span style="font:24px/1.05 'Caveat Brush';color:#1d2029;flex:1">${m(q.ad)}</span><span class="meta" style="margin:0;flex-wrap:nowrap"><span>${Z[q.z]}</span><span>${q.sure}</span></span></div><div class="fikir${q.sv ? ' yan' : ''}" style="font-size:17.8px"><div>${m(q.ozet)}</div>${q.sv ?? ''}</div></div>${goz(q).join('')}</div>`,
  iki(`<section class="kt ornek" style="--r:#3b4254;flex:1"><h4>Çözüm</h4><div class="ic">${q.svc ? `<div style="display:flex;justify-content:center;margin-bottom:4px">${q.svc}</div>` : ''}<ol>${q.coz.map((a) => `<li>${m(a)}</li>`).join('')}</ol><p style="margin-top:6px"><span class="sik">${q.c}</span>${m(q.d)}</p></div></section>`,
    [tuzak('Nerede takılırsın', `<ul>${q.takil.map((a) => `<li>${a}</li>`).join('')}</ul>`), taktik('Trik', q.trik)]),
];
