import { R, C, ciz, bolum, kural, somut, taktik, tuzak, ornek, fikir, orta, iki } from '../ayt-matematik/lib.mjs';
import { RENK, liste, mad, dene, cik } from './kart.mjs';
const p = bolum({ ad: 'Cümle türleri', renk: RENK.cumle, toplam: 1,
  resim: ciz(200, 150, (s) => { [['yüklemi', 26, '#fbdada'], ['dizilişi', 60, '#d9e7ff'], ['anlamı', 94, '#d5f0e0'], ['yapısı', 128, '#fff3c9']].forEach(([t, y, f], i) => { s.rect(40, y - 18, 120, 28, { f, fs: 'solid', w: 2 }); s.t(100, y + 3, t, { b: 1, s: 20 }); }); }),
  giris: R`Bir cümleye **dört ayrı gözlükle** bakılır: yüklemi ne, dizilişi nasıl, anlamı ne, kaç yargısı var? Aynı cümle dört ad birden alır; adlar birbirine karışmaz.`,
  tipler: [['Yükleminin türüne göre', 1, '24 S9'], ['Yapısına göre', 0, 'gelmedi']],
  analiz: R`Tek soru geldi, o da en kolay gözlükten: **isim cümlesi mi, fiil cümlesi mi?** Yapı bilgisi (sıralı, bağlı, birleşik) doğrudan sorulmadı ama ==virgül ve noktalı virgül kuralları== buna dayanıyor.`,
  altin: [R`Yüklem **fiilse** fiil cümlesi, **isimse** isim cümlesi. Ek fiil gizli olabilir.`, R`Yüklem sondaysa **kurallı**, değilse **devrik**.`, R`Yargı sayısı = yüklem + fiilimsi sayısı.`] });
p({ kod: 'YÜKLEM', ad: 'Yüklemine, dizilişine, anlamına göre', kz: 'İlk üç gözlük.', radar: ['1 soru', '2024'], ic: [
  kural('Yükleminin türüne göre', liste([['tür', 'örnek'], ['fiil cümlesi', R`Şehre erken **indim**.`], ['isim cümlesi', R`Deniz bugün **sakin**. Tek derdim **sensin**. Evde kimse **yok**.`]], '0.8fr 2fr')),
  kural('Yükleminin yerine göre', liste([['tür', 'örnek'], ['kurallı', R`Rotamı Sinop'a **çevirdim**.`], ['devrik', R`**Çevirdim** rotamı Sinop'a.`], ['eksiltili', R`Karşımızda uçsuz bucaksız bir deniz… (yüklem yok)`]], '0.8fr 2fr')),
  kural('Anlamına göre', liste([['tür', 'örnek'], ['olumlu', R`Geldi. Evde.`], ['olumsuz', R`Gel**me**di. Evde **değil**. Param **yok**.`], ['soru', R`Geldi **mi**?`], ['ünlem', R`Ne güzel bir gün**!**`]], '0.8fr 2fr')),
  tuzak('Biçim ile anlam ters düşebilir', R`"Seni sevmez **olur muyum**?" biçimce soru ve olumsuz, anlamca **olumlu**: severim. "**Ne** arar **ne** sorar" biçimce olumlu, anlamca **olumsuz**: aramaz, sormaz.`),
  dene([R`"Yoktu o yıllarda bu kadar gürültü." Üç gözlükle bak.`, R`İsim cümlesi, devrik, olumsuz`, R`Yüklem "yoktu": isim soylu + ek fiil. Başta duruyor. "Yok" olumsuzdur.`],
    [R`"Bu kahveler, denizi izlemek için en doğru adres." Yüklemi ve türü?`, R`"en doğru adres", isim cümlesi`, R`Ek fiil (-tir) düşmüş. Yüklem çekimli fiil olmadığı için isim cümlesi.`]),
] });
p({ kod: 'YAPI', ad: 'Yapısına göre', kz: 'Kaç yargı var, nasıl bağlanmış?', ic: [
  fikir(R`Tek oda, odası olan ev, yan yana evler, köprüyle bağlı evler. ==Basit, birleşik, sıralı, bağlı== cümle tam olarak budur.`),
  kural('Dört yapı', liste([['yapı', 'nasıl', 'örnek'], ['basit', 'tek yüklem, fiilimsi yok', R`Kuşlar güneye **göçtü**.`], ['birleşik', 'temel + yan cümle', R`Havalar **soğuyunca** kuşlar göçtü.`], ['sıralı', 'virgül ya da noktalı virgülle', R`Hava **soğudu,** kuşlar **göçtü**.`], ['bağlı', 'bağlaçla', R`Hava **soğudu ama** kuşlar **göçmedi**.`]], '0.7fr 1.3fr 1.8fr')),
  kural('Birleşik cümlenin çeşitleri', liste([['çeşit', 'işareti', 'örnek'], ['girişik', 'fiilimsi', R`Kapıyı **açan** çocuk gülümsedi.`], ['şartlı', '-sa / -se', R`Erken **kalkarsan** yetişirsin.`], ['iç içe', 'alıntı cümle', R`"**Yarın gelirim.**" dedi.`], ['ki\'li', 'ki bağlacı', R`Bir baktım **ki** herkes gitmiş.`]], '0.7fr 1fr 2fr')),
  iki(kural('Bağımlı sıralı', R`Ortak öge var: "**Çocuk** kalktı, yüzünü yıkadı." Özne ortak.`), kural('Bağımsız sıralı', R`Ortak öge yok: "**At** ölür, **meydan** kalır."`)),
  taktik(R`Önce **fiilimsi** ara: varsa birleşik. Yoksa **yüklemleri** say: bir ise basit, birden çoksa aradaki işarete bak: virgül sıralı, bağlaç bağlı.`),
  dene([R`"Kapıyı çaldım, bekledim fakat kimse açmadı." Yapısı?`, R`Üç yüklemli; sıralı ve bağlı`, R`çaldım, bekledim: virgülle (sıralı). fakat: bağlı. Fiilimsi yok.`],
    [R`"Güneş batarken sahilde kalan son kişi bendim." Yapısı ve yüklem türü?`, R`Girişik birleşik, isim cümlesi`, R`batar**ken**, kal**an**: iki fiilimsi, iki yan cümle. Yüklem "bendim".`]),
] });
p({ kod: 'ÇIKMIŞ', ad: 'Cümle türü: 1 çıkmış soru', kz: 'Gizli ek fiil tuzağı.', ic: [
  cik({ y: '2024 S9', ad: 'Yükleminin türü farklı olan', oz: R`Sinop gezisi. Beş cümleden hangisi, **yükleminin türüne göre** ötekilerden farklıdır?`, n: R`Devrik cümleleri (I ve V) farklı sanır; türü değil dizilişi inceler.`, g: R`Yalnız yüklemleri alt alta yazar: çevirdim, yöneldim, **adres**, istedim, öğrendim. Biri fiil değil.`, coz: [R`I: çevirdim, II: uğradım … yöneldim, IV: istedim, V: öğrendim: **fiil**`, R`III: bu çay bahçeleri **en doğru adres**(tir): **isim**`], c: 'C', t: R`III. cümlede -dir yazmadığı için yüklemi bulamamak, "izlemek, öğrenmek"i yüklem sanmak.`, k: R`"Türü" dediğinde yalnız **isim mi fiil mi**; "yeri" ya da "dizilişi" dediğinde **devrik mi kurallı mı**. Soru kökünü çiz.` }),
] });
