<!--
seviyeler:
-->
# Bilgisayar ve programlar

Cpu seviyesini bitirince üstteki **🖥 Bilgisayar** sekmesi açılır. İşlemcin
belleğe, ekrana, klavyeye ve MatMul'a bağlıdır. Daha önce denemek için ana
sayfada **GPU atölyesi → Çalıştır → CPU + GPU ile çalıştır** yolunu izle.
Bu oturumda emülatörle Bilgisayar sekmesine geri dönebilirsin.

![Devre tahtası üzerinde mantık çipleri](img/foto-breadboard.jpg)

*Gerçek hayatta da başlangıç böyle: bir devre tahtası, birkaç mantık çipi
ve teller.*

## Bellek haritası

İşlemci sadece "şu adrese oku/yaz" der. Hangi adreste ne olduğuna
**bellek haritası** karar verir:

| Adres | Ne var |
|---|---|
| `0x00000000` | RAM (16 MB). Program buraya yüklenir, işlemci buradan başlar |
| `0x10000000` | konsol: yazılan bayt ekrana basılır; okunca sıradaki tuşu verir |
| `0x10000004` | zaman: açılıştan beri geçen milisaniye |
| `0x10000008` | klavye: sıradaki tuş olayı (bit 8 = basıldı, alt bayt = tuş) |
| `0x1000000C` | buraya yazınca ekran güncellenir |
| `0x10000010`, `0x10000014` | ekran genişliği ve yüksekliği |
| `0x10000018` | rastgele sayı |
| `0x10000020` | GPU A: dört satır |
| `0x10000024` | GPU B: iki sütun, yazınca işlemi başlatır |
| `0x10000028` | GPU OUT: son sonuç |
| `0x1000002C` | GPU: sıfırlamadan bu yana işlem sayısı |
| `0x11000000` | ekran: 320×200 piksel, her biri bir `0x00RRGGBB` kelimesi |

Buna **bellek eşlemeli giriş/çıkış** (memory-mapped I/O) denir. Ekrana bir
şey çizmek için özel bir komut gerekmez, sadece `sw`. Gerçek bilgisayarlar da
çoğunlukla böyle çalışır.

## GPU'ya veri gönder

Bu programı `.s` dosyası olarak yükle. İşlemci A ve B'yi yazar, ardından
sonucu `a0` yazmacına okur. Durduğunda `a0` değeri `0x83211111`, GPU işlem
sayısı 1 olmalı. Sonucu tekrar okumak yeni bir işlem başlatmaz.

```asm
        li t0, 0x10000020
        li t1, 0xFF070301
        sw t1, 0(t0)
        li t1, 0xFF01
        sw t1, 4(t0)
        lw a0, 8(t0)
        ebreak
```

Sonucu nasıl okuyacağını [GPU sayfasında](gpu.md) öğrenebilirsin.

## İlk program

```asm
        li   t1, 0x10000000     # konsolun adresi
        li   t0, 'H'
        sb   t0, 0(t1)          # 'H' yaz
        li   t0, 'i'
        sb   t0, 0(t1)          # 'i' yaz
        ebreak                  # dur
```

**Örnekler** bölümünde hazır programlar var: *Merhaba* (konsol), *Renkler*
(ekran) ve *Klavye* (ok tuşlarıyla kare).

## Hız: ⚡ ve 🚀

| Mod | Ne simüle edilir | Hız (yaklaşık) |
|---|---|---|
| ⚡ kapalı | her şey NAND seviyesinde | ~1 500 komut/sn |
| ⚡ açık | testi geçmiş çipler, aynı davranışı gösteren hızlı modellerle | ~100 000 komut/sn |
| 🚀 Turbo | referans işlemci (seninkinin test edildiği) | ~200 000 000 komut/sn |

⚡ açıkken sonuç değişmez: her model, senin çipinin geçtiği testin
aynısından geçer. Çip tasarımcıları da böyle çalışır. Önce hızlı bir
davranış modeli yazılır, sonra kapı seviyesindeki devre bu modelle
karşılaştırılır.

## C programları

Assembly yazmak uzun sürer. Bunun yerine C yazıp bir **derleyiciyle**
RISC-V komutlarına çevirebilirsin:

```c
#include <stdio.h>
#include <makine.h>

int main(void) {
    printf("Merhaba C!\n");
    for (int t = 0;; t++) {
        for (int i = 0; i < 320 * 200; i++)
            MK_SCREEN[i] = (i + t) * 0x010203;
        mk_show();
    }
}
```

```sh
make build-c SRC=program.c        # ya da: sdk/build.sh program.c
```

Çıkan `program.elf`'i **Dosyadan yükle** ile aç.

## Doom

1993'ün efsane oyunu **Doom**, C ile yazılmış ve kaynak kodu açık. Onu
RISC-V için derleyip senin bilgisayarında çalıştırabilirsin:

```sh
make build-doom
```

Sonra **👹 Doom** → **🎮 Oyna**. Oklar yürür, Ctrl ateş eder, boşluk
kapı açar. F10 ile çıkılır.

Doom saniyede on milyonlarca komut ister, bu yüzden 🚀 Turbo ile çalışır.
Ama çalışan program **aynı**: senin işlemcinin test edildiği komut seti, aynı
bellek haritası, aynı ekran. Elinde bir NAND kapısıyla başladın ve sonunda
gerçek bir bilgisayar yaptın.

## Daha ileri

- **Nand2Tetris** ("From NAND to Tetris"): bu oyuna ilham veren kurs ve
  kitap.
- **Ben Eater**'ın "8-bit breadboard computer" videoları: aynı yolculuk,
  gerçek çiplerle.
- **"Digital Design and Computer Architecture: RISC-V Edition"** (Harris &
  Harris): tek çevrimli ve boru hattılı RISC-V'nin ayrıntılı anlatımı.
- RISC-V belirtimi: <https://riscv.org/specifications/>
