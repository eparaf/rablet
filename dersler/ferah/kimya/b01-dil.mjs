import { bolum, foto, lead, not, yan, gal, mad, akl, dik, tab } from '../kit.mjs';
const p = bolum({ ad: 'Kimyanın dili', renk: '#1f5fd0', resim: 'beher', at: '50% 40%', giris: 'Semboller, yaygın adlar, uyarı işaretleri. Hesap yok. Bildiğin an net.', sinav: 'Her yıl 8. soru', kolay: 'Kolay' });
p('Element', lead('**Tek tür** atomdan oluşur. Daha basit bir maddeye ayrılmaz.'),
  gal(3, 170, ['bakir', 'Bakır', 'Cu'], ['kukurt', 'Kükürt', 'S'], ['altin', 'Altın', 'Au']),
  yan(foto('k_element', '', 230), 'Bazı elementlerde atomlar **ikişerli** gezer: {O2}, {N2}, {Cl2}.<br><br>İki atom var ama ikisi de aynı. Hâlâ element.'));
p('Bileşik', lead('**Farklı** atomlar birbirine bağlanmıştır. Oranları hep aynıdır.'),
  yan(foto('k_bilesik', 'Her parça aynı: bir mavi, bir turuncu.', 250), foto('m_h2o', 'Su, {H2O}: iki hidrojen, bir oksijen.', 250)),
  akl('Formülde **kaç farklı büyük harf** var? Bir ise element, birden çoksa bileşik.<br>{O3} element. {CO2} bileşik.', 'Kolay yol'));
p('Karışım', lead('Maddeler yan yana durur ama birbirine **bağlanmaz**. İstediğin oranda karıştırırsın.'),
  yan(foto('cay', 'Şekerli çay bir karışımdır.', 330, { at: '50% 70%' }), foto('k_karisim', 'Mavi ile turuncu karışık ama takılı değil.', 270)),
  akl('Bileşik ancak **kimyasal** yolla ayrılır.<br>Karışım **fiziksel** yolla ayrılır: süz, buharlaştır, damıt.'));
p('Molekül her zaman bileşik değildir', gal(3, 190, ['m_o2', '{O2}', 'Molekül **ve** element'], ['m_h2o', '{H2O}', 'Molekül **ve** bileşik'], ['nacl', 'NaCl', 'Bileşik ama molekül **değil**']),
  lead('Molekül, atomların **kovalent bağla** kurduğu küçük gruptur.'),
  dik('Yemek tuzunda tek tek moleküller yoktur. İyonlar dev bir **örgü** kurar.'));
p('Fiziksel mi, kimyasal mı?', lead('Yeni bir madde oluştu mu? Tek soru bu.'),
  yan(foto('buz', '**Fiziksel.** Buz eriyince yine su.', 230), foto('pas', '**Kimyasal.** Demir pas oldu.', 230)),
  tab('1fr 1fr', ['Fiziksel', 'Kimyasal'], ['erime, donma, kaynama', '**yanma**'], ['tuzun suda çözünmesi', '**paslanma**'], ['kuru buzun gaza geçmesi', '**ekşime, çürüme**']),
  akl('Okun iki yanındaki formül aynıysa **fizikseldir**: {CO2}(k) → {CO2}(g)'));
p.dene(['{Cl2}, {CH4}, Au, {H2SO4}, {O3} içinde kaç element var?', 'Üç', '{Cl2}, Au ve {O3}. Üçünde de tek tür atom var.'], ['Su, hidrojen ile oksijene ayrılıyor. Fiziksel mi, kimyasal mı?', 'Kimyasal', 'Yeni maddeler oluştu.'], ['{N2} bileşik mi?', 'Hayır', 'İki atom var ama ikisi de azot. Element.']);
p('Adına benzemeyen semboller', not('Soru hep bunlardan gelir. Fotoğrafa bak, sembolü söyle.'),
  gal(3, 148, ['sodyum', 'Na', 'Sodyum'], ['potasyum', 'K', 'Potasyum'], ['demir', 'Fe', 'Demir'], ['bakir', 'Cu', 'Bakır'], ['gumus', 'Ag', 'Gümüş'], ['altin', 'Au', 'Altın'], ['kalay', 'Sn', 'Kalay'], ['civa', 'Hg', 'Cıva'], ['kursun', 'Pb', 'Kurşun']));
const iz = (...a) => `<div style="display:grid;grid-template-columns:repeat(4,1fr);gap:22px 12px">${a.map((x) => { const [s, ...r] = x.split(' '); return `<div style="text-align:center"><div style="font:40px/1.1 'Caveat Brush';color:var(--b)">${s}</div><div style="font-size:17px;color:#444b5b">${r.join(' ')}</div></div>`; }).join('')}</div>`;
p('Adına benzeyen semboller', not('Bunlar kolay. Bir kez oku.'), iz('H hidrojen', 'He helyum', 'Li lityum', 'Be berilyum', 'B bor', 'C karbon', 'N azot', 'O oksijen', 'F flor', 'Ne neon', 'Mg magnezyum', 'Al alüminyum', 'Si silisyum', 'P fosfor', 'S kükürt', 'Cl klor', 'Ar argon', 'Ca kalsiyum', 'Mn mangan', 'Zn çinko', 'Br brom', 'I iyot', 'Ba baryum', 'Pt platin'));
p('Sembol tuzakları', tab('1.1fr 1fr 1.4fr', ['Element', 'Doğrusu', 'Sanılan sembol kimin?'], ['Magnezyum', '**Mg**', 'Mn mangandır'], ['Potasyum', '**K**', 'P fosfordur'], ['Bakır', '**Cu**', 'Ba baryumdur'], ['Sodyum', '**Na**', 'S kükürttür'], ['Cıva', '**Hg**', 'C karbondur'], ['Kurşun', '**Pb**', 'K potasyumdur']),
  dik('P ile başlayan üç sembol karışır: **P** fosfor, **Pb** kurşun, **Pt** platin.'));
p('Asitlerin sokak adı', tab('1.2fr 1fr', ['Yaygın adı', 'Formülü'], ['Tuz ruhu', 'HCl'], ['Zaç yağı', '{H2SO4}'], ['Kezzap', '{HNO3}'], ['Sirke asidi', '{CH3COOH}']),
  foto('limonk', 'Ekşi tat asitten gelir. Limonda sitrik asit, sirkede asetik asit var.', 230), akl('Hepsinde **H** var. Asit deyince önce H ara.'));
p('Bazların ve tuzların sokak adı', tab('1.2fr 1fr', ['Bazlar', 'Formülü'], ['Sud kostik', 'NaOH'], ['Potas kostik', 'KOH'], ['Amonyak', '{NH3}']),
  tab('1.2fr 1fr', ['Tuzlar', 'Formülü'], ['Yemek tuzu', 'NaCl'], ['Yemek sodası', '{NaHCO3}'], ['Çamaşır sodası', '{Na2CO3}']),
  akl('**Na** görürsen **sud**, **K** görürsen **potas**.', 'Kolay yol'));
p('Kirecin hikâyesi', yan(foto('kirectasi', '', 210), '<h3 style="font-size:30px;color:var(--b)">1. Kireç taşı</h3>{CaCO3}<br>Dağdaki beyaz kaya.', '1.2fr 1fr'),
  yan(foto('sonmemis', '', 210), '<h3 style="font-size:30px;color:var(--b)">2. Sönmemiş kireç</h3>CaO<br>Kayayı fırında yaktın, {CO2} uçtu.', '1.2fr 1fr'),
  yan(foto('kirecsu', '', 210), '<h3 style="font-size:30px;color:var(--b)">3. Sönmüş kireç</h3>{Ca(OH)2}<br>Üstüne su döktün, cızırdadı ve söndü.', '1.2fr 1fr'),
  akl('Üçünde de ortak olan: **Ca ve O**. 2023 bunu sordu.'));
p('Uyarı işaretleri', gal(3, 128, ['ghs_yanici', 'Yanıcı', 'kolay tutuşur'], ['ghs_yakici', 'Yakıcı', 'yanmayı güçlendirir'], ['ghs_patlayici', 'Patlayıcı', ''], ['ghs_toksik', 'Zehirli', ''], ['ghs_asindirici', 'Aşındırıcı', 'cildi ve metali yer'], ['ghs_cevre', 'Çevreye zararlı', '']),
  yan(foto('radyoaktif', '', 105), '**Radyoaktif**<br>Üç yapraklı pervane.', '1fr 2fr'),
  dik('Alevin **altında daire** varsa yakıcıdır. Yanıcı kendisi yanar (benzin). Yakıcı yanmaya yardım eder (oksijen).'));
p('Laboratuvar malzemeleri', gal(3, 218, ['beher', 'Beherglas', 'karıştırma'], ['erlen', 'Erlenmayer', 'çalkalama'], ['mezur', 'Mezür', 'hacim ölçme'], ['pipet', 'Pipet', 'az sıvı **çekip aktarma**'], ['buret', 'Büret', '**damla damla** ekleme'], ['balonjoje', 'Balon joje', '**belli hacimde** çözelti']),
  not('**Ayırma hunisi** ise birbirine karışmayan sıvıları ayırır: zeytinyağı ile su.'));
p('Kimyanın dalları', lead('Her dalın tek bir sorusu var.'), tab('1fr 1.6fr', ['Dal', 'Neye bakar?'], ['Analitik', '**İçinde ne var, ne kadar var?**'], ['Organik', 'karbon bileşikleri'], ['Anorganik', 'karbon dışındaki bileşikler'], ['Biyokimya', 'canlıdaki tepkimeler'], ['Fizikokimya', 'enerji, hız, etkileşim'], ['Polimer', 'plastik, kauçuk, lif']),
  akl('Sudaki kurşunu ölçmek, kandaki şekeri ölçmek: hepsi **analitik**.'));
p.dene(['Azot trihidrürün yaygın adı ne?', 'Amonyak', '"tri" üç, "hidrür" hidrojen demek: {NH3}.'], ['Titrasyonda sıvı damla damla neyle eklenir?', 'Büret', 'Pipet çeker ve aktarır, büret damlatır.'], ['Kalay ve gümüşün sembolü?', 'Sn ve Ag', 'İkisi de adına benzemez.']);
p.soru({ y: '2025 · 8. soru', s: 'X tek tür atom içeriyor. Y kimyasal yolla iki saf maddeye ayrışıyor. X ve Y hangileri olabilir?', sk: ['{N2} ve {F2}', '{O2} ve {NH3}', 'HCl ve {P4}', 'Mg ve {Cl2}', 'NaCl ve HCl'], coz: ['X **element**, Y **bileşik** olmalı.', 'X için HCl ve NaCl olmaz: C ve E gider.', 'Y için {F2} ve {Cl2} olmaz: A ve D gider.'], c: 'B', t: 'Cümleyi önce tek sözcüğe çevir: "element", "bileşik". Sonra şıklara bak.' });
p.soru({ y: '2026 · 8. soru', s: 'X taneciklerinde iki farklı atom birbirine bağlı. Y taneciklerinde aynı atomlar ikişerli bağlı. Atomların hepsi **ametal**. Buna göre "X taneciklerindeki bağ iyoniktir" cümlesi doğru mu?', g: yan(foto('k_bilesik', 'X', 200), foto('k_element', 'Y', 200)), coz: ['X iki tür atom: bileşik. Y tek tür atom: element.', 'Ametal ile ametal **kovalent** bağ yapar.', 'O hâlde "iyoniktir" cümlesi **yanlış**. Soru da yanlışı istiyordu.'], c: 'C', t: 'İyonik bağ için **metal** gerekir. Metal yoksa iyonik de yok.' });
p.hizli(['2019', 'Hangi ad ile sembol doğru eşleşmiş?', 'Potasyum, K', 'C'], ['2020', 'Şişede alev ve ölü balık işareti var.', 'Yanıcı ve çevreye zararlı', 'C'], ['2021', 'Azot trihidrürün yaygın adı?', 'Amonyak', 'A'], ['2022', 'Alev renginden element bulmak hangi dalın işi?', 'Analitik kimya', 'A'], ['2023', 'Üç kirecin ortak elementleri?', 'Ca ve O', 'E'], ['2024', '5 mL sıvı al, 1 litreye tamamla. Hangi malzemeler?', 'Pipet ve balon joje', 'B']);
p.kapan('', ['Sud kostiğin formülü?', 'NaOH'], ['Kezzabın formülü?', '{HNO3}'], ['{O3} element mi, bileşik mi?', 'Element'], ['Kurşunun sembolü?', 'Pb'], ['Alevin altında daire varsa?', 'Yakıcı'], ['"Ne var, ne kadar?" hangi dal?', 'Analitik kimya']);
