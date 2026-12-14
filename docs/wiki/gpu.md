<!--
seviyeler: Simd4, Edge, Triangle, ScanCounter, Fill, Shade, DepthTest, FrameScan, Raster3, Dot8, MatVec4, MatMul
-->
# Grafik işlemci: GPU nasıl çalışır?

İşlemci (CPU) her işi yapabilen bir genel amaçlı çalışandır. Komutları
sırayla, birbiri ardına ve çok hızlı yürütür. Grafik işlemci (GPU) ise
başka bir soruya cevap verir: **aynı küçük işi milyonlarca kez, aynı anda**
nasıl yaparız?

Bir ekran karesini düşün. 1920 × 1080'lik bir ekranda iki milyondan fazla
piksel vardır ve saniyede 60 kare çizilir. Her pikselin rengi hesaplanmalıdır.
Bu, saniyede 120 milyondan fazla piksel eder. Ama bu hesapların hiçbiri
birbirini beklemez: sol üst pikselin rengi, sağ alttakini etkilemez. GPU bu
bağımsızlıktan yararlanır.

## CPU ile GPU arasındaki fark

| | CPU | GPU |
|---|---|---|
| Çekirdek sayısı | birkaç ile birkaç on | binlerce |
| Bir çekirdek | büyük, akıllı (dallanma tahmini, sırasız yürütme) | küçük, basit |
| İyi olduğu iş | sırayla gelen, birbirine bağlı adımlar | birbirinden bağımsız, aynı işlemler |
| Bellek | düşük gecikme (önbellekler) | yüksek bant genişliği |

Apple M1'in GPU'sunda 8 çekirdek vardır. Her çekirdekte 128 hesap birimi
bulunur; toplam 1024 birim aynı anda çalışır.

## 1. SIMD: tek komut, çok veri

GPU'nun temel yapı taşı **SIMD**'dir (Single Instruction, Multiple Data).
Geniş bir yazmaç birkaç **şeride** bölünür ve aynı işlem her şeride aynı anda
uygulanır.

**Simd4** seviyesinde 32 bitlik bir yazmacı dört 8 bitlik şeride bölersin.
Her şerit bir pikselin bir renk kanalı olabilir. Önemli kural: bir şeridin
eldesi yandakine **geçmemelidir**. Tek bir 32 bitlik toplayıcı kullanırsan,
0xFF + 1 yandaki pikseli bozar.

**Doyurmalı toplama** (saturation) da grafikte önemlidir. Bir rengi
parlatırken 200 + 100 = 300 olur; bu 8 bite sığmaz. Taşanı atarsan sonuç 44
olur: beyaz olması gereken piksel neredeyse siyaha döner. Doyurmalı toplama
sonucu 255'te tutar.

## 2. Üçgenler

Bir oyundaki her şey, karakterler, binalar, ağaçlar, üçgenlerden yapılır.
Modern oyunlarda bir karede milyonlarca üçgen olabilir. GPU'nun ana işi bu
üçgenleri piksellere çevirmektir. Buna **rasterleme** denir.

### Kenar fonksiyonu

Bir noktanın bir kenarın hangi yanında olduğunu bulmak için **kenar
fonksiyonu** kullanılır. a'dan b'ye giden bir kenar ve bir p noktası için:

```
E = (bx − ax) × (py − ay) − (by − ay) × (px − ax)
```

E'nin işareti cevabı verir. Ekranda y aşağı doğru büyür. Bu yüzden E ≥ 0
olduğunda p, kenarın **sağındadır** (ya da tam üstündedir).

**Edge** seviyesinde bunu kapılarla kurarsın. İki çarpma gerekir, ama çarpanlar
küçüktür (−31 ile 31 arası). Bu yüzden büyük çarpma birimine gerek yoktur:
altı satırlık kaydır-topla yeter. İşaret biti için son satırda toplamak yerine
çıkarırsın, çünkü ikiye tümleyen sayılarda en üst bitin değeri negatiftir.

### Üçgen testi

Bir nokta, bir üçgenin **üç kenarının da sağındaysa** üçgenin içindedir
(köşeler saat yönünde sıralandığında). **Triangle** seviyesinde üç kenar
fonksiyonunu AND ile birleştirirsin.

Köşeler ters sırada verilirse hiçbir nokta üç kenarın da sağında olmaz ve
üçgen boş çıkar. Gerçek GPU'lar bunu işe yarar bir şekilde kullanır: ters
sıralı üçgenler, bir cismin **arka yüzüdür** ve çizilmeleri gerekmez (back-face
culling).

## 3. Ekranı taramak

Bir ekran pikselleri sabit bir sırayla çizer: soldan sağa, yukarıdan aşağıya.
**ScanCounter** seviyesinde bu sırayı üreten sayacı kurarsın. x her saatte
artar; 31'den sonra 0'a döner ve y bir artar.

32 × 32'lik ekranın bir karesi 1024 saat sürer. Saniyede 60 kare için saatin
61 440 Hz olması gerekir. 1920 × 1080'lik bir ekranda bu yaklaşık 124 MHz eder.
Bu yüzden gerçek bir GPU pikselleri tek tek değil, binlercesini birden
hesaplar.

## 4. Rasterleyici

**Fill** seviyesinde parçaları birleştirirsin: sayaç ekranı tarar, üçgen testi
her piksel için "içeride mi?" sorusunu cevaplar.

Seviyeyi çözünce panelde **🖥 Dünya'da: GPU: üçgen çiz** düğmesi çıkar. Bu
düğme bir Dünya açar. Orada senin Fill çipin bir 32 × 32 ekrana bağlıdır ve
üçgeni çizer. Köşelerin girişlerine tıklayıp üçgeni değiştirebilirsin.

Örnek üçgenin köşeleri (2,3), (29,8) ve (9,27)'dir. Bir karede 309 piksel
yanar.

## 5. Renk, derinlik ve birçok üçgen

Bir sahne tek bir siyah beyaz üçgen değildir. Dört seviye daha bunu ekler:

- **Renkli Piksel (Shade):** Her piksel artık 12 bitlik bir renktir: dört bit
  kırmızı, dört bit yeşil, dört bit mavi. Uzaktaki şeyler daha koyu görünür:
  her kanal, yakınlığa göre ¼, ½, ¾ ya da tam parlaklıkla çarpılır. Üç kanal
  aynı hesabı ayrı ayrı yapar, Simd4'teki şeritler gibi.
- **Derinlik Testi (DepthTest):** Üçgenler üst üste binince hangisi görünür?
  Her piksel için en yakın şeyin yakınlığı bir bellekte, **derinlik
  tamponunda** (z-buffer) tutulur. Yeni piksel ancak daha yakınsa çizilir.
  Böylece üçgenlerin hangi sırayla çizildiği önemsizleşir.
- **Üçgen Sırası (FrameScan):** Tarayıcıya bir basamak daha eklenir: her
  kare bitince üçgen sayacı t bir artar. Her karede bir üçgen çizilir.
- **Sahne Rasterleyici (Raster3):** Hepsi bir arada: tara, içeride mi bak,
  derinliği karşılaştır, rengi hesapla.

Raster3'ü çözünce **🖥 Dünya'da: GPU: renkli sahne** düğmesi çıkar. Orada
t, dört ROM'dan üçgenin köşelerini, rengini ve yakınlığını seçer; bir RAM
derinlik tamponudur; **renkli ekran** yazılan pikselleri boyar. Dört
kare sonra sahne tamamdır: sarı üçgen en önde, mavi en arkada ve en koyu.
ROM'ları değiştirerek kendi sahneni kurabilirsin. Renkli ekranı Dünya'nın
parça listesinde de bulursun.

## 6. Gerçek bir GPU'ya giden yol

Burada kurduğun rasterleyici pikselleri tek tek hesaplar. Gerçek GPU'lar şu
fikirlerle hızlanır:

- **Paralel rasterleme:** Ekran küçük karolara (örneğin 16 × 16) bölünür. Her
  karonun pikselleri ayrı çekirdeklerde aynı anda test edilir. Kenar
  fonksiyonu bunun için çok uygundur: bir pikselden yandakine geçerken E
  sadece sabit bir sayı kadar değişir. Yani çarpma bile gerekmez, toplama
  yeter.
- **Gölgelendiriciler (shader):** Her piksel için bir program çalışır. Bu
  program rengi, ışığı ve dokuyu hesaplar. Binlerce piksel aynı programı,
  farklı verilerle çalıştırır. Bu, Simd4'teki fikrin büyük halidir.
- **Derinliği her pikselde hesaplamak:** Burada bir üçgenin yakınlığı her
  yerde aynıdır. Gerçek GPU'lar yakınlığı köşeler arasında, kenar
  fonksiyonlarının oranlarıyla karıştırır; eğik yüzeyler böyle çizilir.
- **Dokular ve önbellekler:** Resimler (dokular) özel önbelleklerden okunur.
- **Yüksek bant genişlikli bellek:** Milyonlarca pikselin verisini taşımak
  için çok geniş bir bellek yolu gerekir.

Bu bölümde kurduğun parçalar, bu dev makinelerin en küçük hücreleridir:
şeritler, kenar fonksiyonu, üçgen testi ve tarayıcı. Bir GPU, bunların
binlercesinin yan yana çalışmasıdır.

Tasarımını gerçek donanımda denemek için [Gerçek çip](silikon.md) sayfasına,
işlemcileri hızlandıran fikirler için [Hızlı işlemci](hizli.md) sayfasına bak.

## 7. CPU ve GPU birlikte

Ana sayfadan **GPU atölyesi**'ni aç. **Temizle** ile çizimi sil, bir harf çiz,
bir yuvaya ad ver ve **Kaydet**'e bas. Harfi yeniden çiz, bu kez bir pikseli
eksik bırak. **Çalıştır** ile dört şablonu karşılaştır. Çizim, şablonlar ve
program profilde saklanır. Puan bir olasılık değil, piksel örtüşmesidir:
2 × ortak piksel / (çizimdeki + şablondaki piksel sayısı). Boş şekil puan almaz.

**Al** ile L'yi yükle ve şu programı **Tek adım** ile izle:

```
ROT
SHIFT 1 -1
MATCH
```

ROT saat yönünde çeyrek tur döndürür. SHIFT sağa ve aşağıya kaydırır
(−7..7); dışarı taşan pikseller kaybolur. MIRROR sağ ve solu, INV ise açık
ve kapalı pikselleri değiştirir. Bu ön işlemleri ana bilgisayar yapar.
Son komut MATCH, işlenen çizimi sekiz satır halinde MatMul'a gönderir.

- **Dot8:** İki baytın ortak 1 bitlerini sayar. Bit 0 soldaki pikseldir.
- **MatVec4:** Dört Dot8, çizimin bir satırını dört şablonun aynı satırıyla karşılaştırır.
- **MatMul:** İki MatVec4 paralel çalışır. A'nın dört baytı şablon satırlarıdır.
  B'nin düşük baytı çizim, yüksek baytı 255'tir. Böylece OUT'un alt yarısı
  ortak pikselleri, üst yarısı şablon piksellerini sayar. Her sonuç 4 bittir.
  Örneğin A=FF070301 ve B=FF01 için OUT=83211111. İlk şablon düşük bitlerdedir.

Devre seviyesindeki **Devreye yükle** aynı satırı tuvale taşır. Dot8 ilk
şablonu, MatVec4 ilk sütunu alır. Atölyede MatMul testini geçene kadar örnek,
sonrasında testi geçen son devren kullanılır.

**CPU + GPU ile çalıştır**, işlenen çizimi ve şablonları bir RISC-V programına
veri olarak ekler. CPU matrisleri tekrar GPU'ya gönderir, sonuçları toplar,
tam yüzdeye aşağı yuvarlar ve çubukları çizer. **RISC-V kodunu kopyala** ile
programı değiştirip `.s` olarak yükleyebilirsin. Örneğin `palette` renklerini
değiştir. Kendi CPU'nu kullanmak için Cpu'yu tamamla ve Turbo'yu kapat.

| Adres | Bilgisayarın GPU yazmaçları |
|---|---|
| 0x10000020 | A: dört satır |
| 0x10000024 | B: iki sütun, yazınca hesaplanır |
| 0x10000028 | OUT: son sonuç |
| 0x1000002C | Sıfırlamadan bu yana işlem sayısı |

C'de `#include <makine.h>` ile `mk_matmul(0xFF070301u, 0xFF01u)` aynı işi yapar.
