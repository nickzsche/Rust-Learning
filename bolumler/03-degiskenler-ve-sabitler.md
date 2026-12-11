# 03 — Değişkenler, mut ve shadowing

[İçindekiler](../README.md)

Rust'ta değişkenler varsayılan olarak değiştirilemez (immutable). Bu özellik yanlışlıkla değer değiştirmemizi engeller.

~~~rust
fn main() {
    let isim = "Ada";
    let mut skor = 0;
    skor += 10;
    println!("{isim}: {skor}");
}
~~~

`mut` mutable yani değiştirilebilir anlamında. İlk değer atamasından sonra `isim = "Deniz";` yazmak derleme hatası verir.

## Sabitler

~~~rust
const MAKSIMUM_BAGLANTI: usize = 64;

fn main() {
    println!("{MAKSIMUM_BAGLANTI}");
}
~~~

`const` için tür açıkça yazılır ve değer derleme zamanında değerlendirilebilmelidir. `usize` bellek adresleme genişliğine uygun işaretsiz tamsayıdır. `static` ise sabit bir bellek konumu olan ayrı bir kavramdır; global değişkenle her zaman aynı şey değildir.

## Shadowing

~~~rust
fn main() {
    let giris = "42";
    let giris: i32 = giris.parse().expect("Geçerli sayı");
    let giris = giris + 1;
    assert_eq!(giris, 43);
}
~~~

Shadowing, aynı isimle yeni bir binding (bağlama) açmak demek. Önce metin, sonra tamsayı; `mut` ile tür değiştiremezdik. İç blokta yapılan shadowing dışarıdaki ismi değiştirmez.

~~~rust
fn main() {
    let x = 5;
    {
        let x = x * 2;
        println!("{x}"); // 10
    }
    println!("{x}"); // 5
}
~~~

Alıştırma: sıcaklık için mutable değişken kullan. Bir metni sayıya çevirirken shadowing kullan. Sonuçların türlerini tahmin et.

---
[Önceki bölüm](02-kurulum-ve-cargo.md) · [Sonraki bölüm](04-veri-tipleri.md)
