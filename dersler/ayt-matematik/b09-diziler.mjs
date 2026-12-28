import { R, C, ciz, bolum, kural, somut, taktik, tuzak, ornek, fikir, iki, tablo, sira, goz } from './lib.mjs';
const p = bolum({ ad: 'Diziler', renk: '#5b6b1e', toplam: 11,
  resim: ciz(220, 130, (s) => { [18, 34, 50, 66, 82, 98].forEach((h, i) => s.rect(10 + i * 34, 122 - h, 28, h, { f: ['#eef3d8', '#dbe8b4'][i % 2], fs: 'solid', w: 2 })); s.kisi(196, 24, 0.9, { f: '#ffd1d1' }); }),
  giris: R`Dizi, sıra numarası verilmiş sayılardır: 1. koltuk, 2. koltuk, 3. koltuk… Aritmetik dizi **merdiven** (hep aynı basamak), geometrik dizi **çığ** (hep aynı kat) gibidir.`,
  tipler: [['Aritmetik', 5, '2018-21-22-24-25'], ['İndirgeme (önceki terimden sonraki)', 3, '2019-20-23'], ['İkisi bir arada', 2, '2023-26'], ['Geometrik', 1, '2020']],
  analiz: R`Her yıl en az 1 soru. Aritmetik ağırlıklı; ama "ikisi bir arada" ve indirgeme de geliyor. ==Formül yazmadan önce ortadaki terime bak.==`,
  altin: [R`Aritmetikte fark, geometrikte **oran** sabittir.`, R`İndisler toplamı eşitse: aritmetikte **toplamlar**, geometrikte **çarpımlar** eşit.`, R`$a_n=S_n-S_{n-1}$ (ve $a_1=S_1$).`] });

p({ kod: '12.2.1.1-2', ad: 'Dizi kavramı ve indirgeme', kz: 'Genel terimi veya indirgeme bağıntısı verilen dizinin terimlerini bulur.', radar: ['3 soru', '2019-20-23'], ic: [
  fikir(R`İndirgeme bağıntısı bir **domino** kuralıdır: "her taş bir sonrakini şöyle devirir." İlk taşı ve kuralı bilirsen hepsini bilirsin.`, ciz(230, 66, (s) => { for (let i = 0; i < 6; i++) { const x = 16 + i * 36, k = Math.max(0, 3 - i) * 7; s.poly([[x, 58], [x + 10, 58], [x + 10 + k, 12 + k / 2], [x + k, 12 + k / 2]], { f: i < 3 ? '#dbe8b4' : '#fff', fs: 'solid', w: 1.8 }); } })),
  iki(kural(R`Dizi, tanım kümesi $1,2,3,\ldots$ olan fonksiyondur.<br>$a_n=\f12$ gibi bir terim aranıyorsa çıkan $n$ **pozitif tam sayı** olmalı.`), taktik('Uzak terim istenirse', R`$a_{50}$, $a_{2026}$ isteniyorsa formül aramadan **ilk 4-5 terimi yaz**. Ya döner (periyot) ya toplanır (teleskop).`)),
  iki(ornek(R`$a_1=2,\;a_{n+1}=a_n+n$ ise $a_5$?`, [R`Her adımda $n$ ekle: $+1,+2,+3,+4$`, R`$2+10$`, R`$\kir{12}$`]),
    ornek(R`$a_n=n^2-6n+10$ dizisinin en küçük terimi?`, [R`Parabol, tepe $n=3$`, R`$9-18+10$`, R`$\kir1$ (3. terim)`])),
  goz(R`$a_1=5,\;\;a_{n+1}=\f{n+1}n\,a_n$ ise $a_{20}$?`, R`$a_2,a_3,a_4$'ü kesirlerle hesaplar, 20'ye kadar gitmeye çalışır.`, R`Çarpanları yan yana dizer: $\f21\cdot\f32\cdots\f{20}{19}$. Hepsi **götürür**, 20 kalır; $5\cdot20=100$.`, R`Terimleri **hesaplayıp** yazınca desen kaybolur. Çarpımı açık bırak, sadeleşmeyi gör.`),
  tuzak(R`<ul><li>$a_{n+1}=\cdots$ bağıntısında $a_5$ için $n=4$ konur.</li><li>Dizide $n=2{,}5$ yok; tepe ondalıklıysa iki komşu tam sayıyı dene.</li></ul>`),
  sira([R`$a_1=1,\;a_{n+1}=2a_n+1$ ise $a_5$?`, R`$31$`, R`Terimler $2^n-1$; bir sonrakini tahmin edip denetle.`, R`$1\to3\to7$|$7\to15\to31$|$a_5=31$`], [R`$a_1=2,\;a_{n+1}=1-\f1{a_n}$ ise $a_{2026}$?`, R`$2$`, R`Uzak indis, periyot işaretidir. 2026'yı periyoda böl.`, R`$2,\;\f12,\;-1,\;2,\ldots$: periyot 3|$2026=3\cdot675+1$|$a_{2026}=a_1=2$`]) ] });

p({ kod: '12.2.1.3 a', ad: 'Aritmetik dizi', kz: 'Aritmetik dizilerin özelliklerini kullanarak işlemler yapar.', radar: ['5 soru', '2018-21-22-24-25'], ic: [
  fikir(R`Merdiven: 3. basamaktan 8. basamağa ==5 adım== vardır. Yükseklik farkını 5'e böl, bir basamağın boyunu bul. Formül bundan ibaret.`, ciz(220, 100, (s) => { for (let i = 0; i < 6; i++) { s.line(12 + i * 32, 90 - i * 14, 44 + i * 32, 90 - i * 14, { w: 2.4 }); if (i < 5) s.line(44 + i * 32, 90 - i * 14, 44 + i * 32, 76 - i * 14, { w: 2.4, c: C.kir }); } s.f(28, 78, 'a_3', { s: 15 }).f(188, 8, 'a_8', { s: 15 }); })),
  kural(R`$$a_n=a_1+(n-1)d\qquad a_n-a_m=(n-m)d\qquad S_n=\f n2(a_1+a_n)$$ $$m+n=p+q\;\Rightarrow\;a_m+a_n=a_p+a_q$$`),
  iki(ornek(R`$a_3=7,\;a_8=22$ ise $a_{20}$?`, [R`5 adımda 15: $d=3$`, R`8'den 20'ye 12 adım: $+36$`, R`$\kir{58}$; $a_1$'e gerek yok`]),
    ornek(R`$a_1=2,\;d=3$ ise ilk 10 terim toplamı?`, [R`$a_{10}=2+27=29$`, R`$\f{10}2(2+29)$`, R`$\kir{155}$`])),
  goz(R`Aritmetik dizide $a_2+a_5+a_8+a_{11}=48$ ise ilk 12 terim toplamı?`, R`Hepsini $a_1$ ve $d$ ile yazar: $4a_1+22d=48$. İki bilinmeyen, tek denklem; takılır.`, R`İndisleri **eşler**: $2+11=5+8=13=1+12$. $a_1+a_{12}=24$; toplam $6\cdot24=144$.`, R`Tek denklem yetmiyorsa bilinmeyenleri değil **toplamı** arıyorsun demektir. İndis toplamlarına bak.`),
  tuzak(R`<ul><li>$S_n$ verilmişse $a_n$ değil, **toplam** verilmiştir.</li><li>5. ile 12. terim arası 7 adım, ama 8 terim.</li></ul>`),
  sira([R`Aritmetik dizide $a_4+a_{10}=30$ ise $a_7$?`, R`$15$`, R`Ortadaki terim, iki yanındakilerin **ortalamasıdır**.`, R`$4+10=7+7$|$2a_7=30$|$a_7=15$`], [R`İlk $n$ terim toplamı $S_n=n^2+3n$ ise $a_5$?`, R`$12$`, R`$S_5=40$'ı işaretleyen, toplamı terim sanmıştır.`, R`$S_5=25+15=40$|$S_4=16+12=28$|$a_5=40-28=12$`]) ] });

p({ kod: '12.2.1.3 b', ad: 'Geometrik dizi', kz: 'Geometrik dizilerin özelliklerini kullanarak işlemler yapar.', radar: ['1 + 2 soru', '2020; 2023-26 karışık'], ic: [
  fikir(R`Aritmetikteki her **toplama**, burada **çarpma** olur: fark yerine oran, adım sayısı kadar çarpan. ==$+$ yerine $\times$, $\times$ yerine üs.==`, ciz(230, 80, (s) => { [5, 10, 20, 40, 70].forEach((h, i) => s.rect(14 + i * 42, 74 - h, 28, h, { f: '#dbe8b4', fs: 'solid', w: 1.8 })); })),
  iki(kural(R`$$a_n=a_1r^{n-1}\qquad\f{a_n}{a_m}=r^{\,n-m}$$ $$S_n=a_1\f{r^n-1}{r-1}\;(r\ne1)$$`), taktik('Ortadaki terim', R`Art arda $x,y,z$: $\;y^2=xz$.<br>İndis toplamı eşitse çarpımlar eşit: $a_3a_7=a_5^2$.`)),
  iki(ornek(R`$a_2=6,\;a_5=48$ ise $a_1$?`, [R`3 adımda 8 kat: $r^3=8$`, R`$r=2$`, R`$a_1=6:2=\kir3$`]),
    ornek(R`$a_1=3,\;r=2$ ise ilk 5 terim toplamı?`, [R`$3\cdot\f{2^5-1}{2-1}$`, R`$3\cdot31$`, R`$\kir{93}$`])),
  goz(R`Geometrik dizide $\f{S_6}{S_3}=9$ ise $r$?`, R`İki toplam formülünü yazıp içinden çıkmaya çalışır.`, R`$S_6$'yı ikiye böler: ilk üçlü ve onun $r^3$ katı. $S_6=S_3(1+r^3)$, $r^3=8$, $r=2$.`, R`Formül uzun görünüyorsa terimleri **grupla**; geometrik dizide her blok, öncekinin sabit katıdır.`),
  tuzak(R`<ul><li>$r^2=9$ ise $r=\pm3$; "pozitif terimli" denmedikçe ikisi de aday.</li><li>$r^3=8$'de tek gerçek değer var.</li></ul>`),
  sira([R`Pozitif terimli geometrik dizide $a_3\cdot a_7=36$ ise $a_5$?`, R`$6$`, R`"Pozitif terimli" kelimesi $-6$'yı eler.`, R`$3+7=5+5$|$a_5^2=36$|$a_5=6$`], [R`Pozitif terimli geometrik dizide $a_1+a_2=4,\;a_3+a_4=36$ ise $a_1$?`, R`$1$`, R`İkinci ikili, birincinin $r^2$ katıdır.`, R`$a_3+a_4=r^2(a_1+a_2)$|$r^2=9\Rightarrow r=3$|$a_1(1+3)=4\Rightarrow a_1=1$`]) ] });

p({ kod: '12.2.1.4', ad: 'İkisi bir arada ve problemler', kz: 'Diziler yardımıyla gerçek hayat durumları ile ilgili problemler çözer.', radar: ['2 soru', '2023-26'], ic: [
  fikir(R`Üç terim **aritmetikse** ortadaki toplamın yarısı, **geometrikse** karesi çarpım. İki cümle, iki denklem.`),
  iki(kural(R`Art arda $x,y,z$ $$\text{aritmetik: }2y=x+z$$ $$\text{geometrik: }y^2=xz$$`), taktik('Üç terimi ortadan yaz', R`Aritmetik: $\;y-d,\;y,\;y+d$ (toplam $3y$)<br>Geometrik: $\;\f yr,\;y,\;yr$ (çarpım $y^3$)<br>Bir bilinmeyen baştan düşer.`)),
  iki(ornek(R`$x-2,\;x+1,\;x+7$ geometrik dizi ise $x$?`, [R`$(x+1)^2=(x-2)(x+7)$`, R`$2x+1=5x-14$`, R`$x=\kir5$ ($3,6,12$ ✓)`]),
    ornek(R`Salonun ilk sırasında 20 koltuk var, her sırada 2 artıyor. 10 sırada kaç koltuk?`, [R`$a_{10}=20+18=38$`, R`$\f{10}2(20+38)$`, R`$\kir{290}$`])),
  goz(R`Üç sayı hem aritmetik hem geometrik dizi oluşturuyor`, R`İki denklemi yazıp uzun uzun çözer.`, R`$2y=x+z$ ve $y^2=xz$ ise $(x-z)^2=0$: **hepsi eşit**. $r=1,\;d=0$.`, R`İki şart birden geliyorsa sonuç genelde **çok özel** bir durumdur. Önce en basit örneği dene: $5,5,5$.`),
  somut(R`Sıçrayan topta tek hesapta iki tuzak var: "4. kez yere vurduğunda" ile "4. sekişteki yükseklik" farklı. Küçük bir çizimle **ilk düşüşü** ayrı yaz.`),
  sira([R`Artan aritmetik dizi oluşturan üç sayının toplamı 12'dir. Üçüncüye 2 eklenince geometrik dizi oluyor. En küçük sayı?`, R`$2$`, R`Ortadaki sayı toplamdan hemen çıkar: $12:3=4$.`, R`$4-d,\;4,\;4+d$|$16=(4-d)(6+d)\Rightarrow d^2+2d-8=0$|$d=2$: sayılar $2,4,6$; en küçük $2$`], [R`16 m'den bırakılan top her sekişte bir önceki yüksekliğinin yarısına çıkıyor. 4. sekişte kaç m yükselir?`, R`$1$`, R`16 bir sekiş yüksekliği değil, bırakılma yüksekliğidir.`, R`1. sekiş $8$|Sonra $4,\;2$|4. sekiş $1$ m`]) ] });
