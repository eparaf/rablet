import { R, C, ciz, bolum, kural, somut, taktik, tuzak, ornek, fikir, orta, iki } from '../ayt-matematik/lib.mjs';
import { RENK, ek, liste, mad, dene } from './kart.mjs';
const p = bolum({ ad: 'Fiiller', renk: RENK.fiil, toplam: 0, baslik: '9 yılın analizi: doğrudan soru yok',
  resim: ciz(200, 150, (s) => { s.ok(14, 110, 188, 110, { c: C.gri }); [['geldi', 38], ['geliyor', 100], ['gelecek', 160]].forEach(([t, x], i) => { s.nokta(x, 110, { c: i === 1 ? C.kir : C.k, r: 5 }); s.t(x, 92, t, { b: 1, s: 20, c: i === 1 ? C.kir : C.k }); }); s.kisi(100, 60, 1, { c: C.mavi }); s.t(100, 138, 'dün · şimdi · yarın', { s: 17, c: C.gri }); }),
  giris: R`Fiil cümlenin **motorudur**: ne yapıldığını, ne zaman yapıldığını ve kimin yaptığını tek sözcükte taşır. "Gelemeyecekmişsiniz" tek sözcük, koca bir cümle.`,
  tipler: [['Kip, kişi, anlam kayması', 0, 'gelmedi'], ['Ek fiil', 0, 'şıklarda geçti'], ['Çatı', 0, 'gelmedi']],
  analiz: R`2018-2026 arasında fiil tek başına hiç sorulmadı. Ama **şıkların içinde** hep var: geniş zaman (20 S9), yeterlilik (21 S9), emir ve olumsuz geniş zaman (25 S10), yüklemin türü (24 S9). ==Bu bölümü hızlı oku, tabloları tanı, ezberle boğuşma.==`,
  altin: [R`Çekimli fiil = **kök + kip + kişi**: gel-iyor-um.`, R`Bir isim yüklem olmuşsa arkasında **ek fiil** vardır: çalışkan-dır.`, R`Nesne almayan fiil **geçişsiz**, işi yapanı belli olmayan fiil **edilgendir**.`] });

p({ kod: 'KİP', ad: 'Kip ve kişi', kz: 'Haber kipleri zaman söyler, dilek kipleri istek söyler.', ic: [
  orta(ek('gel|k|fiil', 'iyor|c|kip', 'uz|c|kişi'), 'geliyoruz: ne? gelmek. ne zaman? şimdi. kim? biz.'),
  iki(kural('Haber kipleri', liste([['zaman', 'ek', 'örnek'], ['görülen geçmiş', '-dı', 'geldi'], ['duyulan geçmiş', '-mış', 'gelmiş'], ['şimdiki', '-yor', 'geliyor'], ['gelecek', '-ecek', 'gelecek'], ['geniş', '-r', 'gelir / gelmez']], '1.3fr 0.7fr 1fr')), kural('Dilek kipleri', liste([['kip', 'ek', 'örnek'], ['gereklilik', '-malı', 'gelmeliyim'], ['dilek-şart', '-sa', 'gelsem'], ['istek', '-a', 'geleyim, gele'], ['emir', 'ek yok', 'gel, gelsin, gelin']], '1.2fr 0.7fr 1.3fr'))),
  kural('Birleşik çekim: iki kip üst üste', R`Kipin üstüne ek fiil gelir: **hikâye** (-dı) geliyor**du**, **rivayet** (-mış) geliyor**muş**, **şart** (-sa) geliyor**sa**. "Taşın-ır-lar-dı": geniş zamanın hikâyesi. Asıl kip **-ır**'dır.`),
  tuzak('Geniş zamanın olumsuzu', R`Olumluda -r, olumsuzda **-maz**: gerekti**rir** / gerektir**mez**. 1. kişide -r büsbütün kaybolur: gel**mem**, gel**meyiz**. Yine de geniş zamandır.`),
  dene([R`"Bekleyecekmişsiniz" fiilini çözümle.`, R`bekle-yecek-miş-siniz: gelecek zamanın rivayeti, 2. çoğul`, R`Asıl kip -ecek; -miş ek fiil. Fiil kökü "bekle-".`],
    [R`"Yeter ki o da başkalarından ayrılsın." Yüklemin kipi ve kişisi?`, R`Emir, 3. tekil kişi`, R`-sın eki emir kipinin üçüncü kişisidir. 2025'te bir şıkta aynen böyle geçti.`]),
] });

p({ kod: 'KAYMA', ad: 'Anlam (zaman) kayması', kz: 'Ek bir zamanı, anlam başka zamanı söylerse.', ic: [
  fikir(R`"Yarın İzmir'e **gidiyorum**." Ek şimdi diyor, anlam gelecek. Kip kılık değiştirmiştir. ==Eki kapat, "aslında ne zaman?" diye sor.==`),
  kural('Sık görülen kaymalar', liste([['cümle', 'ek', 'gerçek anlam'], [R`Haftaya sınava **giriyoruz**.`, 'şimdiki', 'gelecek zaman'], [R`Her sabah **koşuyor**.`, 'şimdiki', 'geniş zaman'], [R`Nasrettin Hoca bir gün göle **gider**.`, 'geniş', 'geçmiş zaman'], [R`Bu ödev bugün **bitecek**!`, 'gelecek', 'emir'], [R`Kapıyı **kapatır mısın**?`, 'geniş', 'rica, emir'], [R`Yarın erkenden **kalkıyorsun**!`, 'şimdiki', 'emir']], '1.8fr 0.7fr 1.1fr')),
  taktik(R`Cümledeki **zaman zarfını** bul (yarın, her gün, geçen yıl). Zarf ile ek anlaşamıyorsa kayma vardır.`),
] });

p({ kod: 'EK FİİL', ad: 'Ek fiil ve birleşik fiil', kz: 'İsmi yüklem yapan ek; iki sözcükten doğan fiil.', ic: [
  kural('Ek fiilin iki görevi', mad(R`**İsmi yüklem yapar:** öğretmen**im**, çalışkan**sın**, evde**ydi**, güzel**miş**, hasta**ysa**, doktor**dur**`, R`**Fiili birleşik çekime sokar:** geliyor**du**, gelecek**miş**, gelir**se**`, R`Olumsuzu **değil** ile: çalışkan **değilim**`)),
  tuzak('Ek fiil saklanabilir', R`"Deniz bugün çok **sakin**." Yüklem "sakin", ek fiili (-dir) düşmüş. Yine **isim cümlesidir**. 2024 S9'da "en doğru **adres**." böyle geldi.`),
  kural('Birleşik fiil: üç yol', liste([['tür', 'nasıl', 'örnek'], ['yardımcı fiille', 'isim + et-, ol-, eyle-', R`yardım et-, kaybol-, affet-`], ['kurallı', 'fiil + -a/-ı + bil-, ver-, dur-, kal-, gel-, yaz-', R`yapa**bil**- (yeterlilik), gidi**ver**- (tezlik), baka**kal**-, süre**gel**- (sürerlik), düşe**yaz**- (yaklaşma)`], ['anlamca kaynaşmış', 'deyimleşmiş', R`gözden düş-, kulak as-`]], '0.9fr 1.4fr 1.9fr')),
  kural('Yeterliliğin olumsuzu', R`yap-a-bil-ir → yap-**a-ma**-z. "bil-" düşer, geriye **-ama / -eme** kalır. koru-**yama**-z: "gücü yetmez" demek. Düz olumsuz ise yap-**maz**: "yapmıyor" demek.`),
  dene([R`"Yetişemedim, yetişmedim" arasındaki fark?`, R`Birincisi yeterliliğin olumsuzu, ikincisi düz olumsuz`, R`yetiş-**e-me**-dim: çabaladım, olmadı. yetiş-**me**-dim: öyle oldu ya da istemedim.`],
    [R`"Kapı açıktı, içeridekiler susmuştu." -tı ekleri aynı mı?`, R`İkisi de ek fiil; ilki ismi yüklem yapmış, ikincisi birleşik çekim`, R`açık-**tı**: isim yüklem. sus-muş-**tu**: duyulan geçmişin hikâyesi.`]),
] });

p({ kod: 'ÇATI', ad: 'Fiilde çatı', kz: 'Özneye göre dört, nesneye göre dört ad.', ic: [
  fikir(R`Çatı iki soruya cevap verir: ==İşi yapan belli mi? İşten etkilenen bir nesne var mı?== Çatı **yalnız fiil cümlelerinde** aranır.`),
  kural('Özneye göre', liste([['çatı', 'ipucu', 'örnek'], ['etken', 'İşi yapan belli.', R`Ali camı **kırdı**.`], ['edilgen', R`-l, -n. "Biri tarafından."`, R`Cam **kırıldı**. Yemek **yendi**.`], ['dönüşlü', R`-n, -l. Yapan da etkilenen de aynı.`, R`Çocuk **giyindi**, **yıkandı**.`], ['işteş', R`-ş. Birlikte ya da karşılıklı.`, R`**Kucaklaştılar**. Kuşlar **uçuştu**.`]], '0.7fr 1.5fr 1.5fr')),
  kural('Nesneye göre', liste([['çatı', 'ipucu', 'örnek'], ['geçişli', R`"Neyi, kimi, ne" sorusuna cevap verebilir.`, R`Kitabı **okudu**. (Nesne yazılmasa da: **okudu**)`], ['geçişsiz', R`Nesne alamaz.`, R`**Uyudu**, **geldi**, **düştü**.`], ['oldurgan', R`Geçişsizken -t, -r, -dır ile geçişli olur.`, R`Bebeği **uyuttu**. (uyu-t)`], ['ettirgen', R`Zaten geçişliyken bir kat daha artar.`, R`Kitabı ona **okuttu**. (oku-t)`]], '0.7fr 1.6fr 1.7fr')),
  taktik('"Onu" testi', R`Fiilin önüne **"onu"** koy: onu okudu ✓ geçişli. Onu uyudu ✗ geçişsiz. Onu gezdi ✓ geçişli.`),
  tuzak('Edilgen mi, dönüşlü mü?', R`"Saçlarını taradı, **süslendi**": kendi yaptı, dönüşlü. "Salon balonlarla **süslendi**": başkası yaptı, edilgen. Ek aynı, ==özne cansızsa neredeyse hep edilgendir.==`),
  dene([R`"Mektup yazıldı, çocuklar yazıştı, öğretmen yazdırdı." Çatıları?`, R`edilgen, işteş, ettirgen`, R`Yazan belli değil; karşılıklı; yaz- zaten geçişliydi, -dır ile bir kat daha.`],
    [R`"Bütün camlar silindi." Özne nedir, nesne var mı?`, R`Sözde özne: bütün camlar. Nesne yok`, R`Edilgen fiilde etkilenen varlık **sözde özne** olur. Bu yüzden "neyi?" sorusunu soramazsın.`]),
] });
