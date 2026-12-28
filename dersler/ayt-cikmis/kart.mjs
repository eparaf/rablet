// Yıl dosyasını (y2018.mjs …) kitabın bölümüne çevirir.
import { bolum, kural, somut, taktik, tuzak, ornek, fikir, m, ciz, C } from '../ayt-matematik/lib.mjs';
const RENK = ['#1f5fd0', '#7a3cc8', '#c7387d', '#d9680a', '#128a4c', '#0b8f9c', '#c9343b', '#5b6b1e', '#4b3fc4'];
/** İki bakış yan yana: çoğu öğrencinin ilk gördüğü ile derece gözünün ilk gördüğü, altında farkın nedeni. */
export const goz = (q) => (q.normal ? [`<section class="kt" style="--r:#7a3cc8;background:#fff"><h4>İlk 5 saniye: kim ne görür?</h4><div class="iki" style="grid-template-columns:1fr 1.15fr"><div style="background:#f1f3f7;border-radius:12px 5px 11px 6px;padding:7px 11px"><span style="font:18px 'Caveat Brush';color:#7d8596">Çoğu öğrenci</span><div>${m(q.normal)}</div></div><div style="background:#fff3c9;border-radius:12px 5px 11px 6px;padding:7px 11px"><span style="font:18px 'Caveat Brush';color:#b35a00">Derece gözü</span><div>${m(q.gor)}</div></div></div>${q.fark ? `<p style="margin-top:7px"><b>Farkı kapat:</b> ${m(q.fark)}</p>` : ''}</section>`] : [somut('İlk bakışta gör', q.gor)]);
const Z = ['', 'kolay', 'orta', 'zor'];
export function yil({ yil: y, giris, analiz, altin, sorular }) {
  const say = {}; for (const q of sorular) say[q.konu] = (say[q.konu] ?? 0) + 1;
  const no = {}; for (const q of sorular) (no[q.konu] ??= []).push(q.no);
  const p = bolum({ ad: `${y} AYT`, ust: 'Soru soru çözüm ve analiz', etiket: `’${y % 100}`, renk: RENK[y - 2018], toplam: sorular.length, baslik: `${sorular.length} sorunun konu dağılımı`, giris, analiz, altin,
    tipler: Object.entries(say).sort((a, b) => b[1] - a[1]).map(([k, n]) => [k, n, 'S' + no[k].join(', ')]),
    resim: ciz(170, 150, (s) => { s.rect(24, 10, 104, 130, { f: '#fff', fs: 'solid', w: 2.4 }); s.t(76, 48, String(y), { b: 1, s: 34, c: RENK[y - 2018] }); [70, 90, 110].forEach((v, i) => { s.circ(42, v, 6, { f: i === 1 ? C.kir : undefined, fs: 'solid', w: 1.6 }); s.line(56, v, 114, v, { c: '#b9c0cf' }); }); s.poly([[118, 128], [148, 80], [160, 88], [130, 136], [116, 142]], { f: C.sari, fs: 'solid', w: 2 }); }) });
  for (const q of sorular) p({ kod: `S${q.no}`, ad: q.baslik, kz: q.konu, radar: [Z[q.zorluk], q.sure], ic: [
    `<div class="cs">${fikir(q.ozet, q.sv)}</div>`,
    ...goz(q),
    `<section class="kt ornek" style="--r:#3b4254"><h4>Çözüm</h4><div class="ic${q.svc ? ' yan' : ''}"><div><ol>${q.coz.map((a) => `<li>${m(a)}</li>`).join('')}</ol><p style="margin-top:6px"><span class="sik">${q.cevap}</span>${m(q.deger)}</p></div>${q.svc ?? ''}</div></section>`,
    tuzak('Nerede takılırsın', `<ul>${q.takil.map((a) => `<li>${a}</li>`).join('')}</ul>`),
    taktik('Trik', q.trik)] });
}
