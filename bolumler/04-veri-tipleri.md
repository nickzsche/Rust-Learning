# 04 — Veri tipleri ve dönüşümler

[İçindekiler](../README.md)

Derleyici bir değerin türünü çoğu zaman kendisi çıkarır (type inference). Gerekince iki nokta ile açıkça belirtiriz.

| Tür | Ne saklar? |
|---|---|
| i8..i128, isize | İşaretli tamsayı |
| u8..u128, usize | İşaretsiz tamsayı |
| f32, f64 | Kayan noktalı sayı |
| bool | true veya false |
| char | Unicode scalar value, tek tırnak |
| &str | UTF-8 metin dilimi |
| () | Unit, anlamlı sonuç yok |

~~~rust
fn main() {
    let adet: u32 = 3;
    let fiyat: f64 = 19.90;
    let aktif = true;
    let harf = 'ğ';
    println!("{aktif} {harf} {}", f64::from(adet) * fiyat);
}
~~~

Para hesabında kayan nokta yuvarlama hataları olabilir. Kuruşu tamsayı tutmak çoğu basit hesapta daha iyi.

~~~rust
fn main() {
    let kurus: u64 = 1990;
    let toplam = kurus * 3;
    println!("{} TL {:02} kuruş", toplam / 100, toplam % 100);
    assert_eq!(toplam, 5970);
}
~~~

## Dönüşüm ve taşma

`as` ile dönüşüm bazen değer kaybettirir. Güvenli alternatif gerektiğinde `TryFrom` kullan.

~~~rust
fn main() {
    let n = 300u16;
    assert_eq!(n as u8, 44);
    assert!(u8::try_from(n).is_err());
    assert_eq!(255u8.checked_add(1), None);
    assert_eq!(255u8.saturating_add(1), 255);
    assert_eq!(255u8.wrapping_add(1), 0);
}
~~~

Normal tamsayı taşması debug varsayılanlarında panic verir; release varsayılanlarında sarabilir. Bu profil davranışına güvenmek yerine niyetini yukarıdaki yöntemlerle açıkça göster.

Alıştırma: saniyeyi saat/dakika/saniye olarak ayır. 256 sayısını u8'e güvenli biçimde dönüştürmeyi dene.

---
[Önceki bölüm](03-degiskenler-ve-sabitler.md) · [Sonraki bölüm](05-tuple-array-ve-slice.md)
