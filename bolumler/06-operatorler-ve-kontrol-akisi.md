# 06 — Operatörler, if ve match

[İçindekiler](../README.md)

Karar vermeyi öğrenelim. `==` eşitlik karşılaştırması, `=` değer atamasıdır. `&&` ve, `||` veya, `!` değil anlamına gelir. `%` kalan hesabıdır.

~~~rust
fn main() {
    let yas = 21;
    let kayitli = true;
    if yas >= 18 && kayitli {
        println!("Giriş açık");
    } else {
        println!("Giriş kapalı");
    }

    let mesaj = if yas >= 18 { "yetişkin" } else { "çocuk" };
    println!("{mesaj}");
}
~~~

`if` yalnızca komut değil, expression (değer üreten ifade) olabilir. İki dalın türü uyumlu olmalı.

~~~rust
fn main() {
    let kod = 404;
    let mesaj = match kod {
        200..=299 => "başarılı",
        404 => "bulunamadı",
        500..=599 => "sunucu hatası",
        _ => "diğer",
    };
    assert_eq!(mesaj, "bulunamadı");
}
~~~

`match` olası durumları kapsamalı (exhaustive). `_` kalan her şey. Aralıkta `..=` son değeri de kapsar.

~~~rust
fn main() {
    let sayi = 12;
    let grup = match sayi {
        0 => "sıfır",
        n if n % 2 == 0 => "çift",
        _ => "tek",
    };
    println!("{grup}");
}
~~~

Buradaki `if` bir match guard (ek koşul). Alıştırma: 0–100 arası puanı harf notuna çevir; aralık dışını da ele al.

---
[Önceki bölüm](05-tuple-array-ve-slice.md) · [Sonraki bölüm](07-donguler.md)
