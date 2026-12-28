import { R, C, ciz, bolum, kural, somut, taktik, tuzak, ornek, fikir, orta, iki } from '../ayt-matematik/lib.mjs';
import { RENK, liste, mad, dene } from './kart.mjs';
const p = bolum({ ad: 'Anlatım bozukluğu', renk: RENK.bozuk, toplam: 0, baslik: '9 yılın analizi: hiç gelmedi',
  resim: ciz(200, 150, (s) => { s.line(16, 104, 84, 104, { w: 3 }); s.line(118, 104, 186, 104, { w: 3 }); s.line(84, 104, 94, 122, { w: 3, c: C.kir }); s.line(118, 104, 108, 124, { w: 3, c: C.kir }); s.kisi(56, 98, 1.1, { c: C.mavi }); s.t(101, 78, '?', { b: 1, s: 40, c: C.kir }); }),
  giris: R`Cümle bir köprüdür; bir tahtası fazla, eksik ya da ters çakılmışsa okur düşer. Bozukluk iki kaynaktan gelir: **anlam** ve **yapı**.`,
  tipler: [['Anlatım bozukluğu', 0, '2018-2026 arasında yok']],
  analiz: R`Eski sınavların gözdesiydi; **2018'den bu yana TYT'de tek soru bile gelmedi**. Yine de kısa tutarak ekledim: öge, ek ve çatı bilgini sınamanın en iyi yolu bu. ==Zamanın azsa bu bölümü en sona bırak.==`,
  altin: [R`Önce **gereksiz sözcüğü** ara: çıkarınca anlam değişmiyorsa fazladır.`, R`Sıralı cümlede her yüklemin **nesnesi ve tümleci** var mı, tek tek sor.`, R`Özne ile yüklem **tekil-çoğul** ve **olumlu-olumsuz** anlaşmalı.`] });
p({ kod: 'ANLAM', ad: 'Anlamdan doğan bozukluklar', kz: 'Fazla, yanlış ya da yanlış yerde sözcük.', ic: [
  kural('Altı tür', liste([['tür', 'bozuk', 'neden'], ['gereksiz sözcük', R`**Yaklaşık** on beş kişi **kadar** vardı.`, 'İkisi aynı şey, biri yeter.'], ['yanlış anlamda sözcük', R`Başarısına çalışkanlığı **neden oldu**.`, R`"Neden olmak" kötü sonuç ister. Doğrusu: başarısını … **sağladı**.`], ['karışan sözcük', R`Çocukların arasında **ayrıntı** yapma.`, R`Doğrusu **ayrım**. Benzer ikizler: etkin / etken, öğretim / öğrenim`], ['yanlış yerde', R`**Yeni** eve geldim ki telefon çaldı.`, R`Eve **yeni** geldim: ev yeni değil.`], ['çelişki', R`**Kesinlikle** gelmiş **olabilir**.`, 'Hem kesin hem ihtimal.'], ['mantık ve deyim', R`Değil mektup, **roman** bile yazamaz.`, R`Sıra ters. Kolay olan "bile" ile gelir: değil roman, mektup bile yazamaz.`]], '0.9fr 1.7fr 1.5fr')),
  taktik(R`Şüphelendiğin sözcüğü **parmağınla kapat**. Anlam değişmiyorsa gereksizdir: "karşılıklı selamlaştılar" → selamlaştılar (-ş zaten karşılıklı).`),
  dene([R`"Arkadaşıyla karşılıklı mektuplaşıyordu." Bozukluk?`, R`"karşılıklı" gereksiz`, R`Mektuplaşmak işteş bir fiildir; karşılıklılık zaten içinde.`],
    [R`"Şüphesiz bu sonuç onu üzmüş olmalı." Bozukluk?`, R`Çelişki: şüphesiz ile olmalı`, R`Biri kesinlik, öteki tahmin. Birini çıkar.`]),
] });
p({ kod: 'YAPI', ad: 'Yapıdan doğan bozukluklar', kz: 'Öge, ek, tamlama ve çatı hataları.', ic: [
  kural('Altı tür', liste([['tür', 'bozuk', 'doğrusu'], ['özne-yüklem', R`**Hiç kimse** gelmedi, evde **kaldı**.`, R`… **herkes** evde kaldı.`], ['nesne eksik', R`Ona güvenir, **severdi**.`, R`Ona güvenir, **onu** severdi.`], ['tümleç eksik', R`Onu arar, **danışırdı**.`, R`Onu arar, **ona** danışırdı.`], ['ek fiil eksik', R`Yemek az, ama lezzetli **değildi**.`, R`Yemek az**dı** ama …`], ['tamlama hatası', R`**Siyasi ve ekonomi** sorunları`, R`**Siyasi** sorunlar ve **ekonomi** sorunları`], ['çatı uyuşmazlığı', R`Pencere **açılıp** odayı **havalandırdı**.`, R`Pencereyi **açıp** … havalandırdı.`]], '0.9fr 1.7fr 1.7fr')),
  kural('Tekil mi, çoğul mu?', mad(R`İnsan özne çoğulsa yüklem tekil de çoğul da olur: Çocuklar geldi / geldiler ✓`, R`**Hayvan, bitki, cansız ve soyut** çoğul öznede yüklem **tekil**: Yapraklar döküldü ✓ döküldüler ✗`, R`**Ben + sen = biz**: Sen ve ben gideriz. **Sen + o = siz**: Sen ve Ali gidersiniz.`)),
  dene([R`"Kitabı çok beğendim ve hemen başladım." Bozukluk?`, R`Yer tamlayıcısı eksik: **ona** hemen başladım`, R`Beğen- "neyi" ister, başla- "neye" ister. Tek öge ikisine birden yetmez.`],
    [R`"Kuşlar sabaha kadar öttüler." Bozukluk?`, R`Özne-yüklem uyumsuzluğu: öttü`, R`Hayvan çoğul öznede yüklem tekil kullanılır.`]),
] });
