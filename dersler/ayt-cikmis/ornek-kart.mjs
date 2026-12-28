// ŞABLON: ajanlar bu biçimi izler. (2025 S27)
import { R, C, ciz } from '../ayt-matematik/lib.mjs';
export default { yil: 2025, giris: R`...`, analiz: R`...`, altin: [R`...`, R`...`, R`...`], sorular: [
  { no: 27, konu: 'Trigonometri', baslik: 'İki kat açıyı iki kez aç', zorluk: 2, sure: '60-75 sn',
    ozet: R`Payında $1-\cos4x$, paydasında $\sin4x+2\sin2x$ olan kesrin en sade hâli soruluyor. Şıklar tek kelimelik: $\sin x,\tan x,\cot x,\sec x,\cosec x$.`,
    normal: R`Karışık bir kesir görür, $\sin4x$'i hemen açmaya başlar; pay ve paydayı ayrı ayrı uzatır, ortada dört terim kalır.`,
    gor: R`$4x$ ile $2x$ yan yana: birincisi ikincisinin **iki katı**. Payda da ortak çarpan saklıyor. Şıklarda yalnız $x$ var, demek ki ==iki kez== ineceksin.`,
    fark: R`Normal öğrenci **işleme**, derece yapan **şıklara** bakarak başlıyor. Alışkanlık: sadeleştirme sorusunda kalemi oynatmadan önce şıklardaki açıyı oku, sorudaki açıyla farkını yaz ($4x\to x$: iki iniş).`,
    coz: [R`Pay: "eksi varsa sinüs" kılığı. $1-\cos4x=2\sin^2 2x$`, R`Payda: $\sin4x=2\sin2x\cos2x$, yani $2\sin2x(\cos2x+1)$`, R`$2\sin2x$ sadeleşir: $\f{\sin2x}{1+\cos2x}$`, R`Bir kez daha: $\f{2\sin x\cos x}{2\cos^2x}=\f{\sin x}{\cos x}$`],
    cevap: 'B', deger: R`$\tan x$`,
    takil: [R`**$\f{\sin2x}{1+\cos2x}$'te durmak.** Şıklarda $2x$ yok; bitmedi demek. Aynı hamleyi tekrar et.`, R`**Payı $\sin^24x+\cos^24x-\cos4x$ diye açmak.** 1'i öldüren kılık varken 1'i büyütmek yolu uzatır.`, R`Paydada $2\sin2x$'i **ortak paranteze almayı** görmezsen hiçbir şey sadeleşmez. İki terimde de $\sin2x$ olduğunu fark et.`],
    trik: R`$\f{1-\cos2\theta}{\sin2\theta}=\tan\theta$ ve $\f{\sin2\theta}{1+\cos2\theta}=\tan\theta$ ikilisini ezberle. Emin olmak için $x=30\d$ dene: $\f{1+\f12}{\f{\sqrt3}{2}+\sqrt3}=\f{1}{\sqrt3}=\tan30\d$.` },
] };
