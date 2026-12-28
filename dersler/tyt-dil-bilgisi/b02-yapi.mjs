import { R, C, ciz, bolum, kural, somut, taktik, tuzak, ornek, fikir, orta, iki } from '../ayt-matematik/lib.mjs';
import { RENK, ek, liste, sutun, mad, dene, cik } from './kart.mjs';
const p = bolum({ ad: 'Kök, ek ve sözcükte yapı', renk: RENK.yapi, toplam: 2,
  resim: ciz(200, 150, (s) => { s.rect(10, 84, 62, 44, { f: '#e9ecf2', fs: 'solid', w: 2.4 }); s.rect(74, 84, 54, 44, { f: '#d5f0e0', fs: 'solid', w: 2.4 }); s.rect(130, 84, 58, 44, { f: '#ffe3cb', fs: 'solid', w: 2.4 }); s.t(41, 114, 'göz', { b: 1, s: 25 }); s.t(101, 114, 'lük', { b: 1, s: 25, c: C.yes }); s.t(159, 114, 'ler', { b: 1, s: 25, c: C.tur }); [30, 52, 90, 112, 148, 170].forEach((x) => s.rect(x - 6, 74, 12, 9, { w: 2 })); s.t(100, 46, 'tuğla tuğla', { s: 20, c: C.gri }); }),
  giris: R`Türkçe **lego** gibidir: kök hiç bozulmaz, ekler sırayla arkasına takılır. Parçaları ayırabilen kişi yapı sorusunu da ek sorusunu da aynı yöntemle çözer.`,
  tipler: [['Kökü isim mi fiil mi?', 1, '18 S8'], ['Yapım eki almamış sözcük', 1, '18 S11']],
  analiz: R`Doğrudan yapı sorusu 2018'den sonra gelmedi. Yine de bölüm vazgeçilmez: ses olayını, çekim ekini, fiilimsiyi ve yazımı bulmanın ilk adımı ==sözcüğü köküne ayırmak==.`,
  altin: [R`Kök ile sözcük arasında **anlam bağı** olmalı. "Balık"ın kökü "bal" değildir.`, R`**Yapım eki** yeni sözcük yapar, **çekim eki** var olan sözcüğü cümleye bağlar.`, R`Sıra değişmez: **kök + yapım + çekim**.`] });

p({ kod: 'KÖK', ad: 'Kök: isim mi, fiil mi?', kz: 'Sözcüğün anlamlı en küçük parçası.', radar: ['1 soru', '2018'], ic: [
  fikir(R`Kökün sonuna **-mek / -mak** koy. Anlamlı oluyorsa **fiil köküdür**: sev-mek, bil-mek. Olmuyorsa **isim köküdür**: göz-mek ✗, iş-mek ✗. ==Kural kısa, uygulaması: önce sözcüğün en sade, anlamı kopmayan parçasını bul.==`),
  iki(kural('Üç kök türü', liste([['tür', 'örnek'], ['isim kökü', 'göz, iş, yaş, su'], ['fiil kökü', 'gel-, yaz-, biç-'], ['ortak kök', R`Hem isim hem fiil, **anlam bağı var**: boya / boya-, barış / barış-, eski / eski-, ağrı / ağrı-`]], '0.7fr 1.6fr')), tuzak('Sesteş kök ortak kök değildir', R`**yüz** (surat) ile **yüz-** (suda) ses olarak aynı ama anlam bağı yok: **sesteş** kök. **gül** (çiçek) ile **gül-** de öyle. Ortak kökte iki anlam birbirini hatırlatır.`)),
  somut(R`"Balıkçı" sözcüğünde bal var mı? Var ama arı yok. Kök bulurken "bu parçanın sözcükle bir ilgisi var mı?" diye sor. **Balık** isim köküdür; **bal** değildir. Aynı biçimde "kelebek"te kel, "oda"da od yoktur.`),
  ornek(R`"Yaşam, yazı, işçi, bilgi" sözcüklerinden hangileri isim kökünden gelir?`, [R`yaşam: yaşa-m, yaşa- ise **yaş**-a. Kök isim: yaş.`, R`yazı: **yaz-**ı. Kök fiil.`, R`işçi: **iş**-çi. Kök isim.`, R`bilgi: **bil-**gi. Kök fiil.`, R`Cevap: **yaşam** ve **işçi**.`]),
  taktik(R`Fiil gibi duran gövdelere aldanma, bir adım daha geri git: başla- → **baş**, yaşa- → **yaş**, temizle- → **temiz**, oyna- → **oyun**. Hepsi isim kökünden çıkmış fiillerdir.`),
] });

p({ kod: 'YAPIM', ad: 'Yapım ekleri: dört yol', kz: 'İsimden isme, isimden fiile, fiilden isme, fiilden fiile.', radar: ['1 soru', '2018'], ic: [
  fikir(R`Yapım eki sözcüğün **anlamını** değiştirir; sözlükte yeni madde açtırır. "Göz" başka, "gözlük" başka, "gözlükçü" bambaşka. Yapım eki almış sözcüğe **gövde** ya da **türemiş** sözcük denir.`),
  orta(ek('göz|k|isim', 'lük|y|isimden isim', 'çü|y|isimden isim', 'ler|c|çokluk', 'den|c|ayrılma'), 'gözlükçülerden: önce yapım, sonra çekim'),
  kural('İsimden isim', sutun(4, R`**-lık** kitaplık`, R`**-lı** şehirli`, R`**-sız** susuz`, R`**-cı** sütçü`, R`**-cık** kitapçık`, R`**-daş** vatandaş`, R`**-sal** bilimsel`, R`**-ıncı** ikinci`, R`**-er** üçer`, R`**-ca** Türkçe`, R`**-msı** ekşimsi`)),
  kural('İsimden fiil', sutun(4, R`**-la** suçla-`, R`**-al** azal-`, R`**-l** kısal-, doğrul-`, R`**-ar** morar-`, R`**-a** kana-, yaşa-`, R`**-sa** susa-`, R`**-ımsa** benimse-`, R`**-da** fısılda-`, R`**-kır** hıçkır-`)),
  kural('Fiilden isim', sutun(4, R`**-gı** sevgi`, R`**-ı** yazı`, R`**-ım** seçim`, R`**-gın** bilgin`, R`**-ıcı** yapıcı`, R`**-ak** durak`, R`**-ç** sevinç`, R`**-gaç** süzgeç`, R`**-gan** çalışkan`, R`**-ıntı** ayrıntı`, R`**-k** açık`, R`**-ıt** yakıt`, R`**-ma, -ış** dondurma, giriş (kalıcı ad)`)),
  kural('Fiilden fiil', sutun(4, R`**-l** kırıl-`, R`**-n** giyin-`, R`**-ş** görüş-`, R`**-t** okut-`, R`**-dır** yaptır-`, R`**-r** içir-`) + R`<p style="margin-top:6px">Bunlara **çatı ekleri** denir; fiil bölümünde yeniden karşına çıkacak.</p>`),
  tuzak('Benzeyen ekler', mad(R`**-ı:** yaz**ı** (yapım, fiilden isim), kapıy**ı** açtı (çekim, belirtme), kız**ı** geldi (çekim, iyelik).`, R`**-ım:** ölü**m**, seç**im** (yapım), kitab**ım** (çekim, iyelik).`, R`**-la:** taş**la**- (yapım, fiil yapar), taş**la** kırdı (ile).`, R`**-ma:** dondur**ma** yedik (yapım), gel**me** (olumsuzluk).`)),
  dene([R`"Yolculuklarımızdaki" sözcüğünü eklerine ayır.`, R`yol-cu-luk-lar-ımız-da-ki`, R`-cu, -luk yapım; -lar çokluk, -ımız iyelik, -da bulunma. Sondaki -ki sıfat yapan aitlik eki.`],
    [R`"Kapıcı, kapıdan, kapılar, kapım" sözcüklerinden hangisi türemiştir?`, R`Yalnız kapıcı`, R`-cı yeni bir anlam (meslek) kurdu. Ötekiler hâlâ "kapı"; ekleri çekim eki.`]),
] });

p({ kod: 'YAPI', ad: 'Basit, türemiş, birleşik', kz: 'Sözcük hangi yolla kurulmuş?', ic: [
  kural('Üç yapı', liste([['yapı', 'nasıl anlaşılır', 'örnek'], ['basit', R`Yapım eki **yok**. Çekim eki olabilir.`, 'ev, evlerimizden, geldiler'], ['türemiş', R`En az bir **yapım eki** var.`, 'evli, sevgi, başlamak, susuzluk'], ['birleşik', R`İki sözcük **tek anlam** olmuş.`, 'hanımeli, gecekondu, kaybolmak, yapabilmek']], '0.6fr 1.3fr 1.6fr')),
  tuzak(R`"Evlerimizden" uzun görünür ama **basittir**: -ler, -imiz, -den üçü de çekim eki. "Evli" kısacık ama **türemiştir**. ==Uzunluğa değil, ekin türüne bak.==`),
  iki(orta(ek('ev|k', 'ler|c|çokluk', 'imiz|c|iyelik', 'den|c|ayrılma'), 'basit'), orta(ek('ev|k', 'li|y|isimden isim'), 'türemiş')),
  taktik('Yapım mı, çekim mi? İki soru', R`<ol><li>**Eki kaldırınca başka bir şeyden mi söz ediyorum?** gözlük → göz: evet, yapım. gözler → göz: hayır, çekim.</li><li>**Ekten sonra ne gelmiş?** Çekim ekinden sonra yapım eki neredeyse hiç gelmez. Arkasında -lık varsa önündeki de yapımdır.</li></ol>`),
  ornek(R`"Sevgisizliğin", "sevdiklerimizden", "sevimli" sözcüklerinin yapısı nedir?`, [R`sev-**gi-siz-liğ**-in: üç yapım eki. Türemiş.`, R`sev-**dik**-ler-imiz-den: -dik fiilimsi eki. Fiilimsi ekleri de yapım eki sayılır. Türemiş.`, R`sev-**im-li**: iki yapım eki. Türemiş.`]),
  dene([R`"Aslanağzı, başlık, defterlerinde, düşünebilmek" sözcüklerini yapısına göre ayır.`, R`birleşik, türemiş, basit, birleşik`, R`aslan + ağzı; baş-lık; defter-ler-i-n-de (hepsi çekim); düşün-e + bil- (kurallı birleşik fiil).`],
    [R`"Kendinden, saygılı, varlık, süreci" sözcüklerinden hangisi yapım eki almamıştır?`, R`kendinden`, R`kendi-n-den: yalnız çekim. say-gı-lı, var-lık, sür-eç-i sözcüklerinde yapım eki var. 2018'in sorusu tam böyleydi.`]),
] });

p({ kod: 'ÇIKMIŞ', ad: 'Kök ve yapı: 2 çıkmış soru', kz: 'İkisi de 2018 kitapçığından.', ic: [
  cik({ y: '2018 S8', ad: 'İsim kökünden türeyenler', oz: R`Numaralı sözcükler: etkileşim, esinlenerek, işlemcilerin, biçimde, yaşanması. Hangileri isim kökünden türemiştir?`, n: R`Sözcüğün son hâline bakar: "etkileşim bir isim, demek ki isim kökü."`, g: R`Her birini en sade parçasına indirir ve sonuna **-mek** koyar: et-, es-, iş, biç-, yaş.`, coz: [R`**et-**ki-leş-im: fiil`, R`**es-**in-len-erek: fiil`, R`**iş**-lem-ci: isim ✓`, R`**biç-**im: fiil`, R`**yaş**-a-n-ma: isim ✓`], c: 'D', t: R`"Yaşamak" fiil diye kökü de fiil sanmak. Bir adım daha geride **yaş** var.`, k: R`Şıklar ikili. İşlemci'nin "iş"ten geldiğini görmek B ve D'yi bırakır; geriye yalnız biri kalır: etkileşim mi, yaşanma mı?` }),
  cik({ y: '2018 S11', ad: 'Yapım eki almamış olan', oz: R`süreci, varlık, saygılı, kendinden, yeterliğe sözcüklerinden hangisinde yapım eki yoktur?`, n: R`En kısa sözcüğe (süreci) yönelir, "sadece -i almış" der.`, g: R`Süreç'in **sür-**'den geldiğini görür. "Kendinden"de yalnız -n- ve -den var.`, coz: [R`sür-**eç**-i ✓`, R`var-**lık** ✓`, R`say-**gı-lı** ✓`, R`kendi-n-den: yapım eki yok`, R`yet-**er-lik**-e ✓`], c: 'D', t: R`Sona gelen çekim ekini görüp ortadaki yapım ekini atlamak.`, k: R`Önce **sondaki çekim ekini sil**: süreç, varlık, saygılı, kendi, yeterlik. "Kendi" çırılçıplak kaldı.` }),
] });
