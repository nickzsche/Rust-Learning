# 12 — String, &str ve Unicode

[İçindekiler](../README.md)

Rust'ın String ve &str türleri UTF-8 kodlaması kullanır. Türkçe karakterler tek bayttan büyük olabilir. Bu yüzden bir metnin uzunluğunu ve ekrandaki karakter sayısını aynı sanma.

~~~rust
fn main() {
    let s = String::from("şeker");
    assert_eq!(s.len(), 6); // bayt
    assert_eq!(s.chars().count(), 5); // Unicode scalar
    for c in s.chars() {
        print!("{c} ");
    }
}
~~~

Bir kullanıcı tarafından algılanan karakter (grapheme cluster), birden fazla Unicode scalar içerebilir. Emoji ve birleşik harfler için unicode-segmentation gibi bir crate gerekebilir.

~~~rust
fn main() {
    let mut ad = "Rust".to_owned();
    ad.push_str(" öğreniyorum");
    let mesaj = format!("Ders: {ad}");
    assert!(mesaj.contains("Rust"));
    let parcalar: Vec<&str> = mesaj.split_whitespace().collect();
    println!("{parcalar:?}");
}
~~~

`format!` String üretir, `println!` ekrana yazar. `push` char, `push_str` &str ekler.

~~~rust
fn main() {
    let s = "şeker";
    assert_eq!(s.get(..1), None); // ş'nin ortasından kesme
    assert_eq!(s.get(..2), Some("ş"));
    assert_eq!(s.chars().nth(1), Some('e'));
    assert_eq!("  merhaba  ".trim(), "merhaba");
}
~~~

String'i s[0] ile indeksleyemezsin. Dilim sınırları UTF-8 sınırlarına uymalı. `get` geçersiz sınırda None verir. Şifre veya dosya verisi mutlaka UTF-8 olmak zorunda değildir, ham baytlar için Vec<u8> kullan.

Alıştırma: Türkçe bir cümlenin bayt, scalar ve kelime sayılarını ayrı hesapla.

---
[Önceki bölüm](11-borrowing-ve-referanslar.md) · [Sonraki bölüm](13-struct-ve-method.md)
